//! Unit and end-to-end tests for Singularity AI Chat.

use crate::hud::HudState;
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::{
    HEADER_NEW_CHAT_ID, HEADER_SIDEBAR_ID, LAYER_COMPOSER_INPUT, REG_POP_PROVIDER_BASE,
    REG_POP_TAB_MODEL, REG_PROVIDER_PILL, REG_SEND_STOP,
};
use crate::llm_req::{ChatRequestArgs, build_chat_request};
use crate::llm_sse::StreamParser;
use crate::model::{
    BoardContext, ChatMessage, ChatRole, ChatSettings, ChatThread, ErrorKind, ToolCall,
};
use crate::model_io::{deserialize_threads, serialize_threads};
use crate::providers::{ProtocolDialect, find_provider, parse_models_list_response};
use crate::text_wrap::{FontMetrics, MdBlock, parse_markdown_blocks, wrap_text};
use crate::tools_exec::{ToolDispatch, dispatch_tool_call};

fn parse_shfe_json(bytes: &[u8]) -> JsonValue {
    assert!(bytes.len() >= 16);
    assert_eq!(
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        0x5348_4645
    );
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
    let json_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let json_str = std::str::from_utf8(&bytes[16..16 + json_len]).unwrap();
    parse_json(json_str).unwrap()
}

#[test]
fn json_dom_handles_escapes_surrogates_depth_and_ids() {
    let raw = r#"{"id_num":42,"id_str":"9876543210","txt":"hi\n\u2603 \uD83D\uDE00","nested":{"ok":true,"arr":[1,2.5,null,false]}}"#;
    let v = parse_json(raw).unwrap();
    assert_eq!(v.get("id_num").unwrap().as_u64_id(), Some(42));
    assert_eq!(v.get("id_str").unwrap().as_u64_id(), Some(9_876_543_210));
    assert_eq!(v.get("txt").unwrap().as_str(), Some("hi\n☃ 😀"));
    assert_eq!(
        v.get("nested").unwrap().get("ok").unwrap().as_bool(),
        Some(true)
    );

    let too_deep = "[".repeat(40) + &"]".repeat(40);
    assert!(parse_json(&too_deep).is_none());
}

