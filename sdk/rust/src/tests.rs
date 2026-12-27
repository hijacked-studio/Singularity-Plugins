use super::*;

#[test]
fn spdl_builder_emits_all_six_opcodes_border_style_mask_and_lod() {
    let mut dl = DisplayListBuilder::new();
    dl.imposter_prim(&ImposterPrim {
        rect: [0.0, 0.0, 200.0, 200.0],
        corner_radius: 8.0,
        border_width: 1.0,
        border_style: BorderStyle::Dashed,
        has_shadow: true,
        fill: ColorSpec::Theme(ThemeToken::ElementBg),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_screen_px: 32.0,
    })
    .card_prim(&CardPrim {
        rect: [0.0, 0.0, 200.0, 200.0],
        corner_radius: 8.0,
        border_width: 2.0,
        border_style: BorderStyle::Dotted,
        has_shadow: false,
        fill: ColorSpec::Rgba([10, 20, 30, 255]),
        border: ColorSpec::Theme(ThemeToken::UiAccent),
        lod_min_px: 24,
    })
    .shape(&ShapePrim {
        shape_id: 1,
        rect: [10.0, 10.0, 40.0, 40.0],
        rotation: 0.25,
        stroke_width: 2.0,
        fill: ColorSpec::Theme(ThemeToken::UiAccent),
        stroke: ColorSpec::Rgba([255, 255, 255, 255]),
        asset_ref: None,
        lod_min_px: 40,
    })
    .text_prim(&TextPrim {
        rect: [10.0, 60.0, 180.0, 24.0],
        font_size: 14.0,
        align: TextAlign::Left,
        valign: TextVAlign::Center,
        weight: 400,
        italic: false,
        color: ColorSpec::Theme(ThemeToken::ElementText),
        value: "Hello",
        lod_min_px: 16,
    })
    .media(&MediaPrim {
        rect: [10.0, 90.0, 48.0, 48.0],
        asset_ref: "thumb_1",
        corner_radius: 6.0,
        mask_kind: MaskKind::Circle,
        opacity: 0.9,
        lod_min_px: 32,
    })
    .stroke(&StrokePrim {
        points: &[[10.0, 150.0], [100.0, 170.0], [190.0, 150.0]],
        width: 3.0,
        color: ColorSpec::Rgba([255, 100, 0, 255]),
        lod_min_px: 20,
    })
    .surface_with_lod([0.0, 0.0, 100.0, 100.0], SurfaceKind::PixelSurface, 7, 12);
    let bytes = dl.finish();
    assert_eq!(&bytes[0..4], &DISPLAY_LIST_MAGIC.to_le_bytes());
    assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]), 6);
    assert_eq!(bytes[64], 0x01);
    assert_eq!(bytes[65], 24);
}

#[test]
fn spdl_builder_emits_valid_header_and_surface_opcode() {
    let mut dl = DisplayListBuilder::new();
    dl.imposter_prim(&ImposterPrim {
        rect: [0.0, 0.0, 200.0, 200.0],
        corner_radius: 8.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: ColorSpec::Theme(ThemeToken::ElementBg),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_screen_px: 32.0,
    })
    .surface([8.0, 8.0, 184.0, 184.0], SurfaceKind::WgslShader, 1)
    .hit_region_prim(&HitRegionPrim {
        region_id: 1,
        rect: [8.0, 8.0, 184.0, 184.0],
        cursor: CursorKind::Pointer,
        hover_alpha: 24,
        flags: 0,
        tooltip: Some("Click"),
    });
    let bytes = dl.finish();
    assert_eq!(&bytes[0..4], &DISPLAY_LIST_MAGIC.to_le_bytes());
    assert_eq!(
        u16::from_le_bytes([bytes[4], bytes[5]]),
        DISPLAY_LIST_VERSION
    );
    assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]), 1);
    assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 1);
}

#[test]
fn spsf_and_shader_spec_encode_cleanly() {
    let mut frame = PixelSurfaceFrame::full(4, 4, true);
    frame.set_pixel(1, 2, [10, 20, 30, 255]);
    let raw = frame.encode();
    assert_eq!(raw.len(), 32 + 4 * 4 * 4);
    assert_eq!(&raw[0..4], &PIXEL_SURFACE_MAGIC.to_le_bytes());
    assert_eq!(u16::from_le_bytes([raw[6], raw[7]]), 1);

    let spec = ShaderSpec {
        wgsl_source: "fn plugin_fragment() -> vec4<f32> { return vec4<f32>(1.0); }",
        target_fps: 30,
        params: [1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        cache_key: 99,
    };
    let json = String::from_utf8(spec.to_json()).expect("utf8 json");
    assert_eq!(json_extract_u32(&json, "target_fps"), Some(30));
    assert_eq!(json_extract_u64(&json, "cache_key"), Some(99));
}

#[derive(Default)]
struct DummyPlugin;

impl SingularityPlugin for DummyPlugin {}

#[expect(
    unreachable_pub,
    reason = "export_plugin! emits pub extern C ABI symbols inside private test module"
)]
mod exported {
    use super::DummyPlugin;
    crate::export_plugin!(DummyPlugin);
}

