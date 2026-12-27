//! Targeted regression tests for popover geometry/lifecycle, streaming model catalogs, and manifest.

use crate::hud::HudState;
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::{
    PickerTab, PopoverKind, REG_MORE_MENU, REG_POP_PROVIDER_BASE, REG_POP_REFRESH_MODELS,
    REG_PROVIDER_PILL,
};
use crate::models_stream::ModelsStreamExtractor;
use crate::providers::{PROVIDERS, ProtocolDialect};

pub(super) fn parse_shfe_json(bytes: &[u8]) -> JsonValue {
    assert!(bytes.len() >= 16);
    assert_eq!(
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        0x5348_4645
    );
    let json_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let json_str = std::str::from_utf8(&bytes[16..16 + json_len]).unwrap();
    parse_json(json_str).unwrap()
}

pub(super) fn find_layer_by_id(node: &JsonValue, target_id: u64) -> Option<&JsonValue> {
    if node.get("id").and_then(JsonValue::as_u64_id) == Some(target_id) {
        return Some(node);
    }
    if let Some(children) = node.get("children").and_then(JsonValue::as_arr) {
        for ch in children {
            if let Some(found) = find_layer_by_id(ch, target_id) {
                return Some(found);
            }
        }
    }
    None
}

pub(super) fn click_region(hud: &mut HudState, rid: u32) -> JsonValue {
    let down = format!(r#"{{"type":"pointer_down","button":"primary","region_id":{rid}}}"#);
    let _ = hud.handle_panel_event("main", down.as_bytes());
    let up = format!(r#"{{"type":"pointer_up","button":"primary","region_id":{rid}}}"#);
    parse_shfe_json(&hud.handle_panel_event("main", up.as_bytes()))
}

#[test]
fn streaming_models_extractor_handles_large_openrouter_and_github_arrays() {
    let mut body = String::from(r#"{"data":["#);
    let pad = "x".repeat(1600);
    for i in 0..320 {
        if i > 0 {
            body.push(',');
        }
        body.push_str(&format!(
            r#"{{"id":"vendor/model-{i}","description":"{pad}","nested":{{"a":{{"b":{{"c":"ignored"}}}}}}}}"#
        ));
    }
    body.push_str(r#"]}"#);
    assert!(body.len() > 400 * 1024);

    let mut ext = ModelsStreamExtractor::new("openrouter", ProtocolDialect::OpenAi, false);
    // Split across odd boundaries including mid-string and mid-object.
    let mut pos = 0;
    while pos < body.len() {
        let end = (pos + 4093).min(body.len());
        ext.feed_chunk(&body[pos..end]);
        pos = end;
    }
    let models = ext.into_models();
    assert_eq!(models.len(), 320);
    assert_eq!(models[0], "vendor/model-0");
    assert_eq!(models[319], "vendor/model-319");

    // Top-level JSON array format used by GitHub Models.
    let mut gh = ModelsStreamExtractor::new("github", ProtocolDialect::OpenAi, false);
    gh.feed_chunk(r#"[{"id":"openai/gpt-4.1","name":"GPT 4.1"},{"id":"meta/llama-\u0033"}]"#);
    assert_eq!(gh.into_models(), vec!["openai/gpt-4.1", "meta/llama-3"]);

    // Mid-escape chunk boundary and deeply nested skipped subtree.
    let mut split = ModelsStreamExtractor::new("openrouter", ProtocolDialect::OpenAi, false);
    let deep_open = "{".repeat(70);
    let deep_close = "}".repeat(70);
    split.feed_chunk(r#"{"data":[{"id":"a/b\u00"#);
    split.feed_chunk(&format!(
        r#"31","deep":{deep_open}"k":"v"{deep_close}}},{{"id":"c/d"}}],"extra":1}}"#
    ));
    assert_eq!(split.into_models(), vec!["a/b1", "c/d"]);
}

#[test]
fn openrouter_refresh_switches_to_model_tab_and_replaces_curated_list() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[420,620],"has_secret_slots":{"openrouter":true}}"#;
    let _ = parse_shfe_json(&hud.handle_panel_event("main", mount));
    let _ = click_region(&mut hud, REG_PROVIDER_PILL);
    let or_idx = PROVIDERS.iter().position(|p| p.id == "openrouter").unwrap();
    let pick_out = click_region(&mut hud, REG_POP_PROVIDER_BASE + or_idx as u32);
    assert_eq!(hud.settings.provider_id, "openrouter");
    assert_eq!(
        hud.popover,
        PopoverKind::ProviderPicker {
            tab: PickerTab::Model
        }
    );
    let reqs = pick_out.get("host_requests").unwrap().as_arr().unwrap();
    let models_req = reqs
        .iter()
        .find(|r| r.get("op").and_then(JsonValue::as_str) == Some("http_stream_start"))
        .unwrap();
    let sid = models_req.get("stream_id").unwrap().as_u64_id().unwrap();
    assert!(
        models_req
            .get("url")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("openrouter.ai/api/v1/models")
    );

    let chunk = format!(
        r#"{{"type":"http_stream_chunk","stream_id":{sid},"data":"{{\"data\":[{{\"id\":\"openrouter/alpha\"}},{{\"id\":\"openrouter/beta\"}}]}}"}}"#
    );
    let _ = hud.handle_panel_event("main", chunk.as_bytes());
    let done = format!(r#"{{"type":"http_stream_done","stream_id":{sid},"status":200}}"#);
    let done_out = parse_shfe_json(&hud.handle_panel_event("main", done.as_bytes()));
    let notice = done_out
        .get("host_requests")
        .unwrap()
        .as_arr()
        .unwrap()
        .iter()
        .find(|r| r.get("op").and_then(JsonValue::as_str) == Some("show_notice"))
        .unwrap();
    assert_eq!(
        notice.get("message").and_then(JsonValue::as_str),
        Some("Loaded 2 models.")
    );
    let visible = hud.models_for_active();
    assert!(visible.iter().any(|m| m == "openrouter/alpha"));
    assert!(visible.iter().any(|m| m == "openrouter/beta"));
    assert!(!visible.iter().any(|m| m == "deepseek/deepseek-r1"));

    // Clicking toggle pill while open closes on pointer_down; pointer_up is a no-op.
    let pill_down =
        format!(r#"{{"type":"pointer_down","button":"primary","region_id":{REG_PROVIDER_PILL}}}"#);
    let pill_up =
        format!(r#"{{"type":"pointer_up","button":"primary","region_id":{REG_PROVIDER_PILL}}}"#);
    let _ = parse_shfe_json(&hud.handle_panel_event("main", pill_down.as_bytes()));
    assert_eq!(hud.handle_panel_event("main", pill_up.as_bytes()), br#"{}"#);
    assert_eq!(hud.popover, PopoverKind::None);
    // Reopen Provider tab, then click Refresh -> switches to Model tab.
    let _ = click_region(&mut hud, REG_PROVIDER_PILL);
    assert_eq!(
        hud.popover,
        PopoverKind::ProviderPicker {
            tab: PickerTab::Provider
        }
    );
    let _ = click_region(&mut hud, REG_POP_REFRESH_MODELS);
    assert_eq!(
        hud.popover,
        PopoverKind::ProviderPicker {
            tab: PickerTab::Model
        }
    );
}

#[test]
fn popover_geometry_transparent_and_flexible_scroll_viewport() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[420,620],"has_secret_slots":{"openai":false}}"#;
    let _ = parse_shfe_json(&hud.handle_panel_event("main", mount));

    let picker_out = click_region(&mut hud, REG_PROVIDER_PILL);
    let ops = picker_out
        .get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap();
    let fl = ops
        .iter()
        .find(|op| op.get("op").and_then(JsonValue::as_str) == Some("upsert_floating_layer"))
        .unwrap()
        .get("layer")
        .unwrap();
    assert_eq!(
        fl.get("transparent").and_then(JsonValue::as_bool),
        Some(true)
    );
    let vp = find_layer_by_id(fl.get("root").unwrap(), u64::from(hud.popover_list_vp_id)).unwrap();
    let style = vp.get("style").unwrap();
    assert_eq!(
        style
            .get("height")
            .and_then(|h| h.get("kind"))
            .and_then(JsonValue::as_str),
        Some("fill")
    );
    assert_eq!(
        style.get("flex_grow").and_then(JsonValue::as_f32),
        Some(1.0)
    );

    let more_out = click_region(&mut hud, REG_MORE_MENU);
    let more_ops = more_out
        .get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap();
    let more_fl = more_ops
        .iter()
        .find(|op| op.get("op").and_then(JsonValue::as_str) == Some("upsert_floating_layer"))
        .unwrap()
        .get("layer")
        .unwrap();
    assert_eq!(
        more_fl.get("transparent").and_then(JsonValue::as_bool),
        Some(true)
    );
    let off = more_fl.get("offset").unwrap().as_arr().unwrap();
    assert_eq!(off[0].as_f32(), Some(0.0));
    assert_eq!(off[1].as_f32(), Some(4.0));
}

#[test]
fn more_menu_pointer_up_stale_dismiss_and_bounce_guard() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[420,620]}"#;
    let _ = parse_shfe_json(&hud.handle_panel_event("main", mount));

    // pointer_down alone must NOT open the menu.
    let down =
        format!(r#"{{"type":"pointer_down","button":"primary","region_id":{REG_MORE_MENU}}}"#);
    assert_eq!(hud.handle_panel_event("main", down.as_bytes()), br#"{}"#);
    assert_eq!(hud.popover, PopoverKind::None);

    let up = format!(r#"{{"type":"pointer_up","button":"primary","region_id":{REG_MORE_MENU}}}"#);
    let _ = parse_shfe_json(&hud.handle_panel_event("main", up.as_bytes()));
    assert_eq!(hud.popover, PopoverKind::MoreMenu);
    let fl_id_1 = hud.active_floating_id.unwrap();

    // Host dismisses fl_id_1 -> must NOT emit redundant remove_floating_layer patch.
    let dismiss1 = format!(r#"{{"type":"floating_dismissed","layer_id":{fl_id_1}}}"#);
    assert_eq!(
        hud.handle_panel_event("main", dismiss1.as_bytes()),
        br#"{}"#
    );
    assert_eq!(hud.popover, PopoverKind::None);

    // Same-click bounce (<50ms) on toggle button must NOT reopen immediately.
    assert_eq!(hud.handle_panel_event("main", down.as_bytes()), br#"{}"#);
    assert_eq!(hud.handle_panel_event("main", up.as_bytes()), br#"{}"#);
    assert_eq!(hud.popover, PopoverKind::None);

    // Reopening after >50ms gets a distinct rotating floating layer ID.
    let _ = hud.handle_panel_event("main", down.as_bytes());
    let _ = hud.handle_panel_event("main", up.as_bytes());
    let fl_id_2 = hud.active_floating_id.unwrap();
    assert_ne!(fl_id_1, fl_id_2);

    // Stale dismiss for fl_id_1 arriving after fl_id_2 opened must be ignored.
    assert_eq!(
        hud.handle_panel_event("main", dismiss1.as_bytes()),
        br#"{}"#
    );
    assert_eq!(hud.popover, PopoverKind::MoreMenu);
    assert_eq!(hud.active_floating_id, Some(fl_id_2));

    // Clicking toggle button while open closes cleanly via pointer_down.
    let close_out = parse_shfe_json(&hud.handle_panel_event("main", down.as_bytes()));
    let ops = close_out
        .get("scene_patch")
        .unwrap()
        .get("ops")
        .unwrap()
        .as_arr()
        .unwrap();
    assert!(ops.iter().any(|op| {
        op.get("op").and_then(JsonValue::as_str) == Some("remove_floating_layer")
            && op.get("layer_id").and_then(JsonValue::as_u64_id) == Some(u64::from(fl_id_2))
    }));
    assert_eq!(hud.popover, PopoverKind::None);
}

#[test]
fn manifest_omits_byok_assistant_subtitle() {
    let manifest = include_str!("../manifest.toml");
    assert!(!manifest.contains("BYOK Assistant"));
}
