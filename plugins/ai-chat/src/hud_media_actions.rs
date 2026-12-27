//! Board placement, audio playback toggling, and drag-to-canvas actions for chat media cards.

use singularity_plugin_sdk::kernel::HudDragSpec;
use singularity_plugin_sdk::{AudioPlayOpts, BoardOp, HostRequest, HudAudioSource, JsonWriter};

use crate::hud::{EventEffect, HudState};
use crate::hud_agent::{PendingHostOp, PendingHostOpKind};
use crate::hud_agent_tools::finish_tool_op;
use crate::hud_media::{MediaToolCtx, MediaToolStart};
use crate::json_dom::JsonValue;
use crate::layout::{
    PANEL_ID, REG_MEDIA_ADD_BASE, REG_MEDIA_DRAG_BASE, REG_MEDIA_FOCUS_BASE, REG_MEDIA_PLAY_BASE,
};
use crate::model::{MediaAttachment, MediaKind, ToolActivity, ToolCall};
use crate::tools_fmt::truncate;

const DRAG_THRESHOLD_PX: f32 = 6.0;

pub(crate) fn on_media_board_placed(
    hud: &mut HudState,
    op: PendingHostOp,
    attachment_id: u64,
    ok: bool,
    created: &[u64],
    eff: &mut EventEffect,
) {
    let is_tool = matches!(op.kind, PendingHostOpKind::ToolMediaPlace { .. });
    let placed_id = created.first().copied();
    let mut snapshot = None;
    if let Some(att) = find_attachment_mut(hud, attachment_id) {
        if ok && let Some(eid) = placed_id {
            att.board_element_id = Some(eid);
        }
        snapshot = Some(att.clone());
    }
    if ok {
        eff.reqs.push(hud.persist_threads_req());
    }
    if is_tool {
        let (result_json, summary) = match snapshot {
            Some(ref att) if ok => (
                format_media_tool_result(att, placed_id),
                format!("Added {} to board", att.kind.as_str()),
            ),
            Some(ref att) => (
                format_media_tool_result(att, None),
                "Saved in chat (board add failed)".to_owned(),
            ),
            None => (
                r#"{"ok":false,"error":"media attachment missing"}"#.to_owned(),
                "Board add failed".to_owned(),
            ),
        };
        finish_tool_op(hud, op, (ok, result_json, summary, placed_id), eff);
    } else {
        let (msg, tone) = if ok {
            let kind_lbl = snapshot.as_ref().map_or("media", |a| a.kind.as_str());
            (format!("Added {kind_lbl} to board."), "success")
        } else {
            ("Could not add media to board.".to_owned(), "warning")
        };
        eff.reqs.push(HostRequest::show_notice(&msg, tone));
        eff.patch = true;
    }
}

pub(crate) fn handle_media_click(hud: &mut HudState, rid: u32, eff: &mut EventEffect) -> bool {
    let (base, action) = if (REG_MEDIA_ADD_BASE..REG_MEDIA_FOCUS_BASE).contains(&rid) {
        (REG_MEDIA_ADD_BASE, 0u8)
    } else if (REG_MEDIA_FOCUS_BASE..REG_MEDIA_PLAY_BASE).contains(&rid) {
        (REG_MEDIA_FOCUS_BASE, 1u8)
    } else if (REG_MEDIA_PLAY_BASE..REG_MEDIA_DRAG_BASE).contains(&rid) {
        (REG_MEDIA_PLAY_BASE, 2u8)
    } else {
        return false;
    };
    let idx = (rid - base) as usize;
    let Some(&att_id) = hud.media.cached_ids.get(idx) else {
        return true;
    };
    let Some(att) = find_attachment(hud, att_id).cloned() else {
        return true;
    };
    match action {
        0 => place_attachment_on_board(hud, &att, None, eff),
        1 => {
            if let Some(eid) = att.board_element_id {
                eff.reqs.push(HostRequest::focus_element(eid));
            }
        }
        _ => toggle_audio_playback(hud, &att, eff),
    }
    true
}

pub(crate) fn note_media_pointer_down(hud: &mut HudState, rid: u32, panel_pos: Option<[f32; 2]>) {
    hud.media.drag_candidate = None;
    if (REG_MEDIA_DRAG_BASE..REG_MEDIA_DRAG_BASE + 500).contains(&rid)
        && let Some(pos) = panel_pos
        && let Some(&att_id) = hud
            .media
            .cached_ids
            .get((rid - REG_MEDIA_DRAG_BASE) as usize)
    {
        hud.media.drag_candidate = Some((att_id, pos));
    }
}

