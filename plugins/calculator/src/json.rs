//! Minimal zero-dependency JSON writer, extractor, and number formatter for Calculator v2.

use crate::state::HistoryEntry;

/// Formats a finite `f64` cleanly without floating-point noise like `0.30000000000000004`.
pub(crate) fn format_f64(v: f64) -> String {
    if !v.is_finite() {
        return "Error".to_owned();
    }
    if v == 0.0 {
        return "0".to_owned();
    }
    let abs = v.abs();
    if !(1e-6..1e12).contains(&abs) {
        let raw = format!("{v:.10e}");
        return trim_scientific(&raw);
    }
    let exp = abs.log10().floor() as i32;
    let scale_exp = (11 - exp).clamp(0, 17);
    let scale = 10_f64.powi(scale_exp);
    let rounded = (v * scale).round() / scale;
    if rounded == 0.0 {
        return "0".to_owned();
    }
    let s = format!("{rounded:.*}", scale_exp as usize);
    trim_decimal(s)
}

fn trim_decimal(mut s: String) -> String {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" || s.is_empty() {
        "0".to_owned()
    } else {
        s
    }
}

fn trim_scientific(raw: &str) -> String {
    let Some((mant, exp)) = raw.split_once('e') else {
        return raw.to_owned();
    };
    let clean_mant = trim_decimal(mant.to_owned());
    if clean_mant == "0" {
        return "0".to_owned();
    }
    format!("{clean_mant}e{exp}")
}

/// Lightweight JSON string writer with automatic comma handling.
pub(crate) struct JsonWriter {
    buf: String,
    need_comma: Vec<bool>,
}

impl JsonWriter {
    pub(crate) fn with_capacity(cap: usize) -> Self {
        Self {
            buf: String::with_capacity(cap),
            need_comma: Vec::new(),
        }
    }

    fn comma_if_needed(&mut self) {
        if let Some(flag) = self.need_comma.last_mut() {
            if *flag {
                self.buf.push(',');
            }
            *flag = true;
        }
    }

    pub(crate) fn begin_object(&mut self) -> &mut Self {
        self.comma_if_needed();
        self.buf.push('{');
        self.need_comma.push(false);
        self
    }

    pub(crate) fn end_object(&mut self) -> &mut Self {
        self.need_comma.pop();
        self.buf.push('}');
        self
    }

    pub(crate) fn begin_field_array(&mut self, key: &str) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push_str(":[");
        self.need_comma.push(false);
        self
    }

    pub(crate) fn end_array(&mut self) -> &mut Self {
        self.need_comma.pop();
        self.buf.push(']');
        self
    }

    pub(crate) fn field_str(&mut self, key: &str, val: &str) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push(':');
        push_escaped(&mut self.buf, val);
        self
    }

    pub(crate) fn field_bool(&mut self, key: &str, val: bool) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push_str(if val { ":true" } else { ":false" });
        self
    }

    pub(crate) fn field_u64(&mut self, key: &str, val: u64) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push(':');
        self.buf.push_str(&val.to_string());
        self
    }

    pub(crate) fn field_f32(&mut self, key: &str, val: f32) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push(':');
        let safe = if val.is_finite() { val } else { 0.0 };
        self.buf.push_str(&format!("{safe:.1}"));
        self
    }

    pub(crate) fn field_f64(&mut self, key: &str, val: f64) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push(':');
        if val.is_finite() {
            self.buf.push_str(&format!("{val}"));
        } else {
            self.buf.push('0');
        }
        self
    }

    pub(crate) fn field_raw(&mut self, key: &str, raw_json: &str) -> &mut Self {
        self.comma_if_needed();
        push_escaped(&mut self.buf, key);
        self.buf.push(':');
        self.buf.push_str(raw_json);
        self
    }

    pub(crate) fn finish(self) -> String {
        self.buf
    }
}

pub(crate) fn push_escaped(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out.push('"');
}

fn find_value_slice<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let bytes = json.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let str_start = i + 1;
        i += 1;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i = (i + 2).min(bytes.len());
            } else if bytes[i] == b'"' {
                break;
            } else {
                i += 1;
            }
        }
        let str_end = i;
        if i < bytes.len() {
            i += 1;
        }
        let rest = json.get(i..)?.trim_start();
        if let Some(after_colon) = rest.strip_prefix(':')
            && json.get(str_start..str_end) == Some(key)
        {
            return Some(after_colon.trim_start());
        }
    }
    None
}

fn parse_json_string(raw: &str) -> Option<(String, &str)> {
    let rest = raw.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((idx, ch)) = chars.next() {
        match ch {
            '"' => return Some((out, rest.get(idx + 1..).unwrap_or(""))),
            '\\' => {
                let (_, esc) = chars.next()?;
                match esc {
                    '"' | '\\' | '/' => out.push(esc),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000c}'),
                    'u' => {
                        let mut hex = String::with_capacity(4);
                        for _ in 0..4 {
                            hex.push(chars.next()?.1);
                        }
                        if let Ok(cp) = u32::from_str_radix(&hex, 16)
                            && let Some(decoded) = char::from_u32(cp)
                        {
                            out.push(decoded);
                        }
                    }
                    other => out.push(other),
                }
            }
            c => out.push(c),
        }
    }
    None
}

pub(crate) fn extract_str(json: &str, key: &str) -> Option<String> {
    let rest = find_value_slice(json, key)?;
    if rest.starts_with("null") {
        return None;
    }
    parse_json_string(rest).map(|(s, _)| s)
}

pub(crate) fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let rest = find_value_slice(json, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub(crate) fn extract_u32(json: &str, key: &str) -> Option<u32> {
    let rest = find_value_slice(json, key)?;
    let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    rest.get(..digits_len)?.parse::<u32>().ok()
}

pub(crate) fn extract_f64(json: &str, key: &str) -> Option<f64> {
    let rest = find_value_slice(json, key)?;
    let len = rest
        .bytes()
        .take_while(|b| matches!(b, b'-' | b'+' | b'0'..=b'9' | b'.' | b'e' | b'E'))
        .count();
    let val = rest.get(..len)?.parse::<f64>().ok()?;
    val.is_finite().then_some(val)
}

pub(crate) fn extract_history(json: &str, max_items: usize) -> Vec<HistoryEntry> {
    let Some(rest) = find_value_slice(json, "history") else {
        return Vec::new();
    };
    let Some(mut cur) = rest.strip_prefix('[') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while out.len() < max_items {
        cur = cur.trim_start();
        if cur.starts_with(']') || cur.is_empty() {
            break;
        }
        let Some(start) = cur.find('{') else {
            break;
        };
        let Some(after_start) = cur.get(start..) else {
            break;
        };
        let Some(end) = find_object_end(after_start) else {
            break;
        };
        let obj = after_start.get(..=end).unwrap_or("");
        if let (Some(expr), Some(result)) = (extract_str(obj, "expr"), extract_str(obj, "result"))
            && !result.is_empty()
        {
            out.push(HistoryEntry { expr, result });
        }
        cur = after_start.get(end + 1..).unwrap_or("");
        if let Some(after_comma) = cur.trim_start().strip_prefix(',') {
            cur = after_comma;
        }
    }
    out
}

fn find_object_end(s: &str) -> Option<usize> {
    let mut in_str = false;
    let mut escape = false;
    let mut depth = 0usize;
    for (idx, b) in s.bytes().enumerate() {
        if in_str {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}
