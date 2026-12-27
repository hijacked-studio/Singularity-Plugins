//! JSON serialization and deserialization for `ChatSettings` and `ChatThread` KV persistence.

use singularity_plugin_sdk::JsonWriter;

use crate::json_dom::{JsonValue, parse_json};
use crate::model::{
    ChatMessage, ChatRole, ChatSettings, ChatThread, ErrorKind, MAX_MESSAGES_PER_THREAD,
    MAX_THREADS, MediaAttachment, MediaKind, ToolActivity, ToolCall,
};
use crate::providers::{find_provider, sanitize_local_port};

impl ChatSettings {
    #[must_use]
    pub(crate) fn to_json(&self) -> String {
        let mut w = JsonWriter::with_capacity(256);
        w.begin_object()
            .field_str("provider_id", &self.provider_id)
            .field_u32("local_port", u32::from(self.local_port))
            .field_str("local_path", &self.local_path)
            .field_bool("board_tools_enabled", self.board_tools_enabled)
            .field_bool("show_sidebar", self.show_sidebar)
            .field_str("custom_system_prompt", &self.custom_system_prompt)
            .field_u64("active_thread_id", self.active_thread_id)
            .begin_field_object("models");
        for (p, m) in &self.models_by_provider {
            w.field_str(p, m);
        }
        w.end_object().end_object();
        w.finish_string()
    }

    #[must_use]
    pub(crate) fn from_json(raw: &str) -> Option<Self> {
        let root = parse_json(raw)?;
        let mut s = Self::default();
        if let Some(pid) = root.get("provider_id").and_then(JsonValue::as_str) {
            s.provider_id = find_provider(pid).id.to_owned();
        }
        if let Some(port) = root.get("local_port").and_then(JsonValue::as_u64_id) {
            s.local_port = sanitize_local_port(port.min(u64::from(u16::MAX)) as u16);
        }
        if let Some(lp) = root.get("local_path").and_then(JsonValue::as_str)
            && !lp.trim().is_empty()
        {
            s.local_path = lp.trim().to_owned();
        }
        if let Some(bt) = root.get("board_tools_enabled").and_then(JsonValue::as_bool) {
            s.board_tools_enabled = bt;
        }
        if let Some(ss) = root.get("show_sidebar").and_then(JsonValue::as_bool) {
            s.show_sidebar = ss;
        }
        if let Some(sp) = root.get("custom_system_prompt").and_then(JsonValue::as_str) {
            s.custom_system_prompt = sp.chars().take(4000).collect();
        }
        if let Some(tid) = root.get("active_thread_id").and_then(JsonValue::as_u64_id) {
            s.active_thread_id = tid.max(1);
        }
        if let Some(entries) = root.get("models").and_then(JsonValue::as_obj) {
            for (k, v) in entries.iter().take(24) {
                if let Some(m) = v.as_str().filter(|x| !x.trim().is_empty()) {
                    s.models_by_provider.push((k.clone(), m.trim().to_owned()));
                }
            }
        }
        Some(s)
    }
}

#[must_use]
pub(crate) fn serialize_threads(threads: &[ChatThread]) -> String {
    let mut w = JsonWriter::with_capacity(512);
    w.begin_array();
    for t in threads.iter().take(MAX_THREADS) {
        w.begin_object()
            .field_u64("id", t.id)
            .field_str("title", &t.title)
            .begin_field_array("messages");
        let start = t.messages.len().saturating_sub(MAX_MESSAGES_PER_THREAD);
        for m in t.messages.iter().skip(start) {
            write_message(&mut w, m);
        }
        w.end_array().end_object();
    }
    w.end_array();
    w.finish_string()
}

fn write_message(w: &mut JsonWriter, m: &ChatMessage) {
    w.begin_object()
        .field_u64("id", m.id)
        .field_str("role", m.role.as_str())
        .field_str("text", &m.text)
        .field_str("tool_call_id", &m.tool_call_id)
        .field_str("tool_name", &m.tool_name)
        .field_bool("is_error", m.is_error)
        .field_str("error_kind", m.error_kind.as_str());
    if !m.tool_calls.is_empty() {
        w.begin_field_array("tool_calls");
        for tc in &m.tool_calls {
            w.begin_object()
                .field_str("id", &tc.id)
                .field_str("name", &tc.name)
                .field_str("args_json", &tc.args_json);
            if let Some(sig) = tc.thought_signature.as_deref() {
                w.field_str("thought_signature", sig);
            }
            w.end_object();
        }
        w.end_array();
    }
    if !m.activities.is_empty() {
        w.begin_field_array("activities");
        for act in &m.activities {
            w.begin_object()
                .field_str("call_id", &act.call_id)
                .field_str("name", &act.name)
                .field_str("summary", &act.summary)
                .field_bool("ok", act.ok)
                .field_bool("pending", false);
            if let Some(fid) = act.focus_element_id {
                w.field_u64("focus_element_id", fid);
            }
            w.end_object();
        }
        w.end_array();
    }
    if !m.media.is_empty() {
        w.begin_field_array("media");
        for att in m.media.iter().take(12) {
            w.begin_object()
                .field_u64("id", att.id)
                .field_str("kind", att.kind.as_str())
                .field_str("blob_ref", &att.blob_ref)
                .field_str("mime_type", &att.mime_type)
                .field_str("title", &att.title)
                .field_u32("width", att.width)
                .field_u32("height", att.height);
            if let Some(eid) = att.board_element_id {
                w.field_u64("board_element_id", eid);
            }
            w.end_object();
        }
        w.end_array();
    }
    w.end_object();
}

