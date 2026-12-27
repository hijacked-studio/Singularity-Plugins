//! Zero-DOM streaming JSON extractor for provider `/models` endpoints (handles multi-MB catalogs).

use crate::providers::ProtocolDialect;

pub(crate) const MAX_LIVE_MODELS: usize = 1000;
const MAX_ERR_HEAD_BYTES: usize = 2048;
const MAX_STACK_DEPTH: usize = 64;
const MAX_KEY_BYTES: usize = 32;
const MAX_VAL_BYTES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContainerFrame {
    Obj { expect_key: bool, want_value: bool },
    Arr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaptureKind {
    None,
    RootKey,
    ItemKey,
    ItemVal,
}

/// Incremental byte-level extractor for `{"data":[{"id":...}]}`, `{"models":[{"name":...}]}`,
/// and top-level `[{"id":...}]` responses with O(1) memory overhead per skipped field.
#[derive(Debug)]
pub(crate) struct ModelsStreamExtractor {
    provider_id: String,
    dialect: ProtocolDialect,
    is_ollama: bool,
    models: Vec<String>,
    err_head: String,
    stack: Vec<ContainerFrame>,
    target_arr_depth: Option<usize>,
    root_key_matches: bool,
    in_str: bool,
    escape: bool,
    unicode_rem: u8,
    unicode_acc: u16,
    high_surrogate: Option<u16>,
    utf8_pending: Vec<u8>,
    capturing: CaptureKind,
    str_buf: String,
    str_overflow: bool,
    overflow_depth: usize,
}

impl ModelsStreamExtractor {
    #[must_use]
    pub(crate) fn new(provider_id: &str, dialect: ProtocolDialect, is_ollama: bool) -> Self {
        Self {
            provider_id: provider_id.to_owned(),
            dialect,
            is_ollama,
            models: Vec::new(),
            err_head: String::new(),
            stack: Vec::new(),
            target_arr_depth: None,
            root_key_matches: false,
            in_str: false,
            escape: false,
            unicode_rem: 0,
            unicode_acc: 0,
            high_surrogate: None,
            utf8_pending: Vec::with_capacity(4),
            capturing: CaptureKind::None,
            str_buf: String::new(),
            str_overflow: false,
            overflow_depth: 0,
        }
    }

    #[must_use]
    pub(crate) fn provider_id(&self) -> &str {
        &self.provider_id
    }
    #[must_use]
    pub(crate) fn err_head(&self) -> &str {
        &self.err_head
    }
    #[must_use]
    pub(crate) fn into_models(self) -> Vec<String> {
        self.models
    }

    pub(crate) fn feed_chunk(&mut self, chunk: &str) {
        self.feed_chunk_err_head(chunk);
        for &b in chunk.as_bytes() {
            if self.in_str {
                self.feed_string_byte(b);
            } else {
                self.feed_outside_byte(b);
            }
        }
    }

    fn feed_chunk_err_head(&mut self, chunk: &str) {
        if self.err_head.len() < MAX_ERR_HEAD_BYTES {
            let mut end = chunk.len().min(MAX_ERR_HEAD_BYTES - self.err_head.len());
            while end > 0 && !chunk.is_char_boundary(end) {
                end -= 1;
            }
            self.err_head.push_str(&chunk[..end]);
        }
    }

    fn feed_outside_byte(&mut self, b: u8) {
        if self.overflow_depth > 0 {
            match b {
                b'"' => self.begin_string(),
                b'{' | b'[' => self.overflow_depth = self.overflow_depth.saturating_add(1),
                b'}' | b']' => self.overflow_depth -= 1,
                _ => {}
            }
            return;
        }
        match b {
            b'"' => self.begin_string(),
            b'{' => self.open_container(true),
            b'[' => self.open_container(false),
            b'}' | b']' => self.close_container(),
            b':' => {
                if let Some(ContainerFrame::Obj { expect_key, .. }) = self.stack.last_mut() {
                    *expect_key = false;
                }
            }
            b',' => {
                if self.stack.len() == 1 {
                    self.root_key_matches = false;
                }
                if let Some(ContainerFrame::Obj {
                    expect_key,
                    want_value,
                }) = self.stack.last_mut()
                {
                    *expect_key = true;
                    *want_value = false;
                }
            }
            b' ' | b'\t' | b'\r' | b'\n' => {}
            _ => {
                if let Some(ContainerFrame::Obj { want_value, .. }) = self.stack.last_mut() {
                    *want_value = false;
                }
            }
        }
    }

    fn begin_string(&mut self) {
        (
            self.in_str,
            self.escape,
            self.unicode_rem,
            self.high_surrogate,
            self.str_overflow,
        ) = (true, false, 0, None, false);
        self.utf8_pending.clear();
        self.str_buf.clear();
        self.capturing = self.classify_string();
    }

    fn classify_string(&self) -> CaptureKind {
        if self.overflow_depth > 0 {
            return CaptureKind::None;
        }
        let depth = self.stack.len();
        let top = self.stack.last().copied();
        if depth == 1
            && matches!(
                top,
                Some(ContainerFrame::Obj {
                    expect_key: true,
                    ..
                })
            )
        {
            return CaptureKind::RootKey;
        }
        if let Some(arr_d) = self.target_arr_depth
            && depth == arr_d + 1
            && let Some(ContainerFrame::Obj {
                expect_key,
                want_value,
            }) = top
        {
            if expect_key {
                return CaptureKind::ItemKey;
            }
            if want_value {
                return CaptureKind::ItemVal;
            }
        }
        CaptureKind::None
    }

    fn feed_string_byte(&mut self, b: u8) {
        if self.unicode_rem > 0 {
            self.feed_unicode_hex(b);
            return;
        }
        if self.escape {
            self.escape = false;
            self.feed_escape(b);
            return;
        }
        if b == b'\\' {
            self.escape = true;
            return;
        }
        if b == b'"' {
            self.finish_string();
            return;
        }
        if self.capturing == CaptureKind::None || self.str_overflow {
            return;
        }
        if b < 0x80 {
            self.push_char(b as char);
        } else {
            self.utf8_pending.push(b);
            if let Ok(s) = std::str::from_utf8(&self.utf8_pending) {
                let ch = s.chars().next();
                self.utf8_pending.clear();
                if let Some(c) = ch {
                    self.push_char(c);
                }
            } else if self.utf8_pending.len() >= 4 {
                self.utf8_pending.clear();
            }
        }
    }

    fn feed_escape(&mut self, b: u8) {
        let ch = match b {
            b'"' => Some('"'),
            b'\\' => Some('\\'),
            b'/' => Some('/'),
            b'b' => Some('\u{0008}'),
            b'f' => Some('\u{000C}'),
            b'n' => Some('\n'),
            b'r' => Some('\r'),
            b't' => Some('\t'),
            b'u' => {
                self.unicode_rem = 4;
                self.unicode_acc = 0;
                return;
            }
            _ => None,
        };
        if let Some(c) = ch {
            self.push_char(c);
        }
    }

    fn feed_unicode_hex(&mut self, b: u8) {
        let d = match b {
            b'0'..=b'9' => u16::from(b - b'0'),
            b'a'..=b'f' => u16::from(b - b'a' + 10),
            b'A'..=b'F' => u16::from(b - b'A' + 10),
            _ => {
                self.unicode_rem = 0;
                self.high_surrogate = None;
                return;
            }
        };
        self.unicode_acc = (self.unicode_acc << 4) | d;
        self.unicode_rem -= 1;
        if self.unicode_rem > 0 {
            return;
        }
        let u = self.unicode_acc;
        if (0xD800..=0xDBFF).contains(&u) {
            self.high_surrogate = Some(u);
        } else if (0xDC00..=0xDFFF).contains(&u) {
            if let Some(hi) = self.high_surrogate.take() {
                let cp = 0x1_0000 + (u32::from(hi - 0xD800) << 10) + u32::from(u - 0xDC00);
                if let Some(ch) = char::from_u32(cp) {
                    self.push_char(ch);
                }
            }
        } else {
            self.high_surrogate = None;
            if let Some(ch) = char::from_u32(u32::from(u)) {
                self.push_char(ch);
            }
        }
    }

    fn push_char(&mut self, ch: char) {
        let limit = match self.capturing {
            CaptureKind::None => return,
            CaptureKind::RootKey | CaptureKind::ItemKey => MAX_KEY_BYTES,
            CaptureKind::ItemVal => MAX_VAL_BYTES,
        };
        if self.str_buf.len() + ch.len_utf8() <= limit {
            self.str_buf.push(ch);
        } else {
            self.str_overflow = true;
        }
    }

    fn finish_string(&mut self) {
        self.in_str = false;
        self.utf8_pending.clear();
        let kind = std::mem::replace(&mut self.capturing, CaptureKind::None);
        let ok = !self.str_overflow;
        let by_name = self.is_ollama || self.dialect == ProtocolDialect::Gemini;
        match kind {
            CaptureKind::RootKey => {
                self.root_key_matches = ok
                    && if by_name {
                        self.str_buf == "models"
                    } else {
                        self.str_buf == "data" || self.str_buf == "models"
                    };
            }
            CaptureKind::ItemKey => {
                let target = if by_name { "name" } else { "id" };
                let matched = ok && self.str_buf == target;
                if let Some(ContainerFrame::Obj { want_value, .. }) = self.stack.last_mut() {
                    *want_value = matched;
                }
            }
            CaptureKind::ItemVal => {
                if ok {
                    self.push_model_candidate();
                }
                if let Some(ContainerFrame::Obj { want_value, .. }) = self.stack.last_mut() {
                    *want_value = false;
                }
            }
            CaptureKind::None => {}
        }
    }

    fn push_model_candidate(&mut self) {
        if self.models.len() >= MAX_LIVE_MODELS {
            return;
        }
        let raw = if self.dialect == ProtocolDialect::Gemini {
            self.str_buf
                .strip_prefix("models/")
                .unwrap_or(&self.str_buf)
        } else {
            &self.str_buf
        };
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !self.models.iter().any(|existing| existing == trimmed) {
            self.models.push(trimmed.to_owned());
        }
    }

    fn open_container(&mut self, is_obj: bool) {
        if self.stack.len() >= MAX_STACK_DEPTH {
            self.overflow_depth = 1;
            return;
        }
        if !is_obj
            && self.target_arr_depth.is_none()
            && (self.stack.is_empty() || (self.stack.len() == 1 && self.root_key_matches))
        {
            self.target_arr_depth = Some(self.stack.len() + 1);
        }
        if self.stack.len() == 1 {
            self.root_key_matches = false;
        }
        match self.stack.last_mut() {
            Some(ContainerFrame::Obj { want_value, .. }) => *want_value = false,
            Some(ContainerFrame::Arr) | None => {}
        }
        self.stack.push(if is_obj {
            ContainerFrame::Obj {
                expect_key: true,
                want_value: false,
            }
        } else {
            ContainerFrame::Arr
        });
    }

    fn close_container(&mut self) {
        let prev_len = self.stack.len();
        self.stack.pop();
        if self.target_arr_depth == Some(prev_len) {
            self.target_arr_depth = None;
        }
    }
}
