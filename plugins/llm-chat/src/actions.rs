//! UI event actions, model discovery, streaming send/cancel, and Mindmap synthesis for `ChatState`.

use crate::history::{ChatMessage, MsgRole, build_chat_request_body};
use crate::json::{Json, push_json_str};
use crate::mindmap::build_mindmap_op_json;
use crate::providers::{ProviderKind, sanitize_model_id};
use crate::state::{ChatState, KV_HISTORY_KEY, MODEL_STREAM_ID_BASE};
use crate::ui_json::{
    NODE_BTN_API_KEYS, NODE_BTN_CLEAR, NODE_BTN_CUSTOM_MODEL, NODE_BTN_ERROR_KEYS,
    NODE_BTN_ERROR_MODELS, NODE_BTN_ERROR_RETRY, NODE_BTN_MINDMAP, NODE_BTN_REFRESH_MODELS,
    NODE_BTN_SELECTION, NODE_BTN_SEND, NODE_BTN_STOP, NODE_CHIP_BASE, NODE_CUSTOM_MODEL_APPLY,
    NODE_CUSTOM_MODEL_INPUT, NODE_INPUT, NODE_MODEL, NODE_MSG_BASE, NODE_PROVIDER, STARTER_PROMPTS,
};

impl ChatState {
    pub(crate) fn on_ui_event(&mut self, panel_id: &str, val: &Json) -> String {
        let node_id = val.get("node_id").and_then(Json::as_u64).unwrap_or(0) as u32;
        let kind_obj = val.get("kind").unwrap_or(val);
        let ev = kind_obj.get("event").and_then(Json::as_str).unwrap_or("");
        if let Some(resp) = self.on_model_ui_event(panel_id, node_id, ev, kind_obj) {
            return resp;
        }
        self.on_chat_ui_event(panel_id, node_id, ev, kind_obj)
    }

