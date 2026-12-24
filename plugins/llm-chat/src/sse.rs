//! Incremental SSE / NDJSON delta extractor and HTTP error parser for OpenAI, Anthropic,
//! Gemini, and Ollama.

use crate::json::{Json, parse_json};
use crate::providers::ProviderKind;

/// Feeds a streaming chunk into `line_buf`, emitting extracted assistant text deltas.
pub(crate) fn consume_stream_chunk(
    provider: ProviderKind,
    line_buf: &mut String,
    chunk: &str,
) -> String {
    line_buf.push_str(chunk);
    let mut delta_out = String::new();
    while let Some(pos) = line_buf.find('\n') {
        let raw_line: String = line_buf.drain(..=pos).collect();
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let payload = if provider == ProviderKind::Ollama {
            line
        } else if let Some(rest) = line.strip_prefix("data:") {
            rest.trim()
        } else {
            continue;
        };
        if payload == "[DONE]" {
            continue;
        }
        if let Some(json) = parse_json(payload)
            && let Some(text) = extract_text_delta(provider, &json)
        {
            delta_out.push_str(text);
        }
    }
    if line_buf.len() > 64 * 1024 {
        line_buf.clear();
    }
    delta_out
}

fn extract_text_delta(provider: ProviderKind, v: &Json) -> Option<&str> {
    match provider {
        ProviderKind::OpenAi => v
            .get("choices")?
            .as_arr()?
            .first()?
            .get("delta")?
            .get("content")?
            .as_str(),
        ProviderKind::Anthropic => v.get("delta")?.get("text")?.as_str(),
        ProviderKind::Gemini => v
            .get("candidates")?
            .as_arr()?
            .first()?
            .get("content")?
            .get("parts")?
            .as_arr()?
            .first()?
            .get("text")?
            .as_str(),
        ProviderKind::Ollama => v.get("message")?.get("content")?.as_str(),
    }
}

/// Extracts a concise, actionable error message from a non-2xx HTTP status and response body.
pub(crate) fn extract_api_error(status: u64, raw_body: &str) -> String {
    let trimmed = raw_body.trim();
    let parsed_msg = extract_error_field(trimmed);
    let detail = parsed_msg.unwrap_or_else(|| {
        let snippet: String = trimmed.chars().take(180).collect();
        snippet
    });
    let hint = match status {
        401 | 403 => "Check your API key in Settings -> Plugins.",
        404 => "Model or endpoint not found — click Refresh Models or enter a custom model ID.",
        429 => "Rate limit or quota exceeded.",
        _ => "",
    };
    if detail.is_empty() {
        if hint.is_empty() {
            format!("HTTP {status}")
        } else {
            format!("HTTP {status}: {hint}")
        }
    } else if hint.is_empty() {
        format!("HTTP {status}: {detail}")
    } else {
        format!("HTTP {status}: {detail} ({hint})")
    }
}

fn extract_error_field(body: &str) -> Option<String> {
    let json = parse_json(body)?;
    if let Some(msg) = json
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(Json::as_str)
    {
        return Some(msg.to_owned());
    }
    if let Some(arr) = json.as_arr()
        && let Some(msg) = arr
            .first()
            .and_then(|e| e.get("error"))
            .and_then(|e| e.get("message"))
            .and_then(Json::as_str)
    {
        return Some(msg.to_owned());
    }
    json.get("message")
        .and_then(Json::as_str)
        .map(ToOwned::to_owned)
}
