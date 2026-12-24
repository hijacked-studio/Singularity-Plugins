//! Structured multi-turn chat history persistence and native provider request body builders.

use crate::json::{Json, parse_json, push_json_str};
use crate::providers::ProviderKind;

const MAX_MESSAGES: usize = 60;
const MAX_HISTORY_TURNS: usize = 20;
const MAX_HISTORY_BODY_BYTES: usize = 48 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MsgRole {
    User,
    Assistant,
}

impl MsgRole {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }

    pub(crate) const fn as_gemini_role(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "model",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ChatMessage {
    pub(crate) role: MsgRole,
    pub(crate) text: String,
    pub(crate) provider_label: String,
    pub(crate) model: String,
}

/// Serializes chat messages as a compact JSON array for `storage.kv`.
pub(crate) fn serialize_history(messages: &[ChatMessage]) -> String {
    let start = messages.len().saturating_sub(MAX_MESSAGES);
    let mut out = String::from("[");
    for (i, msg) in messages[start..].iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"role\":\"");
        out.push_str(msg.role.as_str());
        out.push_str("\",\"text\":");
        push_json_str(&mut out, &msg.text);
        out.push_str(",\"provider\":");
        push_json_str(&mut out, &msg.provider_label);
        out.push_str(",\"model\":");
        push_json_str(&mut out, &msg.model);
        out.push('}');
    }
    out.push(']');
    out
}

/// Parses persisted JSON history, gracefully falling back to a single restored message if an
/// older flat-Markdown string is encountered in `storage.kv`.
pub(crate) fn deserialize_history(raw: &str) -> Vec<ChatMessage> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.starts_with('[')
        && let Some(Json::Arr(items)) = parse_json(trimmed)
    {
        let mut out = Vec::new();
        for item in items.into_iter().take(MAX_MESSAGES) {
            let role = match item.get("role").and_then(Json::as_str) {
                Some("user") => MsgRole::User,
                _ => MsgRole::Assistant,
            };
            let text = item
                .get("text")
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_owned();
            if text.is_empty() {
                continue;
            }
            let provider_label = item
                .get("provider")
                .and_then(Json::as_str)
                .unwrap_or("Assistant")
                .to_owned();
            let model = item
                .get("model")
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_owned();
            out.push(ChatMessage {
                role,
                text,
                provider_label,
                model,
            });
        }
        return out;
    }
    vec![ChatMessage {
        role: MsgRole::Assistant,
        text: trimmed.to_owned(),
        provider_label: "History".to_owned(),
        model: String::new(),
    }]
}

/// Builds a native multi-turn JSON request body for `provider` using up to the last 20 turns
/// (capped at 48 KiB), attaching `selection_items` onto the latest user prompt.
pub(crate) fn build_chat_request_body(
    provider: ProviderKind,
    model: &str,
    messages: &[ChatMessage],
    selection_items: &[String],
) -> String {
    let window = select_turn_window(messages);
    let mut out = String::with_capacity(512);
    match provider {
        ProviderKind::Gemini => {
            out.push_str("{\"contents\":[");
            for (idx, msg) in window.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                let text = maybe_with_selection(msg, idx + 1 == window.len(), selection_items);
                out.push_str("{\"role\":\"");
                out.push_str(msg.role.as_gemini_role());
                out.push_str("\",\"parts\":[{\"text\":");
                push_json_str(&mut out, &text);
                out.push_str("}]}");
            }
            out.push_str("]}");
        }
        ProviderKind::OpenAi | ProviderKind::Anthropic | ProviderKind::Ollama => {
            out.push_str("{\"model\":");
            push_json_str(&mut out, model);
            if provider == ProviderKind::Anthropic {
                out.push_str(",\"max_tokens\":2048");
            }
            out.push_str(",\"stream\":true,\"messages\":[");
            for (idx, msg) in window.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                let text = maybe_with_selection(msg, idx + 1 == window.len(), selection_items);
                out.push_str("{\"role\":\"");
                out.push_str(msg.role.as_str());
                out.push_str("\",\"content\":");
                push_json_str(&mut out, &text);
                out.push('}');
            }
            out.push_str("]}");
        }
    }
    out
}

fn select_turn_window(messages: &[ChatMessage]) -> Vec<&ChatMessage> {
    let mut picked = Vec::new();
    let mut bytes = 0usize;
    for msg in messages.iter().rev() {
        if msg.text.is_empty() {
            continue;
        }
        let next = bytes.saturating_add(msg.text.len());
        if !picked.is_empty()
            && (picked.len() >= MAX_HISTORY_TURNS || next > MAX_HISTORY_BODY_BYTES)
        {
            break;
        }
        bytes = next;
        picked.push(msg);
    }
    picked.reverse();
    picked
}

fn maybe_with_selection(msg: &ChatMessage, is_last: bool, selection: &[String]) -> String {
    if !is_last || msg.role != MsgRole::User || selection.is_empty() {
        return msg.text.clone();
    }
    let mut s = msg.text.clone();
    s.push_str("\n\nSelected canvas notes:\n");
    for item in selection {
        s.push_str("- ");
        s.push_str(item);
        s.push('\n');
    }
    s
}
