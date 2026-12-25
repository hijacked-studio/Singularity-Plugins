//! Minimal zero-dependency JSON reader/writer helpers for the Live Chart plugin guest.

pub(crate) fn push_json_escaped(out: &mut Vec<u8>, text: &str) {
    out.push(b'"');
    for b in text.bytes() {
        match b {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            c if c < 0x20 => {
                out.extend_from_slice(b"\\u00");
                let hi = (c >> 4) & 0xf;
                let lo = c & 0xf;
                out.push(if hi < 10 { b'0' + hi } else { b'a' + (hi - 10) });
                out.push(if lo < 10 { b'0' + lo } else { b'a' + (lo - 10) });
            }
            c => out.push(c),
        }
    }
    out.push(b'"');
}

pub(crate) fn push_f64(out: &mut Vec<u8>, val: f64) {
    if !val.is_finite() {
        out.push(b'0');
        return;
    }
    let clean = if val == 0.0 { 0.0 } else { val };
    if (clean - clean.round()).abs() < 1e-6 && clean.abs() < 1e12 {
        let i = clean.round() as i64;
        out.extend_from_slice(i.to_string().as_bytes());
    } else {
        let s = format!("{clean:.2}");
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        out.extend_from_slice(if trimmed.is_empty() {
            b"0"
        } else {
            trimmed.as_bytes()
        });
    }
}

pub(crate) fn find_key_value<'a>(json: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut i = 0usize;
    while i + key.len() < json.len() {
        if &json[i..i + key.len()] == key {
            let mut j = i + key.len();
            while j < json.len() && json[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < json.len() && json[j] == b':' {
                j += 1;
                while j < json.len() && json[j].is_ascii_whitespace() {
                    j += 1;
                }
                return Some(&json[j..]);
            }
        }
        i += 1;
    }
    None
}

pub(crate) fn extract_str(json: &[u8], key: &[u8]) -> Option<String> {
    let rest = find_key_value(json, key)?;
    if rest.first()? != &b'"' {
        return None;
    }
    parse_json_string(rest).map(|(s, _)| s)
}

pub(crate) fn parse_json_string(bytes: &[u8]) -> Option<(String, usize)> {
    if bytes.first()? != &b'"' {
        return None;
    }
    let mut out = Vec::new();
    let mut i = 1usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            return String::from_utf8(out).ok().map(|s| (s, i + 1));
        }
        if b == b'\\' && i + 1 < bytes.len() {
            i += 1;
            match bytes[i] {
                b'"' => out.push(b'"'),
                b'\\' => out.push(b'\\'),
                b'/' => out.push(b'/'),
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                b'u' if i + 4 < bytes.len() => {
                    let hex = core::str::from_utf8(&bytes[i + 1..i + 5]).ok()?;
                    let code = u32::from_str_radix(hex, 16).ok()?;
                    if let Some(ch) = char::from_u32(code) {
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    }
                    i += 4;
                }
                other => out.push(other),
            }
        } else {
            out.push(b);
        }
        i += 1;
    }
    None
}

pub(crate) fn extract_u64(json: &[u8], key: &[u8]) -> Option<u64> {
    let rest = find_key_value(json, key)?;
    let slice = if rest.first() == Some(&b'"') {
        let end = rest[1..].iter().position(|&b| b == b'"')?;
        &rest[1..1 + end]
    } else {
        let end = rest
            .iter()
            .position(|&b| !b.is_ascii_digit())
            .unwrap_or(rest.len());
        &rest[..end]
    };
    if slice.is_empty() || !slice.iter().all(u8::is_ascii_digit) {
        return None;
    }
    core::str::from_utf8(slice).ok()?.parse::<u64>().ok()
}

pub(crate) fn extract_f64(json: &[u8], key: &[u8]) -> Option<f64> {
    let rest = find_key_value(json, key)?;
    parse_f64_prefix(rest)
}

pub(crate) fn parse_f64_prefix(bytes: &[u8]) -> Option<f64> {
    let mut end = 0usize;
    while end < bytes.len() {
        let b = bytes[end];
        if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
            end += 1;
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    let s = core::str::from_utf8(&bytes[..end]).ok()?;
    let v = s.parse::<f64>().ok()?;
    v.is_finite().then_some(v)
}

pub(crate) fn extract_f64_array(json: &[u8], key: &[u8], max_items: usize) -> Vec<f64> {
    let Some(rest) = find_key_value(json, key) else {
        return Vec::new();
    };
    if rest.first() != Some(&b'[') {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut i = 1usize;
    while i < rest.len() && out.len() < max_items {
        while i < rest.len() && (rest[i].is_ascii_whitespace() || rest[i] == b',') {
            i += 1;
        }
        if i >= rest.len() || rest[i] == b']' {
            break;
        }
        if let Some(v) = parse_f64_prefix(&rest[i..]) {
            out.push(v);
        }
        while i < rest.len() && rest[i] != b',' && rest[i] != b']' {
            i += 1;
        }
    }
    out
}

pub(crate) fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

pub(crate) fn split_top_level_objects(array_bytes: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut arr_depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut start: Option<usize> = None;
    for (i, &b) in array_bytes.iter().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' => arr_depth += 1,
            b']' => {
                arr_depth -= 1;
                if depth == 0 && arr_depth <= 0 {
                    break;
                }
            }
            b'{' => {
                if depth == 0 {
                    start = Some(i);
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0
                    && let Some(s) = start.take()
                {
                    out.push(&array_bytes[s..=i]);
                }
            }
            _ => {}
        }
    }
    out
}
