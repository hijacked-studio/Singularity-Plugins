//! Regression tests for floating viewport scroll resets and live selection repainting.

use singularity_plugin_sdk::SingularityStatefulPlugin;

use crate::AiChatPlugin;
use crate::hud::HudState;
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::{
    LAYER_COMPOSER_DOCK, LAYER_COMPOSER_INPUT, LAYER_MORE_MENU_SURF, REG_CLEAR_SELECTION_CHIP,
    REG_MORE_MENU, REG_POP_PORT_BASE, REG_POP_PROVIDER_BASE, REG_POP_TAB_MODEL, REG_PROVIDER_PILL,
    SURFACE_MORE_MENU,
};
use crate::providers::PROVIDERS;
use crate::tests_ui::{click_region, find_layer_by_id, parse_shfe_json};

#[test]
fn popover_scroll_vp_rotates_on_open_tab_switch_and_models_load() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[420,620],"has_secret_slots":{"openrouter":true}}"#;
    let _ = parse_shfe_json(&hud.handle_panel_event("main", mount));
    let _ = click_region(&mut hud, REG_PROVIDER_PILL);
    let vp1 = hud.popover_list_vp_id;
    let d =
        format!(r#"{{"type":"pointer_down","button":"primary","region_id":{REG_PROVIDER_PILL}}}"#);
    let _ = hud.handle_panel_event("main", d.as_bytes());
    let _ = click_region(&mut hud, REG_PROVIDER_PILL);
    let vp2 = hud.popover_list_vp_id;
    assert_ne!(vp1, vp2);
    let tab_out = click_region(&mut hud, REG_POP_TAB_MODEL);
    let vp3 = hud.popover_list_vp_id;
    assert_ne!(vp2, vp3);
    let fl = find_upsert_fl(&tab_out);
    assert!(find_layer_by_id(fl.get("root").unwrap(), u64::from(vp3)).is_some());
    assert!(find_layer_by_id(fl.get("root").unwrap(), u64::from(vp3 + 1)).is_some());
    let sec = br#"{"type":"secrets_updated","has_secret_slots":{"openrouter":true}}"#;
    let _ = hud.handle_panel_event("main", sec);
    assert_eq!(hud.popover_list_vp_id, vp3);
    let local_idx = PROVIDERS.iter().position(|p| p.id == "local").unwrap();
    let local_out = click_region(&mut hud, REG_POP_PROVIDER_BASE + local_idx as u32);
    let vp4 = hud.popover_list_vp_id;
    assert_ne!(vp3, vp4);
    let sid = local_out
        .get("host_requests")
        .unwrap()
        .as_arr()
        .unwrap()
        .iter()
        .find(|r| r.get("op").and_then(JsonValue::as_str) == Some("http_stream_start"))
        .unwrap()
        .get("stream_id")
        .unwrap()
        .as_u64_id()
        .unwrap();
    let _ = click_region(&mut hud, REG_POP_PORT_BASE);
    assert_eq!(hud.popover_list_vp_id, vp4);
    let chunk = format!(
        r#"{{"type":"http_stream_chunk","stream_id":{sid},"data":"{{\"data\":[{{\"id\":\"m1\"}},{{\"id\":\"m2\"}}]}}"}}"#
    );
    let _ = hud.handle_panel_event("main", chunk.as_bytes());
    let done = format!(r#"{{"type":"http_stream_done","stream_id":{sid},"status":200}}"#);
    let _ = hud.handle_panel_event("main", done.as_bytes());
    assert_ne!(hud.popover_list_vp_id, vp4);
    let more_out = click_region(&mut hud, REG_MORE_MENU);
    let more_fl = find_upsert_fl(&more_out);
    let mr = more_fl.get("root").unwrap();
    assert_eq!(
        mr.get("id").and_then(JsonValue::as_u64_id),
        Some(u64::from(LAYER_MORE_MENU_SURF))
    );
    assert_eq!(
        mr.get("kind")
            .unwrap()
            .get("surface_id")
            .and_then(JsonValue::as_u64_id),
        Some(u64::from(SURFACE_MORE_MENU))
    );
}

#[test]
fn selection_changed_triggers_repaint_and_shifts_composer_styles() {
    let mut p = AiChatPlugin::default();
    let sel_one = br#"{"board_id":"b1","selected":[{"id":1,"kind":"sticky_note","text":"Hi"}]}"#;
    let sel_none = br#"{"board_id":"b1","selected":[]}"#;
    let pre = parse_json(std::str::from_utf8(&p.on_selection_changed(sel_one)).unwrap()).unwrap();
    assert!(pre.get("host_requests").is_none());
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[420,620]}"#;
    let _ = p.on_panel_event("main", mount);
    let r_clear =
        parse_json(std::str::from_utf8(&p.on_selection_changed(sel_none)).unwrap()).unwrap();
    assert_repaint_req(&r_clear);
    assert_composer_styles(
        &parse_shfe_json(
            &p.on_panel_event("main", br#"{"type":"frame_tick","now_ms":10,"dt_ms":16}"#),
        ),
        82.0,
        18.0,
    );
    let r_add = parse_json(std::str::from_utf8(&p.on_selection_changed(sel_one)).unwrap()).unwrap();
    assert_repaint_req(&r_add);
    let r_dup = parse_json(std::str::from_utf8(&p.on_selection_changed(sel_one)).unwrap()).unwrap();
    assert!(r_dup.get("host_requests").is_none());
    assert_composer_styles(
        &parse_shfe_json(
            &p.on_panel_event("main", br#"{"type":"frame_tick","now_ms":26,"dt_ms":16}"#),
        ),
        106.0,
        42.0,
    );
    assert_composer_styles(
        &click_region(&mut p.hud, REG_CLEAR_SELECTION_CHIP),
        82.0,
        18.0,
    );
    let sel_two = br#"{"board_id":"b1","selected":[{"id":2,"kind":"text","text":"Yo"}]}"#;
    assert_repaint_req(
        &parse_json(std::str::from_utf8(&p.on_selection_changed(sel_two)).unwrap()).unwrap(),
    );
    assert_composer_styles(
        &parse_shfe_json(
            &p.on_panel_event("main", br#"{"type":"panel_focus_changed","focused":true}"#),
        ),
        106.0,
        42.0,
    );
    assert_repaint_req(
        &parse_json(std::str::from_utf8(&p.on_selection_changed(sel_none)).unwrap()).unwrap(),
    );
    assert_composer_styles(
        &parse_shfe_json(&p.on_panel_event("main", br#"{"type":"pointer_enter"}"#)),
        82.0,
        18.0,
    );
}

fn find_upsert_fl(out: &JsonValue) -> &JsonValue {
    out.get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap()
        .iter()
        .find(|op| op.get("op").and_then(JsonValue::as_str) == Some("upsert_floating_layer"))
        .unwrap()
        .get("layer")
        .unwrap()
}

fn assert_repaint_req(v: &JsonValue) {
    let req = &v.get("host_requests").unwrap().as_arr().unwrap()[0];
    assert_eq!(
        req.get("op").and_then(JsonValue::as_str),
        Some("request_repaint_after")
    );
    assert_eq!(
        req.get("panel_id").and_then(JsonValue::as_str),
        Some("main")
    );
    assert_eq!(req.get("delay_ms").and_then(JsonValue::as_u64_id), Some(0));
}

fn assert_composer_styles(out: &JsonValue, dock_h: f32, input_top: f32) {
    let ops = out
        .get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap();
    let style_for = |id: u32| {
        ops.iter()
            .find(|o| {
                o.get("op").and_then(JsonValue::as_str) == Some("set_layer_style")
                    && o.get("layer_id").and_then(JsonValue::as_u64_id) == Some(u64::from(id))
            })
            .unwrap()
            .get("style")
            .unwrap()
    };
    assert_eq!(
        style_for(LAYER_COMPOSER_DOCK)
            .get("height")
            .unwrap()
            .get("value")
            .and_then(JsonValue::as_f32),
        Some(dock_h)
    );
    assert_eq!(
        style_for(LAYER_COMPOSER_INPUT)
            .get("position")
            .unwrap()
            .get("top")
            .and_then(JsonValue::as_f32),
        Some(input_top)
    );
}