#[must_use]
pub(crate) fn deserialize_threads(raw: &str) -> Vec<ChatThread> {
    let Some(arr) = parse_json(raw).and_then(|v| v.as_arr().map(<[JsonValue]>::to_vec)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr.iter().take(MAX_THREADS) {
        let Some(id) = item.get("id").and_then(JsonValue::as_u64_id) else {
            continue;
        };
        let title = item
            .get("title")
            .and_then(JsonValue::as_str)
            .unwrap_or("Chat")
            .to_owned();
        let mut messages = Vec::new();
        if let Some(msgs) = item.get("messages").and_then(JsonValue::as_arr) {
            for m in msgs.iter().take(MAX_MESSAGES_PER_THREAD) {
                if let Some(parsed) = parse_message(m) {
                    messages.push(parsed);
                }
            }
        }
        out.push(ChatThread {
            id: id.max(1),
            title,
            messages,
        });
    }
    out
}

fn parse_message(v: &JsonValue) -> Option<ChatMessage> {
    let role = ChatRole::from_str(v.get("role")?.as_str()?)?;
    Some(ChatMessage {
        id: v.get("id").and_then(JsonValue::as_u64_id).unwrap_or(1),
        role,
        text: str_field(v, "text"),
        tool_calls: parse_tool_calls(v),
        tool_call_id: str_field(v, "tool_call_id"),
        tool_name: str_field(v, "tool_name"),
        activities: parse_activities(v),
        media: parse_media(v),
        is_error: v
            .get("is_error")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false),
        error_kind: v
            .get("error_kind")
            .and_then(JsonValue::as_str)
            .map_or(ErrorKind::None, ErrorKind::from_str),
    })
}

fn parse_tool_calls(v: &JsonValue) -> Vec<ToolCall> {
    let Some(tcs) = v.get("tool_calls").and_then(JsonValue::as_arr) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for tc in tcs.iter().take(16) {
        let (Some(id), Some(name)) = (
            tc.get("id").and_then(JsonValue::as_str),
            tc.get("name").and_then(JsonValue::as_str),
        ) else {
            continue;
        };
        out.push(ToolCall {
            id: id.to_owned(),
            name: name.to_owned(),
            args_json: tc
                .get("args_json")
                .and_then(JsonValue::as_str)
                .unwrap_or("{}")
                .to_owned(),
            thought_signature: tc
                .get("thought_signature")
                .and_then(JsonValue::as_str)
                .map(str::to_owned),
        });
    }
    out
}

fn parse_activities(v: &JsonValue) -> Vec<ToolActivity> {
    let Some(acts) = v.get("activities").and_then(JsonValue::as_arr) else {
        return Vec::new();
    };
    acts.iter()
        .take(32)
        .map(|a| ToolActivity {
            call_id: str_field(a, "call_id"),
            name: str_field(a, "name"),
            summary: str_field(a, "summary"),
            ok: a.get("ok").and_then(JsonValue::as_bool).unwrap_or(true),
            pending: false,
            focus_element_id: a.get("focus_element_id").and_then(JsonValue::as_u64_id),
        })
        .collect()
}

fn parse_media(v: &JsonValue) -> Vec<MediaAttachment> {
    let Some(items) = v.get("media").and_then(JsonValue::as_arr) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for a in items.iter().take(12) {
        let Some(kind) = a
            .get("kind")
            .and_then(JsonValue::as_str)
            .and_then(MediaKind::from_str)
        else {
            continue;
        };
        let blob_ref = str_field(a, "blob_ref");
        if blob_ref.is_empty() {
            continue;
        }
        out.push(MediaAttachment {
            id: a.get("id").and_then(JsonValue::as_u64_id).unwrap_or(1),
            kind,
            blob_ref,
            mime_type: str_field(a, "mime_type"),
            title: str_field(a, "title"),
            width: a.get("width").and_then(JsonValue::as_u64_id).unwrap_or(0) as u32,
            height: a.get("height").and_then(JsonValue::as_u64_id).unwrap_or(0) as u32,
            board_element_id: a.get("board_element_id").and_then(JsonValue::as_u64_id),
        });
    }
    out
}

fn str_field(v: &JsonValue, key: &str) -> String {
    v.get(key)
        .and_then(JsonValue::as_str)
        .unwrap_or("")
        .to_owned()
}
