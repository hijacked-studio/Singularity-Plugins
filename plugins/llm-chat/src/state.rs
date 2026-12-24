//! Stateful multi-turn Tier-4 UI controller for the Reference LLM Chat plugin.

use crate::history::{ChatMessage, MsgRole, deserialize_history, serialize_history};
use crate::json::{Json, parse_json, push_json_str};
use crate::providers::{ProviderKind, parse_discovered_models};
use crate::sse::{consume_stream_chunk, extract_api_error};
use crate::ui_json::{
    ChatUiView, build_tree_json, msg_markdown_id, patch_append_msg, patch_status_only,
};

pub(crate) const KV_HISTORY_KEY: &str = "chat_history_v1";
pub(crate) const MAX_ERROR_BODY_BYTES: usize = 32 * 1024;
pub(crate) const MODEL_STREAM_ID_BASE: u64 = 1_000_000;

pub(crate) struct ChatState {
    pub(crate) provider: ProviderKind,
    pub(crate) provider_idx: usize,
    pub(crate) models: Vec<String>,
    pub(crate) model_idx: usize,
    pub(crate) custom_model_open: bool,
    pub(crate) custom_model_draft: String,
    pub(crate) prompt_draft: String,
    pub(crate) last_sent_prompt: String,
    pub(crate) messages: Vec<ChatMessage>,
    pub(crate) selection_items: Vec<String>,
    pub(crate) has_openai_key: bool,
    pub(crate) has_anthropic_key: bool,
    pub(crate) has_gemini_key: bool,
    pub(crate) active_stream_id: Option<u64>,
    pub(crate) active_model_stream_id: Option<u64>,
    pub(crate) next_stream_id: u64,
    pub(crate) next_model_stream_id: u64,
    pub(crate) next_req_id: u64,
    pub(crate) sse_buf: String,
    pub(crate) raw_error_buf: String,
    pub(crate) model_list_buf: String,
    pub(crate) error_banner: Option<String>,
    pub(crate) error_is_404: bool,
    pub(crate) status_text: String,
}

impl ChatState {
    pub(crate) fn new() -> Self {
        let provider = ProviderKind::OpenAi;
        Self {
            provider,
            provider_idx: 0,
            models: provider.default_models(),
            model_idx: 0,
            custom_model_open: false,
            custom_model_draft: String::new(),
            prompt_draft: String::new(),
            last_sent_prompt: String::new(),
            messages: Vec::new(),
            selection_items: Vec::new(),
            has_openai_key: false,
            has_anthropic_key: false,
            has_gemini_key: false,
            active_stream_id: None,
            active_model_stream_id: None,
            next_stream_id: 1,
            next_model_stream_id: MODEL_STREAM_ID_BASE,
            next_req_id: 1,
            sse_buf: String::new(),
            raw_error_buf: String::new(),
            model_list_buf: String::new(),
            error_banner: None,
            error_is_404: false,
            status_text: "No Key".to_owned(),
        }
    }

    pub(crate) fn handle_event(&mut self, panel_id: &str, event_json: &str) -> String {
        let Some(val) = parse_json(event_json) else {
            return "{}".to_owned();
        };
        let Some(kind) = val.get("type").and_then(Json::as_str) else {
            return "{}".to_owned();
        };
        match kind {
            "mount" => self.on_mount(panel_id, &val),
            "secrets_updated" => self.on_secrets_updated(panel_id, &val),
            "ui" => self.on_ui_event(panel_id, &val),
            "selection_snapshot" => self.on_selection_snapshot(panel_id, &val),
            "kv_value" => self.on_kv_value(panel_id, &val),
            "http_stream_chunk" => self.on_stream_chunk(panel_id, &val),
            "http_stream_done" => self.on_stream_done(panel_id, &val),
            "board_ops_result" => self.on_board_ops_result(panel_id, &val),
            _ => "{}".to_owned(),
        }
    }

    pub(crate) fn handle_action(&mut self, req_json: &str) -> String {
        let Some(val) = parse_json(req_json) else {
            return r#"{"handled":false}"#.to_owned();
        };
        if val.get("action_id").and_then(Json::as_str) != Some("ask_selection") {
            return r#"{"handled":false}"#.to_owned();
        }
        self.selection_items.clear();
        if let Some(items) = val
            .get("selected_elements")
            .or_else(|| val.get("selection"))
            .and_then(Json::as_arr)
        {
            for item in items.iter().take(24) {
                if let Some(text) = item.get("text").and_then(Json::as_str) {
                    let t = text.trim();
                    if !t.is_empty() {
                        self.selection_items.push(t.to_owned());
                    }
                }
            }
        }
        self.status_text = format!("{} selected", self.selection_items.len());
        r#"{"handled":true,"undo_label":"Ask AI","ops":[],"open_panel_id":"chat","notice":"Opened AI Chat with selection context"}"#.to_owned()
    }

