//! Chat state model and board summary types (KV serialization lives in `model_io`).

use crate::providers::find_provider;

pub(crate) const KV_SETTINGS_KEY: &str = "ai_chat_settings_v1";
pub(crate) const KV_THREADS_KEY: &str = "ai_chat_threads_v1";
pub(crate) const MAX_THREADS: usize = 24;
pub(crate) const MAX_MESSAGES_PER_THREAD: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChatRole {
    User,
    Assistant,
    Tool,
}

impl ChatRole {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }

    pub(crate) fn from_str(raw: &str) -> Option<Self> {
        match raw {
            "user" => Some(Self::User),
            "assistant" => Some(Self::Assistant),
            "tool" => Some(Self::Tool),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ErrorKind {
    #[default]
    None,
    Auth,
    RateLimit,
    Network,
    Other,
}

impl ErrorKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Auth => "auth",
            Self::RateLimit => "rate_limit",
            Self::Network => "network",
            Self::Other => "other",
        }
    }

    pub(crate) fn from_str(raw: &str) -> Self {
        match raw {
            "auth" => Self::Auth,
            "rate_limit" => Self::RateLimit,
            "network" => Self::Network,
            "other" => Self::Other,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolCall {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) args_json: String,
    pub(crate) thought_signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolActivity {
    pub(crate) call_id: String,
    pub(crate) name: String,
    pub(crate) summary: String,
    pub(crate) ok: bool,
    pub(crate) pending: bool,
    pub(crate) focus_element_id: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MediaKind {
    Image,
    Audio,
}

impl MediaKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Audio => "audio",
        }
    }

    pub(crate) fn from_str(raw: &str) -> Option<Self> {
        match raw {
            "image" => Some(Self::Image),
            "audio" => Some(Self::Audio),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MediaAttachment {
    pub(crate) id: u64,
    pub(crate) kind: MediaKind,
    pub(crate) blob_ref: String,
    pub(crate) mime_type: String,
    pub(crate) title: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) board_element_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChatMessage {
    pub(crate) id: u64,
    pub(crate) role: ChatRole,
    pub(crate) text: String,
    pub(crate) tool_calls: Vec<ToolCall>,
    pub(crate) tool_call_id: String,
    pub(crate) tool_name: String,
    pub(crate) activities: Vec<ToolActivity>,
    pub(crate) media: Vec<MediaAttachment>,
    pub(crate) is_error: bool,
    pub(crate) error_kind: ErrorKind,
}

impl ChatMessage {
    #[must_use]
    pub(crate) fn user(id: u64, text: impl Into<String>) -> Self {
        Self {
            id,
            role: ChatRole::User,
            text: text.into(),
            tool_calls: Vec::new(),
            tool_call_id: String::new(),
            tool_name: String::new(),
            activities: Vec::new(),
            media: Vec::new(),
            is_error: false,
            error_kind: ErrorKind::None,
        }
    }

    #[must_use]
    pub(crate) fn assistant(id: u64, text: impl Into<String>) -> Self {
        Self {
            id,
            role: ChatRole::Assistant,
            text: text.into(),
            tool_calls: Vec::new(),
            tool_call_id: String::new(),
            tool_name: String::new(),
            activities: Vec::new(),
            media: Vec::new(),
            is_error: false,
            error_kind: ErrorKind::None,
        }
    }

    #[must_use]
    pub(crate) fn tool_result(id: u64, call_id: String, name: String, text: String) -> Self {
        Self {
            id,
            role: ChatRole::Tool,
            text,
            tool_calls: Vec::new(),
            tool_call_id: call_id,
            tool_name: name,
            activities: Vec::new(),
            media: Vec::new(),
            is_error: false,
            error_kind: ErrorKind::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChatThread {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) messages: Vec<ChatMessage>,
}

impl ChatThread {
    #[must_use]
    pub(crate) fn new(id: u64) -> Self {
        Self {
            id,
            title: "New Chat".to_owned(),
            messages: Vec::new(),
        }
    }

    pub(crate) fn auto_title_from(&mut self, prompt: &str) {
        if self.title != "New Chat" {
            return;
        }
        let single_line: String = prompt
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .chars()
            .take(36)
            .collect();
        if !single_line.is_empty() {
            self.title = single_line;
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SelectionItemSummary {
    pub(crate) id: u64,
    pub(crate) kind: String,
    pub(crate) label: String,
    pub(crate) rect: [f32; 4],
}

#[derive(Debug, Clone, Default)]
pub(crate) struct BoardContext {
    pub(crate) board_id: String,
    pub(crate) board_title: String,
    pub(crate) viewport: Option<[f32; 5]>,
    pub(crate) item_count: usize,
    pub(crate) compact_lines: Vec<String>,
}

impl BoardContext {
    #[must_use]
    pub(crate) fn viewport_center(&self) -> [f32; 2] {
        match self.viewport {
            Some([x, y, _z, w, h]) => [x + w * 0.5, y + h * 0.5],
            None => [0.0, 0.0],
        }
    }
}

/// Persisted user settings stored in `storage_kv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChatSettings {
    pub(crate) provider_id: String,
    pub(crate) models_by_provider: Vec<(String, String)>,
    pub(crate) local_port: u16,
    pub(crate) local_path: String,
    pub(crate) board_tools_enabled: bool,
    pub(crate) show_sidebar: bool,
    pub(crate) custom_system_prompt: String,
    pub(crate) active_thread_id: u64,
}

impl Default for ChatSettings {
    fn default() -> Self {
        Self {
            provider_id: "openai".to_owned(),
            models_by_provider: Vec::new(),
            local_port: 11434,
            local_path: "/v1/chat/completions".to_owned(),
            board_tools_enabled: true,
            show_sidebar: false,
            custom_system_prompt: String::new(),
            active_thread_id: 1,
        }
    }
}

impl ChatSettings {
    #[must_use]
    pub(crate) fn active_model(&self) -> &str {
        if let Some((_, m)) = self
            .models_by_provider
            .iter()
            .find(|(p, _)| p == &self.provider_id)
            && !m.trim().is_empty()
        {
            return m.as_str();
        }
        find_provider(&self.provider_id).default_model
    }

    pub(crate) fn set_model_for_active(&mut self, model: &str) {
        let trimmed = model.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some((_, slot)) = self
            .models_by_provider
            .iter_mut()
            .find(|(p, _)| p == &self.provider_id)
        {
            *slot = trimmed.to_owned();
        } else {
            self.models_by_provider
                .push((self.provider_id.clone(), trimmed.to_owned()));
        }
    }
}