    fn on_model_ui_event(
        &mut self,
        panel_id: &str,
        node_id: u32,
        ev: &str,
        kind_obj: &Json,
    ) -> Option<String> {
        let res = match (node_id, ev) {
            (NODE_PROVIDER, "selected") => {
                let idx = kind_obj.get("index").and_then(Json::as_u64).unwrap_or(0) as usize;
                self.provider_idx = idx.min(3);
                self.provider = ProviderKind::from_index(self.provider_idx);
                self.models = self.provider.default_models();
                self.model_idx = 0;
                self.error_banner = None;
                self.error_is_404 = false;
                self.status_text = self.key_status_badge().to_owned();
                format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
            }
            (NODE_MODEL, "selected") => {
                let idx = kind_obj.get("index").and_then(Json::as_u64).unwrap_or(0) as usize;
                if idx < self.models.len() {
                    self.model_idx = idx;
                }
                "{}".to_owned()
            }
            (NODE_BTN_REFRESH_MODELS | NODE_BTN_ERROR_MODELS, "clicked") => {
                self.start_model_discovery(panel_id)
            }
            (NODE_BTN_CUSTOM_MODEL, "clicked") => {
                self.custom_model_open = !self.custom_model_open;
                self.custom_model_draft = self.current_model().to_owned();
                format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
            }
            (NODE_CUSTOM_MODEL_INPUT, "text_changed") => {
                if let Some(s) = kind_obj.get("value").and_then(Json::as_str) {
                    self.custom_model_draft = s.to_owned();
                }
                "{}".to_owned()
            }
            (NODE_CUSTOM_MODEL_INPUT, "submitted") | (NODE_CUSTOM_MODEL_APPLY, "clicked") => {
                let clean = sanitize_model_id(&self.custom_model_draft);
                if let Some(pos) = self.models.iter().position(|m| m == &clean) {
                    self.model_idx = pos;
                } else {
                    self.models.insert(0, clean);
                    self.model_idx = 0;
                }
                self.custom_model_open = false;
                self.error_banner = None;
                self.error_is_404 = false;
                format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id))
            }
            _ => return None,
        };
        Some(res)
    }

    fn on_chat_ui_event(
        &mut self,
        panel_id: &str,
        node_id: u32,
        ev: &str,
        kind_obj: &Json,
    ) -> String {
        match (node_id, ev) {
            (NODE_BTN_API_KEYS | NODE_BTN_ERROR_KEYS, "clicked") => {
                "{\"host_requests\":[{\"op\":\"open_plugin_settings\",\"section\":\"secrets\"}]}"
                    .to_owned()
            }
            (NODE_INPUT, "text_changed") => {
                if let Some(s) = kind_obj.get("value").and_then(Json::as_str) {
                    self.prompt_draft = s.to_owned();
                }
                "{}".to_owned()
            }
            (NODE_INPUT, "submitted") => {
                if let Some(s) = kind_obj.get("value").and_then(Json::as_str) {
                    self.prompt_draft = s.to_owned();
                }
                self.start_send(panel_id)
            }
            (NODE_BTN_SEND, "clicked") => self.start_send(panel_id),
            (NODE_BTN_ERROR_RETRY, "clicked") => {
                if !self.last_sent_prompt.is_empty() && self.prompt_draft.trim().is_empty() {
                    self.prompt_draft = self.last_sent_prompt.clone();
                }
                self.start_send(panel_id)
            }
            (NODE_BTN_STOP, "clicked") => self.cancel_stream(panel_id),
            (NODE_BTN_SELECTION, "clicked") => {
                let req_id = self.alloc_req_id();
                format!("{{\"host_requests\":[{{\"op\":\"read_selection\",\"req_id\":{req_id}}}]}}")
            }
            (NODE_BTN_MINDMAP, "clicked") => self.emit_synthesize_mindmap(None),
            (NODE_BTN_CLEAR, "clicked") => {
                self.messages.clear();
                self.selection_items.clear();
                self.error_banner = None;
                self.error_is_404 = false;
                self.status_text = self.key_status_badge().to_owned();
                format!(
                    "{{\"ui_tree\":{},\"host_requests\":[{{\"op\":\"kv_delete\",\"key\":\"{KV_HISTORY_KEY}\"}}]}}",
                    self.render_tree(panel_id)
                )
            }
            (id, "clicked") if (NODE_CHIP_BASE..NODE_CHIP_BASE + 3).contains(&id) => {
                let idx = (id - NODE_CHIP_BASE) as usize;
                self.prompt_draft = STARTER_PROMPTS[idx].to_owned();
                self.start_send(panel_id)
            }
            (id, "clicked") if id >= NODE_MSG_BASE => self.on_message_action(id),
            _ => "{}".to_owned(),
        }
    }

    fn on_message_action(&mut self, id: u32) -> String {
        let offset = id - NODE_MSG_BASE;
        let idx = (offset / 10) as usize;
        let action = offset % 10;
        let Some(msg_text) = self.messages.get(idx).map(|m| m.text.clone()) else {
            return "{}".to_owned();
        };
        match action {
            3 => self.emit_synthesize_mindmap(Some(msg_text)),
            4 => {
                let req_id = self.alloc_req_id();
                let mut out = format!(
                    "{{\"host_requests\":[{{\"op\":\"commit_board_ops\",\"req_id\":{req_id},\"undo_label\":\"Pin AI Reply\",\"ops\":[{{\"kind\":\"create_sticky_note\",\"text\":"
                );
                push_json_str(&mut out, &msg_text.chars().take(600).collect::<String>());
                out.push_str("}]}]}");
                out
            }
            _ => "{}".to_owned(),
        }
    }

    fn start_model_discovery(&mut self, panel_id: &str) -> String {
        if !self.has_active_key() {
            self.error_banner = Some(format!(
                "Configure your {} API key first to list available models.",
                self.provider.label()
            ));
            self.error_is_404 = false;
            return format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id));
        }
        let sid = self.next_model_stream_id;
        self.next_model_stream_id = self
            .next_model_stream_id
            .wrapping_add(1)
            .max(MODEL_STREAM_ID_BASE);
        self.active_model_stream_id = Some(sid);
        self.model_list_buf.clear();
        self.status_text = "Refreshing...".to_owned();
        let mut req = format!(
            "{{\"op\":\"http_stream_start\",\"stream_id\":{sid},\"method\":\"GET\",\"url\":"
        );
        push_json_str(&mut req, self.provider.models_list_url());
        req.push_str(",\"headers\":");
        req.push_str(self.provider.extra_headers_json());
        if let Some(slot) = self.provider.secret_slot() {
            req.push_str(",\"secret_slot\":");
            push_json_str(&mut req, slot);
        }
        req.push_str(",\"body\":\"\"}");
        format!(
            "{{\"ui_tree\":{},\"host_requests\":[{req}]}}",
            self.render_tree(panel_id)
        )
    }

    fn start_send(&mut self, panel_id: &str) -> String {
        let prompt = self.prompt_draft.trim().to_owned();
        if prompt.is_empty() || self.active_stream_id.is_some() {
            return "{}".to_owned();
        }
        if !self.has_active_key() {
            self.error_banner = Some(format!(
                "No API key configured for {}. Click API Keys to add one.",
                self.provider.label()
            ));
            self.error_is_404 = false;
            self.status_text = "No Key".to_owned();
            return format!("{{\"ui_tree\":{}}}", self.render_tree(panel_id));
        }
        let stream_id = self.next_stream_id;
        self.next_stream_id = self.next_stream_id.wrapping_add(1).max(1);
        self.active_stream_id = Some(stream_id);
        self.sse_buf.clear();
        self.raw_error_buf.clear();
        self.error_banner = None;
        self.error_is_404 = false;
        self.last_sent_prompt = prompt.clone();
        self.prompt_draft.clear();

        let model = self.current_model().to_owned();
        self.messages.push(ChatMessage {
            role: MsgRole::User,
            text: prompt,
            provider_label: "You".to_owned(),
            model: String::new(),
        });
        let req_body =
            build_chat_request_body(self.provider, &model, &self.messages, &self.selection_items);
        self.messages.push(ChatMessage {
            role: MsgRole::Assistant,
            text: String::new(),
            provider_label: self.provider.label().to_owned(),
            model: model.clone(),
        });
        self.status_text = "Streaming...".to_owned();

        let url = self.provider.chat_url(&model);
        let mut req = format!(
            "{{\"op\":\"http_stream_start\",\"stream_id\":{stream_id},\"method\":\"POST\",\"url\":"
        );
        push_json_str(&mut req, &url);
        req.push_str(",\"headers\":");
        req.push_str(self.provider.extra_headers_json());
        if let Some(slot) = self.provider.secret_slot() {
            req.push_str(",\"secret_slot\":");
            push_json_str(&mut req, slot);
        }
        req.push_str(",\"body\":");
        push_json_str(&mut req, &req_body);
        req.push('}');

        format!(
            "{{\"ui_tree\":{},\"host_requests\":[{req}]}}",
            self.render_tree(panel_id)
        )
    }

    fn cancel_stream(&mut self, panel_id: &str) -> String {
        let Some(sid) = self.active_stream_id.take() else {
            return "{}".to_owned();
        };
        self.status_text = "Stopped".to_owned();
        format!(
            "{{\"ui_tree\":{},\"host_requests\":[{{\"op\":\"http_stream_cancel\",\"stream_id\":{sid}}}]}}",
            self.render_tree(panel_id)
        )
    }

    fn emit_synthesize_mindmap(&mut self, explicit: Option<String>) -> String {
        let req_id = self.alloc_req_id();
        let fallback_title = self
            .selection_items
            .first()
            .map(String::as_str)
            .unwrap_or("AI Mindmap");
        let reply_text = explicit.unwrap_or_else(|| {
            self.messages
                .iter()
                .rev()
                .find(|m| m.role == MsgRole::Assistant && !m.text.is_empty())
                .map(|m| m.text.clone())
                .unwrap_or_default()
        });
        let op = build_mindmap_op_json(fallback_title, &reply_text, &self.selection_items);
        format!(
            "{{\"host_requests\":[{{\"op\":\"commit_board_ops\",\"req_id\":{req_id},\"undo_label\":\"Synthesize Mindmap\",\"ops\":[{op}]}}]}}"
        )
    }
}
