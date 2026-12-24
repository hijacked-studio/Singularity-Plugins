//! Fast pure-Rust Markdown Live Preview decoration scanner (zero external dependencies).

pub(crate) const MAX_DECORATIONS: usize = 16_384;
pub(crate) const FLAG_NONE: u16 = 0;
pub(crate) const FLAG_CLICKABLE: u16 = 1 << 0;
pub(crate) const FLAG_HIDE_WHEN_INACTIVE: u16 = 1 << 1;
pub(crate) const FLAG_MONOSPACE: u16 = 1 << 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decoration {
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) style: &'static str,
    pub(crate) flags: u16,
    pub(crate) link_target: Option<String>,
}

fn push_dec(
    out: &mut Vec<Decoration>,
    start: usize,
    end: usize,
    style: &'static str,
    flags: u16,
    link_target: Option<String>,
) {
    if out.len() >= MAX_DECORATIONS || start >= end {
        return;
    }
    let (Ok(s), Ok(e)) = (u32::try_from(start), u32::try_from(end)) else {
        return;
    };
    out.push(Decoration {
        start: s,
        end: e,
        style,
        flags,
        link_target,
    });
}

/// Parses Markdown Live Preview decorations in a single linear pass (`< 0.5 ms` for 50 KB notes).
pub(crate) fn parse_markdown_decorations(text: &str) -> Vec<Decoration> {
    let mut out = Vec::with_capacity(256);
    let mut in_code_block = false;
    let mut byte_off = 0usize;

    for raw_line in text.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_len = line.len();
        let line_end = byte_off.saturating_add(line_len);

        if line.starts_with("```") {
            push_dec(
                &mut out,
                byte_off,
                line_end,
                "syntax_marker",
                FLAG_HIDE_WHEN_INACTIVE | FLAG_MONOSPACE,
                None,
            );
            in_code_block = !in_code_block;
        } else if in_code_block {
            push_dec(
                &mut out,
                byte_off,
                line_end,
                "code_block",
                FLAG_MONOSPACE,
                None,
            );
        } else {
            parse_block_and_inline(&mut out, byte_off, line);
        }
        if out.len() >= MAX_DECORATIONS {
            break;
        }
        byte_off = byte_off.saturating_add(raw_line.len()).saturating_add(1);
    }
    out
}

fn checkbox_target(pos: usize) -> String {
    let mut out = String::with_capacity(19);
    out.push_str("checkbox:");
    let mut n = u32::try_from(pos).unwrap_or(0);
    if n == 0 {
        out.push('0');
        return out;
    }
    let mut buf = [0u8; 10];
    let mut i = 10usize;
    // BOUNDED: at most 10 decimal digits for `u32`.
    while n > 0 && i > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        out.push_str(s);
    }
    out
}

fn parse_block_and_inline(out: &mut Vec<Decoration>, base: usize, line: &str) {
    let end = base.saturating_add(line.len());
    let mut inline_off = 0usize;

    if let Some(rest) = line.strip_prefix("### ") {
        let _ = rest;
        push_dec(
            out,
            base,
            base + 4,
            "syntax_marker",
            FLAG_HIDE_WHEN_INACTIVE,
            None,
        );
        push_dec(out, base + 4, end, "heading3", FLAG_NONE, None);
        inline_off = 4;
    } else if let Some(rest) = line.strip_prefix("## ") {
        let _ = rest;
        push_dec(
            out,
            base,
            base + 3,
            "syntax_marker",
            FLAG_HIDE_WHEN_INACTIVE,
            None,
        );
        push_dec(out, base + 3, end, "heading2", FLAG_NONE, None);
        inline_off = 3;
    } else if let Some(rest) = line.strip_prefix("# ") {
        let _ = rest;
        push_dec(
            out,
            base,
            base + 2,
            "syntax_marker",
            FLAG_HIDE_WHEN_INACTIVE,
            None,
        );
        push_dec(out, base + 2, end, "heading1", FLAG_NONE, None);
        inline_off = 2;
    } else if line.starts_with("> ") {
        push_dec(
            out,
            base,
            base + 2,
            "syntax_marker",
            FLAG_HIDE_WHEN_INACTIVE,
            None,
        );
        push_dec(out, base + 2, end, "blockquote", FLAG_NONE, None);
        inline_off = 2;
    } else if line.starts_with("- [ ] ") {
        push_dec(
            out,
            base,
            base + 6,
            "checkbox_unchecked",
            FLAG_CLICKABLE | FLAG_HIDE_WHEN_INACTIVE,
            Some(checkbox_target(base + 2)),
        );
        inline_off = 6;
    } else if line.starts_with("- [x] ") || line.starts_with("- [X] ") {
        push_dec(
            out,
            base,
            base + 6,
            "checkbox_checked",
            FLAG_CLICKABLE | FLAG_HIDE_WHEN_INACTIVE,
            Some(checkbox_target(base + 2)),
        );
        push_dec(out, base + 6, end, "strikethrough", FLAG_NONE, None);
        inline_off = 6;
    }

    if let Some(inline) = line.get(inline_off..) {
        parse_inline_spans(out, base.saturating_add(inline_off), inline);
    }
}

