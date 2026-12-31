//! Dynamic MCP tool handlers (`get_status`, `read_thread`, `configure`) for AI Chat.
//! Strictly non-secret: API keys and auth headers are never inspected or returned.

use singularity_plugin_sdk::{HostRequest, JsonWriter, McpToolOutcomeBuilder};

use crate::hud::HudState;
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::PANEL_ID;
use crate::model::{ChatThread, MAX_THREADS};
use crate::providers::{LOCAL_PORTS, PROVIDERS, find_provider};

const DEFAULT_MAX_MESSAGES: usize = 25;
const MAX_RETURNED_MESSAGES: usize = 100;

/// Routes `on_mcp_tool_call` requests to AI Chat's declared `[[mcp_tools]]`.
pub(crate) fn handle_mcp_tool_call(hud: &mut HudState, req: &[u8]) -> Vec<u8> {
    let Ok(raw) = std::str::from_utf8(req) else {
        return McpToolOutcomeBuilder::err("invalid UTF-8 MCP request").finish();
    };
    let Some(root) = parse_json(raw) else {
        return McpToolOutcomeBuilder::err("invalid JSON MCP request").finish();
    };
    let tool_id = root
        .get("tool_id")
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    let args = root.get("args");
    match tool_id {
        "get_status" => handle_get_status(hud),
        "read_thread" => handle_read_thread(hud, args),
        "configure" => handle_configure(hud, args),
        _ => McpToolOutcomeBuilder::err("unknown ai-chat MCP tool").finish(),
    }
}

fn handle_get_status(hud: &HudState) -> Vec<u8> {
    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&encode_status_json(hud));
    out.finish()
}

fn handle_read_thread(hud: &HudState, args: Option<&JsonValue>) -> Vec<u8> {
    let target_thread = match args
        .and_then(|a| a.get("thread_id"))
        .and_then(JsonValue::as_u64_id)
    {
        Some(tid) => match hud.threads.iter().find(|t| t.id == tid) {
            Some(t) => t,
            None => return McpToolOutcomeBuilder::err("thread not found").finish(),
        },
        None => hud.active_thread(),
    };
    let limit = args
        .and_then(|a| a.get("max_messages"))
        .and_then(JsonValue::as_u64_id)
        .map_or(DEFAULT_MAX_MESSAGES, |n| {
            (n as usize).clamp(1, MAX_RETURNED_MESSAGES)
        });
    let total = target_thread.messages.len();
    let skip = total.saturating_sub(limit);

    let mut w = JsonWriter::with_capacity(512);
    w.begin_object()
        .field_u64("thread_id", target_thread.id)
        .field_str("title", &target_thread.title)
        .field_u64("total_messages", total as u64)
        .begin_field_array("messages");
    for m in target_thread.messages.iter().skip(skip) {
        w.begin_object()
            .field_u64("id", m.id)
            .field_str("role", m.role.as_str())
            .field_str("text", &m.text)
            .field_bool("is_error", m.is_error)
            .field_u64("media_count", m.media.len() as u64)
            .end_object();
    }
    w.end_array().end_object();

    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&w.finish_string());
    out.finish()
}

fn handle_configure(hud: &mut HudState, args: Option<&JsonValue>) -> Vec<u8> {
    let mut settings_changed = false;
    let mut threads_changed = false;
    let mut open_panel = false;

    if let Some(a) = args {
        if let Err(msg) = apply_provider_and_model(hud, a, &mut settings_changed) {
            return McpToolOutcomeBuilder::err(msg).finish();
        }
        if let Err(msg) = apply_config_flags_and_thread(
            hud,
            a,
            &mut settings_changed,
            &mut threads_changed,
            &mut open_panel,
        ) {
            return McpToolOutcomeBuilder::err(msg).finish();
        }
    }

    let mut out = McpToolOutcomeBuilder::ok();
    if settings_changed {
        out.host_request_raw(&hud.persist_settings_req());
    }
    if threads_changed {
        out.host_request_raw(&hud.persist_threads_req());
    }
    if hud.panel_mounted {
        out.host_request_raw(&HostRequest::request_repaint_after(Some(PANEL_ID), 0));
    }
    if open_panel {
        out.open_panel(PANEL_ID);
    }
    out.result_json_raw(&encode_status_json(hud));
    out.finish()
}