pub(crate) fn maybe_start_media_drag(hud: &mut HudState, v: &JsonValue, eff: &mut EventEffect) {
    let Some((att_id, start)) = hud.media.drag_candidate else {
        return;
    };
    let Some(cur) = json_vec2(v.get("panel_pos")) else {
        return;
    };
    if (cur[0] - start[0]).hypot(cur[1] - start[1]) < DRAG_THRESHOLD_PX {
        return;
    }
    hud.media.drag_candidate = None;
    hud.pressed_region = None;
    let Some(att) = find_attachment(hud, att_id) else {
        return;
    };
    let payload = format!("media:{att_id}");
    let label = truncate(&att.title, 40);
    eff.reqs.push(HostRequest::start_hud_drag(
        Some(PANEL_ID),
        &HudDragSpec {
            payload: &payload,
            label: &label,
            ghost_floating_layer_id: None,
            allow_board_drop: true,
        },
    ));
}

pub(crate) fn on_dropped_on_canvas(hud: &mut HudState, v: &JsonValue, eff: &mut EventEffect) {
    let payload = v.get("payload").and_then(JsonValue::as_str).unwrap_or("");
    let Some(id_str) = payload.strip_prefix("media:") else {
        return;
    };
    let Ok(att_id) = id_str.parse::<u64>() else {
        return;
    };
    let (Some(wx), Some(wy)) = (
        v.get("world_x").and_then(JsonValue::as_f32),
        v.get("world_y").and_then(JsonValue::as_f32),
    ) else {
        return;
    };
    let Some(att) = find_attachment(hud, att_id).cloned() else {
        return;
    };
    let [w, h] = default_media_size(&att);
    place_attachment_on_board(hud, &att, Some([wx - w * 0.5, wy - h * 0.5, w, h]), eff);
}

pub(crate) fn stop_audio_if_in_thread(hud: &mut HudState, thread_id: u64, eff: &mut EventEffect) {
    let Some((att_id, _)) = hud.media.playing_audio else {
        return;
    };
    let belongs = hud
        .threads
        .iter()
        .find(|t| t.id == thread_id)
        .is_some_and(|t| {
            t.messages
                .iter()
                .any(|m| m.media.iter().any(|a| a.id == att_id))
        });
    if belongs && let Some((_, voice_id)) = hud.media.playing_audio.take() {
        eff.reqs.push(HostRequest::stop_audio(Some(voice_id)));
        eff.patch = true;
    }
}

pub(crate) fn build_media_board_op(
    att: &MediaAttachment,
    explicit_rect: Option<[f32; 4]>,
    viewport_center: [f32; 2],
) -> String {
    let [dw, dh] = default_media_size(att);
    let rect = explicit_rect.unwrap_or([
        viewport_center[0] - dw * 0.5,
        viewport_center[1] - dh * 0.5,
        dw,
        dh,
    ]);
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("world_coords", true)
        .field_str("asset_ref", &att.blob_ref)
        .field_str("title", &att.title)
        .end_object();
    BoardOp::create_element(att.kind.as_str(), rect, &w.finish_string())
}

pub(crate) fn format_media_tool_result(att: &MediaAttachment, placed_id: Option<u64>) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("ok", true)
        .field_str("kind", att.kind.as_str())
        .field_str("blob_ref", &att.blob_ref)
        .field_str("mime_type", &att.mime_type)
        .field_u32("width", att.width)
        .field_u32("height", att.height)
        .field_bool("placed_on_board", placed_id.is_some());
    if let Some(eid) = placed_id {
        w.field_u64("element_id", eid);
    }
    w.end_object();
    w.finish_string()
}

pub(crate) fn json_vec2(val: Option<&JsonValue>) -> Option<[f32; 2]> {
    let arr = val?.as_arr()?;
    Some([arr.first()?.as_f32()?, arr.get(1)?.as_f32()?])
}

fn toggle_audio_playback(hud: &mut HudState, att: &MediaAttachment, eff: &mut EventEffect) {
    if let Some((cur_id, cur_voice)) = hud.media.playing_audio.take() {
        eff.reqs.push(HostRequest::stop_audio(Some(cur_voice)));
        if cur_id == att.id {
            eff.patch = true;
            return;
        }
    }
    let voice_id = (hud.media.next_voice_id % 8) + 1;
    hud.media.next_voice_id = voice_id;
    hud.media.playing_audio = Some((att.id, voice_id));
    eff.reqs.push(HostRequest::play_audio(
        voice_id,
        &HudAudioSource::Blob {
            blob_ref: &att.blob_ref,
        },
        AudioPlayOpts::default(),
    ));
    eff.patch = true;
}