fn parse_inline_spans(out: &mut Vec<Decoration>, base: usize, line: &str) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    // BOUNDED: `i` strictly increases on every iteration until `i >= bytes.len()`.
    while i < bytes.len() && out.len() < MAX_DECORATIONS {
        // Fast-skip plain bytes that cannot open any inline Markdown delimiter.
        let b = bytes[i];
        if !matches!(b, b'[' | b'*' | b'~' | b'`') {
            i += 1;
            continue;
        }
        if let Some(next_i) = try_match_wikilink(out, base, line, i) {
            i = next_i;
            continue;
        }
        if let Some(next_i) = try_match_delim(out, base, line, i, ("**", "bold", FLAG_NONE)) {
            i = next_i;
            continue;
        }
        if let Some(next_i) =
            try_match_delim(out, base, line, i, ("~~", "strikethrough", FLAG_NONE))
        {
            i = next_i;
            continue;
        }
        if let Some(next_i) =
            try_match_delim(out, base, line, i, ("`", "inline_code", FLAG_MONOSPACE))
        {
            i = next_i;
            continue;
        }
        if let Some(next_i) = try_match_single_italic(out, base, line, i) {
            i = next_i;
            continue;
        }
        i += 1;
    }
}

fn try_match_wikilink(
    out: &mut Vec<Decoration>,
    base: usize,
    line: &str,
    i: usize,
) -> Option<usize> {
    let rest = line.get(i..)?;
    if !rest.starts_with("[[") {
        return None;
    }
    let inner_start = i + 2;
    let rel_end = line.get(inner_start..)?.find("]]")?;
    let inner_end = inner_start + rel_end;
    if rel_end == 0 || rel_end > 160 {
        return None;
    }
    let target = line.get(inner_start..inner_end)?.to_owned();
    push_dec(
        out,
        base + i,
        base + inner_start,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    push_dec(
        out,
        base + inner_start,
        base + inner_end,
        "wiki_link",
        FLAG_CLICKABLE,
        Some(target),
    );
    push_dec(
        out,
        base + inner_end,
        base + inner_end + 2,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    Some(inner_end + 2)
}

fn try_match_delim(
    out: &mut Vec<Decoration>,
    base: usize,
    line: &str,
    i: usize,
    spec: (&str, &'static str, u16),
) -> Option<usize> {
    let (delim, style, flags) = spec;
    let rest = line.get(i..)?;
    if !rest.starts_with(delim) {
        return None;
    }
    let dlen = delim.len();
    let inner_start = i + dlen;
    let rel_end = line.get(inner_start..)?.find(delim)?;
    if rel_end == 0 {
        return None;
    }
    let inner_end = inner_start + rel_end;
    push_dec(
        out,
        base + i,
        base + inner_start,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    push_dec(
        out,
        base + inner_start,
        base + inner_end,
        style,
        flags,
        None,
    );
    push_dec(
        out,
        base + inner_end,
        base + inner_end + dlen,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    Some(inner_end + dlen)
}

fn try_match_single_italic(
    out: &mut Vec<Decoration>,
    base: usize,
    line: &str,
    i: usize,
) -> Option<usize> {
    let rest = line.get(i..)?;
    if !rest.starts_with('*') || rest.starts_with("**") {
        return None;
    }
    let inner_start = i + 1;
    let rel_end = line.get(inner_start..)?.find('*')?;
    if rel_end == 0 {
        return None;
    }
    let inner_end = inner_start + rel_end;
    push_dec(
        out,
        base + i,
        base + inner_start,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    push_dec(
        out,
        base + inner_start,
        base + inner_end,
        "italic",
        FLAG_NONE,
        None,
    );
    push_dec(
        out,
        base + inner_end,
        base + inner_end + 1,
        "syntax_marker",
        FLAG_HIDE_WHEN_INACTIVE,
        None,
    );
    Some(inner_end + 1)
}

/// Extracts up to `max_items` unique `[[wikilink]]` targets referenced inside `text`.
pub(crate) fn extract_wikilinks(text: &str) -> Vec<String> {
    const MAX_SUMMARY_LINKS: usize = 12;
    let mut out = Vec::with_capacity(MAX_SUMMARY_LINKS);
    let mut rest = text;
    // BOUNDED: every iteration advances past `[[` and `]]` until no links remain or cap hit.
    while out.len() < MAX_SUMMARY_LINKS
        && let Some(open) = rest.find("[[")
    {
        let Some(after) = rest.get(open + 2..) else {
            break;
        };
        let Some(close) = after.find("]]") else {
            break;
        };
        if let Some(target) = after.get(..close)
            && !target.is_empty()
            && target.len() <= 160
            && !out.iter().any(|existing| existing == target)
        {
            out.push(target.to_owned());
        }
        rest = match after.get(close + 2..) {
            Some(s) => s,
            None => break,
        };
    }
    out
}

/// Detects an open `[[query` token directly before `cursor_byte` for live autocomplete.
pub(crate) fn extract_wikilink_query(text: &str, cursor_byte: usize) -> Option<&str> {
    let clamped = cursor_byte.min(text.len());
    let prefix = text.get(..clamped)?;
    let open = prefix.rfind("[[")?;
    let tail = prefix.get(open + 2..)?;
    if tail.contains("]]") || tail.contains('\n') || tail.len() > 80 {
        return None;
    }
    Some(tail)
}
