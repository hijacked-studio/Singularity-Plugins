//! Async media generation streaming and `blob_store` lifecycle (actions in `hud_media_actions`).

use singularity_plugin_sdk::HostRequest;

use crate::hud::{EventEffect, HudState};
use crate::hud_media_actions::{complete_media_tool_after_store, fail_media_tool, immediate_err};
use crate::json_dom::{JsonValue, parse_json};
use crate::media_api::{
    build_audio_gen_request, build_image_gen_request, pick_media_model, resolve_media_provider,
};
use crate::media_codec::{
    MAX_AUDIO_RAW_BYTES, RawMediaPayload, base64_decode, default_media_title, normalize_media,
};
use crate::media_parse::{find_header_ci, media_http_error, parse_media_http_response};
use crate::model::{MediaAttachment, MediaKind, ToolActivity, ToolCall};
use crate::tools_fmt::truncate;

pub(crate) use crate::hud_media_actions::{
    handle_media_click, json_vec2, maybe_start_media_drag, note_media_pointer_down,
    on_dropped_on_canvas, on_media_board_placed, stop_audio_if_in_thread,
};

const MAX_MEDIA_TEXT_BYTES: usize = 7_500_000;

#[derive(Debug, Clone)]
pub(crate) struct MediaToolCtx {
    pub(crate) tool_call_id: String,
    pub(crate) tool_name: String,
    pub(crate) add_to_board: bool,
    pub(crate) board_rect: Option<[f32; 4]>,
}

#[derive(Debug)]
pub(crate) struct PendingMediaStream {
    pub(crate) stream_id: u64,
    pub(crate) assistant_msg_id: u64,
    pub(crate) kind: MediaKind,
    pub(crate) binary_response: bool,
    pub(crate) title: String,
    pub(crate) tool_ctx: MediaToolCtx,
    pub(crate) text_buf: String,
    pub(crate) raw_bytes: Vec<u8>,
    pub(crate) overflowed: bool,
}

#[derive(Debug)]
pub(crate) struct PendingBlobStore {
    pub(crate) req_id: u64,
    pub(crate) assistant_msg_id: u64,
    pub(crate) kind: MediaKind,
    pub(crate) mime_type: String,
    pub(crate) title: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) tool_ctx: Option<MediaToolCtx>,
}

/// Active media streams, pending blob writes, playback voice, and drag state.
#[derive(Debug, Default)]
pub(crate) struct MediaRuntimeState {
    pub(crate) streams: Vec<PendingMediaStream>,
    pub(crate) pending_blobs: Vec<PendingBlobStore>,
    pub(crate) playing_audio: Option<(u64, u32)>,
    pub(crate) next_voice_id: u32,
    pub(crate) cached_ids: Vec<u64>,
    pub(crate) drag_candidate: Option<(u64, [f32; 2])>,
}

impl MediaRuntimeState {
    #[must_use]
    pub(crate) fn is_busy(&self) -> bool {
        !self.streams.is_empty() || !self.pending_blobs.is_empty()
    }
}

pub(crate) enum MediaToolStart {
    Async(ToolActivity),
    Immediate {
        activity: ToolActivity,
        result_json: String,
    },
}

pub(crate) fn start_media_tool(
    hud: &mut HudState,
    assistant_msg_id: u64,
    call: &ToolCall,
    eff: &mut EventEffect,
) -> MediaToolStart {
    let kind = if call.name == "generate_audio" {
        MediaKind::Audio
    } else {
        MediaKind::Image
    };
    let args = parse_json(&call.args_json).unwrap_or(JsonValue::Obj(Vec::new()));
    let (req, title) = match resolve_media_req(hud, kind, &args) {
        Ok(pair) => pair,
        Err(err) => return immediate_err(call, &err),
    };
    let stream_id = hud.alloc_id();
    let binary_response = req.binary_response;
    eff.reqs.push(req.to_host_request(stream_id));
    hud.media.streams.push(PendingMediaStream {
        stream_id,
        assistant_msg_id,
        kind,
        binary_response,
        title,
        tool_ctx: MediaToolCtx {
            tool_call_id: call.id.clone(),
            tool_name: call.name.clone(),
            add_to_board: args
                .get("add_to_board")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false),
            board_rect: parse_explicit_rect(&args, kind),
        },
        text_buf: String::new(),
        raw_bytes: Vec::new(),
        overflowed: false,
    });
    MediaToolStart::Async(ToolActivity {
        call_id: call.id.clone(),
        name: call.name.clone(),
        summary: format!("Generating {}…", kind.as_str()),
        ok: true,
        pending: true,
        focus_element_id: None,
    })
}

