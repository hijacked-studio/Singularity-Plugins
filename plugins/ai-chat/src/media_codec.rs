//! Zero-dependency base64, data-URI, and media normalization helpers (sniffing in `media_sniff`).

use crate::media_sniff::{
    is_raw_pcm_mime, parse_pcm_rate, sniff_image_header_from_b64, wrap_pcm16_as_wav,
};
use crate::model::MediaKind;

#[cfg(test)]
pub(crate) use crate::media_sniff::{sniff_image_dimensions, sniff_image_mime};

pub(crate) const MAX_IMAGE_B64_LEN: usize = 5_500_000;
pub(crate) const MAX_AUDIO_RAW_BYTES: usize = 4 * 1024 * 1024;
pub(crate) const MAX_AUDIO_B64_LEN: usize = 5_333_336;
const MAX_INLINE_MD_IMAGES: usize = 4;

const B64_ENC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Raw extracted media payload before size/header/container normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawMediaPayload {
    pub(crate) kind: MediaKind,
    pub(crate) mime_type: String,
    pub(crate) b64: String,
    pub(crate) title: String,
}

/// Validated media payload ready for `HostRequest::blob_store`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedMedia {
    pub(crate) kind: MediaKind,
    pub(crate) mime_type: String,
    pub(crate) b64: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) title: String,
}

