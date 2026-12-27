//! Tool batch execution and board/selection/workspace host reply handlers for the agent loop.

use singularity_plugin_sdk::{BoardOp, HostRequest};

use crate::hud::{EventEffect, HudState};
use crate::hud_agent::{
    ActiveStream, PendingHostOp, PendingHostOpKind, PendingToolRound, StreamPurpose,
    start_llm_stream,
};
use crate::hud_media::{MediaToolStart, on_media_board_placed, start_media_tool};
use crate::hud_scene::FloatingDelta;
use crate::json_dom::JsonValue;
use crate::layout::{PickerTab, PopoverKind};
use crate::llm_req::build_models_request;
use crate::llm_sse::{StreamParser, extract_error_message};
use crate::model::{ChatMessage, ToolActivity, ToolCall};
use crate::models_stream::ModelsStreamExtractor;
use crate::providers::find_provider;
use crate::tools_exec::{
    ToolDispatch, dispatch_tool_call, format_board_ops_result, format_board_snapshot,
    format_selection_snapshot, format_workspace_snapshot,
};

pub(crate) fn execute_tool_batch(
    hud: &mut HudState,
    assistant_msg_id: u64,
    calls: &[ToolCall],
    round_idx: u8,
    eff: &mut EventEffect,
) {
    let vp_center = hud.board_ctx.viewport_center();
    let mut async_count = 0usize;
    let mut next_rid = hud.next_id;
    let mut immediate_msgs = Vec::new();
    let mut activities = Vec::new();
    for call in calls {
        if dispatch_media_or_board(
            hud,
            assistant_msg_id,
            call,
            (&mut next_rid, vp_center),
            (&mut activities, &mut immediate_msgs),
            eff,
        ) {
            async_count += 1;
        }
    }
    hud.next_id = next_rid;
    if let Some(msg) = hud
        .active_thread_mut()
        .messages
        .iter_mut()
        .find(|m| m.id == assistant_msg_id)
    {
        msg.activities.extend(activities);
    }
    for (cid, name, res) in immediate_msgs {
        let tid = hud.alloc_id();
        hud.active_thread_mut()
            .messages
            .push(ChatMessage::tool_result(tid, cid, name, res));
    }
    hud.pending_round = Some(PendingToolRound {
        assistant_msg_id,
        remaining_calls: async_count,
        round_index: round_idx + 1,
    });
    if async_count == 0 {
        let next_aid = hud.alloc_id();
        hud.active_thread_mut()
            .messages
            .push(ChatMessage::assistant(next_aid, ""));
        start_llm_stream(hud, next_aid, round_idx + 1, eff);
    }
}

pub(crate) fn on_board_snapshot(
    hud: &mut HudState,
    v: &JsonValue,
    raw: &str,
    eff: &mut EventEffect,
) {
    let rid = v.get("req_id").and_then(JsonValue::as_u64_id).unwrap_or(0);
    let (result_json, summary) = format_board_snapshot(raw, &mut hud.board_ctx);
    let Some(op) = take_pending_op(hud, rid) else {
        return;
    };
    match op.kind {
        PendingHostOpKind::RefreshBoard
        | PendingHostOpKind::ToolMediaPlace { .. }
        | PendingHostOpKind::ManualMediaPlace { .. } => {}
        PendingHostOpKind::GroundBeforeChat => {
            let aid = hud.pending_round.as_ref().map_or(0, |r| r.assistant_msg_id);
            start_llm_stream(hud, aid, 0, eff);
        }
        PendingHostOpKind::Tool(_) => {
            finish_tool_op(hud, op, (true, result_json, summary, None), eff);
        }
    }
}

pub(crate) fn on_selection_snapshot(
    hud: &mut HudState,
    v: &JsonValue,
    raw: &str,
    eff: &mut EventEffect,
) {
    let rid = v.get("req_id").and_then(JsonValue::as_u64_id).unwrap_or(0);
    let (items, result_json, summary) = format_selection_snapshot(raw);
    hud.selection = items;
    if let Some(op) = take_pending_op(hud, rid) {
        finish_tool_op(hud, op, (true, result_json, summary, None), eff);
    }
}