fn resolve_media_req(
    hud: &HudState,
    kind: MediaKind,
    args: &JsonValue,
) -> Result<(crate::llm_req::BuiltHttpRequest, String), String> {
    let key = if kind == MediaKind::Audio {
        "text"
    } else {
        "prompt"
    };
    let prompt = args
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::trim)
        .unwrap_or("");
    if prompt.is_empty() {
        return Err(format!("{key} must be a non-empty string"));
    }
    let Some(pid) = resolve_media_provider(kind, &hud.settings.provider_id, &hud.has_secret_slots)
    else {
        return Err(format!(
            "No {}-capable API key configured (add OpenAI, Gemini, or OpenRouter in Secrets).",
            kind.as_str()
        ));
    };
    let model = pick_media_model(
        kind,
        pid,
        &hud.settings.provider_id,
        hud.settings.active_model(),
        &hud.live_models,
        args.get("model").and_then(JsonValue::as_str),
    );
    let title = args
        .get("title")
        .and_then(JsonValue::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(
            || default_media_title(kind),
            |s| s.chars().take(60).collect(),
        );
    let req = if kind == MediaKind::Image {
        build_image_gen_request(
            pid,
            &model,
            prompt,
            args.get("size").and_then(JsonValue::as_str),
            hud.settings.local_port,
        )
    } else {
        build_audio_gen_request(
            pid,
            &model,
            prompt,
            args.get("voice").and_then(JsonValue::as_str),
            hud.settings.local_port,
        )
    };
    Ok((req, title))
}

pub(crate) fn on_media_stream_chunk(hud: &mut HudState, stream_id: u64, v: &JsonValue) -> bool {
    let Some(st) = hud
        .media
        .streams
        .iter_mut()
        .find(|s| s.stream_id == stream_id)
    else {
        return false;
    };
    if st.overflowed {
        return true;
    }
    if st.binary_response {
        let b64 = v
            .get("data_base64")
            .or_else(|| v.get("data"))
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        if let Some(chunk) = base64_decode(b64) {
            if st.raw_bytes.len().saturating_add(chunk.len()) > MAX_AUDIO_RAW_BYTES {
                st.overflowed = true;
                st.raw_bytes.clear();
            } else {
                st.raw_bytes.extend_from_slice(&chunk);
            }
        }
    } else {
        let data = v.get("data").and_then(JsonValue::as_str).unwrap_or("");
        if st.text_buf.len().saturating_add(data.len()) > MAX_MEDIA_TEXT_BYTES {
            st.overflowed = true;
            st.text_buf.clear();
        } else {
            st.text_buf.push_str(data);
        }
    }
    true
}

pub(crate) fn on_media_stream_done(
    hud: &mut HudState,
    stream_id: u64,
    status: u16,
    v: &JsonValue,
    eff: &mut EventEffect,
) -> bool {
    let Some(pos) = hud
        .media
        .streams
        .iter()
        .position(|s| s.stream_id == stream_id)
    else {
        return false;
    };
    let st = hud.media.streams.remove(pos);
    let host_err = v
        .get("error")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.trim().is_empty());
    let err = if let Some(e) = host_err {
        Some(e.to_owned())
    } else if st.overflowed {
        Some("Generated media exceeded the 4 MiB limit.".to_owned())
    } else if status == 0 || status >= 400 {
        Some(media_http_error(status, &st.text_buf, &st.raw_bytes))
    } else {
        None
    };
    if let Some(msg) = err {
        fail_media_tool(hud, st.tool_ctx, &msg, eff);
        return true;
    }
    let content_type = find_header_ci(v, "content-type");
    let parsed = parse_media_http_response(
        st.kind,
        st.binary_response,
        &st.raw_bytes,
        &st.text_buf,
        content_type.as_deref(),
        &st.title,
    )
    .and_then(|raw| normalize_media(&raw));
    match parsed {
        Ok(norm) => {
            queue_blob_store(hud, st.assistant_msg_id, norm, Some(st.tool_ctx), eff);
            eff.patch = true;
        }
        Err(msg) => fail_media_tool(hud, st.tool_ctx, &msg, eff),
    }
    true
}

