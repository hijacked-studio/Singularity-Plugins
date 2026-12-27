//! Unit tests for Palette Studio covering color math, harmonies, Apple HUD, popovers, and actions.

use singularity_plugin_sdk::kernel::{SHDL_MAGIC, SHFE_MAGIC};
use singularity_plugin_sdk::{json_extract_bool, json_extract_str, json_extract_str_unescaped};

use crate::color::{CvdMode, Oklch, Rgb, color_name};
use crate::extensions::{handle_action_triggered, handle_export_board};
use crate::harmony::{HarmonyMode, PaletteState};
use crate::hud::{HudState, InspectorTab, OpenMenu};
use crate::layout::{
    BottomLayout, HEADER_LIBRARY_ID, LAYER_HEX_INPUT, REGION_ACTIONS_MENU, REGION_COPY_HEX,
    REGION_HARMONY_MENU, REGION_POP_EXPORT_CSS, REGION_POP_HARMONY_BASE, REGION_POP_SAVE,
    REGION_RAMP_BASE, REGION_SHUFFLE, REGION_SLIDER_H, REGION_SWATCH_BASE, REGION_TAB_ADJUST,
    REGION_TAB_SHADES, REGION_WCAG_PILL, SURFACE_BOTTOM, SURFACE_HEX_BG, SURFACE_HEX_COPY,
    SURFACE_IDENTITY, SURFACE_LIBRARY, SURFACE_POPOVER, SURFACE_TOP, compute_section_heights,
};
use crate::presets::{parse_saved_palettes, serialize_saved_palettes};

fn parse_shfe_json(bytes: &[u8]) -> (&str, u16) {
    assert!(bytes.len() >= 16);
    assert_eq!(&bytes[0..4], &SHFE_MAGIC.to_le_bytes());
    let surf_count = u16::from_le_bytes([bytes[6], bytes[7]]);
    let json_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let json = std::str::from_utf8(&bytes[16..16 + json_len]).expect("valid shfe json");
    let mut off = 16 + json_len;
    for _ in 0..surf_count {
        let _sid = u32::from_le_bytes(bytes[off..off + 4].try_into().expect("sid"));
        let len = u32::from_le_bytes(bytes[off + 4..off + 8].try_into().expect("len")) as usize;
        let dl = &bytes[off + 8..off + 8 + len];
        assert_eq!(&dl[0..4], &SHDL_MAGIC.to_le_bytes());
        off += 8 + len;
    }
    assert_eq!(off, bytes.len());
    (json, surf_count)
}

#[test]
fn oklch_roundtrip_and_gamut_clamping_stay_accurate() {
    let samples = [
        Rgb::new(0, 0, 0),
        Rgb::new(255, 255, 255),
        Rgb::new(99, 102, 241),
        Rgb::new(236, 72, 153),
        Rgb::new(16, 185, 129),
        Rgb::new(245, 158, 11),
    ];
    for c in samples {
        let back = c.to_oklch().to_rgb_clamped();
        assert!((i16::from(c.r) - i16::from(back.r)).abs() <= 2);
        assert!((i16::from(c.g) - i16::from(back.g)).abs() <= 2);
        assert!((i16::from(c.b) - i16::from(back.b)).abs() <= 2);
    }
    let extreme = Oklch {
        l: 0.72,
        c: 0.39,
        h: 145.0,
    }
    .to_rgb_clamped();
    assert!(extreme.g > extreme.r && extreme.g > extreme.b);
    assert_eq!(color_name(Rgb::new(10, 10, 14)), "Obsidian");
}

#[test]
fn wcag_contrast_cvd_and_hex_extraction_work() {
    let black = Rgb::new(0, 0, 0);
    let white = Rgb::new(255, 255, 255);
    let ratio = black.contrast_ratio(white);
    assert!((ratio - 21.0).abs() < 0.05);
    assert_eq!(Rgb::contrast_grade(ratio), "AAA");
    assert_eq!(Rgb::contrast_grade(4.6), "AA");
    assert_eq!(Rgb::contrast_grade(3.2), "AA+");
    assert_eq!(Rgb::contrast_grade(2.1), "Fail");

    let red = Rgb::new(220, 38, 38);
    assert_ne!(CvdMode::Protan.simulate(red), red);
    assert_ne!(CvdMode::Deutan.simulate(red), red);
    assert_eq!(CvdMode::Normal.simulate(red), red);

    assert_eq!(Rgb::parse_hex("#f0a"), Some(Rgb::new(255, 0, 170)));
    assert_eq!(
        Rgb::extract_hex_tokens("brand #6366f1 & accent #10B981!"),
        vec![Rgb::new(99, 102, 241), Rgb::new(16, 185, 129)]
    );
}

