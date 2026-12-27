//! Font-metric-aware word wrapping and lightweight Markdown block parser.

use crate::json_dom::{JsonValue, parse_json};

/// Optional glyph advance metrics delivered on `mount.font_metrics`.
#[derive(Debug, Clone)]
pub(crate) struct FontMetrics {
    pub(crate) mono_advance_at_14: f32,
    pub(crate) line_height_at_14: f32,
    pub(crate) ascii_advances_at_14: Vec<f32>,
}

impl Default for FontMetrics {
    fn default() -> Self {
        Self {
            mono_advance_at_14: 8.4,
            line_height_at_14: 19.0,
            ascii_advances_at_14: Vec::new(),
        }
    }
}

impl FontMetrics {
    #[must_use]
    pub(crate) fn parse_from_event(raw: &str) -> Option<Self> {
        let root = parse_json(raw)?;
        let fm = root.get("font_metrics")?;
        let mono = fm
            .get("mono_advance_at_14")
            .and_then(JsonValue::as_f32)
            .unwrap_or(8.4)
            .clamp(4.0, 20.0);
        let lh = fm
            .get("line_height_at_14")
            .and_then(JsonValue::as_f32)
            .unwrap_or(19.0)
            .clamp(12.0, 36.0);
        let ascii: Vec<f32> = fm
            .get("ascii_advances_at_14")
            .and_then(JsonValue::as_arr)
            .map(|a| a.iter().filter_map(JsonValue::as_f32).collect())
            .unwrap_or_default();
        Some(Self {
            mono_advance_at_14: mono,
            line_height_at_14: lh,
            ascii_advances_at_14: ascii,
        })
    }

    #[must_use]
    pub(crate) fn char_width(&self, ch: char, font_size: f32, monospace: bool) -> f32 {
        let scale = font_size / 14.0;
        let base = if monospace {
            self.mono_advance_at_14
        } else if (32..=126).contains(&(ch as u32)) {
            let idx = (ch as usize) - 32;
            self.ascii_advances_at_14
                .get(idx)
                .copied()
                .unwrap_or_else(|| approx_prop_width(ch))
        } else {
            9.2
        };
        base * scale
    }

    #[must_use]
    pub(crate) fn text_width(&self, s: &str, font_size: f32, monospace: bool) -> f32 {
        s.chars()
            .map(|c| self.char_width(c, font_size, monospace))
            .sum()
    }

    #[must_use]
    pub(crate) fn line_height(&self, font_size: f32) -> f32 {
        (self.line_height_at_14 * (font_size / 14.0)).max(font_size * 1.32)
    }
}

fn approx_prop_width(ch: char) -> f32 {
    match ch {
        ' ' => 4.0,
        'i' | 'l' | 'I' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' => 3.7,
        't' | 'f' | 'r' | 'j' | '(' | ')' | '[' | ']' | '-' => 5.1,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 10.6,
        'A'..='Z' => 8.8,
        '0'..='9' => 7.6,
        _ => 7.1,
    }
}