fn place_attachment_on_board(
    hud: &mut HudState,
    att: &MediaAttachment,
    explicit_rect: Option<[f32; 4]>,
    eff: &mut EventEffect,
) {
    let op_json = build_media_board_op(att, explicit_rect, hud.board_ctx.viewport_center());
    let req_id = hud.alloc_id();
    let label = format!("Add {} to board", att.kind.as_str());
    eff.reqs
        .push(HostRequest::commit_board_ops(req_id, &label, &[op_json]));
    hud.pending_ops.push(PendingHostOp {
        req_id,
        kind: PendingHostOpKind::ManualMediaPlace {
            attachment_id: att.id,
        },
        tool_call_id: String::new(),
        tool_name: String::new(),
        summary_label: label,
        select_after: false,
    });
}

fn default_media_size(att: &MediaAttachment) -> [f32; 2] {
    match att.kind {
        MediaKind::Audio => [320.0, 110.0],
        MediaKind::Image => {
            let iw = att.width.max(1) as f32;
            let ih = att.height.max(1) as f32;
            let scale = 360.0 / iw.max(ih);
            [
                (iw * scale).clamp(120.0, 640.0),
                (ih * scale).clamp(120.0, 640.0),
            ]
        }
    }
}

fn find_attachment(hud: &HudState, id: u64) -> Option<&MediaAttachment> {
    hud.threads
        .iter()
        .flat_map(|t| t.messages.iter())
        .flat_map(|m| m.media.iter())
        .find(|a| a.id == id)
}

fn find_attachment_mut(hud: &mut HudState, id: u64) -> Option<&mut MediaAttachment> {
    hud.threads
        .iter_mut()
        .flat_map(|t| t.messages.iter_mut())
        .flat_map(|m| m.media.iter_mut())
        .find(|a| a.id == id)
}

pub(crate) fn complete_media_tool_after_store(
    hud: &mut HudState,
    ctx: MediaToolCtx,
    att: &MediaAttachment,
    eff: &mut EventEffect,
) {
    if ctx.add_to_board {
        let op_json = build_media_board_op(att, ctx.board_rect, hud.board_ctx.viewport_center());
        let commit_rid = hud.alloc_id();
        let label = format!("AI: Add {} to board", att.kind.as_str());
        eff.reqs.push(HostRequest::commit_board_ops(
            commit_rid,
            &label,
            &[op_json],
        ));
        hud.pending_ops.push(PendingHostOp {
            req_id: commit_rid,
            kind: PendingHostOpKind::ToolMediaPlace {
                attachment_id: att.id,
            },
            tool_call_id: ctx.tool_call_id,
            tool_name: ctx.tool_name,
            summary_label: label,
            select_after: false,
        });
        return;
    }
    let result_json = format_media_tool_result(att, None);
    let summary = format!("Generated {}", att.kind.as_str());
    finish_media_tool(hud, ctx, (true, result_json, summary), eff);
}

pub(crate) fn immediate_err(call: &ToolCall, err: &str) -> MediaToolStart {
    MediaToolStart::Immediate {
        activity: ToolActivity {
            call_id: call.id.clone(),
            name: call.name.clone(),
            summary: truncate(err, 40),
            ok: false,
            pending: false,
            focus_element_id: None,
        },
        result_json: err_json(err),
    }
}

pub(crate) fn fail_media_tool(
    hud: &mut HudState,
    ctx: MediaToolCtx,
    err: &str,
    eff: &mut EventEffect,
) {
    finish_media_tool(hud, ctx, (false, err_json(err), truncate(err, 40)), eff);
}

fn finish_media_tool(
    hud: &mut HudState,
    ctx: MediaToolCtx,
    (ok, result_json, summary): (bool, String, String),
    eff: &mut EventEffect,
) {
    finish_tool_op(
        hud,
        PendingHostOp {
            req_id: 0,
            kind: PendingHostOpKind::RefreshBoard,
            tool_call_id: ctx.tool_call_id,
            tool_name: ctx.tool_name,
            summary_label: summary.clone(),
            select_after: false,
        },
        (ok, result_json, summary, None),
        eff,
    );
}

fn err_json(err: &str) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("ok", false)
        .field_str("error", err)
        .end_object();
    w.finish_string()
}
