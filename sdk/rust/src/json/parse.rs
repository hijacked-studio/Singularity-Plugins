//! Additional zero-dependency JSON extraction helpers for nested objects, arrays, and pairs.

use super::extract::{find_top_level_value_start, skip_json_value};

/// Extracts a finite top-level `f64` field value.
#[must_use]
pub fn json_extract_f64(json: &str, key: &str) -> Option<f64> {
    let rest = find_top_level_value_start(json, key)?;
    let end = rest
        .bytes()
        .position(|b| !matches!(b, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E'))
        .unwrap_or(rest.len());
    let val = rest.get(..end)?.parse::<f64>().ok()?;
    val.is_finite().then_some(val)
}

/// Extracts the exact raw JSON slice (`{...}`, `[...]`, `"..."`, number, bool, or `null`)
/// for a top-level field inside a JSON object.
#[must_use]
pub fn json_extract_raw<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let start = find_top_level_value_start(json, key)?;
    let after = skip_json_value(start)?;
    let len = start.len().checked_sub(after.len())?;
    start.get(..len).map(str::trim)
}

/// Splits a top-level JSON array slice (`[...]`) into its raw element slices.
#[must_use]
pub fn json_array_elements(array_json: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let s = array_json.trim();
    let Some(inner) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) else {
        return out;
    };
    let mut rest = inner.trim_start();
    // BOUNDED: each iteration consumes one JSON array element and strictly shrinks `rest`.
    while !rest.is_empty() {
        let Some(after) = skip_json_value(rest) else {
            break;
        };
        let len = rest.len().saturating_sub(after.len());
        if let Some(elem) = rest.get(..len) {
            let trimmed = elem.trim();
            if !trimmed.is_empty() {
                out.push(trimmed);
            }
        }
        rest = after.trim_start();
        if let Some(next) = rest.strip_prefix(',') {
            rest = next.trim_start();
        } else {
            break;
        }
    }
    out
}

/// Extracts a 2-element JSON array of finite `f32` values (e.g., `[x, y]`).
#[must_use]
pub fn json_extract_f32_2(json: &str, key: &str) -> Option<[f32; 2]> {
    let raw = json_extract_raw(json, key)?;
    let elems = json_array_elements(raw);
    if elems.len() != 2 {
        return None;
    }
    let a = elems.first()?.parse::<f32>().ok()?;
    let b = elems.get(1)?.parse::<f32>().ok()?;
    (a.is_finite() && b.is_finite()).then_some([a, b])
}

/// Extracts a 2-element JSON array of `u32` values (e.g., `[start, end]`).
#[must_use]
pub fn json_extract_u32_2(json: &str, key: &str) -> Option<[u32; 2]> {
    let raw = json_extract_raw(json, key)?;
    let elems = json_array_elements(raw);
    if elems.len() != 2 {
        return None;
    }
    let a = elems.first()?.parse::<u32>().ok()?;
    let b = elems.get(1)?.parse::<u32>().ok()?;
    Some([a, b])
}