#[test]
fn all_harmonies_generate_and_respect_locks() {
    let mut st = PaletteState::default_palette();
    st.swatches[1].locked = true;
    let locked_col = st.swatches[1].color;
    for (i, &mode) in HarmonyMode::ALL.iter().enumerate() {
        st.mode = mode;
        st.regenerate(1000 + i as u64 * 97);
        assert_eq!(st.swatches[1].color, locked_col);
    }
    let saved = vec![st.to_saved()];
    let json = serialize_saved_palettes(&saved);
    assert_eq!(parse_saved_palettes(&json), saved);
}

#[test]
fn hud_mount_and_library_emit_valid_shfe() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","plugin_id":"dev.singularity.palette-studio","is_dark":true,"panel_size":[344,424],"theme_colors":{"panel_bg":[24,24,28,255],"accent":[120,90,240,255]}}"#;
    let out = hud.handle_panel_event("main", mount);
    let (json, count) = parse_shfe_json(&out);
    assert_eq!(count, 5);
    assert!(json.contains(r#""op":"kv_get""#));
    assert!(json.contains(r#""icon":"layers""#));
    assert!(!json.contains("Drop Palette Card"));

    // Toggle Library drawer on -> 6 surfaces + resize_panel.
    let lib_ev = format!(r#"{{"type":"header_action_clicked","action_id":{HEADER_LIBRARY_ID}}}"#);
    let lib_out = hud.handle_panel_event("main", lib_ev.as_bytes());
    let (lib_json, lib_count) = parse_shfe_json(&lib_out);
    assert_eq!(lib_count, 6);
    assert!(lib_json.contains(r#""op":"resize_panel""#));
}

#[test]
fn hud_popovers_harmony_export_and_save_work() {
    let mut hud = HudState::default();
    let _ = hud.handle_panel_event("main", br#"{"type":"mount","panel_size":[344,424]}"#);

    // Open Harmony popover -> upsert_floating_layer + SURFACE_POPOVER (5 surfaces in patch).
    let open_h = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_TOP},"region_id":{REGION_HARMONY_MENU},"button":"primary","local_pos":[40,26]}}"#
    );
    let open_out = hud.handle_panel_event("main", open_h.as_bytes());
    let (open_json, open_count) = parse_shfe_json(&open_out);
    assert_eq!(open_count, 5);
    assert_eq!(hud.open_menu, OpenMenu::Harmony);
    assert!(open_json.contains(r#""op":"upsert_floating_layer""#));

    // Select a harmony mode -> updates mode and removes floating layer.
    let pick_rid = REGION_POP_HARMONY_BASE + 2;
    let pick_h = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_POPOVER},"region_id":{pick_rid},"button":"primary","local_pos":[60,40]}}"#
    );
    let pick_out = hud.handle_panel_event("main", pick_h.as_bytes());
    let (pick_json, _) = parse_shfe_json(&pick_out);
    assert_eq!(hud.palette.mode, HarmonyMode::ALL[2]);
    assert_eq!(hud.open_menu, OpenMenu::None);
    assert!(pick_json.contains(r#""op":"remove_floating_layer""#));

    // Open Harmony menu again, then verify floating_dismissed clears state.
    let _ = hud.handle_panel_event("main", open_h.as_bytes());
    assert_eq!(hud.open_menu, OpenMenu::Harmony);
    let _ = hud.handle_panel_event("main", br#"{"type":"floating_dismissed"}"#);
    assert_eq!(hud.open_menu, OpenMenu::None);

    // Open Actions menu -> Export CSS copies and dismisses popover.
    let open_a = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_TOP},"region_id":{REGION_ACTIONS_MENU},"button":"primary","local_pos":[320,26]}}"#
    );
    let _ = hud.handle_panel_event("main", open_a.as_bytes());
    assert_eq!(hud.open_menu, OpenMenu::Actions);
    let css_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_POPOVER},"region_id":{REGION_POP_EXPORT_CSS},"button":"primary","local_pos":[60,120]}}"#
    );
    let css_out = hud.handle_panel_event("main", css_ev.as_bytes());
    let (css_json, _) = parse_shfe_json(&css_out);
    assert!(css_json.contains(r#""op":"remove_floating_layer""#));
    assert!(css_json.contains(r#""op":"clipboard_write""#));
    assert_eq!(hud.open_menu, OpenMenu::None);

    // Reopen Actions menu -> Save persists via kv_set.
    let _ = hud.handle_panel_event("main", open_a.as_bytes());
    let save_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_POPOVER},"region_id":{REGION_POP_SAVE},"button":"primary","local_pos":[60,200]}}"#
    );
    let save_out = hud.handle_panel_event("main", save_ev.as_bytes());
    let (save_json, _) = parse_shfe_json(&save_out);
    assert!(save_json.contains(r#""op":"kv_set""#));
    assert_eq!(hud.saved.len(), 1);
}

#[test]
fn hud_tabs_copy_and_sliders_work() {
    let mut hud = HudState::default();
    let _ = hud.handle_panel_event("main", br#"{"type":"mount","panel_size":[344,424]}"#);
    let wcag_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_IDENTITY},"region_id":{REGION_WCAG_PILL},"button":"primary","local_pos":[120,16]}}"#
    );
    let _ = hud.handle_panel_event("main", wcag_ev.as_bytes());
    assert_eq!(hud.tab, InspectorTab::Shades);
    let ramp_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_BOTTOM},"region_id":{},"button":"primary","local_pos":[80,60]}}"#,
        REGION_RAMP_BASE + 1
    );
    let before_ramp = hud.palette.active_color();
    let _ = hud.handle_panel_event("main", ramp_ev.as_bytes());
    assert_ne!(hud.palette.active_color(), before_ramp);
    let copy_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_HEX_COPY},"region_id":{REGION_COPY_HEX},"button":"primary","local_pos":[22,16]}}"#
    );
    let copy_out = hud.handle_panel_event("main", copy_ev.as_bytes());
    assert!(
        std::str::from_utf8(&copy_out)
            .expect("utf8")
            .contains(r#""op":"clipboard_write""#)
    );
    let tab_shades = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_BOTTOM},"region_id":{REGION_TAB_SHADES},"button":"primary","local_pos":[200,20]}}"#
    );
    let _ = hud.handle_panel_event("main", tab_shades.as_bytes());
    assert_eq!(hud.tab, InspectorTab::Shades);
    let tab_adj = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_BOTTOM},"region_id":{REGION_TAB_ADJUST},"button":"primary","local_pos":[60,20]}}"#
    );
    let _ = hud.handle_panel_event("main", tab_adj.as_bytes());
    assert_eq!(hud.tab, InspectorTab::Adjust);
    let (_, bot_h) = compute_section_heights(424.0);
    let mid_x = BottomLayout::compute([344.0, bot_h]).tracks[0][0]
        + BottomLayout::compute([344.0, bot_h]).tracks[0][2] * 0.5;
    let before = hud.palette.active_color();
    let down = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_BOTTOM},"region_id":{REGION_SLIDER_H},"button":"primary","local_pos":[{mid_x},68]}}"#
    );
    let down_out = hud.handle_panel_event("main", down.as_bytes());
    let (json, count) = parse_shfe_json(&down_out);
    assert_eq!(count, 4);
    assert!(json.contains(r#""op":"set_raw_text_value""#));
    assert_ne!(hud.palette.active_color(), before);
}

#[test]
fn hud_hex_drag_pick_and_right_click_lock_work() {
    let mut hud = HudState::default();
    let _ = hud.handle_panel_event("main", br#"{"type":"mount","panel_size":[344,424]}"#);
    let typed = format!(
        r##"{{"type":"raw_text_changed","layer_id":{LAYER_HEX_INPUT},"value":"#123456","selection_utf8":[7,7]}}"##
    );
    let typed_out = hud.handle_panel_event("main", typed.as_bytes());
    let (typed_json, _) = parse_shfe_json(&typed_out);
    assert!(!typed_json.contains(r#""op":"set_raw_text_value""#));
    assert_eq!(hud.palette.active_color(), Rgb::new(0x12, 0x34, 0x56));
    let sw_down = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_TOP},"region_id":{REGION_SWATCH_BASE},"button":"primary","local_pos":[40,80]}}"#
    );
    let _ = hud.handle_panel_event("main", sw_down.as_bytes());
    let drag_out = hud.handle_panel_event(
        "main",
        br#"{"type":"pointer_move","surface_id":1,"region_id":110,"local_pos":[70,80]}"#,
    );
    assert!(
        std::str::from_utf8(&drag_out)
            .expect("utf8")
            .contains(r#""op":"start_hud_drag""#)
    );
    let drop_out = hud.handle_panel_event(
        "main",
        br#"{"type":"dropped_on_canvas","payload":"swatch:#FF0055","world_x":200,"world_y":300}"#,
    );
    let drop_json = std::str::from_utf8(&drop_out).expect("utf8");
    assert!(drop_json.contains(r#""element_kind":"color_swatch""#));
    assert!(drop_json.contains(r#""world_coords":true"#));
    let pick_out = hud.handle_panel_event(
        "main",
        br#"{"type":"color_picked","req_id":1,"rgba":[10,200,150,255],"cancelled":false}"#,
    );
    let _ = parse_shfe_json(&pick_out);
    assert_eq!(hud.palette.active_color(), Rgb::new(10, 200, 150));
    let lock_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_TOP},"region_id":{REGION_SWATCH_BASE},"button":"secondary","local_pos":[30,90]}}"#
    );
    let _ = hud.handle_panel_event("main", lock_ev.as_bytes());
    assert!(hud.palette.swatches[0].locked);
    let shuf_ev = format!(
        r#"{{"type":"pointer_down","surface_id":{SURFACE_BOTTOM},"region_id":{REGION_SHUFFLE},"button":"primary","local_pos":[40,180]}}"#
    );
    let _ = hud.handle_panel_event("main", shuf_ev.as_bytes());
    assert_eq!(hud.palette.swatches[0].color, Rgb::new(10, 200, 150));
}

#[test]
fn actions_css_exporter_and_pull_fallback_work() {
    let mut hud = HudState::default();
    let apply = handle_action_triggered(
        &mut hud,
        br#"{"action_id":"apply-palette","surface":"element_toolbar","world_x":0,"world_y":0,"selected_elements":[{"element_id":5,"kind":"sticky_note","text":"Hi","x":0,"y":0,"w":100,"h":100}]}"#,
    );
    assert!(
        std::str::from_utf8(&apply)
            .expect("utf8")
            .contains(r#""kind":"update_element""#)
    );

    let extract = handle_action_triggered(
        &mut hud,
        br##"{"action_id":"extract-palette","surface":"context_menu","world_x":0,"world_y":0,"selected_elements":[{"element_id":9,"kind":"color_swatch","color":"#FF5500","text":"","x":0,"y":0,"w":80,"h":80}]}"##,
    );
    assert_eq!(
        json_extract_str(
            std::str::from_utf8(&extract).expect("utf8"),
            "open_panel_id"
        ),
        Some("main")
    );
    assert_eq!(hud.palette.swatches[0].color, Rgb::new(0xFF, 0x55, 0x00));

    let exported = handle_export_board(
        &hud,
        br#"{"exporter_id":"css-tokens","board_title":"Design","elements":[{"element_id":1,"kind":"text","title":"","text":"Primary #112233","x":0,"y":0,"w":50,"h":20}]}"#,
    );
    let exp_str = std::str::from_utf8(&exported).expect("utf8");
    assert_eq!(json_extract_bool(exp_str, "ok"), Some(true));
    let css = json_extract_str_unescaped(exp_str, "content_utf8").expect("css");
    assert!(css.contains("#112233"));
    assert!(css.contains("oklch("));

    // Verify pull fallback returns valid SHDL for all 7 surfaces.
    hud.open_menu = OpenMenu::Harmony;
    for sid in [
        SURFACE_TOP,
        SURFACE_IDENTITY,
        SURFACE_HEX_BG,
        SURFACE_HEX_COPY,
        SURFACE_BOTTOM,
        SURFACE_LIBRARY,
        SURFACE_POPOVER,
    ] {
        let pull = hud.render_drawlist_pull(sid, 344.0, 424.0);
        assert_eq!(&pull[0..4], &SHDL_MAGIC.to_le_bytes());
    }
}
