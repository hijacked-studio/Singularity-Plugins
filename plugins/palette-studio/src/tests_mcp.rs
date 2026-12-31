//! Unit tests for Palette Studio dynamic MCP tools.

use singularity_plugin_sdk::{
    json_array_elements, json_extract_bool, json_extract_f32, json_extract_raw, json_extract_str,
};

use crate::hud::HudState;
use crate::mcp::handle_mcp_tool_call;

fn call(hud: &mut HudState, req: &str) -> String {
    let bytes = handle_mcp_tool_call(hud, req.as_bytes());
    String::from_utf8(bytes).expect("valid UTF-8 MCP outcome")
}

#[test]
fn generate_seeds_palette_inserts_strip_and_saves_library() {
    let mut hud = HudState::default();
    let raw = call(
        &mut hud,
        r##"{"tool_id":"generate","args":{"mode":"triadic","seed_hex":"#2563EB","name":"Oceanic","insert_strip":true,"x":50,"y":80,"save_to_library":true,"open_panel":true}}"##,
    );
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    assert_eq!(json_extract_str(&raw, "open_panel_id"), Some("main"));
    assert_eq!(
        json_extract_str(&raw, "undo_label"),
        Some("Insert Palette Swatch Strip")
    );
    let ops = json_extract_raw(&raw, "board_ops").expect("board_ops");
    assert_eq!(json_array_elements(ops).len(), 6);
    assert!(raw.contains("kv_set"));
    assert!(raw.contains("request_repaint_after"));

    let res = json_extract_raw(&raw, "result_json").expect("result_json");
    assert_eq!(json_extract_str(res, "name"), Some("Oceanic"));
    assert_eq!(json_extract_str(res, "mode"), Some("triadic"));
    assert_eq!(hud.saved.len(), 1);
}

#[test]
fn generate_accepts_explicit_colors_and_rejects_bad_inputs() {
    let mut hud = HudState::default();
    let raw = call(
        &mut hud,
        r##"{"tool_id":"generate","args":{"colors":["#112233","#445566","#778899","#AABBCC","#DDEEFF"]}}"##,
    );
    assert_eq!(json_extract_bool(&raw, "ok"), Some(true));
    assert_eq!(hud.palette.swatches[0].color.to_hex(), "#112233");
    assert_eq!(hud.palette.swatches[4].color.to_hex(), "#DDEEFF");

    let bad_hex = call(
        &mut hud,
        r#"{"tool_id":"generate","args":{"seed_hex":"not-a-color"}}"#,
    );
    assert_eq!(json_extract_bool(&bad_hex, "ok"), Some(false));

    let bad_mode = call(
        &mut hud,
        r#"{"tool_id":"generate","args":{"mode":"rainbow"}}"#,
    );
    assert_eq!(json_extract_bool(&bad_mode, "ok"), Some(false));
}

#[test]
fn analyze_contrast_and_get_palette() {
    let mut hud = HudState::default();
    let hi = call(
        &mut hud,
        r##"{"tool_id":"analyze_contrast","args":{"foreground":"#FFFFFF","background":"#000000"}}"##,
    );
    assert_eq!(json_extract_bool(&hi, "ok"), Some(true));
    let res = json_extract_raw(&hi, "result_json").expect("result_json");
    assert_eq!(json_extract_str(res, "grade"), Some("AAA"));
    let ratio = json_extract_f32(res, "contrast_ratio").expect("contrast_ratio");
    assert!((ratio - 21.0).abs() < 0.05, "got {ratio}");

    let lo = call(
        &mut hud,
        r##"{"tool_id":"analyze_contrast","args":{"foreground":"#777777","background":"#888888"}}"##,
    );
    let lo_res = json_extract_raw(&lo, "result_json").expect("lo result_json");
    assert_eq!(json_extract_str(lo_res, "grade"), Some("Fail"));

    let bad = call(
        &mut hud,
        r##"{"tool_id":"analyze_contrast","args":{"foreground":"#ZZZZZZ","background":"#000000"}}"##,
    );
    assert_eq!(json_extract_bool(&bad, "ok"), Some(false));

    let current = call(&mut hud, r#"{"tool_id":"get_palette","args":{}}"#);
    assert_eq!(json_extract_bool(&current, "ok"), Some(true));
    let cur_res = json_extract_raw(&current, "result_json").expect("cur result_json");
    let swatches = json_extract_raw(cur_res, "swatches").expect("swatches");
    assert_eq!(json_array_elements(swatches).len(), 5);
}
