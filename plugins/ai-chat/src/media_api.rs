//! Media provider routing, model heuristics, and HTTP request builders (parsers in `media_parse`).

use singularity_plugin_sdk::JsonWriter;

use crate::llm_req::BuiltHttpRequest;
use crate::model::MediaKind;
use crate::providers::sanitize_local_port;

#[cfg(test)]
pub(crate) use crate::media_parse::parse_media_http_response;

const IMAGE_CLOUD_ORDER: [&str; 5] = ["openai", "gemini", "openrouter", "xai", "together"];
const AUDIO_CLOUD_ORDER: [&str; 3] = ["openai", "gemini", "openrouter"];
const GEMINI_VOICES: [&str; 8] = [
    "Kore", "Puck", "Charon", "Fenrir", "Aoede", "Leda", "Orus", "Zephyr",
];

#[must_use]
pub(crate) fn looks_like_image_model(model: &str) -> bool {
    let m = model.to_ascii_lowercase();
    m.contains("image") || looks_like_image_only_model(&m)
}

#[must_use]
pub(crate) fn looks_like_image_only_model(model: &str) -> bool {
    let m = model.to_ascii_lowercase();
    [
        "flux",
        "imagen",
        "dall-e",
        "ideogram",
        "recraft",
        "seedream",
        "riverflow",
        "sdxl",
        "stable-diffusion",
    ]
    .iter()
    .any(|kw| m.contains(kw))
}

#[must_use]
pub(crate) fn looks_like_tts_model(model: &str) -> bool {
    let m = model.to_ascii_lowercase();
    m.contains("-tts") || m.contains("tts-") || m.ends_with("tts")
}

#[must_use]
pub(crate) fn looks_like_audio_chat_model(model: &str) -> bool {
    let m = model.to_ascii_lowercase();
    m.contains("gpt-audio") || m.contains("audio-preview")
}

#[must_use]
pub(crate) fn resolve_media_provider(
    kind: MediaKind,
    active_id: &str,
    has_secret_slots: &[(String, bool)],
) -> Option<&'static str> {
    let cloud_order: &[&str] = match kind {
        MediaKind::Image => &IMAGE_CLOUD_ORDER,
        MediaKind::Audio => &AUDIO_CLOUD_ORDER,
    };
    if matches!(active_id, "local" | "lmstudio" | "ollama") {
        return Some(match active_id {
            "lmstudio" => "lmstudio",
            "ollama" => "ollama",
            _ => "local",
        });
    }
    let has_key = |slot: &str| has_secret_slots.iter().any(|(k, v)| k == slot && *v);
    if let Some(&cap) = cloud_order.iter().find(|&&p| p == active_id)
        && has_key(cap)
    {
        return Some(cap);
    }
    cloud_order.iter().copied().find(|&p| has_key(p))
}

#[must_use]
pub(crate) fn pick_media_model(
    kind: MediaKind,
    provider_id: &str,
    active_provider: &str,
    active_model: &str,
    live_models: &[(String, Vec<String>)],
    override_model: Option<&str>,
) -> String {
    if let Some(ov) = override_model.map(str::trim).filter(|s| !s.is_empty()) {
        return ov.to_owned();
    }
    let matches_kind = |m: &str| match kind {
        MediaKind::Image => looks_like_image_model(m),
        MediaKind::Audio => looks_like_tts_model(m) || looks_like_audio_chat_model(m),
    };
    if provider_id == active_provider && matches_kind(active_model) {
        return active_model.to_owned();
    }
    if let Some((_, list)) = live_models.iter().find(|(p, _)| p == provider_id)
        && let Some(found) = preferred_live_model(kind, provider_id, list, matches_kind)
    {
        return found.to_owned();
    }
    default_media_model(kind, provider_id).to_owned()
}

fn preferred_live_model<'a>(
    kind: MediaKind,
    provider_id: &str,
    list: &'a [String],
    matches_kind: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    let hints: &[&str] = match (kind, provider_id) {
        (MediaKind::Image, "gemini") => &["gemini-2.5-flash-image", "imagen"],
        (MediaKind::Image, "openrouter") => &["google/gemini-2.5-flash-image", "gpt-image"],
        (MediaKind::Image, "openai") => &["gpt-image-1", "dall-e-3"],
        (MediaKind::Audio, "gemini") => &["gemini-2.5-flash-preview-tts", "flash-preview-tts"],
        (MediaKind::Audio, "openai") => &["gpt-4o-mini-tts", "tts-1"],
        (MediaKind::Audio, "openrouter") => &["openai/gpt-audio-mini", "gpt-4o-audio-preview"],
        _ => &[],
    };
    hints
        .iter()
        .find_map(|h| list.iter().find(|m| m.contains(h)).map(String::as_str))
        .or_else(|| list.iter().find(|m| matches_kind(m)).map(String::as_str))
}

