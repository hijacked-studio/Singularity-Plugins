//! Unit tests for AI Chat dynamic MCP tools (`get_status`, `read_thread`, `configure`).

use singularity_plugin_sdk::{
    json_array_elements, json_extract_bool, json_extract_raw, json_extract_str, json_extract_u64,
};

use crate::hud::HudState;
use crate::mcp::handle_mcp_tool_call;
use crate::model::{ChatMessage, ChatThread};

fn call(hud: &mut HudState, req: &str) -> String {
    let bytes = handle_mcp_tool_call(hud, req.as_bytes());
    String::from_utf8(bytes).expect("valid UTF-8 MCP outcome")
}

#[test]
fn get_status_never_leaks_secret_values() {
    let mut hud = HudState::default();
    hud.has_secret_slots.push(("openai".to_owned(), true));
    let raw = call(&mut hud, r#"{"tool_id":"get_status","args":{}}"#);
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    let res = json_extract_raw(&raw, "result_json").expect("result_json");
    assert_eq!(json_extract_str(res, "provider_id"), Some("openai"));
    assert_eq!(json_extract_bool(res, "has_key"), Some(true));
    assert!(!res.contains("sk-"));
    assert!(!res.contains("Bearer"));
}

#[test]
fn read_thread_supports_active_explicit_and_limit() {
    let mut hud = HudState::default();
    let mut t = ChatThread::new(7);
    t.title = "Design Review".to_owned();
    t.messages.push(ChatMessage::user(1, "First"));
    t.messages.push(ChatMessage::assistant(2, "Second"));
    t.messages.push(ChatMessage::user(3, "Third"));
    hud.threads.push(t);

    let limited = call(
        &mut hud,
        r#"{"tool_id":"read_thread","args":{"thread_id":7,"max_messages":2}}"#,
    );
    assert_eq!(json_extract_bool(&limited, "ok"), Some(true));
    let res = json_extract_raw(&limited, "result_json").expect("result_json");
    assert_eq!(json_extract_u64(res, "total_messages"), Some(3));
    let msgs = json_extract_raw(res, "messages").expect("messages");
    let items = json_array_elements(msgs);
    assert_eq!(items.len(), 2);
    assert_eq!(json_extract_str(items[0], "text"), Some("Second"));
    assert_eq!(json_extract_str(items[1], "text"), Some("Third"));

    let missing = call(
        &mut hud,
        r#"{"tool_id":"read_thread","args":{"thread_id":999}}"#,
    );
    assert_eq!(json_extract_bool(&missing, "ok"), Some(false));
}

#[test]
fn configure_updates_settings_creates_thread_and_validates_inputs() {
    let mut hud = HudState::default();
    let raw = call(
        &mut hud,
        r#"{"tool_id":"configure","args":{"provider_id":"ollama","model":"llama3.2","local_port":11434,"board_tools_enabled":false,"custom_system_prompt":"Be brief.","new_thread":true,"composer_draft":"Summarize this board","open_panel":true}}"#,
    );
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    assert_eq!(json_extract_str(&raw, "open_panel_id"), Some("main"));
    assert_eq!(hud.settings.provider_id, "ollama");
    assert_eq!(hud.settings.active_model(), "llama3.2");
    assert_eq!(hud.settings.local_port, 11434);
    assert!(!hud.settings.board_tools_enabled);
    assert_eq!(hud.settings.custom_system_prompt, "Be brief.");
    assert_eq!(hud.composer_text, "Summarize this board");
    assert_eq!(hud.threads.len(), 2);
    let reqs = json_extract_raw(&raw, "host_requests").expect("host_requests");
    assert_eq!(json_array_elements(reqs).len(), 2);
    assert!(raw.contains("ai_chat_settings_v1"));
    assert!(raw.contains("ai_chat_threads_v1"));

    let bad_provider = call(
        &mut hud,
        r#"{"tool_id":"configure","args":{"provider_id":"nonexistent"}}"#,
    );
    assert_eq!(json_extract_bool(&bad_provider, "ok"), Some(false));

    let bad_port = call(
        &mut hud,
        r#"{"tool_id":"configure","args":{"local_port":9999}}"#,
    );
    assert_eq!(json_extract_bool(&bad_port, "ok"), Some(false));

    let unknown = call(&mut hud, r#"{"tool_id":"bogus","args":{}}"#);
    assert_eq!(json_extract_bool(&unknown, "ok"), Some(false));
}
