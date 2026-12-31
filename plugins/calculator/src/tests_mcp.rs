//! Unit tests for Calculator dynamic MCP tools (`evaluate`, `get_state`).

use singularity_plugin_sdk::{
    json_array_elements, json_extract_bool, json_extract_f64, json_extract_raw, json_extract_str,
};

use crate::hud::HudState;
use crate::mcp::handle_mcp_tool_call;

fn call(hud: &mut HudState, req: &str) -> String {
    let bytes = handle_mcp_tool_call(hud, req.as_bytes());
    String::from_utf8(bytes).expect("valid UTF-8 MCP outcome")
}

#[test]
fn evaluate_handles_deg_rad_and_updates_tape() {
    let mut hud = HudState::default();
    let raw = call(
        &mut hud,
        r#"{"tool_id":"evaluate","args":{"expr":"sin(30)*10","deg":true}}"#,
    );
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    let res = json_extract_raw(&raw, "result_json").expect("result_json");
    let val = json_extract_f64(res, "value").expect("value");
    assert!((val - 5.0).abs() < 1e-9, "got {val}");
    assert_eq!(json_extract_bool(res, "deg"), Some(true));
    assert_eq!(hud.calc.tape.len(), 1);
    assert!(raw.contains("request_repaint_after"));

    let rad = call(
        &mut hud,
        r#"{"tool_id":"evaluate","args":{"expr":"cos(pi)","deg":false}}"#,
    );
    assert_eq!(json_extract_bool(&rad, "ok"), Some(true));
    let rad_res = json_extract_raw(&rad, "result_json").expect("rad result_json");
    let rad_val = json_extract_f64(rad_res, "value").expect("rad value");
    assert!((rad_val + 1.0).abs() < 1e-9, "got {rad_val}");
    assert_eq!(hud.calc.tape.len(), 2);
}

#[test]
fn evaluate_supports_insert_card_pin_sticky_and_open_panel() {
    let mut hud = HudState::default();
    let raw = call(
        &mut hud,
        r#"{"tool_id":"evaluate","args":{"expr":"2+3*4","insert_card":true,"pin_sticky":true,"x":120,"y":240,"open_panel":true}}"#,
    );
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    assert_eq!(json_extract_str(&raw, "open_panel_id"), Some("main"));
    assert_eq!(
        json_extract_str(&raw, "undo_label"),
        Some("Insert Calculator card")
    );
    let ops = json_extract_raw(&raw, "board_ops").expect("board_ops");
    let elems = json_array_elements(ops);
    assert_eq!(elems.len(), 2);
    assert!(elems[0].contains("create_plugin_element"));
    assert!(elems[0].contains("\"calculator\""));
    assert!(elems[1].contains("create_sticky_note"));
    assert!(elems[1].contains("= 14"));
}

#[test]
fn evaluate_rejects_bad_expressions_and_empty_input() {
    let mut hud = HudState::default();
    let div0 = call(&mut hud, r#"{"tool_id":"evaluate","args":{"expr":"1/0"}}"#);
    assert_eq!(json_extract_bool(&div0, "ok"), Some(false));
    assert!(json_extract_str(&div0, "error").is_some());

    let empty = call(&mut hud, r#"{"tool_id":"evaluate","args":{"expr":"   "}}"#);
    assert_eq!(json_extract_bool(&empty, "ok"), Some(false));

    let missing = call(&mut hud, r#"{"tool_id":"evaluate","args":{}}"#);
    assert_eq!(json_extract_bool(&missing, "ok"), Some(false));
}

#[test]
fn get_state_and_unknown_tool() {
    let mut hud = HudState::default();
    let _ = call(&mut hud, r#"{"tool_id":"evaluate","args":{"expr":"6*7"}}"#);
    let state = call(&mut hud, r#"{"tool_id":"get_state","args":{}}"#);
    assert_eq!(json_extract_bool(&state, "ok"), Some(true));
    let res = json_extract_raw(&state, "result_json").expect("result_json");
    assert_eq!(json_extract_str(res, "display"), Some("42"));
    let tape = json_extract_raw(res, "tape").expect("tape");
    assert_eq!(json_array_elements(tape).len(), 1);

    let unknown = call(&mut hud, r#"{"tool_id":"nope","args":{}}"#);
    assert_eq!(json_extract_bool(&unknown, "ok"), Some(false));
}
