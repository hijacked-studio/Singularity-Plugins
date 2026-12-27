//! Response extractors for inline multimodal media and error/status classification helpers.

use crate::json_dom::{JsonValue, parse_json};
use crate::media_codec::{
    MAX_AUDIO_RAW_BYTES, RawMediaPayload, base64_encode, default_media_title, parse_data_uri,
};
use crate::model::{ErrorKind, MediaKind};

pub(crate) fn extract_openai_text_delta(obj: &JsonValue) -> String {
    if let Some(content) = obj.get("content").and_then(JsonValue::as_str) {
        return content.to_owned();
    }
    if let Some(parts) = obj.get("content").and_then(JsonValue::as_arr) {
        let mut out = String::new();
        for p in parts {
            if let Some(t) = p.get("text").and_then(JsonValue::as_str) {
                out.push_str(t);
            }
        }
        return out;
    }
    obj.get("audio")
        .and_then(|a| a.get("transcript"))
        .and_then(JsonValue::as_str)
        .unwrap_or("")
        .to_owned()
}

pub(crate) fn extract_openai_media_obj(
    obj: &JsonValue,
    out: &mut Vec<RawMediaPayload>,
    stream_audio_b64: &mut String,
    stream_audio_mime: &mut String,
) {
    if let Some(images) = obj.get("images").and_then(JsonValue::as_arr) {
        for img in images.iter().take(4) {
            push_image_entry(img, out);
        }
    }
    if let Some(parts) = obj.get("content").and_then(JsonValue::as_arr) {
        for p in parts.iter().take(8) {
            match p.get("type").and_then(JsonValue::as_str).unwrap_or("") {
                "image_url" => push_image_entry(p, out),
                "output_audio" | "audio" => {
                    if let Some(a) = p.get("audio").or(Some(p)) {
                        push_audio_obj(a, stream_audio_b64, stream_audio_mime);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(audio) = obj.get("audio") {
        push_audio_obj(audio, stream_audio_b64, stream_audio_mime);
    }
}

fn push_image_entry(img: &JsonValue, out: &mut Vec<RawMediaPayload>) {
    if let Some(b64) = img
        .get("b64_json")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
    {
        out.push(RawMediaPayload {
            kind: MediaKind::Image,
            mime_type: "image/png".to_owned(),
            b64: b64.to_owned(),
            title: default_media_title(MediaKind::Image),
        });
        return;
    }
    let url = img
        .get("image_url")
        .and_then(|u| u.get("url"))
        .or_else(|| img.get("url"))
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    if let Some((mime, b64)) = parse_data_uri(url)
        && !b64.is_empty()
    {
        out.push(RawMediaPayload {
            kind: MediaKind::Image,
            mime_type: mime,
            b64: b64.to_owned(),
            title: default_media_title(MediaKind::Image),
        });
    }
}

fn push_audio_obj(audio: &JsonValue, b64_buf: &mut String, mime_buf: &mut String) {
    if let Some(fmt) = audio.get("format").and_then(JsonValue::as_str) {
        *mime_buf = audio_format_to_mime(fmt).to_owned();
    }
    if let Some(data) = audio
        .get("data")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
    {
        b64_buf.push_str(data);
    }
}

pub(crate) fn audio_format_to_mime(fmt: &str) -> &'static str {
    match fmt.trim().to_ascii_lowercase().as_str() {
        "wav" => "audio/wav",
        "mp3" | "mpeg" => "audio/mpeg",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        _ => "audio/L16;codec=pcm;rate=24000",
    }
}

pub(crate) fn extract_gemini_inline_part(part: &JsonValue, out: &mut Vec<RawMediaPayload>) {
    let Some(inline) = part.get("inlineData").or_else(|| part.get("inline_data")) else {
        return;
    };
    let Some(data) = inline
        .get("data")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
    else {
        return;
    };
    let mime = inline
        .get("mimeType")
        .or_else(|| inline.get("mime_type"))
        .and_then(JsonValue::as_str)
        .unwrap_or("image/png");
    let kind = if mime.to_ascii_lowercase().starts_with("audio/") {
        MediaKind::Audio
    } else {
        MediaKind::Image
    };
    out.push(RawMediaPayload {
        kind,
        mime_type: mime.to_owned(),
        b64: data.to_owned(),
        title: default_media_title(kind),
    });
}

pub(crate) fn parse_media_http_response(
    kind: MediaKind,
    binary_response: bool,
    raw_bytes: &[u8],
    body: &str,
    content_type: Option<&str>,
    title: &str,
) -> Result<RawMediaPayload, String> {
    if binary_response {
        return parse_binary_media(kind, raw_bytes, content_type, title);
    }
    let root =
        parse_json(body.trim()).ok_or_else(|| "Invalid JSON in media response.".to_owned())?;
    let mut found = Vec::new();
    if let Some(entry) = root
        .get("data")
        .and_then(JsonValue::as_arr)
        .and_then(|a| a.first())
    {
        push_image_entry(entry, &mut found);
        if found.is_empty() && entry.get("url").and_then(JsonValue::as_str).is_some() {
            return Err(
                "Provider returned an external URL instead of base64 image data.".to_owned(),
            );
        }
    }
    if found.is_empty() {
        extract_imagen_prediction(&root, title, &mut found);
    }
    if found.is_empty()
        && let Some(parts) = root
            .get("candidates")
            .and_then(JsonValue::as_arr)
            .and_then(|a| a.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(JsonValue::as_arr)
    {
        for p in parts {
            extract_gemini_inline_part(p, &mut found);
        }
    }
    if found.is_empty()
        && let Some(msg) = root
            .get("choices")
            .and_then(JsonValue::as_arr)
            .and_then(|a| a.first())
            .and_then(|c| c.get("message"))
    {
        let mut ab = String::new();
        let mut am = "audio/wav".to_owned();
        extract_openai_media_obj(msg, &mut found, &mut ab, &mut am);
        if !ab.is_empty() {
            found.push(RawMediaPayload {
                kind: MediaKind::Audio,
                mime_type: am,
                b64: ab,
                title: title.to_owned(),
            });
        }
    }
    found
        .into_iter()
        .find(|m| m.kind == kind)
        .map(|mut m| {
            m.title = title.to_owned();
            m
        })
        .ok_or_else(|| "Provider response did not include inline media data.".to_owned())
}

fn parse_binary_media(
    kind: MediaKind,
    raw_bytes: &[u8],
    content_type: Option<&str>,
    title: &str,
) -> Result<RawMediaPayload, String> {
    if raw_bytes.is_empty() {
        return Err("Provider returned an empty binary media response.".to_owned());
    }
    if raw_bytes.len() > MAX_AUDIO_RAW_BYTES {
        return Err("Generated media exceeds the 4 MiB limit.".to_owned());
    }
    let mime = content_type
        .and_then(|c| c.split(';').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(match kind {
            MediaKind::Audio => "audio/mpeg",
            MediaKind::Image => "image/png",
        });
    Ok(RawMediaPayload {
        kind,
        mime_type: mime.to_owned(),
        b64: base64_encode(raw_bytes),
        title: title.to_owned(),
    })
}

fn extract_imagen_prediction(root: &JsonValue, title: &str, found: &mut Vec<RawMediaPayload>) {
    if let Some(pred) = root
        .get("predictions")
        .and_then(JsonValue::as_arr)
        .and_then(|a| a.first())
        && let Some(b64) = pred
            .get("bytesBase64Encoded")
            .and_then(JsonValue::as_str)
            .filter(|s| !s.is_empty())
    {
        let mime = pred
            .get("mimeType")
            .and_then(JsonValue::as_str)
            .unwrap_or("image/png");
        found.push(RawMediaPayload {
            kind: MediaKind::Image,
            mime_type: mime.to_owned(),
            b64: b64.to_owned(),
            title: title.to_owned(),
        });
    }
}

pub(crate) fn classify_status(status: u16, msg: &str) -> ErrorKind {
    if status == 401 || status == 403 {
        ErrorKind::Auth
    } else if status == 429 {
        ErrorKind::RateLimit
    } else if status == 0 || msg.to_ascii_lowercase().contains("connect") {
        ErrorKind::Network
    } else {
        ErrorKind::Other
    }
}

pub(crate) fn find_header_ci(v: &JsonValue, name: &str) -> Option<String> {
    v.get("headers")
        .and_then(JsonValue::as_arr)?
        .iter()
        .find_map(|entry| {
            let pair = entry.as_arr()?;
            (pair.len() >= 2
                && pair[0]
                    .as_str()
                    .is_some_and(|k| k.eq_ignore_ascii_case(name)))
            .then(|| pair[1].as_str().map(str::to_owned))?
        })
}

pub(crate) fn media_http_error(status: u16, text_buf: &str, raw_bytes: &[u8]) -> String {
    extract_error_message(text_buf)
        .or_else(|| {
            std::str::from_utf8(raw_bytes)
                .ok()
                .and_then(extract_error_message)
        })
        .unwrap_or_else(|| format!("Media request failed (HTTP {status})."))
}

pub(crate) fn extract_error_message(body: &str) -> Option<String> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(root) = parse_json(trimmed) {
        if let Some(m) = root
            .get("error")
            .and_then(|e| e.get("message").or_else(|| e.as_str().map(|_| e)))
            .and_then(JsonValue::as_str)
        {
            return Some(m.to_owned());
        }
        if let Some(m) = root.get("message").and_then(JsonValue::as_str) {
            return Some(m.to_owned());
        }
    }
    Some(trimmed.chars().take(240).collect())
}
