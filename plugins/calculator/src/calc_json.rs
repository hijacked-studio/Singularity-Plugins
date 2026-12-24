//! Minimal `no_std` JSON extraction and `f64` formatting helpers for the Calculator guest.

use crate::arena::BufWriter;

pub(crate) fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let mut i = 0;
    let limit = haystack.len() - needle.len() + 1;
    // BOUNDED: i increments strictly to limit.
    while i < limit {
        if &haystack[i..i + needle.len()] == needle {
            return true;
        }
        i += 1;
    }
    false
}

pub(crate) fn find_json_value<'a>(json: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut i = 0;
    let limit = json.len().checked_sub(key.len())?;
    // BOUNDED: i increments strictly until limit.
    while i <= limit {
        if &json[i..i + key.len()] == key {
            let mut j = i + key.len();
            // BOUNDED: j increments strictly to json.len().
            while j < json.len() && matches!(json[j], b' ' | b'\t' | b'\r' | b'\n') {
                j += 1;
            }
            if json.get(j) == Some(&b':') {
                j += 1;
                // BOUNDED: j increments strictly to json.len().
                while j < json.len() && matches!(json[j], b' ' | b'\t' | b'\r' | b'\n') {
                    j += 1;
                }
                return Some(&json[j..]);
            }
        }
        i += 1;
    }
    None
}

pub(crate) fn extract_json_str<'a>(json: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let rest = find_json_value(json, key)?;
    if rest.first() != Some(&b'"') {
        return None;
    }
    let mut i = 1;
    // BOUNDED: i increments strictly to rest.len().
    while i < rest.len() {
        if rest[i] == b'\\' {
            i = (i + 2).min(rest.len());
            continue;
        }
        if rest[i] == b'"' {
            return Some(&rest[1..i]);
        }
        i += 1;
    }
    None
}

pub(crate) fn extract_json_bool(json: &[u8], key: &[u8]) -> Option<bool> {
    let rest = find_json_value(json, key)?;
    if rest.starts_with(b"true") {
        Some(true)
    } else if rest.starts_with(b"false") {
        Some(false)
    } else {
        None
    }
}

pub(crate) fn extract_json_number(json: &[u8], key: &[u8]) -> Option<f64> {
    let rest = find_json_value(json, key)?;
    let mut end = 0;
    // BOUNDED: end increments strictly to rest.len().
    while end < rest.len() && matches!(rest[end], b'-' | b'+' | b'0'..=b'9' | b'.' | b'e' | b'E') {
        end += 1;
    }
    if end == 0 {
        return None;
    }
    parse_f64_ascii(&rest[..end])
}

pub(crate) fn parse_f64_ascii(bytes: &[u8]) -> Option<f64> {
    let s = core::str::from_utf8(bytes).ok()?;
    s.parse::<f64>().ok()
}

pub(crate) fn write_f64<const N: usize>(out: &mut BufWriter<N>, v: f64) {
    if !v.is_finite() || v == 0.0 {
        out.push_u8(b'0');
        return;
    }
    let neg = v < 0.0;
    let abs = if neg { -v } else { v };
    if neg {
        out.push_u8(b'-');
    }
    if abs >= 1e12 || abs < 1e-6 {
        let mut exp = 0i32;
        let mut m = abs;
        let mut guard = 0usize;
        // BOUNDED: guard caps scientific normalization at 400 iterations.
        while m >= 10.0 && guard < 400 {
            m /= 10.0;
            exp += 1;
            guard += 1;
        }
        // BOUNDED: guard caps scientific normalization at 400 iterations.
        while m < 1.0 && guard < 400 {
            m *= 10.0;
            exp -= 1;
            guard += 1;
        }
        write_fixed(out, m, 6);
        out.push_u8(b'e');
        if exp < 0 {
            out.push_u8(b'-');
            write_u64(out, (-exp) as u64);
        } else {
            write_u64(out, exp as u64);
        }
        return;
    }
    write_fixed(out, abs, 6);
}

fn write_fixed<const N: usize>(out: &mut BufWriter<N>, abs: f64, max_frac: u32) {
    let scale = 1_000_000.0_f64;
    let rounded = (abs * scale + 0.5) as u64;
    let int_part = rounded / 1_000_000;
    let mut frac_part = rounded % 1_000_000;
    write_u64(out, int_part);
    if frac_part == 0 || max_frac == 0 {
        return;
    }
    let mut digits = [0u8; 6];
    let mut i = 6usize;
    // BOUNDED: i decrements strictly to 0.
    while i > 0 {
        i -= 1;
        digits[i] = b'0' + (frac_part % 10) as u8;
        frac_part /= 10;
    }
    let mut len = 6usize;
    // BOUNDED: len decrements strictly while trailing zero.
    while len > 0 && digits[len - 1] == b'0' {
        len -= 1;
    }
    if len > 0 {
        out.push_u8(b'.');
        out.push_bytes(&digits[..len]);
    }
}

fn write_u64<const N: usize>(out: &mut BufWriter<N>, mut v: u64) {
    if v == 0 {
        out.push_u8(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 0usize;
    // BOUNDED: u64 has at most 20 decimal digits.
    while v > 0 && i < 20 {
        tmp[i] = b'0' + (v % 10) as u8;
        v /= 10;
        i += 1;
    }
    // BOUNDED: i decrements strictly to 0.
    while i > 0 {
        i -= 1;
        out.push_u8(tmp[i]);
    }
}