    pub(crate) fn handle_selection_changed(&mut self, ev_json: &str) -> String {
        if let Some(val) = parse_json(ev_json)
            && self.active_stream_id.is_none()
        {
            let count = val
                .get("selected")
                .or_else(|| val.get("element_ids"))
                .and_then(Json::as_arr)
                .map_or(0, <[Json]>::len);
            if count > 0 {
                self.status_text = format!("{count} selected");
            }
        }
        r#"{"handled":true,"ops":[]}"#.to_owned()
    }

    pub(crate) fn handle_host_event(&mut self, ev_json: &str) -> String {
        if let Some(val) = parse_json(ev_json)
            && val.get("type").and_then(Json::as_str) == Some("board_switched")
        {
            self.selection_items.clear();
        }
        r#"{"handled":true,"ops":[]}"#.to_owned()
    }

    fn apply_secret_slots(&mut self, val: &Json) {
        if let Some(slots) = val.get("has_secret_slots") {
            self.has_openai_key = slots
                .get("openai_key")
                .and_then(Json::as_bool)
                .unwrap_or(false);
            self.has_anthropic_key = slots
                .get("anthropic_key")
                .and_then(Json::as_bool)
                .unwrap_or(false);
            self.has_gemini_key = slots
                .get("gemini_key")
                .and_then(Json::as_bool)
                .unwrap_or(false);
        }
    }

    fn on_mount(&mut self, panel_id: &str, val: &Json) -> String {
        self.apply_secret_slots(val);
        self.status_text = self.key_status_badge().to_owned();
        let req_id = self.alloc_req_id();
        let tree = self.render_tree(panel_id);
        format!(
            "{{\"ui_tree\":{tree},\"host_requests\":[{{\"op\":\"kv_get\",\"req_id\":{req_id},\"key\":\"{KV_HISTORY_KEY}\"}}]}}"
        )
    }

    fn on_secrets_updated(&mut self, panel_id: &str, val: &Json) -> String {
        self.apply_secret_slots(val);
        if self.has_active_key() {
            self.error_banner = None;
            self.error_is_404 = false;
        }
        self.status_text = self.key_status_badge().to_owned();
        format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
    }

    fn on_kv_value(&mut self, panel_id: &str, val: &Json) -> String {
        if val.get("key").and_then(Json::as_str) != Some(KV_HISTORY_KEY) {
            return "{}".to_owned();
        }
        let Some(saved) = val.get("value").and_then(Json::as_str) else {
            return "{}".to_owned();
        };
        if saved.is_empty() {
            return "{}".to_owned();
        }
        self.messages = deserialize_history(saved);
        format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
    }

    fn on_selection_snapshot(&mut self, panel_id: &str, val: &Json) -> String {
        self.selection_items.clear();
        if let Some(items) = val.get("items").and_then(Json::as_arr) {
            for item in items.iter().take(24) {
                if let Some(text) = item.get("text").and_then(Json::as_str) {
                    let t = text.trim();
                    if !t.is_empty() {
                        self.selection_items.push(t.to_owned());
                    }
                }
            }
        }
        self.status_text = format!("{} selected", self.selection_items.len());
        format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
    }

    fn on_stream_chunk(&mut self, panel_id: &str, val: &Json) -> String {
        let sid = val.get("stream_id").and_then(Json::as_u64).unwrap_or(0);
        let chunk = val.get("data").and_then(Json::as_str).unwrap_or("");
        if self.active_model_stream_id == Some(sid) {
            if self.model_list_buf.len() < 256 * 1024 {
                self.model_list_buf.push_str(chunk);
            }
            return "{}".to_owned();
        }
        if self.active_stream_id != Some(sid) {
            return "{}".to_owned();
        }
        if self.raw_error_buf.len() < MAX_ERROR_BODY_BYTES {
            self.raw_error_buf.push_str(chunk);
        }
        let delta = consume_stream_chunk(self.provider, &mut self.sse_buf, chunk);
        if delta.is_empty() {
            return "{}".to_owned();
        }
        if let Some(last) = self.messages.last_mut()
            && last.role == MsgRole::Assistant
        {
            last.text.push_str(&delta);
            return patch_append_msg(panel_id, msg_markdown_id(self.messages.len() - 1), &delta);
        }
        "{}".to_owned()
    }

