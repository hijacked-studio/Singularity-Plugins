//! Zero-dependency depth-bounded RFC-8259 JSON DOM parser and serializer.

use singularity_plugin_sdk::JsonWriter;

const MAX_DEPTH: usize = 32;

/// Owned JSON value node.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum JsonValue {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonValue>),
    Obj(Vec<(String, JsonValue)>),
}

impl JsonValue {
    #[must_use]
    pub(crate) fn get(&self, key: &str) -> Option<&Self> {
        let Self::Obj(entries) = self else {
            return None;
        };
        entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    #[must_use]
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Num(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn as_f32(&self) -> Option<f32> {
        let n = self.as_f64()? as f32;
        n.is_finite().then_some(n)
    }

    #[must_use]
    pub(crate) fn as_i64(&self) -> Option<i64> {
        let n = self.as_f64()?;
        (n >= i64::MIN as f64 && n <= i64::MAX as f64).then_some(n.trunc() as i64)
    }

    /// Parses a `u64` identifier from either a JSON number or a decimal string (`U64OrString`).
    #[must_use]
    pub(crate) fn as_u64_id(&self) -> Option<u64> {
        match self {
            Self::Num(n) if n.is_finite() && *n >= 0.0 => Some(n.trunc() as u64),
            Self::Str(s) => s.trim().parse::<u64>().ok(),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn as_arr(&self) -> Option<&[Self]> {
        match self {
            Self::Arr(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn as_obj(&self) -> Option<&[(String, Self)]> {
        match self {
            Self::Obj(entries) => Some(entries.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn to_json_string(&self) -> String {
        let mut w = JsonWriter::with_capacity(64);
        write_json_value(self, &mut w);
        w.finish_string()
    }
}

/// Parses a UTF-8 JSON document with bounded nesting depth.
#[must_use]
pub(crate) fn parse_json(input: &str) -> Option<JsonValue> {
    let mut parser = Parser {
        src: input.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    (parser.pos == parser.src.len()).then_some(val)
}

/// Serializes a [`JsonValue`] into a [`JsonWriter`].
pub(crate) fn write_json_value(val: &JsonValue, w: &mut JsonWriter) {
    match val {
        JsonValue::Null => {
            w.val_raw("null");
        }
        JsonValue::Bool(b) => {
            w.val_bool(*b);
        }
        JsonValue::Num(n) => {
            w.val_raw(&format_num(*n));
        }
        JsonValue::Str(s) => {
            w.val_str(s);
        }
        JsonValue::Arr(items) => {
            w.begin_array();
            for item in items {
                write_json_value(item, w);
            }
            w.end_array();
        }
        JsonValue::Obj(entries) => {
            w.begin_object();
            for (k, v) in entries {
                w.field_raw(k, &v.to_json_string());
            }
            w.end_object();
        }
    }
}

fn format_num(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_owned();
    }
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        return format!("{}", n as i64);
    }
    n.to_string()
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        // BOUNDED: advances `self.pos` strictly until non-whitespace or EOF.
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn consume_lit(&mut self, lit: &[u8]) -> bool {
        if self.src.get(self.pos..).is_some_and(|s| s.starts_with(lit)) {
            self.pos += lit.len();
            true
        } else {
            false
        }
    }

    fn parse_value(&mut self, depth: usize) -> Option<JsonValue> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_obj(depth + 1),
            b'[' => self.parse_arr(depth + 1),
            b'"' => self.parse_string().map(JsonValue::Str),
            b't' => self.consume_lit(b"true").then_some(JsonValue::Bool(true)),
            b'f' => self.consume_lit(b"false").then_some(JsonValue::Bool(false)),
            b'n' => self.consume_lit(b"null").then_some(JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonValue::Num),
            _ => None,
        }
    }

    fn parse_arr(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Some(JsonValue::Arr(items));
        }
        // BOUNDED: consumes one value and delimiter per iteration until `]` or EOF.
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(JsonValue::Arr(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_obj(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(JsonValue::Obj(entries));
        }
        // BOUNDED: consumes one key:value pair and delimiter per iteration until `}` or EOF.
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return None;
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(JsonValue::Obj(entries));
                }
                _ => return None,
            }
        }
    }

    fn parse_number(&mut self) -> Option<f64> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digits_start = self.pos;
        // BOUNDED: advances strictly over ASCII digits up to EOF.
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == digits_start {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let frac_start = self.pos;
            while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return None;
            }
        }
        let raw = std::str::from_utf8(self.src.get(start..self.pos)?).ok()?;
        let val = raw.parse::<f64>().ok()?;
        val.is_finite().then_some(val)
    }

    fn parse_string(&mut self) -> Option<String> {
        self.pos += 1;
        let mut out = String::new();
        // BOUNDED: advances strictly through bytes until unescaped `"` or EOF.
        while let Some(b) = self.peek() {
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                out.push(self.parse_escape()?);
                continue;
            }
            if b < 0x20 {
                return None;
            }
            if b < 0x80 {
                let start = self.pos;
                self.pos += 1;
                while let Some(&nb) = self.src.get(self.pos) {
                    if (0x20..0x80).contains(&nb) && nb != b'"' && nb != b'\\' {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                let run = std::str::from_utf8(self.src.get(start..self.pos)?).ok()?;
                out.push_str(run);
            } else {
                let tail = std::str::from_utf8(self.src.get(self.pos..)?).ok()?;
                let ch = tail.chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn parse_escape(&mut self) -> Option<char> {
        let esc = self.peek()?;
        self.pos += 1;
        match esc {
            b'"' => Some('"'),
            b'\\' => Some('\\'),
            b'/' => Some('/'),
            b'b' => Some('\u{0008}'),
            b'f' => Some('\u{000C}'),
            b'n' => Some('\n'),
            b'r' => Some('\r'),
            b't' => Some('\t'),
            b'u' => self.parse_unicode_escape(),
            _ => None,
        }
    }

    fn parse_unicode_escape(&mut self) -> Option<char> {
        let u1 = self.parse_hex4()?;
        if !(0xD800..=0xDBFF).contains(&u1) {
            return char::from_u32(u32::from(u1));
        }
        if !self.consume_lit(b"\\u") {
            return None;
        }
        let u2 = self.parse_hex4()?;
        if !(0xDC00..=0xDFFF).contains(&u2) {
            return None;
        }
        let cp = 0x1_0000 + (u32::from(u1 - 0xD800) << 10) + u32::from(u2 - 0xDC00);
        char::from_u32(cp)
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let slice = self.src.get(self.pos..self.pos.checked_add(4)?)?;
        let mut val = 0u16;
        for &b in slice {
            let d = match b {
                b'0'..=b'9' => u16::from(b - b'0'),
                b'a'..=b'f' => u16::from(b - b'a' + 10),
                b'A'..=b'F' => u16::from(b - b'A' + 10),
                _ => return None,
            };
            val = (val << 4) | d;
        }
        self.pos += 4;
        Some(val)
    }
}
