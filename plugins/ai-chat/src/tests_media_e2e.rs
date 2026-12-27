//! End-to-end `HudState` integration tests for media tool calls, blobs, playback, and drag.

use crate::hud::HudState;
use crate::hud_scene::{PatchOpts, build_shfe_patch};
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::{
    LAYER_CHAT_VP, LAYER_COMPOSER_INPUT, REG_MEDIA_ADD_BASE, REG_MEDIA_DRAG_BASE,
    REG_MEDIA_FOCUS_BASE, REG_MEDIA_PLAY_BASE, REG_SEND_STOP,
};
use crate::llm_req::{ChatRequestArgs, build_chat_request};
use crate::media_codec::{base64_decode, base64_encode};
use crate::model::{ChatMessage, ChatRole, ChatThread, MediaAttachment, MediaKind, ToolCall};
use crate::model_io::{deserialize_threads, serialize_threads};
use crate::providers::find_provider;
use crate::tests_media::minimal_png;

fn parse_shfe(bytes: &[u8]) -> (JsonValue, Vec<u8>) {
    if bytes.len() >= 16
        && u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) == 0x5348_4645
    {
        let json_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let json = parse_json(std::str::from_utf8(&bytes[16..16 + json_len]).unwrap()).unwrap();
        (json, bytes[16 + json_len..].to_vec())
    } else {
        let json = parse_json(std::str::from_utf8(bytes).unwrap()).unwrap();
        (json, Vec::new())
    }
}

fn click_region(hud: &mut HudState, rid: u32) -> (JsonValue, Vec<u8>) {
    let down = format!(
        r#"{{"type":"pointer_down","button":"primary","region_id":{rid},"panel_pos":[120,200]}}"#
    );
    let _ = hud.handle_panel_event("main", down.as_bytes());
    let up = format!(
        r#"{{"type":"pointer_up","button":"primary","region_id":{rid},"panel_pos":[120,200]}}"#
    );
    parse_shfe(&hud.handle_panel_event("main", up.as_bytes()))
}

fn start_media_round(hud: &mut HudState) -> (u64, u64) {
    let mount = br#"{"type":"mount","is_dark":true,"board_id":"b1","board_title":"Studio","panel_size":[420,620],"has_secret_slots":{"openai":true}}"#;
    let _ = hud.handle_panel_event("main", mount);
    let type_ev = format!(
        r#"{{"type":"raw_text_changed","layer_id":{LAYER_COMPOSER_INPUT},"value":"Make icon and voice","selection_utf8":[0,19]}}"#
    );
    let _ = hud.handle_panel_event("main", type_ev.as_bytes());
    let (send_out, _) = click_region(hud, REG_SEND_STOP);
    let rb_id = send_out.get("host_requests").unwrap().as_arr().unwrap()[0]
        .get("req_id")
        .unwrap()
        .as_u64_id()
        .unwrap();
    let snap = format!(
        r#"{{"type":"board_snapshot","req_id":{rb_id},"board_id":"b1","board_title":"Studio","items":[],"viewport":{{"x":0,"y":0,"zoom":1,"width":800,"height":600}}}}"#
    );
    let (snap_out, _) = parse_shfe(&hud.handle_panel_event("main", snap.as_bytes()));
    let sid = snap_out.get("host_requests").unwrap().as_arr().unwrap()[0]
        .get("stream_id")
        .unwrap()
        .as_u64_id()
        .unwrap();
    let tool_chunk = format!(
        r#"{{"type":"http_stream_chunk","stream_id":{sid},"data":"data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"img1\",\"function\":{{\"name\":\"generate_image\",\"arguments\":\"{{\\\"prompt\\\":\\\"compass\\\",\\\"title\\\":\\\"Compass\\\",\\\"add_to_board\\\":true}}\"}}}},{{\"index\":1,\"id\":\"aud1\",\"function\":{{\"name\":\"generate_audio\",\"arguments\":\"{{\\\"text\\\":\\\"Ready\\\",\\\"title\\\":\\\"Intro\\\"}}\"}}}}]}}}}]}}\n"}}"#
    );
    let _ = hud.handle_panel_event("main", tool_chunk.as_bytes());
    let (done_out, _) = parse_shfe(&hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"http_stream_done","stream_id":{sid},"status":200}}"#).as_bytes(),
    ));
    let reqs = done_out.get("host_requests").unwrap().as_arr().unwrap();
    assert_eq!(reqs.len(), 2);
    assert_eq!(
        reqs[1].get("binary_response").and_then(JsonValue::as_bool),
        Some(true)
    );
    (
        reqs[0].get("stream_id").unwrap().as_u64_id().unwrap(),
        reqs[1].get("stream_id").unwrap().as_u64_id().unwrap(),
    )
}