    fn on_stream_done(&mut self, panel_id: &str, val: &Json) -> String {
        let sid = val.get("stream_id").and_then(Json::as_u64).unwrap_or(0);
        let status = val.get("status").and_then(Json::as_u64).unwrap_or(0);
        let err = val.get("error").and_then(Json::as_str);

        if self.active_model_stream_id == Some(sid) {
            self.active_model_stream_id = None;
            return self.finish_model_discovery(panel_id, status, err);
        }
        if self.active_stream_id != Some(sid) {
            return "{}".to_owned();
        }
        self.active_stream_id = None;
        let failed = err.is_some_and(|e| !e.is_empty()) || status >= 400;
        if failed {
            let msg = match err {
                Some(e) if !e.is_empty() => e.to_owned(),
                _ => extract_api_error(status, &self.raw_error_buf),
            };
            if self
                .messages
                .last()
                .is_some_and(|m| m.role == MsgRole::Assistant && m.text.is_empty())
            {
                self.messages.pop();
            }
            self.error_banner = Some(msg);
            self.error_is_404 = status == 404;
            self.status_text = format!("Error {status}");
            return format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id));
        }
        self.status_text = self.key_status_badge().to_owned();
        let saved = serialize_history(&self.messages);
        let mut out = format!(
            "{{\"ui_tree\":{},\"host_requests\":[{{\"op\":\"kv_set\",\"key\":\"{KV_HISTORY_KEY}\",\"value\":",
            self.render_tree(panel_id)
        );
        push_json_str(&mut out, &saved);
        out.push_str("}]}");
        out
    }

    fn finish_model_discovery(&mut self, panel_id: &str, status: u64, err: Option<&str>) -> String {
        if let Some(e) = err
            && !e.is_empty()
        {
            self.error_banner = Some(format!("Model refresh failed: {e}"));
            self.status_text = "Error".to_owned();
        } else if status >= 400 {
            self.error_banner = Some(extract_api_error(status, &self.model_list_buf));
            self.status_text = format!("Error {status}");
        } else {
            let found = parse_discovered_models(self.provider, &self.model_list_buf);
            if !found.is_empty() {
                self.models = found;
                self.model_idx = 0;
                self.error_banner = None;
                self.error_is_404 = false;
                self.status_text = format!("{} models", self.models.len());
            } else {
                self.status_text = "No models".to_owned();
            }
        }
        format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
    }

    fn on_board_ops_result(&mut self, panel_id: &str, val: &Json) -> String {
        let ok = val.get("ok").and_then(Json::as_bool).unwrap_or(false);
        self.status_text = if ok {
            "Added to board".to_owned()
        } else {
            let err = val.get("error").and_then(Json::as_str).unwrap_or("denied");
            format!("Failed: {err}")
        };
        patch_status_only(panel_id, &self.status_text)
    }

    pub(crate) fn render_tree(&self, panel_id: &str) -> String {
        let (status_tone, status_text) = if self.active_stream_id.is_some() {
            ("accent", "Streaming...")
        } else if self.error_banner.is_some() {
            ("danger", self.status_text.as_str())
        } else if self.provider == ProviderKind::Ollama {
            ("accent", self.status_text.as_str())
        } else if self.has_active_key() {
            ("success", self.status_text.as_str())
        } else {
            ("warning", self.status_text.as_str())
        };
        build_tree_json(&ChatUiView {
            panel_id,
            provider_idx: self.provider_idx,
            models: &self.models,
            model_idx: self.model_idx,
            custom_model_open: self.custom_model_open,
            custom_model_draft: &self.custom_model_draft,
            status_text,
            status_tone,
            has_active_key: self.has_active_key(),
            streaming: self.active_stream_id.is_some(),
            selection_count: self.selection_items.len(),
            error_banner: self.error_banner.as_deref(),
            error_is_404: self.error_is_404,
            messages: &self.messages,
            prompt_draft: &self.prompt_draft,
        })
    }

    pub(crate) fn current_model(&self) -> &str {
        self.models
            .get(self.model_idx)
            .map(String::as_str)
            .unwrap_or("gemini-2.5-flash")
    }

    pub(crate) fn has_active_key(&self) -> bool {
        match self.provider {
            ProviderKind::OpenAi => self.has_openai_key,
            ProviderKind::Anthropic => self.has_anthropic_key,
            ProviderKind::Gemini => self.has_gemini_key,
            ProviderKind::Ollama => true,
        }
    }

    pub(crate) fn key_status_badge(&self) -> &'static str {
        match self.provider {
            ProviderKind::OpenAi if self.has_openai_key => "Key Ready",
            ProviderKind::Anthropic if self.has_anthropic_key => "Key Ready",
            ProviderKind::Gemini if self.has_gemini_key => "Key Ready",
            ProviderKind::Ollama => "Local",
            _ => "No Key",
        }
    }

    pub(crate) fn alloc_req_id(&mut self) -> u64 {
        let id = self.next_req_id;
        self.next_req_id = self.next_req_id.wrapping_add(1).max(1);
        id
    }
}
