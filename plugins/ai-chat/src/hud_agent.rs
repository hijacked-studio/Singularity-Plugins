//! Async chat streaming lifecycle (tool execution lives in `hud_agent_tools`).

use singularity_plugin_sdk::HostRequest;

use crate::hud::{EventEffect, HudState};
pub(crate) use crate::hud_agent_tools::fetch_provider_models;
use crate::hud_agent_tools::{
    execute_tool_batch, finish_models_fetch, on_board_ops_result, on_board_snapshot,
    on_selection_snapshot, on_workspace_snapshot,
};
use crate::hud_media::{
    enqueue_inline_media, on_blob_stored, on_media_stream_chunk, on_media_stream_done,
    stop_active_media_streams,
};
use crate::json_dom::JsonValue;
use crate::llm_req::{ChatRequestArgs, build_chat_request};
use crate::llm_sse::StreamParser;
use crate::model::ChatMessage;
use crate::models_stream::ModelsStreamExtractor;
use crate::providers::find_provider;
use crate::tools_exec::PendingToolKind;
use crate::tools_schema::build_system_prompt;

pub(crate) const MAX_TOOL_ROUNDS: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StreamPurpose {
    ChatTurn,
    FetchModels,
}

#[derive(Debug)]
pub(crate) struct ActiveStream {
    pub(crate) stream_id: u64,
    pub(crate) purpose: StreamPurpose,
    pub(crate) parser: StreamParser,
    pub(crate) models_extractor: Option<ModelsStreamExtractor>,
    pub(crate) assistant_msg_id: u64,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingHostOp {
    pub(crate) req_id: u64,
    pub(crate) kind: PendingHostOpKind,
    pub(crate) tool_call_id: String,
    pub(crate) tool_name: String,
    pub(crate) summary_label: String,
    pub(crate) select_after: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingHostOpKind {
    RefreshBoard,
    GroundBeforeChat,
    Tool(PendingToolKind),
    ToolMediaPlace { attachment_id: u64 },
    ManualMediaPlace { attachment_id: u64 },
}

impl PendingHostOp {
    #[must_use]
    pub(crate) fn refresh_board(req_id: u64) -> Self {
        Self {
            req_id,
            kind: PendingHostOpKind::RefreshBoard,
            tool_call_id: String::new(),
            tool_name: String::new(),
            summary_label: String::new(),
            select_after: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PendingToolRound {
    pub(crate) assistant_msg_id: u64,
    pub(crate) remaining_calls: usize,
    pub(crate) round_index: u8,
}

pub(crate) fn submit_user_message(hud: &mut HudState, eff: &mut EventEffect) {
    let text = hud.composer_text.trim().to_owned();
    if text.is_empty() || hud.is_busy() {
        return;
    }
    if !hud.has_active_key() {
        eff.reqs.push(HostRequest::show_notice(
            "Add an API key in Secrets or switch to a local model.",
            "warning",
        ));
        eff.reqs.push(HostRequest::open_plugin_settings("secrets"));
        return;
    }
    hud.composer_text.clear();
    hud.auto_scroll = true;
    send_prompt_text(hud, text, eff);
}

pub(crate) fn send_prompt_text(hud: &mut HudState, text: String, eff: &mut EventEffect) {
    let uid = hud.alloc_id();
    let aid = hud.alloc_id();
    {
        let thread = hud.active_thread_mut();
        thread.auto_title_from(&text);
        thread.messages.push(ChatMessage::user(uid, text));
        thread.messages.push(ChatMessage::assistant(aid, ""));
    }
    eff.patch = true;
    eff.opts.sync_composer = true;
    if hud.settings.board_tools_enabled {
        let rid = hud.alloc_id();
        hud.pending_round = Some(PendingToolRound {
            assistant_msg_id: aid,
            remaining_calls: 0,
            round_index: 0,
        });
        hud.pending_ops.push(PendingHostOp {
            req_id: rid,
            kind: PendingHostOpKind::GroundBeforeChat,
            tool_call_id: String::new(),
            tool_name: String::new(),
            summary_label: String::new(),
            select_after: false,
        });
        eff.reqs.push(HostRequest::read_board(rid));
    } else {
        start_llm_stream(hud, aid, 0, eff);
    }
}

pub(crate) fn retry_last_prompt(hud: &mut HudState, eff: &mut EventEffect) {
    if hud.is_busy() {
        return;
    }
    let removed_err = {
        let msgs = &mut hud.active_thread_mut().messages;
        if msgs.last().is_some_and(|m| m.is_error) {
            msgs.pop();
            true
        } else {
            false
        }
    };
    if !removed_err {
        return;
    }
    let aid = hud.alloc_id();
    hud.active_thread_mut()
        .messages
        .push(ChatMessage::assistant(aid, ""));
    hud.auto_scroll = true;
    eff.patch = true;
    start_llm_stream(hud, aid, 0, eff);
}

pub(crate) fn start_llm_stream(
    hud: &mut HudState,
    assistant_msg_id: u64,
    round_index: u8,
    eff: &mut EventEffect,
) {
    let spec = find_provider(&hud.settings.provider_id);
    let sel_ctx = if hud.attach_selection {
        hud.selection.as_slice()
    } else {
        &[]
    };
    let sys_prompt = build_system_prompt(
        &hud.board_ctx,
        sel_ctx,
        hud.settings.board_tools_enabled,
        &hud.settings.custom_system_prompt,
    );
    let req = build_chat_request(&ChatRequestArgs {
        spec,
        model: hud.settings.active_model(),
        local_port: hud.settings.local_port,
        local_path: &hud.settings.local_path,
        system_prompt: &sys_prompt,
        messages: &hud.active_thread().messages,
        include_tools: hud.settings.board_tools_enabled && round_index < MAX_TOOL_ROUNDS,
    });
    let stream_id = hud.alloc_id();
    hud.pending_round = Some(PendingToolRound {
        assistant_msg_id,
        remaining_calls: 0,
        round_index,
    });
    hud.active_stream = Some(ActiveStream {
        stream_id,
        purpose: StreamPurpose::ChatTurn,
        parser: StreamParser::new(spec.dialect),
        models_extractor: None,
        assistant_msg_id,
    });
    eff.reqs.push(req.to_host_request(stream_id));
    eff.patch = true;
}

pub(crate) fn stop_active_run(hud: &mut HudState, eff: &mut EventEffect) {
    if let Some(st) = hud.active_stream.take() {
        eff.reqs.push(HostRequest::http_stream_cancel(st.stream_id));
    }
    stop_active_media_streams(hud, eff);
    if let Some(round) = hud.pending_round.take()
        && let Some(msg) = hud
            .active_thread_mut()
            .messages
            .iter_mut()
            .find(|m| m.id == round.assistant_msg_id)
    {
        for act in &mut msg.activities {
            if act.pending {
                act.pending = false;
                act.ok = false;
                act.summary = "Stopped".to_owned();
            }
        }
    }
    hud.pending_ops.retain(|op| {
        matches!(
            op.kind,
            PendingHostOpKind::RefreshBoard | PendingHostOpKind::ManualMediaPlace { .. }
        )
    });
    eff.patch = true;
}

pub(crate) fn handle_host_reply_internal(
    hud: &mut HudState,
    ev_type: &str,
    v: &JsonValue,
    raw: &str,
    eff: &mut EventEffect,
) {
    match ev_type {
        "http_stream_chunk" => on_stream_chunk(hud, v, eff),
        "http_stream_done" => on_stream_done(hud, v, eff),
        "board_snapshot" => on_board_snapshot(hud, v, raw, eff),
        "selection_snapshot" => on_selection_snapshot(hud, v, raw, eff),
        "workspace_snapshot" => on_workspace_snapshot(hud, v, raw, eff),
        "board_ops_result" => on_board_ops_result(hud, v, raw, eff),
        "blob_stored" => on_blob_stored(hud, v, eff),
        "kv_value" => {
            if let (Some(k), Some(val)) = (
                v.get("key").and_then(JsonValue::as_str),
                v.get("value").and_then(JsonValue::as_str),
            ) {
                hud.apply_kv_loaded(k, val, eff);
            }
        }
        "clipboard_write_result" if v.get("ok").and_then(JsonValue::as_bool) == Some(true) => {
            eff.reqs
                .push(HostRequest::show_notice("Copied to clipboard.", "success"));
        }
        _ => {}
    }
}

fn on_stream_chunk(hud: &mut HudState, v: &JsonValue, eff: &mut EventEffect) {
    let sid = v
        .get("stream_id")
        .and_then(JsonValue::as_u64_id)
        .unwrap_or(0);
    if on_media_stream_chunk(hud, sid, v) {
        return;
    }
    let data = v.get("data").and_then(JsonValue::as_str).unwrap_or("");
    if hud
        .model_fetch_stream
        .as_ref()
        .is_some_and(|s| s.stream_id == sid)
    {
        if let Some(st) = hud.model_fetch_stream.as_mut()
            && let Some(ext) = st.models_extractor.as_mut()
        {
            ext.feed_chunk(data);
        }
        return;
    }
    let Some(st) = hud.active_stream.as_mut().filter(|s| s.stream_id == sid) else {
        return;
    };
    let delta = st.parser.feed_chunk(data);
    let mid = st.assistant_msg_id;
    if !delta.text.is_empty()
        && let Some(msg) = hud
            .active_thread_mut()
            .messages
            .iter_mut()
            .find(|m| m.id == mid)
    {
        msg.text.push_str(&delta.text);
        eff.patch = true;
    } else if delta.thinking {
        eff.patch = true;
    }
}

fn on_stream_done(hud: &mut HudState, v: &JsonValue, eff: &mut EventEffect) {
    let sid = v
        .get("stream_id")
        .and_then(JsonValue::as_u64_id)
        .unwrap_or(0);
    let status = v.get("status").and_then(JsonValue::as_u64_id).unwrap_or(0) as u16;
    let host_err = v.get("error").and_then(JsonValue::as_str);
    if on_media_stream_done(hud, sid, status, v, eff) {
        return;
    }
    if hud
        .model_fetch_stream
        .as_ref()
        .is_some_and(|s| s.stream_id == sid)
    {
        finish_models_fetch(hud, status, host_err, eff);
        return;
    }
    let Some(st) = hud.active_stream.take().filter(|s| s.stream_id == sid) else {
        return;
    };
    let outcome = st.parser.finish(status, host_err);
    let mid = st.assistant_msg_id;
    if let Some((kind, err_msg)) = outcome.error {
        hud.pending_round = None;
        if let Some(msg) = hud
            .active_thread_mut()
            .messages
            .iter_mut()
            .find(|m| m.id == mid)
        {
            msg.is_error = true;
            msg.error_kind = kind;
            msg.text = err_msg;
        }
        eff.reqs.push(hud.persist_threads_req());
        eff.patch = true;
        return;
    }
    if let Some(msg) = hud
        .active_thread_mut()
        .messages
        .iter_mut()
        .find(|m| m.id == mid)
    {
        msg.text = outcome.text;
        msg.tool_calls = outcome.tool_calls.clone();
    }
    for raw_media in outcome.media.iter().take(4) {
        enqueue_inline_media(hud, mid, raw_media, eff);
    }
    let round_idx = hud.pending_round.as_ref().map_or(0, |r| r.round_index);
    if !outcome.tool_calls.is_empty() && round_idx < MAX_TOOL_ROUNDS {
        execute_tool_batch(hud, mid, &outcome.tool_calls, round_idx, eff);
    } else {
        hud.pending_round = None;
        eff.reqs.push(hud.persist_threads_req());
    }
    eff.patch = true;
}