#[test]
fn request_builders_cover_openai_anthropic_and_gemini() {
    let messages = vec![
        ChatMessage::user(1, "Add a card"),
        ChatMessage {
            id: 2,
            role: ChatRole::Assistant,
            text: String::new(),
            tool_calls: vec![ToolCall {
                id: "tc_1".to_owned(),
                name: "create_elements".to_owned(),
                args_json: r#"{"elements":[{"kind":"sticky_note","text":"Hello"}]}"#.to_owned(),
                thought_signature: Some("sig-xyz".to_owned()),
            }],
            tool_call_id: String::new(),
            tool_name: String::new(),
            activities: Vec::new(),
            media: Vec::new(),
            is_error: false,
            error_kind: ErrorKind::None,
        },
        ChatMessage::tool_result(
            3,
            "tc_1".to_owned(),
            "create_elements".to_owned(),
            r#"{"ok":true}"#.to_owned(),
        ),
    ];

    let oai = build_chat_request(&ChatRequestArgs {
        spec: find_provider("openai"),
        model: "o4-mini",
        local_port: 11434,
        local_path: "/v1/chat/completions",
        system_prompt: "sys",
        messages: &messages,
        include_tools: true,
    });
    assert!(oai.body.contains(r#""content":null"#));
    assert!(!oai.body.contains("temperature"));
    assert!(!oai.body.contains("max_tokens"));

    let ant = build_chat_request(&ChatRequestArgs {
        spec: find_provider("anthropic"),
        model: "claude-sonnet-4-20250514",
        local_port: 11434,
        local_path: "/v1/chat/completions",
        system_prompt: "sys",
        messages: &messages,
        include_tools: true,
    });
    assert!(ant.headers.iter().any(|(k, _)| *k == "anthropic-version"));
    assert!(ant.body.contains(r#""type":"tool_use""#));
    assert!(ant.body.contains(r#""type":"tool_result""#));

    let gem = build_chat_request(&ChatRequestArgs {
        spec: find_provider("gemini"),
        model: "gemini-2.5-flash",
        local_port: 11434,
        local_path: "/v1/chat/completions",
        system_prompt: "sys",
        messages: &messages,
        include_tools: true,
    });
    assert!(gem.url.contains(":streamGenerateContent?alt=sse"));
    assert!(gem.body.contains(r#""thoughtSignature":"sig-xyz""#));
    assert!(gem.body.contains(r#""functionResponse""#));
}

#[test]
fn sse_parsers_stream_deltas_tool_calls_fallback_and_errors() {
    let mut oai = StreamParser::new(ProtocolDialect::OpenAi);
    let c1 =
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\r\n\r\ndata: {\"choices\":[{\"del";
    let c2 = "ta\":{\"content\":\"lo\",\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"get_board\",\"arguments\":\"{\"}}]}}]}\n";
    let c3 = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"}\"}}]}}]}\ndata: [DONE]\n";
    assert_eq!(oai.feed_chunk(c1).text, "Hel");
    assert_eq!(oai.feed_chunk(c2).text, "lo");
    let _ = oai.feed_chunk(c3);
    let res = oai.finish(200, None);
    assert_eq!(res.text, "Hello");
    assert_eq!(res.tool_calls.len(), 1);
    assert_eq!(res.tool_calls[0].name, "get_board");
    assert_eq!(res.tool_calls[0].args_json, "{}");

    let mut ant = StreamParser::new(ProtocolDialect::Anthropic);
    let _ = ant.feed_chunk("data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"tu_1\",\"name\":\"get_selection\"}}\n");
    let _ = ant.feed_chunk("data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{}\"}}\n");
    let _ = ant.feed_chunk("data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Done\"}}\n");
    let ant_res = ant.finish(200, None);
    assert_eq!(ant_res.text, "Done");
    assert_eq!(ant_res.tool_calls[0].name, "get_selection");

    let mut gem = StreamParser::new(ProtocolDialect::Gemini);
    let _ = gem.feed_chunk("data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"think\",\"thought\":true},{\"text\":\"ok\"},{\"functionCall\":{\"name\":\"get_board\",\"args\":{}},\"thoughtSignature\":\"ts1\"}]}}]}\n");
    let gem_res = gem.finish(200, None);
    assert_eq!(gem_res.text, "ok");
    assert_eq!(
        gem_res.tool_calls[0].thought_signature.as_deref(),
        Some("ts1")
    );

    let mut fallback = StreamParser::new(ProtocolDialect::OpenAi);
    let _ = fallback.feed_chunk(r#"{"choices":[{"message":{"content":"plain"}}]}"#);
    assert_eq!(fallback.finish(200, None).text, "plain");

    let mut auth_err = StreamParser::new(ProtocolDialect::OpenAi);
    let _ = auth_err.feed_chunk(r#"{"error":{"message":"bad key"}}"#);
    let (kind, msg) = auth_err.finish(401, None).error.unwrap();
    assert_eq!(kind, ErrorKind::Auth);
    assert_eq!(msg, "bad key");

    let rl_err = StreamParser::new(ProtocolDialect::OpenAi);
    let (rkind, _) = rl_err.finish(429, None).error.unwrap();
    assert_eq!(rkind, ErrorKind::RateLimit);
    let _ = parse_models_list_response(
        ProtocolDialect::Gemini,
        false,
        r#"{"models":[{"name":"models/gemini-2.5-pro"}]}"#,
    );
}

#[test]
fn models_parser_extracts_all_provider_formats() {
    assert_eq!(
        parse_models_list_response(ProtocolDialect::OpenAi, false, r#"{"data":[{"id":"m1"}]}"#),
        vec!["m1"]
    );
    assert_eq!(
        parse_models_list_response(
            ProtocolDialect::OpenAi,
            true,
            r#"{"models":[{"name":"llama3.2"}]}"#
        ),
        vec!["llama3.2"]
    );
    assert_eq!(
        parse_models_list_response(
            ProtocolDialect::Gemini,
            false,
            r#"{"models":[{"name":"models/gemini-2.5-flash"}]}"#
        ),
        vec!["gemini-2.5-flash"]
    );
}

#[test]
fn all_ten_board_tools_validate() {
    let cases = [
        ("get_board", "{}"),
        ("get_selection", "{}"),
        ("search_workspace", r#"{"query":"launch"}"#),
        (
            "create_elements",
            r#"{"elements":[{"kind":"shape_card","shape_kind":"hexagon","content":"A"},{"kind":"checklist","items":[{"content":"Step 1"}]},{"kind":"kanban","title":"Flow"},{"kind":"table","columns":["C1"],"rows":[["R1"]]}],"connections":[{"from_index":0,"to_index":1,"label":"next"}]}"#,
        ),
        (
            "create_mindmap",
            r#"{"root_title":"Plan","branches":[{"title":"B1","children":["c1"]}]}"#,
        ),
        (
            "update_elements",
            r##"{"updates":[{"element_id":"42","x":10,"y":20,"background":"#112233"}]}"##,
        ),
        ("delete_elements", r#"{"element_ids":[42]}"#),
        (
            "manage_connectors",
            r#"{"ops":[{"action":"create","from_element_id":1,"to_element_id":2},{"action":"delete","connector_id":9}]}"#,
        ),
        (
            "manage_layers",
            r#"{"ops":[{"action":"create","name":"Notes"},{"action":"set_locked","layer_id":2,"locked":true}]}"#,
        ),
        (
            "select_and_focus",
            r#"{"element_ids":[1,2],"focus_element_id":1}"#,
        ),
    ];
    let mut rid = 1u64;
    for (name, args) in cases {
        let tc = ToolCall {
            id: "c".to_owned(),
            name: name.to_owned(),
            args_json: args.to_owned(),
            thought_signature: None,
        };
        let d = dispatch_tool_call(&tc, &mut rid, [100.0, 200.0]);
        match (name, d) {
            (
                "select_and_focus",
                ToolDispatch::Immediate {
                    ok,
                    focus_id,
                    extra_requests,
                    ..
                },
            ) => {
                assert!(ok);
                assert_eq!(focus_id, Some(1));
                assert_eq!(extra_requests.len(), 2);
            }
            (_, ToolDispatch::HostReq { request_json, .. }) => {
                assert!(
                    parse_json(&request_json).is_some(),
                    "bad request json for {name}: {request_json}"
                );
            }
            _ => panic!("unexpected dispatch for {name}"),
        }
    }
}

#[test]
fn kv_persistence_and_markdown_wrap_round_trip() {
    let mut settings = ChatSettings {
        provider_id: "anthropic".to_owned(),
        local_port: 1234,
        board_tools_enabled: false,
        show_sidebar: true,
        custom_system_prompt: "Be brief.".to_owned(),
        ..ChatSettings::default()
    };
    settings.set_model_for_active("claude-opus-4-20250514");
    let parsed_s = ChatSettings::from_json(&settings.to_json()).unwrap();
    assert_eq!(parsed_s, settings);

    let mut t = ChatThread::new(7);
    t.auto_title_from("Launch checklist");
    t.messages.push(ChatMessage::user(1, "hello"));
    t.messages.push(ChatMessage::assistant(2, "world"));
    let loaded = deserialize_threads(&serialize_threads(&[t.clone()]));
    assert_eq!(loaded, vec![t]);

    let blocks = parse_markdown_blocks("# Title\n\n- **Bold** item\n\n```rust\nlet x = 1;\n```");
    assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
    assert!(matches!(blocks[1], MdBlock::Bullet { .. }));
    assert!(matches!(blocks[2], MdBlock::CodeBlock { .. }));
    let wrapped = wrap_text(
        "one two three four five six",
        80.0,
        13.0,
        false,
        &FontMetrics::default(),
    );
    assert!(wrapped.len() >= 2);
    let _ = BoardContext::default();
}

#[test]
fn hud_end_to_end_agent_flow_and_ui_interactions() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"board_id":"b1","board_title":"Design","panel_size":[420,620],"has_secret_slots":{"openai":false}}"#;
    let out = parse_shfe_json(&hud.handle_panel_event("main", mount));
    assert!(out.get("hud_scene").is_some());
    assert!(!hud.has_active_key());

    let sec = br#"{"type":"secrets_updated","has_secret_slots":{"openai":true}}"#;
    let _ = parse_shfe_json(&hud.handle_panel_event("main", sec));
    assert!(hud.has_active_key());

    let type_ev = format!(
        r#"{{"type":"raw_text_changed","layer_id":{LAYER_COMPOSER_INPUT},"value":"Create a sticky note","selection_utf8":[0,20]}}"#
    );
    let _ = hud.handle_panel_event("main", type_ev.as_bytes());
    let send_out = click_region(&mut hud, REG_SEND_STOP);
    let rb_req = send_out.get("host_requests").unwrap().as_arr().unwrap()[0].clone();
    assert_eq!(rb_req.get("op").unwrap().as_str(), Some("read_board"));
    let rb_id = rb_req.get("req_id").unwrap().as_u64_id().unwrap();

    let snap = format!(
        r#"{{"type":"board_snapshot","req_id":{rb_id},"board_id":"b1","board_title":"Design","items":[],"viewport":{{"x":0,"y":0,"zoom":1,"width":800,"height":600}}}}"#
    );
    let snap_out = parse_shfe_json(&hud.handle_panel_event("main", snap.as_bytes()));
    let st_req = snap_out.get("host_requests").unwrap().as_arr().unwrap()[0].clone();
    assert_eq!(
        st_req.get("op").unwrap().as_str(),
        Some("http_stream_start")
    );
    let sid = st_req.get("stream_id").unwrap().as_u64_id().unwrap();

    let chunk = format!(
        r#"{{"type":"http_stream_chunk","stream_id":{sid},"data":"data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"call1\",\"function\":{{\"name\":\"create_elements\",\"arguments\":\"{{\\\"elements\\\":[{{\\\"kind\\\":\\\"sticky_note\\\",\\\"text\\\":\\\"Hi\\\"}}]}}\"}}}}]}}}}]}}\n"}}"#
    );
    let _ = hud.handle_panel_event("main", chunk.as_bytes());
    let done1 = format!(r#"{{"type":"http_stream_done","stream_id":{sid},"status":200}}"#);
    let d1_out = parse_shfe_json(&hud.handle_panel_event("main", done1.as_bytes()));
    let commit = d1_out.get("host_requests").unwrap().as_arr().unwrap()[0].clone();
    assert_eq!(commit.get("op").unwrap().as_str(), Some("commit_board_ops"));
    let crid = commit.get("req_id").unwrap().as_u64_id().unwrap();

    let bres =
        format!(r#"{{"type":"board_ops_result","req_id":{crid},"ok":true,"created_ids":[555]}}"#);
    let br_out = parse_shfe_json(&hud.handle_panel_event("main", bres.as_bytes()));
    let sid2 = br_out.get("host_requests").unwrap().as_arr().unwrap()[0]
        .get("stream_id")
        .unwrap()
        .as_u64_id()
        .unwrap();
    let c2 = format!(
        r#"{{"type":"http_stream_chunk","stream_id":{sid2},"data":"data: {{\"choices\":[{{\"delta\":{{\"content\":\"Created it!\"}}}}]}}\n"}}"#
    );
    let _ = hud.handle_panel_event("main", c2.as_bytes());
    let d2 = format!(r#"{{"type":"http_stream_done","stream_id":{sid2},"status":200}}"#);
    let _ = parse_shfe_json(&hud.handle_panel_event("main", d2.as_bytes()));
    assert!(!hud.is_busy());
    assert!(
        hud.active_thread()
            .messages
            .iter()
            .any(|m| m.text == "Created it!")
    );

    // Sidebar + new thread + provider popover
    let sb = format!(r#"{{"type":"header_action_clicked","action_id":{HEADER_SIDEBAR_ID}}}"#);
    let _ = parse_shfe_json(&hud.handle_panel_event("main", sb.as_bytes()));
    assert!(hud.settings.show_sidebar);
    let nt = format!(r#"{{"type":"header_action_clicked","action_id":{HEADER_NEW_CHAT_ID}}}"#);
    let _ = parse_shfe_json(&hud.handle_panel_event("main", nt.as_bytes()));
    assert_eq!(hud.threads.len(), 2);

    let _ = click_region(&mut hud, REG_PROVIDER_PILL);
    let _ = click_region(&mut hud, REG_POP_PROVIDER_BASE + 1);
    assert_eq!(hud.settings.provider_id, "anthropic");
    let _ = click_region(&mut hud, REG_POP_TAB_MODEL);
}

fn click_region(hud: &mut HudState, rid: u32) -> JsonValue {
    let down = format!(r#"{{"type":"pointer_down","button":"primary","region_id":{rid}}}"#);
    let _ = hud.handle_panel_event("main", down.as_bytes());
    let up = format!(r#"{{"type":"pointer_up","button":"primary","region_id":{rid}}}"#);
    parse_shfe_json(&hud.handle_panel_event("main", up.as_bytes()))
}