#[test]
fn export_plugin_macro_emits_all_core_abi_v1_symbols_and_defaults() {
    let _: extern "C" fn() -> i32 = exported::singularity_abi_version;
    let _: extern "C" fn(i32) -> i32 = exported::singularity_alloc;
    let _: extern "C" fn(i32, i32) = exported::singularity_dealloc;
    let _: extern "C" fn(i64, i32, i32, f32, f32) -> i64 = exported::on_element_render;
    let _: extern "C" fn(i64, i32, i32, i32, i32) -> i64 = exported::on_element_event;
    let _: extern "C" fn(i32, i32, i32, i32) -> i64 = exported::on_panel_event;
    let _: extern "C" fn(i64, i32, i32, i32, i32) -> i64 = exported::on_port_input;
    let _: extern "C" fn(i32, i32, i32, i32) -> i64 = exported::on_tool_event;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_import_file;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_export_board;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_unfurl_url;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_mcp_tool_call;
    let _: extern "C" fn(i64, i64, i32, i32, i32, i32) -> i64 = exported::on_pixel_surface_render;
    let _: extern "C" fn(i64, i64, i32, i32) -> i64 = exported::on_shader_spec;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_action_triggered;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_element_changed;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_selection_changed;
    let _: extern "C" fn(i32, i32) -> i64 = exported::on_connector_changed;

    assert_eq!(exported::singularity_abi_version(), 1);
    let p = DummyPlugin;
    assert_eq!(p.on_port_input(1, b"{}", b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_tool_event("t", b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_import_file(b"{}"), br#"{"handled":false}"#);
    assert_eq!(
        p.on_export_board(b"{}"),
        br#"{"ok":false,"error":"unsupported"}"#
    );
    assert_eq!(p.on_unfurl_url(b"{}"), br#"{"handled":false}"#);
    assert_eq!(
        p.on_mcp_tool_call(b"{}"),
        br#"{"ok":false,"error":"unsupported"}"#
    );
    assert_eq!(p.on_action_triggered(b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_element_changed(b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_selection_changed(b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_connector_changed(b"{}"), br#"{"handled":false}"#);
    assert_eq!(p.on_host_event(b"{}"), br#"{"handled":false}"#);
    assert_eq!(
        p.on_state_migrate(1, 1, 2, br#"{"a":1}"#),
        br#"{"state":{"a":1}}"#
    );
}

#[test]
fn structural_json_extractor_skips_nested_and_quoted_keys_and_unescapes() {
    let raw = r#"{"msg":"contains \"count\":999","nested":{"count":42,"ok":false},"count":7,"ok":true,"neg":-12,"title":"Hi \u0021 \n \"World\""}"#;
    assert_eq!(json_extract_u32(raw, "count"), Some(7));
    assert_eq!(json_extract_bool(raw, "ok"), Some(true));
    assert_eq!(json_extract_i64(raw, "neg"), Some(-12));
    assert_eq!(
        json_extract_str_unescaped(raw, "title").as_deref(),
        Some("Hi ! \n \"World\"")
    );
    assert_eq!(json_extract_u32(r#"{"nested":{"x":5}}"#, "x"), None);
}

#[test]
fn spdl_flags_and_surface_clamping_work() {
    let clamped = PixelSurfaceFrame::full(u32::MAX, u32::MAX, true);
    assert_eq!(clamped.width, MAX_PIXEL_SURFACE_DIM);
    assert_eq!(clamped.height, MAX_PIXEL_SURFACE_DIM);

    let mut dl = DisplayListBuilder::new();
    dl.imposter_prim(&ImposterPrim {
        rect: [0.0, 0.0, 100.0, 80.0],
        corner_radius: 8.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: ColorSpec::Theme(ThemeToken::ElementBg),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_screen_px: 32.0,
    })
    .text_prim(&TextPrim {
        rect: [0.0, 0.0, 100.0, 24.0],
        font_size: 13.0,
        align: TextAlign::Left,
        valign: TextVAlign::Top,
        weight: 400,
        italic: true,
        color: ColorSpec::Theme(ThemeToken::ElementText),
        value: "Hi",
        lod_min_px: 0,
    })
    .surface_with_radius([0.0, 0.0, 80.0, 80.0], SurfaceKind::WgslShader, 5, 14, 0)
    .hit_region_prim(&HitRegionPrim {
        region_id: 9,
        rect: [0.0, 0.0, 80.0, 80.0],
        cursor: CursorKind::Grab,
        hover_alpha: 24,
        flags: HIT_REGION_FLAG_DRAG | HIT_REGION_FLAG_WHEEL,
        tooltip: Some("Drag"),
    });
    let bytes = dl.finish();
    assert_eq!(bytes[64], 0x03);
    assert_eq!(
        u16::from_le_bytes([bytes[66], bytes[67]]),
        TEXT_FLAG_VALIGN_TOP | TEXT_FLAG_ITALIC
    );
    let surf_off = 64 + 4 + 40;
    assert_eq!(bytes[surf_off], 0x06);
    assert_eq!(
        u16::from_le_bytes([bytes[surf_off + 2], bytes[surf_off + 3]]),
        SURFACE_FLAG_EXPLICIT_RADIUS | 14
    );
}

#[test]
fn hud_kernel_scene_patch_shdl_shfe_and_protocol_builders_work() {
    use crate::kernel::{
        FlexBoxOpts, HitRegionBuilder, HitShape, KernelLayerBuilder, LayerStyle, SHDL_MAGIC,
        SHFE_MAGIC, SceneBuilder, ScenePatchBuilder, ShdlWriter,
    };
    let hit = HitRegionBuilder::new(7, HitShape::Rect([0.0, 0.0, 120.0, 32.0]))
        .cursor(CursorKind::ResizeNwSe);
    let root = KernelLayerBuilder::flex_box(1, &FlexBoxOpts::default())
        .style(LayerStyle::fill())
        .child(KernelLayerBuilder::draw_surface_shdl(2, 1, 1, &[hit]));
    let scene = SceneBuilder::new("main", "Demo", root).finish_json();
    assert!(scene.contains(r#""cursor":"resize_nw_se""#));
    assert_eq!(json_extract_str(&scene, "panel_id"), Some("main"));

    let mut patch = ScenePatchBuilder::new();
    patch.set_title("Updated").set_raw_text_value(2, "abc");
    let patch_json = patch.finish("main");
    assert!(patch_json.contains(r#""op":"set_raw_text_value""#));

    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, 80.0, 24.0], [10, 20, 30, 255]);
    let dl_bytes = shdl.finish();
    assert_eq!(&dl_bytes[0..4], &SHDL_MAGIC.to_le_bytes());

    let mut outcome = PanelOutcomeBuilder::new();
    outcome
        .hud_scene_raw(&scene)
        .host_request_raw(&HostRequest::request_repaint_after(Some("main"), 16));
    let shfe = outcome.finish_shfe(&[(1, &dl_bytes)], &[]);
    assert_eq!(&shfe[0..4], &SHFE_MAGIC.to_le_bytes());
    assert_eq!(u16::from_le_bytes([shfe[6], shfe[7]]), 1);
    assert_eq!(u16::from_le_bytes([shfe[12], shfe[13]]), 0);

    let mut res = ElementEventResultBuilder::handled(true);
    res.undo_label("Step")
        .dirty_surface(7)
        .open_panel("main")
        .host_request_raw(&HostRequest::schedule_timer(1, 100, false));
    let ev_json = String::from_utf8(res.finish()).expect("utf8");
    assert!(ev_json.contains(r#""dirty_surfaces":[7]"#));
    assert!(ev_json.contains(r#""op":"schedule_timer""#));

    let op = BoardOp::update_element(9, r#"{"x":10}"#);
    assert!(op.contains(r#""kind":"update_element""#));
}

#[test]
fn shdl_rounded_rect_salts_content_hash_with_paint() {
    use crate::kernel::{KernelPaint, ShdlWriter};
    let hash_for = |rgba: [u8; 4]| {
        let mut w = ShdlWriter::new();
        w.rounded_rect(
            [0.0, 0.0, 40.0, 20.0],
            6.0,
            Some(&KernelPaint::Solid(rgba)),
            None,
        );
        let bytes = w.finish();
        // 12-byte SHDL header + 1-byte opcode (0x02) + 8-byte content_hash
        u64::from_le_bytes(bytes[13..21].try_into().expect("hash bytes"))
    };
    let red = hash_for([255, 0, 0, 255]);
    let blue = hash_for([0, 0, 255, 255]);
    assert_ne!(red, blue);
    assert_eq!(red, hash_for([255, 0, 0, 255]));
}