fn finish_image_stream(hud: &mut HudState, img_sid: u64) {
    let png_b64 = base64_encode(&minimal_png(128, 128));
    let img_body = format!(r#"{{"data":[{{"b64_json":"{png_b64}"}}]}}"#);
    let _ = hud.handle_panel_event(
        "main",
        format!(
            r#"{{"type":"http_stream_chunk","stream_id":{img_sid},"data":{}}}"#,
            JsonValue::Str(img_body).to_json_string()
        )
        .as_bytes(),
    );
    let (img_done, _) = parse_shfe(&hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"http_stream_done","stream_id":{img_sid},"status":200}}"#).as_bytes(),
    ));
    let req_id = img_done.get("host_requests").unwrap().as_arr().unwrap()[0]
        .get("req_id")
        .unwrap()
        .as_u64_id()
        .unwrap();
    let (stored, shdl) = parse_shfe(
        &hud.handle_panel_event(
            "main",
            format!(r#"{{"type":"blob_stored","req_id":{req_id},"blob_ref":"blob://img123"}}"#)
                .as_bytes(),
        ),
    );
    assert!(
        shdl.windows(b"blob://img123".len())
            .any(|w| w == b"blob://img123")
    );
    let commit = stored
        .get("host_requests")
        .unwrap()
        .as_arr()
        .unwrap()
        .iter()
        .find(|r| r.get("op").and_then(JsonValue::as_str) == Some("commit_board_ops"))
        .unwrap();
    let op = &commit.get("ops").unwrap().as_arr().unwrap()[0];
    assert_eq!(
        op.get("element_kind").and_then(JsonValue::as_str),
        Some("image")
    );
    assert_eq!(
        op.get("asset_ref").and_then(JsonValue::as_str),
        Some("blob://img123")
    );
    let cid = commit.get("req_id").unwrap().as_u64_id().unwrap();
    let _ = hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"board_ops_result","req_id":{cid},"ok":true,"created_ids":[777]}}"#)
            .as_bytes(),
    );
}

fn finish_audio_stream(hud: &mut HudState, aud_sid: u64) {
    let c1 = base64_encode(b"ID3a"); // contains `==` padding
    let c2 = base64_encode(b"xyz");
    for chunk in [c1, c2] {
        let ev = format!(
            r#"{{"type":"http_stream_chunk","stream_id":{aud_sid},"data":"","data_base64":"{chunk}"}}"#
        );
        let _ = hud.handle_panel_event("main", ev.as_bytes());
    }
    let done = format!(
        r#"{{"type":"http_stream_done","stream_id":{aud_sid},"status":200,"headers":[["Content-Type","audio/mpeg"]]}}"#
    );
    let (aud_done, _) = parse_shfe(&hud.handle_panel_event("main", done.as_bytes()));
    let blob_req = aud_done.get("host_requests").unwrap().as_arr().unwrap()[0].clone();
    assert_eq!(
        base64_decode(blob_req.get("bytes_base64").unwrap().as_str().unwrap()).as_deref(),
        Some(&b"ID3axyz"[..])
    );
    let rid = blob_req.get("req_id").unwrap().as_u64_id().unwrap();
    let _ = hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"blob_stored","req_id":{rid},"blob_ref":"blob://aud456"}}"#).as_bytes(),
    );
}

#[test]
fn end_to_end_image_auto_place_audio_binary_play_and_drag() {
    let mut hud = HudState::default();
    let (img_sid, aud_sid) = start_media_round(&mut hud);
    finish_image_stream(&mut hud, img_sid);
    finish_audio_stream(&mut hud, aud_sid);

    let (play_out, _) = click_region(&mut hud, REG_MEDIA_PLAY_BASE + 1);
    assert_eq!(
        play_out.get("host_requests").unwrap().as_arr().unwrap()[0]
            .get("op")
            .and_then(JsonValue::as_str),
        Some("play_audio")
    );
    let (stop_out, _) = click_region(&mut hud, REG_MEDIA_PLAY_BASE + 1);
    assert_eq!(
        stop_out.get("host_requests").unwrap().as_arr().unwrap()[0]
            .get("op")
            .and_then(JsonValue::as_str),
        Some("stop_audio")
    );
    let (focus_out, _) = click_region(&mut hud, REG_MEDIA_FOCUS_BASE);
    assert_eq!(
        focus_out.get("host_requests").unwrap().as_arr().unwrap()[0]
            .get("element_id")
            .and_then(JsonValue::as_u64_id),
        Some(777)
    );
    let (add_out, _) = click_region(&mut hud, REG_MEDIA_ADD_BASE + 1);
    assert_eq!(
        add_out.get("host_requests").unwrap().as_arr().unwrap()[0]
            .get("op")
            .and_then(JsonValue::as_str),
        Some("commit_board_ops")
    );
    let _ = hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"pointer_down","button":"primary","region_id":{REG_MEDIA_DRAG_BASE},"panel_pos":[50,50]}}"#).as_bytes(),
    );
    let (drag_out, _) = parse_shfe(&hud.handle_panel_event(
        "main",
        br#"{"type":"pointer_move","region_id":8500,"panel_pos":[80,80]}"#,
    ));
    let drag_req = &drag_out.get("host_requests").unwrap().as_arr().unwrap()[0];
    assert_eq!(
        drag_req.get("op").and_then(JsonValue::as_str),
        Some("start_hud_drag")
    );
    let payload = drag_req.get("payload").unwrap().as_str().unwrap();
    let (drop_out, _) = parse_shfe(&hud.handle_panel_event(
        "main",
        format!(r#"{{"type":"dropped_on_canvas","payload":"{payload}","world_x":500,"world_y":300}}"#)
            .as_bytes(),
    ));
    let drop_op = &drop_out.get("host_requests").unwrap().as_arr().unwrap()[0]
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap()[0];
    assert_eq!(
        drop_op.get("element_kind").and_then(JsonValue::as_str),
        Some("image")
    );
    assert_eq!(drop_op.get("x").and_then(JsonValue::as_f32), Some(320.0));

    let mut t = ChatThread::new(9);
    let mut m = ChatMessage::assistant(10, "");
    m.media.push(MediaAttachment {
        id: 11,
        kind: MediaKind::Image,
        blob_ref: "blob://kv".to_owned(),
        mime_type: "image/png".to_owned(),
        title: "Saved".to_owned(),
        width: 512,
        height: 256,
        board_element_id: Some(88),
    });
    t.messages.push(m);
    assert_eq!(
        deserialize_threads(&serialize_threads(&[t.clone()])),
        vec![t]
    );
}

