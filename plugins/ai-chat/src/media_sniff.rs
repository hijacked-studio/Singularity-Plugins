//! Image header MIME/dimension sniffing and PCM16-to-WAV container wrapping helpers.

use crate::media_codec::base64_decode;

const HEADER_SNIFF_B64_PREFIX: usize = 21_848; // ~16 KiB raw

#[must_use]
pub(crate) fn sniff_image_mime(bytes: &[u8], fallback: &str) -> String {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        "image/png".to_owned()
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg".to_owned()
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp".to_owned()
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif".to_owned()
    } else if !fallback.trim().is_empty() {
        fallback
            .split(';')
            .next()
            .unwrap_or("image/png")
            .trim()
            .to_ascii_lowercase()
    } else {
        "image/png".to_owned()
    }
}

#[must_use]
pub(crate) fn sniff_image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() >= 24 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return (w > 0 && h > 0).then_some((w, h));
    }
    if bytes.len() >= 10 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        let w = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        let h = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
        return (w > 0 && h > 0).then_some((w, h));
    }
    if bytes.len() >= 30 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return sniff_webp_dims(bytes);
    }
    if bytes.len() >= 4 && bytes.starts_with(&[0xFF, 0xD8]) {
        return sniff_jpeg_dims(bytes);
    }
    None
}

fn sniff_webp_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    match &bytes[12..16] {
        b"VP8X" if bytes.len() >= 30 => {
            let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
            let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
            (w > 0 && h > 0).then_some((w, h))
        }
        b"VP8L" if bytes.len() >= 25 && bytes[20] == 0x2F => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
        }
        b"VP8 " if bytes.len() >= 30 && bytes[23..26] == [0x9D, 0x01, 0x2A] => {
            let w = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
            let h = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
            (w > 0 && h > 0).then_some((w, h))
        }
        _ => None,
    }
}

fn sniff_jpeg_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2usize;
    let mut steps = 0usize;
    // BOUNDED: caps marker scans to 512 and strictly advances `i` past each segment.
    while i + 9 < bytes.len() && steps < 512 {
        steps += 1;
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = usize::from(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        if seg_len < 2 {
            break;
        }
        if matches!(marker, 0xC0..=0xC2) && i + 7 <= bytes.len() {
            let h = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let w = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            return (w > 0 && h > 0).then_some((w, h));
        }
        i = i.saturating_add(seg_len);
    }
    None
}

#[must_use]
pub(crate) fn sniff_image_header_from_b64(b64: &str, mime_hint: &str) -> (String, u32, u32) {
    let prefix_len = b64.len().min(HEADER_SNIFF_B64_PREFIX);
    let aligned = prefix_len - (prefix_len % 4);
    let bytes = base64_decode(&b64[..aligned]).unwrap_or_default();
    let mime = sniff_image_mime(&bytes, mime_hint);
    let (w, h) = sniff_image_dimensions(&bytes).unwrap_or((1024, 1024));
    (mime, w, h)
}

#[must_use]
pub(crate) fn is_raw_pcm_mime(mime: &str) -> bool {
    let base = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    base == "audio/l16" || base == "audio/pcm"
}

#[must_use]
pub(crate) fn parse_pcm_rate(mime: &str) -> u32 {
    for part in mime.split(';') {
        if let Some((k, v)) = part.split_once('=')
            && k.trim().eq_ignore_ascii_case("rate")
            && let Ok(rate) = v.trim().parse::<u32>()
        {
            return rate.clamp(8_000, 96_000);
        }
    }
    24_000
}

#[must_use]
pub(crate) fn wrap_pcm16_as_wav(pcm: &[u8], sample_rate: u32, channels: u16) -> Vec<u8> {
    let ch = channels.max(1);
    let byte_rate = sample_rate.saturating_mul(u32::from(ch)).saturating_mul(2);
    let block_align = ch.saturating_mul(2);
    let data_len = pcm.len() as u32;
    let riff_len = 36u32.saturating_add(data_len);
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_len.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&ch.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm);
    out
}