pub(crate) fn on_workspace_snapshot(
    hud: &mut HudState,
    v: &JsonValue,
    raw: &str,
    eff: &mut EventEffect,
) {
    let rid = v.get("req_id").and_then(JsonValue::as_u64_id).unwrap_or(0);
    let (result_json, summary) = format_workspace_snapshot(raw);
    if let Some(op) = take_pending_op(hud, rid) {
        finish_tool_op(hud, op, (true, result_json, summary, None), eff);
    }
}

pub(crate) fn on_board_ops_result(
    hud: &mut HudState,
    v: &JsonValue,
    raw: &str,
    eff: &mut EventEffect,
) {
    let rid = v.get("req_id").and_then(JsonValue::as_u64_id).unwrap_or(0);
    let Some(op) = take_pending_op(hud, rid) else {
        return;
    };
    let (ok, result_json, summary, created) = format_board_ops_result(raw, &op.summary_label);
    match op.kind {
        PendingHostOpKind::ToolMediaPlace { attachment_id }
        | PendingHostOpKind::ManualMediaPlace { attachment_id } => {
            on_media_board_placed(hud, op, attachment_id, ok, &created, eff);
            return;
        }
        _ => {}
    }
    if ok && op.select_after && !created.is_empty() {
        let srid = hud.alloc_id();
        eff.reqs.push(HostRequest::commit_board_ops(
            srid,
            "AI: Select created",
            &[BoardOp::set_selection(&created)],
        ));
    }
    finish_tool_op(
        hud,
        op,
        (ok, result_json, summary, created.first().copied()),
        eff,
    );
}

type ToolOutputs<'a> = (
    &'a mut Vec<ToolActivity>,
    &'a mut Vec<(String, String, String)>,
);

fn dispatch_media_or_board(
    hud: &mut HudState,
    assistant_msg_id: u64,
    call: &ToolCall,
    (next_rid, vp_center): (&mut u64, [f32; 2]),
    (activities, immediate_msgs): ToolOutputs<'_>,
    eff: &mut EventEffect,
) -> bool {
    if call.name == "generate_image" || call.name == "generate_audio" {
        return match start_media_tool(hud, assistant_msg_id, call, eff) {
            MediaToolStart::Async(act) => {
                activities.push(act);
                true
            }
            MediaToolStart::Immediate {
                activity,
                result_json,
            } => {
                activities.push(activity);
                immediate_msgs.push((call.id.clone(), call.name.clone(), result_json));
                false
            }
        };
    }
    match dispatch_tool_call(call, next_rid, vp_center) {
        ToolDispatch::HostReq {
            req_id,
            request_json,
            kind,
            summary_label,
            select_after,
        } => {
            activities.push(ToolActivity {
                call_id: call.id.clone(),
                name: call.name.clone(),
                summary: summary_label.clone(),
                ok: true,
                pending: true,
                focus_element_id: None,
            });
            hud.pending_ops.push(PendingHostOp {
                req_id,
                kind: PendingHostOpKind::Tool(kind),
                tool_call_id: call.id.clone(),
                tool_name: call.name.clone(),
                summary_label,
                select_after,
            });
            eff.reqs.push(request_json);
            true
        }
        ToolDispatch::Immediate {
            result_json,
            summary,
            ok,
            extra_requests,
            focus_id,
        } => {
            activities.push(ToolActivity {
                call_id: call.id.clone(),
                name: call.name.clone(),
                summary,
                ok,
                pending: false,
                focus_element_id: focus_id,
            });
            eff.reqs.extend(extra_requests);
            immediate_msgs.push((call.id.clone(), call.name.clone(), result_json));
            false
        }
    }
}

fn take_pending_op(hud: &mut HudState, req_id: u64) -> Option<PendingHostOp> {
    let pos = hud.pending_ops.iter().position(|o| o.req_id == req_id)?;
    Some(hud.pending_ops.remove(pos))
}