fn default_media_model(kind: MediaKind, provider_id: &str) -> &'static str {
    match (kind, provider_id) {
        (MediaKind::Image, "gemini") => "gemini-2.5-flash-image",
        (MediaKind::Image, "openrouter") => "google/gemini-2.5-flash-image",
        (MediaKind::Image, "xai") => "grok-2-image",
        (MediaKind::Image, "together") => "black-forest-labs/FLUX.1-schnell",
        (MediaKind::Image, _) => "gpt-image-1",
        (MediaKind::Audio, "gemini") => "gemini-2.5-flash-preview-tts",
        (MediaKind::Audio, "openrouter") => "openai/gpt-audio-mini",
        (MediaKind::Audio, "local" | "lmstudio" | "ollama") => "tts-1",
        (MediaKind::Audio, _) => "gpt-4o-mini-tts",
    }
}

#[must_use]
pub(crate) fn build_image_gen_request(
    provider_id: &str,
    model: &str,
    prompt: &str,
    size: Option<&str>,
    local_port: u16,
) -> BuiltHttpRequest {
    match provider_id {
        "gemini" => build_gemini_image_req(model, prompt),
        "openrouter" => build_openrouter_media_req(model, prompt, None),
        _ => build_openai_image_req(provider_id, model, prompt, size, local_port),
    }
}

#[must_use]
pub(crate) fn build_audio_gen_request(
    provider_id: &str,
    model: &str,
    text: &str,
    voice: Option<&str>,
    local_port: u16,
) -> BuiltHttpRequest {
    let chosen_voice = voice.map(str::trim).filter(|s| !s.is_empty());
    match provider_id {
        "gemini" => build_gemini_audio_req(model, text, chosen_voice),
        "openrouter" => {
            build_openrouter_media_req(model, text, Some(chosen_voice.unwrap_or("alloy")))
        }
        _ => {
            let (url, slot) = match provider_id {
                "openai" => (
                    "https://api.openai.com/v1/audio/speech".to_owned(),
                    Some("openai"),
                ),
                _ => (local_url(provider_id, local_port, "/v1/audio/speech"), None),
            };
            let mut w = JsonWriter::with_capacity(256);
            w.begin_object()
                .field_str("model", model)
                .field_str("input", text)
                .field_str("voice", chosen_voice.unwrap_or("alloy"))
                .field_str("response_format", "mp3")
                .end_object();
            post_req(url, slot, w.finish_string(), false, true)
        }
    }
}

fn build_openai_image_req(
    provider_id: &str,
    model: &str,
    prompt: &str,
    size: Option<&str>,
    local_port: u16,
) -> BuiltHttpRequest {
    let (url, slot) = match provider_id {
        "openai" => (
            "https://api.openai.com/v1/images/generations".to_owned(),
            Some("openai"),
        ),
        "xai" => (
            "https://api.x.ai/v1/images/generations".to_owned(),
            Some("xai"),
        ),
        "together" => (
            "https://api.together.xyz/v1/images/generations".to_owned(),
            Some("together"),
        ),
        _ => (
            local_url(provider_id, local_port, "/v1/images/generations"),
            None,
        ),
    };
    let mut w = JsonWriter::with_capacity(256);
    w.begin_object()
        .field_str("model", model)
        .field_str("prompt", prompt)
        .field_u32("n", 1);
    if !model.to_ascii_lowercase().starts_with("gpt-image") {
        w.field_str("response_format", "b64_json");
    }
    if let Some(sz) = size.map(str::trim).filter(|s| !s.is_empty()) {
        w.field_str("size", sz);
    } else if provider_id != "xai" {
        w.field_str("size", "1024x1024");
    }
    w.end_object();
    post_req(url, slot, w.finish_string(), false, false)
}

