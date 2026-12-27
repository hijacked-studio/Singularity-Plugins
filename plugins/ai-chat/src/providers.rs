//! Provider lookup, URL construction, and models-list response parsing.

#[cfg(test)]
use crate::models_stream::ModelsStreamExtractor;
pub(crate) use crate::providers_data::PROVIDERS;

/// Loopback ports allowed in `manifest.toml` `net_local`.
pub(crate) const LOCAL_PORTS: [u16; 9] = [11434, 1234, 8000, 8080, 4000, 3000, 1337, 5001, 8081];

/// Wire protocol family used by an LLM provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProtocolDialect {
    OpenAi,
    Anthropic,
    Gemini,
}

/// Static descriptor for one supported LLM provider or local server preset.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProviderSpec {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) secret_slot: Option<&'static str>,
    pub(crate) is_local: bool,
    pub(crate) dialect: ProtocolDialect,
    pub(crate) host: &'static str,
    pub(crate) chat_path: &'static str,
    pub(crate) models_path: Option<&'static str>,
    pub(crate) default_model: &'static str,
    pub(crate) curated_models: &'static [&'static str],
    pub(crate) default_port: Option<u16>,
}

#[must_use]
pub(crate) fn find_provider(id: &str) -> &'static ProviderSpec {
    PROVIDERS
        .iter()
        .find(|p| p.id == id)
        .unwrap_or(&PROVIDERS[0])
}

#[must_use]
pub(crate) fn sanitize_local_port(port: u16) -> u16 {
    if LOCAL_PORTS.contains(&port) {
        port
    } else {
        11434
    }
}

#[must_use]
pub(crate) fn chat_url(
    spec: &ProviderSpec,
    model: &str,
    local_port: u16,
    local_path: &str,
) -> String {
    if spec.is_local {
        let port = sanitize_local_port(spec.default_port.map_or(local_port, |d| {
            if spec.id == "local" { local_port } else { d }
        }));
        let path = if spec.id == "local" && !local_path.trim().is_empty() {
            ensure_leading_slash(local_path.trim())
        } else {
            spec.chat_path.to_owned()
        };
        return format!("http://127.0.0.1:{port}{path}");
    }
    if spec.dialect == ProtocolDialect::Gemini {
        let clean_model = model.strip_prefix("models/").unwrap_or(model).trim();
        return format!(
            "https://{}{}/{clean_model}:streamGenerateContent?alt=sse",
            spec.host, spec.chat_path
        );
    }
    format!("https://{}{}", spec.host, spec.chat_path)
}

#[must_use]
pub(crate) fn models_url(spec: &ProviderSpec, local_port: u16) -> Option<String> {
    let path = spec.models_path?;
    if spec.is_local {
        let port = sanitize_local_port(spec.default_port.map_or(local_port, |d| {
            if spec.id == "local" { local_port } else { d }
        }));
        return Some(format!("http://127.0.0.1:{port}{path}"));
    }
    Some(format!("https://{}{path}", spec.host))
}

#[must_use]
pub(crate) fn short_model_label(model: &str) -> String {
    let tail = model.rsplit('/').next().unwrap_or(model);
    let stripped = tail.strip_prefix("models/").unwrap_or(tail);
    let mut chars = stripped.chars();
    let head: String = chars.by_ref().take(20).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// Parses model lists across OpenAI, Anthropic, Ollama, Gemini, and top-level array formats.
#[cfg(test)]
#[must_use]
pub(crate) fn parse_models_list_response(
    dialect: ProtocolDialect,
    is_ollama: bool,
    body: &str,
) -> Vec<String> {
    let mut extractor = ModelsStreamExtractor::new("", dialect, is_ollama);
    extractor.feed_chunk(body);
    extractor.into_models()
}

fn ensure_leading_slash(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}
