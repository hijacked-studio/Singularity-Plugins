#[must_use]
pub fn json_extract_u32(json: &str, key: &str) -> Option<u32> {
    extract_number_str(json, key)?.parse::<u32>().ok()
}

#[must_use]
pub fn json_extract_u64(json: &str, key: &str) -> Option<u64> {
    extract_number_str(json, key)?.parse::<u64>().ok()
}

#[must_use]
pub fn json_extract_i64(json: &str, key: &str) -> Option<i64> {
    extract_number_str(json, key)?.parse::<i64>().ok()
}

#[must_use]
pub fn json_extract_f32(json: &str, key: &str) -> Option<f32> {
    let val = extract_number_str(json, key)?.parse::<f32>().ok()?;
    val.is_finite().then_some(val)
}

#[must_use]
pub fn json_extract_bool(json: &str, key: &str) -> Option<bool> {
    let rest = find_top_level_value_start(json, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[must_use]
pub fn json_extract_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let rest = find_top_level_value_start(json, key)?;
    let body = rest.strip_prefix('"')?;
    let end = scan_string_end(body)?;
    body.get(..end)
}

/// Extracts a top-level string field and decodes JSON escapes including `\uXXXX` surrogate pairs.
#[must_use]
pub fn json_extract_str_unescaped(json: &str, key: &str) -> Option<String> {
    let raw = json_extract_str(json, key)?;
    unescape_json_str(raw)
}

fn extract_number_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let rest = find_top_level_value_start(json, key)?;
    let end = rest
        .bytes()
        .position(|b| !matches!(b, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E'))
        .unwrap_or(rest.len());
    let slice = rest.get(..end)?;
    (!slice.is_empty()).then_some(slice)
}

pub(super) fn scan_string_end(body: &str) -> Option<usize> {
    let mut esc = false;
    for (idx, b) in body.bytes().enumerate() {
        if esc {
            esc = false;
            continue;
        }
        if b == b'\\' {
            esc = true;
            continue;
        }
        if b == b'"' {
            return Some(idx);
        }
    }
    None
}

/// Scans ONLY top-level key-value pairs inside a JSON object, skipping nested `{...}`, `[...]`,
/// and string literal contents so keys inside strings or child objects never false-match.
pub(super) fn find_top_level_value_start<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let s = json.trim_start();
    let mut rest = s.strip_prefix('{')?;
    // BOUNDED: each iteration consumes a key-value pair and shortens `rest`.
    loop {
        rest = rest.trim_start();
        if rest.starts_with('}') || rest.is_empty() {
            return None;
        }
        if let Some(after_comma) = rest.strip_prefix(',') {
            rest = after_comma.trim_start();
        }
        let key_body = rest.strip_prefix('"')?;
        let key_end = scan_string_end(key_body)?;
        let raw_key = key_body.get(..key_end)?;
        let after_key = key_body.get(key_end + 1..)?.trim_start();
        let val_start = after_key.strip_prefix(':')?.trim_start();
        let key_matches = raw_key == key
            || (raw_key.contains('\\') && unescape_json_str(raw_key).as_deref() == Some(key));
        if key_matches {
            return Some(val_start);
        }
        rest = skip_json_value(val_start)?;
    }
}

pub(super) fn skip_json_value(input: &str) -> Option<&str> {
    let s = input.trim_start();
    let first = s.as_bytes().first()?;
    match first {
        b'"' => {
            let body = s.get(1..)?;
            let end = scan_string_end(body)?;
            body.get(end + 1..)
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut in_str = false;
            let mut esc = false;
            for (idx, b) in s.bytes().enumerate() {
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
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            return s.get(idx + 1..);
                        }
                    }
                    _ => {}
                }
            }
            None
        }
        _ => {
            let end = s
                .bytes()
                .position(|b| matches!(b, b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t'))
                .unwrap_or(s.len());
            s.get(end..)
        }
    }
}

fn parse_hex4(bytes: &[u8]) -> Option<u16> {
    if bytes.len() < 4 {
        return None;
    }
    let mut val = 0u16;
    for &b in &bytes[..4] {
        let d = match b {
            b'0'..=b'9' => u16::from(b - b'0'),
            b'a'..=b'f' => u16::from(b - b'a' + 10),
            b'A'..=b'F' => u16::from(b - b'A' + 10),
            _ => return None,
        };
        val = (val << 4) | d;
    }
    Some(val)
}

fn unescape_json_str(raw: &str) -> Option<String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices();
    // BOUNDED: each iteration advances `chars`.
    while let Some((_, ch)) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let (_, esc) = chars.next()?;
        let simple = match esc {
            '"' => Some('"'),
            '\\' => Some('\\'),
            '/' => Some('/'),
            'b' => Some('\u{0008}'),
            'f' => Some('\u{000C}'),
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            _ => None,
        };
        if let Some(c) = simple {
            out.push(c);
        } else if esc == 'u' {
            out.push(decode_unicode_escape(&mut chars)?);
        } else {
            return None;
        }
    }
    Some(out)
}

fn decode_unicode_escape(chars: &mut std::str::CharIndices<'_>) -> Option<char> {
    let u1 = parse_hex4(chars.as_str().as_bytes())?;
    for _ in 0..4 {
        let _ = chars.next();
    }
    if !(0xD800..=0xDBFF).contains(&u1) {
        return char::from_u32(u32::from(u1));
    }
    let rem = chars.as_str().as_bytes();
    if !rem.starts_with(b"\\u") {
        return None;
    }
    let u2 = parse_hex4(&rem[2..])?;
    if !(0xDC00..=0xDFFF).contains(&u2) {
        return None;
    }
    for _ in 0..6 {
        let _ = chars.next();
    }
    let cp = 0x1_0000 + (u32::from(u1 - 0xD800) << 10) + u32::from(u2 - 0xDC00);
    char::from_u32(cp)
}