/// Wraps text into lines fitting `max_width` with a 1.04 safety factor against clipping.
#[must_use]
pub(crate) fn wrap_text(
    text: &str,
    max_width: f32,
    font_size: f32,
    monospace: bool,
    metrics: &FontMetrics,
) -> Vec<String> {
    let limit = (max_width / 1.04).max(40.0);
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        if raw_line.is_empty() {
            lines.push(String::new());
            continue;
        }
        wrap_single_line(raw_line, limit, font_size, monospace, metrics, &mut lines);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn wrap_single_line(
    raw: &str,
    limit: f32,
    font_size: f32,
    monospace: bool,
    metrics: &FontMetrics,
    out: &mut Vec<String>,
) {
    let mut current = String::new();
    let mut cur_w = 0.0_f32;
    for token in raw.split_inclusive(' ') {
        let tok_w = metrics.text_width(token, font_size, monospace);
        if !current.is_empty() && cur_w + tok_w > limit {
            out.push(current.trim_end().to_owned());
            current.clear();
            cur_w = 0.0;
        }
        if tok_w > limit {
            push_long_token(
                token,
                limit,
                font_size,
                monospace,
                metrics,
                &mut current,
                &mut cur_w,
                out,
            );
        } else {
            current.push_str(token);
            cur_w += tok_w;
        }
    }
    if !current.is_empty() {
        out.push(current.trim_end().to_owned());
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Long-token breaker threads active line buffer and width cleanly without allocation"
)]
fn push_long_token(
    token: &str,
    limit: f32,
    font_size: f32,
    monospace: bool,
    metrics: &FontMetrics,
    current: &mut String,
    cur_w: &mut f32,
    out: &mut Vec<String>,
) {
    for ch in token.chars() {
        let cw = metrics.char_width(ch, font_size, monospace);
        if !current.is_empty() && *cur_w + cw > limit {
            out.push(std::mem::take(current));
            *cur_w = 0.0;
        }
        current.push(ch);
        *cur_w += cw;
    }
}

/// Simplified editorial Markdown block for assistant responses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MdBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Bullet { marker: String, text: String },
    CodeBlock { lang: String, code: String },
}

#[must_use]
pub(crate) fn parse_markdown_blocks(input: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let mut para = String::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();

    for line in input.split('\n') {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_code {
                blocks.push(MdBlock::CodeBlock {
                    lang: std::mem::take(&mut code_lang),
                    code: std::mem::take(&mut code_buf),
                });
                in_code = false;
            } else {
                flush_para(&mut para, &mut blocks);
                in_code = true;
                code_lang = rest.trim().to_owned();
            }
            continue;
        }
        if in_code {
            if !code_buf.is_empty() {
                code_buf.push('\n');
            }
            code_buf.push_str(line);
            continue;
        }
        if trimmed.is_empty() {
            flush_para(&mut para, &mut blocks);
        } else if let Some((lvl, txt)) = parse_heading(trimmed) {
            flush_para(&mut para, &mut blocks);
            blocks.push(MdBlock::Heading {
                level: lvl,
                text: clean_inline_md(txt),
            });
        } else if let Some((marker, txt)) = parse_bullet(trimmed) {
            flush_para(&mut para, &mut blocks);
            blocks.push(MdBlock::Bullet {
                marker,
                text: clean_inline_md(txt),
            });
        } else {
            if !para.is_empty() {
                para.push('\n');
            }
            para.push_str(&clean_inline_md(line));
        }
    }
    if in_code {
        blocks.push(MdBlock::CodeBlock {
            lang: code_lang,
            code: code_buf,
        });
    } else {
        flush_para(&mut para, &mut blocks);
    }
    blocks
}

fn flush_para(para: &mut String, out: &mut Vec<MdBlock>) {
    if !para.trim().is_empty() {
        out.push(MdBlock::Paragraph(std::mem::take(para)));
    } else {
        para.clear();
    }
}

fn parse_heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
        Some((hashes as u8, line.get(hashes + 1..)?.trim()))
    } else {
        None
    }
}

fn parse_bullet(line: &str) -> Option<(String, &str)> {
    if let Some(rest) = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("• "))
    {
        return Some(("•".to_owned(), rest));
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0
        && digits <= 3
        && line.as_bytes().get(digits) == Some(&b'.')
        && line.as_bytes().get(digits + 1) == Some(&b' ')
    {
        let marker = format!("{}.", line.get(..digits)?);
        return Some((marker, line.get(digits + 2..)?));
    }
    None
}

/// Strips simple inline Markdown tokens (`**`, `__`, `` ` ``) so prose reads cleanly.
#[must_use]
pub(crate) fn clean_inline_md(s: &str) -> String {
    let step1 = s.replace("**", "").replace("__", "");
    step1.replace('`', "")
}