pub(crate) fn finish_tool_op(
    hud: &mut HudState,
    op: PendingHostOp,
    outcome: (bool, String, String, Option<u64>),
    eff: &mut EventEffect,
) {
    let (ok, result_json, summary, focus_id) = outcome;
    let tid = hud.alloc_id();
    hud.active_thread_mut()
        .messages
        .push(ChatMessage::tool_result(
            tid,
            op.tool_call_id.clone(),
            op.tool_name,
            result_json,
        ));
    if let Some(round) = hud.pending_round.as_mut() {
        let aid = round.assistant_msg_id;
        round.remaining_calls = round.remaining_calls.saturating_sub(1);
        let remaining = round.remaining_calls;
        let round_idx = round.round_index;
        if let Some(msg) = hud
            .active_thread_mut()
            .messages
            .iter_mut()
            .find(|m| m.id == aid)
            && let Some(act) = msg
                .activities
                .iter_mut()
                .find(|a| a.call_id == op.tool_call_id)
        {
            act.pending = false;
            act.ok = ok;
            act.summary = summary;
            act.focus_element_id = focus_id;
        }
        eff.patch = true;
        if remaining == 0 {
            let next_aid = hud.alloc_id();
            hud.active_thread_mut()
                .messages
                .push(ChatMessage::assistant(next_aid, ""));
            start_llm_stream(hud, next_aid, round_idx, eff);
        }
    }
}

pub(crate) fn fetch_provider_models(hud: &mut HudState, eff: &mut EventEffect) {
    let spec = find_provider(&hud.settings.provider_id);
    if !spec.is_local && !hud.has_active_key() {
        eff.reqs.push(HostRequest::open_plugin_settings("secrets"));
        return;
    }
    let Some(req) = build_models_request(spec, hud.settings.local_port) else {
        eff.reqs.push(HostRequest::show_notice(
            "Provider does not expose a live models endpoint.",
            "info",
        ));
        return;
    };
    if let Some(old) = hud.model_fetch_stream.take() {
        eff.reqs
            .push(HostRequest::http_stream_cancel(old.stream_id));
    }
    if hud.popover
        == (PopoverKind::ProviderPicker {
            tab: PickerTab::Provider,
        })
    {
        hud.popover_input = hud.settings.active_model().to_owned();
        hud.open_popover(
            PopoverKind::ProviderPicker {
                tab: PickerTab::Model,
            },
            eff,
        );
    }
    let sid = hud.alloc_id();
    hud.model_fetch_stream = Some(ActiveStream {
        stream_id: sid,
        purpose: StreamPurpose::FetchModels,
        parser: StreamParser::new(spec.dialect),
        models_extractor: Some(ModelsStreamExtractor::new(
            spec.id,
            spec.dialect,
            spec.id == "ollama",
        )),
        assistant_msg_id: 0,
    });
    eff.reqs.push(req.to_host_request(sid));
    eff.patch = true;
    if hud.popover != PopoverKind::None {
        eff.opts.floating = FloatingDelta::Upsert;
    }
}

pub(crate) fn finish_models_fetch(
    hud: &mut HudState,
    status: u16,
    host_err: Option<&str>,
    eff: &mut EventEffect,
) {
    let Some(st) = hud.model_fetch_stream.take() else {
        return;
    };
    let Some(ext) = st.models_extractor else {
        return;
    };
    if let Some(err) = host_err.filter(|s| !s.trim().is_empty()) {
        eff.reqs.push(HostRequest::show_notice(err, "warning"));
    } else if status >= 400 {
        let msg = extract_error_message(ext.err_head())
            .unwrap_or_else(|| format!("Failed to load models (HTTP {status})."));
        eff.reqs.push(HostRequest::show_notice(&msg, "warning"));
    } else {
        let pid = ext.provider_id().to_owned();
        let list = ext.into_models();
        let count = list.len();
        if count > 0 {
            if let Some((_, slot)) = hud.live_models.iter_mut().find(|(p, _)| p == &pid) {
                *slot = list;
            } else {
                hud.live_models.push((pid, list));
            }
            hud.reset_popover_scroll();
            eff.reqs.push(HostRequest::show_notice(
                &format!("Loaded {count} models."),
                "success",
            ));
        } else {
            eff.reqs.push(HostRequest::show_notice(
                "No models returned by provider.",
                "info",
            ));
        }
    }
    eff.patch = true;
    if hud.popover != PopoverKind::None {
        eff.opts.floating = FloatingDelta::Upsert;
    }
}