#[test]
fn skips_empty_assistant_placeholder_and_syncs_autoscroll_without_culling() {
    let messages = vec![
        ChatMessage::user(1, "make an image"),
        ChatMessage {
            id: 2,
            role: ChatRole::Assistant,
            text: String::new(),
            tool_calls: vec![ToolCall {
                id: "tc1".to_owned(),
                name: "generate_image".to_owned(),
                args_json: r#"{"prompt":"star"}"#.to_owned(),
                thought_signature: None,
            }],
            tool_call_id: String::new(),
            tool_name: String::new(),
            activities: Vec::new(),
            media: Vec::new(),
            is_error: false,
            error_kind: crate::model::ErrorKind::None,
        },
        ChatMessage::tool_result(
            3,
            "tc1".to_owned(),
            "generate_image".to_owned(),
            r#"{"ok":true,"kind":"image"}"#.to_owned(),
        ),
        ChatMessage::assistant(4, ""), // trailing placeholder must be omitted on wire
    ];
    for pid in ["openai", "anthropic", "gemini"] {
        let req = build_chat_request(&ChatRequestArgs {
            spec: find_provider(pid),
            model: find_provider(pid).default_model,
            local_port: 8080,
            local_path: "/v1/chat/completions",
            system_prompt: "sys",
            messages: &messages,
            include_tools: true,
        });
        let body = parse_json(&req.body).unwrap();
        let arr_key = if pid == "gemini" {
            "contents"
        } else {
            "messages"
        };
        let last = body.get(arr_key).unwrap().as_arr().unwrap().last().unwrap();
        match pid {
            "openai" => assert_eq!(last.get("role").and_then(JsonValue::as_str), Some("tool")),
            "anthropic" => assert!(last.to_json_string().contains(r#""type":"tool_result""#)),
            _ => assert!(last.to_json_string().contains(r#""functionResponse""#)),
        }
    }
}

#[test]
fn autoscroll_syncs_viewport_scroll_without_culling_history() {
    let mut hud = HudState {
        panel_size: [420.0, 520.0],
        chat_scroll_y: 0.0,
        auto_scroll: true,
        ..HudState::default()
    };
    let msgs = &mut hud.active_thread_mut().messages;
    msgs.push(ChatMessage::user(10, "UNIQUE_FIRST_MARKER"));
    for i in 0..20 {
        msgs.push(ChatMessage::assistant(
            20 + i,
            "Line of chat history that pushes the viewport well past the old cull window.",
        ));
    }
    let (patch, shdl) = parse_shfe(&build_shfe_patch(
        &mut hud,
        "main",
        PatchOpts::default(),
        &[],
    ));
    let ops = patch
        .get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap();
    let has_scroll = ops.iter().any(|op| {
        op.get("op").and_then(JsonValue::as_str) == Some("set_viewport_scroll")
            && op.get("layer_id").and_then(JsonValue::as_u64_id) == Some(u64::from(LAYER_CHAT_VP))
    });
    assert!(has_scroll, "expected set_viewport_scroll patch op");
    assert!(
        shdl.windows(b"UNIQUE_FIRST_MARKER".len())
            .any(|w| w == b"UNIQUE_FIRST_MARKER"),
        "first message must remain painted even when scrolled down"
    );
}