fn build_gemini_image_req(model: &str, prompt: &str) -> BuiltHttpRequest {
    let clean = model.strip_prefix("models/").unwrap_or(model).trim();
    let mut w = JsonWriter::with_capacity(256);
    let url = if clean.to_ascii_lowercase().starts_with("imagen") {
        w.begin_object()
            .begin_field_array("instances")
            .begin_object()
            .field_str("prompt", prompt)
            .end_object()
            .end_array()
            .begin_field_object("parameters")
            .field_u32("sampleCount", 1)
            .end_object()
            .end_object();
        format!("https://generativelanguage.googleapis.com/v1beta/models/{clean}:predict")
    } else {
        w.begin_object()
            .begin_field_array("contents")
            .begin_object()
            .field_str("role", "user")
            .begin_field_array("parts")
            .begin_object()
            .field_str("text", prompt)
            .end_object()
            .end_array()
            .end_object()
            .end_array()
            .begin_field_object("generationConfig")
            .begin_field_array("responseModalities")
            .val_str("TEXT")
            .val_str("IMAGE")
            .end_array()
            .end_object()
            .end_object();
        format!("https://generativelanguage.googleapis.com/v1beta/models/{clean}:generateContent")
    };
    post_req(url, Some("gemini"), w.finish_string(), false, false)
}

fn build_gemini_audio_req(model: &str, text: &str, voice: Option<&str>) -> BuiltHttpRequest {
    let clean = model.strip_prefix("models/").unwrap_or(model).trim();
    let vname = voice
        .and_then(|v| {
            GEMINI_VOICES
                .iter()
                .copied()
                .find(|&gv| gv.eq_ignore_ascii_case(v))
        })
        .unwrap_or("Kore");
    let mut w = JsonWriter::with_capacity(256);
    w.begin_object()
        .begin_field_array("contents")
        .begin_object()
        .begin_field_array("parts")
        .begin_object()
        .field_str("text", text)
        .end_object()
        .end_array()
        .end_object()
        .end_array()
        .begin_field_object("generationConfig")
        .begin_field_array("responseModalities")
        .val_str("AUDIO")
        .end_array()
        .begin_field_object("speechConfig")
        .begin_field_object("voiceConfig")
        .begin_field_object("prebuiltVoiceConfig")
        .field_str("voiceName", vname)
        .end_object()
        .end_object()
        .end_object()
        .end_object()
        .end_object();
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{clean}:generateContent");
    post_req(url, Some("gemini"), w.finish_string(), false, false)
}

fn build_openrouter_media_req(
    model: &str,
    input: &str,
    audio_voice: Option<&str>,
) -> BuiltHttpRequest {
    let mut w = JsonWriter::with_capacity(256);
    w.begin_object()
        .field_str("model", model)
        .field_bool("stream", false)
        .begin_field_array("modalities");
    let content = if let Some(voice) = audio_voice {
        w.val_str("text").val_str("audio").end_array();
        w.begin_field_object("audio")
            .field_str("voice", voice)
            .field_str("format", "wav")
            .end_object();
        format!("Read the following text aloud verbatim, with no extra commentary:\n\n{input}")
    } else {
        w.val_str("image");
        if !looks_like_image_only_model(model) {
            w.val_str("text");
        }
        w.end_array();
        input.to_owned()
    };
    w.begin_field_array("messages")
        .begin_object()
        .field_str("role", "user")
        .field_str("content", &content)
        .end_object()
        .end_array()
        .end_object();
    post_req(
        "https://openrouter.ai/api/v1/chat/completions".to_owned(),
        Some("openrouter"),
        w.finish_string(),
        true,
        false,
    )
}

fn post_req(
    url: String,
    secret_slot: Option<&'static str>,
    body: String,
    openrouter_title: bool,
    binary_response: bool,
) -> BuiltHttpRequest {
    let mut headers = vec![("Content-Type", "application/json")];
    if openrouter_title {
        headers.push(("X-Title", "Singularity AI Chat"));
    }
    BuiltHttpRequest {
        url,
        method: "POST",
        headers,
        secret_slot,
        body,
        binary_response,
    }
}

fn local_url(provider_id: &str, custom_port: u16, path: &str) -> String {
    let port = match provider_id {
        "lmstudio" => 1234,
        "ollama" => 11434,
        _ => sanitize_local_port(custom_port),
    };
    format!("http://127.0.0.1:{port}{path}")
}
