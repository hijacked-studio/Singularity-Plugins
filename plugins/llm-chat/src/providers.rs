//! Provider registry, default models, URL builders, and live model discovery parser.

use crate::json::{Json, parse_json};

const MAX_DISCOVERED_MODELS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProviderKind {
    OpenAi,
    Anthropic,
    Gemini,
    Ollama,
}

impl ProviderKind {
    pub(crate) fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Anthropic,
            2 => Self::Gemini,
            3 => Self::Ollama,
            _ => Self::OpenAi,
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::OpenAi => "OpenAI",
            Self::Anthropic => "Anthropic",
            Self::Gemini => "Gemini",
            Self::Ollama => "Ollama (Local)",
        }
    }

    pub(crate) fn default_models(self) -> Vec<String> {
        let slice: &[&str] = match self {
            Self::OpenAi => &["gpt-4.1-mini", "gpt-4.1", "gpt-4o-mini", "o4-mini"],
            Self::Anthropic => &[
                "claude-sonnet-4-20250514",
                "claude-3-7-sonnet-latest",
                "claude-3-5-haiku-latest",
            ],
            Self::Gemini => &[
                "gemini-2.5-flash",
                "gemini-2.5-pro",
                "gemini-2.5-flash-lite",
            ],
            Self::Ollama => &["llama3.2", "qwen2.5", "mistral", "deepseek-r1"],
        };
        slice.iter().map(|s| (*s).to_owned()).collect()
    }

    pub(crate) fn chat_url(self, model: &str) -> String {
        let clean = sanitize_model_id(model);
        match self {
            Self::OpenAi => "https://api.openai.com/v1/chat/completions".to_owned(),
            Self::Anthropic => "https://api.anthropic.com/v1/messages".to_owned(),
            Self::Gemini => format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{clean}:streamGenerateContent?alt=sse"
            ),
            Self::Ollama => "http://127.0.0.1:11434/api/chat".to_owned(),
        }
    }

    pub(crate) const fn models_list_url(self) -> &'static str {
        match self {
            Self::OpenAi => "https://api.openai.com/v1/models",
            Self::Anthropic => "https://api.anthropic.com/v1/models",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta/models",
            Self::Ollama => "http://127.0.0.1:11434/api/tags",
        }
    }

    pub(crate) const fn secret_slot(self) -> Option<&'static str> {
        match self {
            Self::OpenAi => Some("openai_key"),
            Self::Anthropic => Some("anthropic_key"),
            Self::Gemini => Some("gemini_key"),
            Self::Ollama => None,
        }
    }

    pub(crate) fn extra_headers_json(self) -> &'static str {
        match self {
            Self::Anthropic => {
                "[[\"content-type\",\"application/json\"],[\"anthropic-version\",\"2023-06-01\"]]"
            }
            _ => "[[\"content-type\",\"application/json\"]]",
        }
    }
}

/// Strips characters outside `[A-Za-z0-9._:-]` so user-entered model IDs never corrupt URLs.
pub(crate) fn sanitize_model_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-'))
        .take(80)
        .collect();
    if cleaned.is_empty() {
        "gemini-2.5-flash".to_owned()
    } else {
        cleaned
    }
}

/// Parses live model discovery GET responses into up to 32 clean model IDs.
pub(crate) fn parse_discovered_models(provider: ProviderKind, raw_json: &str) -> Vec<String> {
    let Some(root) = parse_json(raw_json) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    match provider {
        ProviderKind::OpenAi => {
            if let Some(arr) = root.get("data").and_then(Json::as_arr) {
                for item in arr {
                    let Some(id) = item.get("id").and_then(Json::as_str) else {
                        continue;
                    };
                    if id.starts_with("gpt-")
                        || id.starts_with("o1")
                        || id.starts_with("o3")
                        || id.starts_with("o4")
                        || id.starts_with("chatgpt-")
                    {
                        push_unique(&mut out, id);
                    }
                    if out.len() >= MAX_DISCOVERED_MODELS {
                        break;
                    }
                }
            }
        }
        ProviderKind::Anthropic => {
            if let Some(arr) = root.get("data").and_then(Json::as_arr) {
                for item in arr {
                    if let Some(id) = item.get("id").and_then(Json::as_str) {
                        push_unique(&mut out, id);
                    }
                    if out.len() >= MAX_DISCOVERED_MODELS {
                        break;
                    }
                }
            }
        }
        ProviderKind::Gemini => {
            if let Some(arr) = root.get("models").and_then(Json::as_arr) {
                for item in arr {
                    let supports_gen = item
                        .get("supportedGenerationMethods")
                        .and_then(Json::as_arr)
                        .is_some_and(|methods| {
                            methods
                                .iter()
                                .any(|m| m.as_str() == Some("generateContent"))
                        });
                    if !supports_gen {
                        continue;
                    }
                    if let Some(name) = item.get("name").and_then(Json::as_str) {
                        let clean = name.strip_prefix("models/").unwrap_or(name);
                        push_unique(&mut out, clean);
                    }
                    if out.len() >= MAX_DISCOVERED_MODELS {
                        break;
                    }
                }
            }
        }
        ProviderKind::Ollama => {
            if let Some(arr) = root.get("models").and_then(Json::as_arr) {
                for item in arr {
                    if let Some(name) = item.get("name").and_then(Json::as_str) {
                        push_unique(&mut out, name);
                    }
                    if out.len() >= MAX_DISCOVERED_MODELS {
                        break;
                    }
                }
            }
        }
    }
    out
}

fn push_unique(out: &mut Vec<String>, model: &str) {
    if !model.is_empty() && !out.iter().any(|m| m == model) {
        out.push(model.to_owned());
    }
}