fn apply_provider_and_model(
    hud: &mut HudState,
    args: &JsonValue,
    settings_changed: &mut bool,
) -> Result<(), &'static str> {
    if let Some(pid) = args.get("provider_id").and_then(JsonValue::as_str) {
        if !PROVIDERS.iter().any(|p| p.id == pid) {
            return Err("unknown provider_id");
        }
        hud.settings.provider_id = pid.to_owned();
        *settings_changed = true;
    }
    if let Some(model) = args.get("model").and_then(JsonValue::as_str) {
        let trimmed = model.trim();
        if trimmed.is_empty() {
            return Err("model must not be empty");
        }
        hud.settings.set_model_for_active(trimmed);
        *settings_changed = true;
    }
    if let Some(port_u64) = args.get("local_port").and_then(JsonValue::as_u64_id) {
        let Ok(port) = u16::try_from(port_u64) else {
            return Err("invalid local_port");
        };
        if !LOCAL_PORTS.contains(&port) {
            return Err("local_port is not in manifest loopback allowlist");
        }
        hud.settings.local_port = port;
        *settings_changed = true;
    }
    Ok(())
}

fn apply_config_flags_and_thread(
    hud: &mut HudState,
    args: &JsonValue,
    settings_changed: &mut bool,
    threads_changed: &mut bool,
    open_panel: &mut bool,
) -> Result<(), &'static str> {
    if let Some(bt) = args.get("board_tools_enabled").and_then(JsonValue::as_bool) {
        hud.settings.board_tools_enabled = bt;
        *settings_changed = true;
    }
    if let Some(sys) = args.get("custom_system_prompt").and_then(JsonValue::as_str) {
        hud.settings.custom_system_prompt = sys.chars().take(4000).collect();
        *settings_changed = true;
    }
    if args.get("new_thread").and_then(JsonValue::as_bool) == Some(true) {
        let tid = hud.alloc_id();
        hud.threads.insert(0, ChatThread::new(tid));
        hud.threads.truncate(MAX_THREADS);
        hud.settings.active_thread_id = tid;
        hud.chat_scroll_y = 0.0;
        hud.auto_scroll = true;
        *settings_changed = true;
        *threads_changed = true;
    } else if let Some(tid) = args.get("active_thread_id").and_then(JsonValue::as_u64_id) {
        if !hud.threads.iter().any(|t| t.id == tid) {
            return Err("active_thread_id not found");
        }
        hud.settings.active_thread_id = tid;
        hud.auto_scroll = true;
        *settings_changed = true;
    }
    if let Some(draft) = args.get("composer_draft").and_then(JsonValue::as_str) {
        hud.composer_text = draft.chars().take(4000).collect();
    }
    if args.get("open_panel").and_then(JsonValue::as_bool) == Some(true) {
        *open_panel = true;
    }
    Ok(())
}

fn encode_status_json(hud: &HudState) -> String {
    let spec = find_provider(&hud.settings.provider_id);
    let mut w = JsonWriter::with_capacity(512);
    w.begin_object()
        .field_bool("panel_mounted", hud.panel_mounted)
        .field_bool("kv_loaded", hud.kv_loaded)
        .field_str("provider_id", &hud.settings.provider_id)
        .field_str("provider_name", spec.name)
        .field_bool("is_local", spec.is_local)
        .field_str("model", hud.settings.active_model())
        .field_u32("local_port", u32::from(hud.settings.local_port))
        .field_bool("has_key", hud.has_active_key())
        .field_bool("board_tools_enabled", hud.settings.board_tools_enabled)
        .field_bool("is_busy", hud.is_busy())
        .field_u64("active_thread_id", hud.settings.active_thread_id)
        .field_u64(
            "composer_draft_len",
            hud.composer_text.chars().count() as u64,
        )
        .begin_field_array("threads");
    for t in &hud.threads {
        w.begin_object()
            .field_u64("id", t.id)
            .field_str("title", &t.title)
            .field_u64("message_count", t.messages.len() as u64)
            .end_object();
    }
    w.end_array().begin_field_array("available_providers");
    for p in PROVIDERS {
        w.val_str(p.id);
    }
    w.end_array().end_object();
    w.finish_string()
}