#[must_use]
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).map_or(0, |&v| u32::from(v));
        let b2 = chunk.get(2).map_or(0, |&v| u32::from(v));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ENC[((n >> 18) & 0x3F) as usize] as char);
        out.push(B64_ENC[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_ENC[((n >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_ENC[(n & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[must_use]
pub(crate) fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut quad = [0u8; 4];
    let mut qlen = 0usize;
    let mut saw_pad = false;
    for &b in input.as_bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            saw_pad = true;
            quad[qlen] = 255;
            qlen += 1;
        } else {
            if saw_pad {
                return None;
            }
            quad[qlen] = decode_b64_char(b)?;
            qlen += 1;
        }
        if qlen == 4 {
            push_decoded_quad(quad, &mut out)?;
            qlen = 0;
        }
    }
    (qlen == 0).then_some(out)
}

fn decode_b64_char(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn push_decoded_quad(q: [u8; 4], out: &mut Vec<u8>) -> Option<()> {
    if q[0] == 255 || q[1] == 255 {
        return None;
    }
    out.push((q[0] << 2) | (q[1] >> 4));
    if q[2] == 255 {
        return (q[3] == 255).then_some(());
    }
    out.push((q[1] << 4) | (q[2] >> 2));
    if q[3] != 255 {
        out.push((q[2] << 6) | q[3]);
    }
    Some(())
}

#[must_use]
pub(crate) fn strip_b64_whitespace(input: &str) -> String {
    if !input.bytes().any(|b| b.is_ascii_whitespace()) {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if !b.is_ascii_whitespace() {
            out.push(b as char);
        }
    }
    out
}

/// Parses `data:<mime>[;params];base64,<data>`, returning `(mime_before_base64, b64_slice)`.
#[must_use]
pub(crate) fn parse_data_uri(uri: &str) -> Option<(String, &str)> {
    let rest = uri.trim().strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?;
    let cleaned = if mime.trim().is_empty() {
        "application/octet-stream"
    } else {
        mime.trim()
    };
    Some((cleaned.to_owned(), data.trim()))
}

/// Extracts `![alt](data:image/...;base64,...)` markdown segments from prose text.
#[must_use]
pub(crate) fn extract_markdown_data_uris(text: &str) -> (String, Vec<RawMediaPayload>) {
    if !text.contains("data:image/") && !text.contains("data:audio/") {
        return (text.to_owned(), Vec::new());
    }
    let mut cleaned = String::with_capacity(text.len().min(4096));
    let mut out = Vec::new();
    let mut cursor = 0usize;
    // BOUNDED: strictly advances `cursor` on every iteration until EOF or limit.
    while cursor < text.len() && out.len() < MAX_INLINE_MD_IMAGES {
        let Some(rel_start) = text[cursor..].find("![") else {
            cleaned.push_str(&text[cursor..]);
            cursor = text.len();
            break;
        };
        let start = cursor + rel_start;
        let Some(rel_mid) = text[start + 2..].find("](") else {
            cleaned.push_str(&text[cursor..start + 2]);
            cursor = start + 2;
            continue;
        };
        let alt_end = start + 2 + rel_mid;
        let uri_start = alt_end + 2;
        let Some(rel_end) = text[uri_start..].find(')') else {
            cleaned.push_str(&text[cursor..uri_start]);
            cursor = uri_start;
            continue;
        };
        let uri_end = uri_start + rel_end;
        if let Some(payload) = parse_md_media(&text[start + 2..alt_end], &text[uri_start..uri_end])
        {
            cleaned.push_str(&text[cursor..start]);
            out.push(payload);
        } else {
            cleaned.push_str(&text[cursor..uri_end + 1]);
        }
        cursor = uri_end + 1;
    }
    if cursor < text.len() {
        cleaned.push_str(&text[cursor..]);
    }
    (cleaned.trim().to_owned(), out)
}

fn parse_md_media(alt: &str, uri: &str) -> Option<RawMediaPayload> {
    let (mime, b64) = parse_data_uri(uri)?;
    if b64.is_empty() {
        return None;
    }
    let lower = mime.to_ascii_lowercase();
    let kind = if lower.starts_with("audio/") {
        MediaKind::Audio
    } else if lower.starts_with("image/") {
        MediaKind::Image
    } else {
        return None;
    };
    let trimmed = alt.trim();
    let title = if trimmed.is_empty() {
        default_media_title(kind)
    } else {
        trimmed.chars().take(60).collect()
    };
    Some(RawMediaPayload {
        kind,
        mime_type: mime,
        b64: b64.to_owned(),
        title,
    })
}

#[must_use]
pub(crate) fn default_media_title(kind: MediaKind) -> String {
    match kind {
        MediaKind::Image => "Generated Image".to_owned(),
        MediaKind::Audio => "Generated Audio".to_owned(),
    }
}

pub(crate) fn normalize_media(raw: &RawMediaPayload) -> Result<NormalizedMedia, String> {
    let title = if raw.title.trim().is_empty() {
        default_media_title(raw.kind)
    } else {
        raw.title.trim().chars().take(60).collect()
    };
    match raw.kind {
        MediaKind::Image => {
            let b64 = strip_b64_whitespace(&raw.b64);
            if b64.is_empty() {
                return Err("Image payload was empty.".to_owned());
            }
            if b64.len() > MAX_IMAGE_B64_LEN {
                return Err("Generated image exceeds the 4 MiB chat storage limit.".to_owned());
            }
            let (mime_type, width, height) = sniff_image_header_from_b64(&b64, &raw.mime_type);
            Ok(NormalizedMedia {
                kind: MediaKind::Image,
                mime_type,
                b64,
                width,
                height,
                title,
            })
        }
        MediaKind::Audio => normalize_audio(&raw.b64, &raw.mime_type, title),
    }
}

fn normalize_audio(
    raw_b64: &str,
    mime_hint: &str,
    title: String,
) -> Result<NormalizedMedia, String> {
    if is_raw_pcm_mime(mime_hint) {
        let pcm = base64_decode(raw_b64).ok_or_else(|| "Invalid base64 PCM audio.".to_owned())?;
        if pcm.is_empty() {
            return Err("Audio payload was empty.".to_owned());
        }
        if pcm.len() + 44 > MAX_AUDIO_RAW_BYTES {
            return Err("Generated audio exceeds the 4 MiB playback limit.".to_owned());
        }
        let wav = wrap_pcm16_as_wav(&pcm, parse_pcm_rate(mime_hint), 1);
        return Ok(NormalizedMedia {
            kind: MediaKind::Audio,
            mime_type: "audio/wav".to_owned(),
            b64: base64_encode(&wav),
            width: 0,
            height: 0,
            title,
        });
    }
    let b64 = strip_b64_whitespace(raw_b64);
    if b64.is_empty() {
        return Err("Audio payload was empty.".to_owned());
    }
    if b64.len() > MAX_AUDIO_B64_LEN {
        return Err("Generated audio exceeds the 4 MiB playback limit.".to_owned());
    }
    let base_mime = mime_hint
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let mime_type = if base_mime.is_empty() {
        "audio/mpeg".to_owned()
    } else {
        base_mime
    };
    Ok(NormalizedMedia {
        kind: MediaKind::Audio,
        mime_type,
        b64,
        width: 0,
        height: 0,
        title,
    })
}