pub(crate) fn enqueue_inline_media(
    hud: &mut HudState,
    assistant_msg_id: u64,
    raw: &RawMediaPayload,
    eff: &mut EventEffect,
) {
    match normalize_media(raw) {
        Ok(norm) => queue_blob_store(hud, assistant_msg_id, norm, None, eff),
        Err(err) => eff
            .reqs
            .push(HostRequest::show_notice(&truncate(&err, 180), "warning")),
    }
}

fn queue_blob_store(
    hud: &mut HudState,
    assistant_msg_id: u64,
    norm: crate::media_codec::NormalizedMedia,
    tool_ctx: Option<MediaToolCtx>,
    eff: &mut EventEffect,
) {
    let req_id = hud.alloc_id();
    eff.reqs
        .push(HostRequest::blob_store(req_id, &norm.b64, &norm.mime_type));
    hud.media.pending_blobs.push(PendingBlobStore {
        req_id,
        assistant_msg_id,
        kind: norm.kind,
        mime_type: norm.mime_type,
        title: norm.title,
        width: norm.width,
        height: norm.height,
        tool_ctx,
    });
}

pub(crate) fn on_blob_stored(hud: &mut HudState, v: &JsonValue, eff: &mut EventEffect) {
    let rid = v.get("req_id").and_then(JsonValue::as_u64_id).unwrap_or(0);
    let Some(pos) = hud.media.pending_blobs.iter().position(|b| b.req_id == rid) else {
        return;
    };
    let pending = hud.media.pending_blobs.remove(pos);
    let Some(bref) = v
        .get("blob_ref")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
    else {
        let err = v
            .get("error")
            .and_then(JsonValue::as_str)
            .unwrap_or("Failed to store generated media blob.");
        if let Some(ctx) = pending.tool_ctx {
            fail_media_tool(hud, ctx, err, eff);
        } else {
            eff.reqs
                .push(HostRequest::show_notice(&truncate(err, 180), "warning"));
        }
        return;
    };
    let att = MediaAttachment {
        id: hud.alloc_id(),
        kind: pending.kind,
        blob_ref: bref.to_owned(),
        mime_type: pending.mime_type,
        title: pending.title,
        width: pending.width,
        height: pending.height,
        board_element_id: None,
    };
    if let Some(msg) = hud
        .threads
        .iter_mut()
        .flat_map(|t| t.messages.iter_mut())
        .find(|m| m.id == pending.assistant_msg_id)
    {
        msg.media.push(att.clone());
    }
    eff.reqs.push(hud.persist_threads_req());
    eff.patch = true;
    if let Some(ctx) = pending.tool_ctx {
        complete_media_tool_after_store(hud, ctx, &att, eff);
    }
}

pub(crate) fn stop_active_media_streams(hud: &mut HudState, eff: &mut EventEffect) {
    for st in hud.media.streams.drain(..) {
        eff.reqs.push(HostRequest::http_stream_cancel(st.stream_id));
    }
    hud.media.pending_blobs.clear();
}

fn parse_explicit_rect(args: &JsonValue, kind: MediaKind) -> Option<[f32; 4]> {
    let (x, y) = (
        args.get("x").and_then(JsonValue::as_f32)?,
        args.get("y").and_then(JsonValue::as_f32)?,
    );
    let (dw, dh) = if kind == MediaKind::Image {
        (360.0, 360.0)
    } else {
        (320.0, 110.0)
    };
    let w = args
        .get("w")
        .and_then(JsonValue::as_f32)
        .unwrap_or(dw)
        .clamp(16.0, 4096.0);
    let h = args
        .get("h")
        .and_then(JsonValue::as_f32)
        .unwrap_or(dh)
        .clamp(16.0, 4096.0);
    Some([x, y, w, h])
}
