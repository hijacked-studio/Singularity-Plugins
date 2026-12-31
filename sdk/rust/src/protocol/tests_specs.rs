//! Wire-format tests for typed HUD Kernel specs, board style patches, and tool previews.

use super::{
    ActionOutcomeBuilder, AudioPlayOpts, ConnectorArrowEnd, ConnectorLineStyle, ConnectorSide,
    CreateElementKind, ElementCaps, FallbackSummary, HostRequest, HudAudioSource,
    HudShaderRegisterSpec, HudShaderUniformUpdate, McpToolOutcomeBuilder, MeasureTextItem,
    PanelDockSide, PortDirection, PortSpec, PortValueKind, SHAPE_KINDS, SurfacePatch,
    TextStylePatch, ToolOutcomeBuilder, ToolPreviewColor, ToolPreviewShape, UiPanelAnchor,
};
use crate::kernel::{
    HudHeaderAction, KernelLayerBuilder, KernelTextureRef, SceneBuilder, ScenePatchBuilder,
    TextureFilterMode,
};
use crate::spdl_types::{CursorKind, ThemeToken};

#[test]
fn typed_anchor_audio_and_measure_match_wire_contract() {
    assert_eq!(
        HostRequest::position_panel(Some("main"), &UiPanelAnchor::TopRight),
        r#"{"op":"position_panel","panel_id":"main","anchor":"top_right"}"#
    );
    assert_eq!(
        UiPanelAnchor::Offset { x: 12.0, y: 24.0 }.to_json(),
        r#"{"offset":{"x":12,"y":24}}"#
    );
    assert_eq!(
        UiPanelAnchor::BesidePanel {
            target_panel_id: "notes",
            side: PanelDockSide::Right,
            gap: 8.0,
        }
        .to_json(),
        r#"{"beside_panel":{"target_panel_id":"notes","side":"right","gap":8}}"#
    );

    let asset = HostRequest::play_audio(
        1,
        &HudAudioSource::Asset { path: "kick.wav" },
        AudioPlayOpts::default(),
    );
    assert!(asset.contains(r#""source":{"kind":"asset","path":"kick.wav"}"#));
    assert_eq!(
        HudAudioSource::Blob {
            blob_ref: "blob://00"
        }
        .to_json(),
        r#"{"kind":"blob","blob_ref":"blob://00"}"#
    );
    let pcm = HudAudioSource::PcmF32 {
        sample_rate: 48_000,
        channels: 2,
        samples_base64: "AAAA",
    }
    .to_json();
    assert_eq!(
        pcm,
        r#"{"kind":"pcm_f32","sample_rate":48000,"channels":2,"samples_base64":"AAAA"}"#
    );
    let i16_src = HudAudioSource::PcmI16 {
        sample_rate: 22_050,
        channels: 1,
        samples_base64: "AA==",
    }
    .to_json();
    assert!(i16_src.contains(r#""kind":"pcm_i16""#));

    let measured = HostRequest::measure_text_batch(
        7,
        &[MeasureTextItem {
            text: "hello",
            font_size: 14.0,
            monospace: true,
            font_asset: Some("assets/mono.woff"),
            max_width: Some(120.0),
            query_x: Some(28.0),
        }],
    );
    assert!(measured.contains(r#""query_x":28"#));
    assert!(measured.contains(r#""font_asset":"assets/mono.woff""#));
}

#[test]
fn typed_shader_and_header_action_match_wire_contract() {
    let reg = HostRequest::register_hud_shader(
        Some("main"),
        &HudShaderRegisterSpec {
            shader_id: 2,
            wgsl_source: "fn hud_fragment(in: HudFragmentInput) -> vec4<f32> { return in.params0; }",
            width: 256,
            height: 256,
            target_fps: 30,
            params0: [1.0, 0.0, 0.0, 1.0],
            params1: [0.0; 4],
            extra_params: &[[0.5, 0.5, 0.0, 1.0]],
            input_a: Some(KernelTextureRef::DynamicSurface(1)),
            input_b: Some(KernelTextureRef::PackageAsset("assets/lut.png")),
            filter: TextureFilterMode::Nearest,
        },
    );
    assert!(reg.contains(r#""input_a":{"kind":"dynamic_surface","surface_id":1}"#));
    assert!(reg.contains(r#""input_b":{"kind":"package_asset","path":"assets/lut.png"}"#));
    assert!(reg.contains(r#""filter":"nearest""#));

    let upd = HudShaderUniformUpdate {
        shader_id: 2,
        params0: Some([0.2, 0.4, 0.6, 1.0]),
        params1: None,
        extra_params: None,
        input_a: Some(KernelTextureRef::ShaderOutput(1)),
        input_b: None,
    };
    assert!(
        HostRequest::set_shader_uniforms(Some("main"), &upd)
            .contains(r#""update":{"shader_id":2,"params0":[0.2,0.4,0.6,1]"#)
    );
    let mut patch = ScenePatchBuilder::new();
    patch
        .set_shader_uniforms(&upd)
        .set_header_actions(&[HudHeaderAction {
            id: 10,
            icon: "pin",
            icon_asset: None,
            tooltip: "Pin",
            active: true,
            disabled: false,
        }]);
    let patch_json = patch.finish("main");
    assert!(patch_json.contains(r#"{"op":"set_shader_uniforms","shader_id":2,"params0""#));
    assert!(patch_json.contains(r#""op":"set_header_actions""#));

    let scene = SceneBuilder::new("main", "T", KernelLayerBuilder::stack_box(1))
        .header_action(&HudHeaderAction {
            id: 11,
            icon: "copy",
            icon_asset: Some("assets/ic.svg"),
            tooltip: "Copy",
            active: false,
            disabled: false,
        })
        .finish_json();
    assert!(scene.contains(r#""header_actions":[{"id":11,"icon":"copy""#));
}

#[test]
fn typed_board_styles_enums_and_tool_preview_match_wire_contract() {
    assert_eq!(SHAPE_KINDS.len(), 46);
    assert_eq!(CreateElementKind::Model3d.as_wire_str(), "model3d");
    assert_eq!(ConnectorSide::Left.as_wire_str(), "left");
    assert_eq!(ConnectorLineStyle::Dotted.as_wire_str(), "dotted");
    assert_eq!(ConnectorArrowEnd::PointArrow.as_wire_str(), "point_arrow");

    let surf = SurfacePatch {
        background: Some("#112233"),
        border_style: Some("dashed"),
        corner_radius: Some(8.0),
        opacity: Some(0.9),
        shadow: Some(true),
        ..SurfacePatch::default()
    }
    .to_json();
    assert!(surf.contains(r##""background":"#112233""##));
    assert!(surf.contains(r#""border_style":"dashed""#));

    let ts = TextStylePatch {
        font_size: Some(16.0),
        color: Some("#ffffff"),
        bold: Some(true),
        align: Some("center"),
        ..TextStylePatch::default()
    }
    .to_json();
    assert!(ts.contains(r#""bold":true"#));
    assert!(ts.contains(r#""align":"center""#));

    let ports = [PortSpec {
        name: "out",
        direction: PortDirection::Output,
        value_kind: PortValueKind::Number,
        label: Some("Value"),
    }];
    let caps = ElementCaps {
        rotatable: true,
        ports: &ports,
        ..ElementCaps::default()
    }
    .to_json();
    assert!(caps.contains(r#""min_width":48"#));
    assert!(caps.contains(r#""value_kind":"number""#));

    let mut fb = FallbackSummary::with_title("Demo");
    fb.accent_color = Some([0.5, 0.25, 1.0, 1.0]);
    assert!(
        fb.to_json()
            .contains(r#""accent_color":{"r":0.5,"g":0.25,"b":1,"a":1}"#)
    );

    let mut out = ToolOutcomeBuilder::handled(true);
    out.cursor(CursorKind::Crosshair)
        .preview(&ToolPreviewShape::Rect {
            rect: [0.0, 0.0, 100.0, 50.0],
            stroke_width: 2.0,
            dashed: true,
            stroke: ToolPreviewColor::ThemeToken(ThemeToken::UiAccent),
            fill: Some(ToolPreviewColor::Rgba([255, 0, 0, 64])),
        })
        .preview(&ToolPreviewShape::Label {
            pos: [10.0, 10.0],
            text: "100x50",
            color: ToolPreviewColor::ThemeToken(ThemeToken::ElementText),
        });
    let tool_json = String::from_utf8(out.finish()).expect("utf8");
    assert!(tool_json.contains(r#""stroke":{"ThemeToken":"UiAccent"}"#));
    assert!(tool_json.contains(r#""fill":{"Rgba":[255,0,0,64]}"#));
    assert!(tool_json.contains(r#""kind":"label""#));
    assert!(tool_json.contains(r#""cursor":"crosshair""#));
}

#[test]
fn typed_action_and_mcp_outcome_builders_match_wire_contract() {
    let mut act = ActionOutcomeBuilder::handled(true);
    act.undo_label("Format")
        .open_panel("inspector")
        .focus_element(7)
        .notice("Formatted")
        .host_request_raw(&HostRequest::show_notice("Done", "success"));
    let act_json = String::from_utf8(act.finish()).expect("utf8");
    assert!(act_json.contains(r#""handled":true"#));
    assert!(act_json.contains(r#""open_panel_id":"inspector""#));
    assert!(act_json.contains(r#""focus_element_id":7"#));
    assert!(act_json.contains(r#""notice":"Formatted""#));
    assert!(act_json.contains(r#""host_requests":[{"op":"show_notice""#));

    let mut mcp = McpToolOutcomeBuilder::ok();
    mcp.result_json_raw(r#"{"saved":true}"#)
        .undo_label("MCP Edit")
        .open_panel("inspector")
        .focus_element(9)
        .notice("Updated")
        .host_request_raw(&HostRequest::kv_set(Some(1), "k", "v"));
    let mcp_json = String::from_utf8(mcp.finish()).expect("utf8");
    assert!(mcp_json.contains(r#""ok":true"#));
    assert!(mcp_json.contains(r#""result_json":{"saved":true}"#));
    assert!(mcp_json.contains(r#""open_panel_id":"inspector""#));
    assert!(mcp_json.contains(r#""focus_element_id":9"#));
    assert!(mcp_json.contains(r#""notice":"Updated""#));
    assert!(mcp_json.contains(r#""host_requests":[{"op":"kv_set""#));

    let err_json =
        String::from_utf8(McpToolOutcomeBuilder::err("bad input").finish()).expect("utf8");
    assert_eq!(err_json, r#"{"ok":false,"error":"bad input"}"#);
}
