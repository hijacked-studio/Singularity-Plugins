//! Tier-3 animated `naga`-validated WGSL fragment shader element (`Shader Canvas`).

use singularity_plugin_sdk::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DisplayListBuilder, HIT_REGION_FLAG_WHEEL,
    HitRegionPrim, ImposterPrim, ShaderSpec, SurfaceKind, TextAlign, TextPrim, TextVAlign,
    ThemeToken, json_extract_f32, json_extract_u32,
};

use crate::state::ShaderCanvasState;

pub(crate) const SHADER_HANDLE: u64 = 2;
const REGION_SURFACE: u32 = 9;
const REGION_PLAY: u32 = 10;
const REGION_PALETTE: u32 = 11;
const REGION_SPEED: u32 = 12;

const NEBULA_WGSL: &str = r#"
fn plugin_fragment(
    uv: vec2<f32>,
    time_sec: f32,
    size_px: vec2<f32>,
    params0: vec4<f32>,
    params1: vec4<f32>,
) -> vec4<f32> {
    let t = time_sec * max(params0.y, 0.1);
    let aspect = size_px.x / max(size_px.y, 1.0);
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0) * 3.2;
    let w1 = sin(p.x * 2.2 + t * 1.1) + cos(p.y * 2.6 - t * 0.8);
    let w2 = sin(length(p) * 3.5 - t * 1.5);
    let m = clamp((w1 * 0.35 + w2 * 0.3 + 0.5), 0.0, 1.0);
    let pal = params0.x;
    var c0 = vec3<f32>(0.09, 0.08, 0.22);
    var c1 = vec3<f32>(0.50, 0.34, 0.85);
    var c2 = vec3<f32>(0.18, 0.83, 0.75);
    if (pal > 0.5 && pal < 1.5) {
        c0 = vec3<f32>(0.05, 0.12, 0.18);
        c1 = vec3<f32>(0.08, 0.58, 0.68);
        c2 = vec3<f32>(0.52, 0.94, 0.78);
    } else if (pal >= 1.5) {
        c0 = vec3<f32>(0.16, 0.06, 0.12);
        c1 = vec3<f32>(0.86, 0.28, 0.42);
        c2 = vec3<f32>(0.98, 0.72, 0.30);
    }
    let col = mix(mix(c0, c1, smoothstep(0.0, 0.65, m)), c2, smoothstep(0.55, 1.0, m));
    return vec4<f32>(col, 1.0);
}
"#;

pub(crate) fn render_display_list(state: &ShaderCanvasState, w: f32, h: f32) -> Vec<u8> {
    let pad = 10.0;
    let header_h = 26.0;
    let btn_h = 26.0;
    let surf_h = (h - pad * 3.0 - header_h - btn_h).max(64.0);
    let surf_w = (w - pad * 2.0).max(64.0);
    let surf_y = pad + header_h;
    let btn_y = surf_y + surf_h + 6.0;
    let bw = ((surf_w - 12.0) / 3.0).max(40.0);

    let mut dl = DisplayListBuilder::new();
    dl.imposter_prim(&ImposterPrim {
        rect: [0.0, 0.0, w, h],
        corner_radius: 12.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: ColorSpec::Theme(ThemeToken::ElementBg),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_screen_px: 32.0,
    })
    .card_prim(&CardPrim {
        rect: [0.0, 0.0, w, h],
        corner_radius: 12.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: ColorSpec::Theme(ThemeToken::ElementBg),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_px: 0,
    })
    .text_prim(&TextPrim {
        rect: [pad, 6.0, surf_w, 22.0],
        font_size: 12.0,
        align: TextAlign::Left,
        valign: TextVAlign::Center,
        weight: 600,
        italic: false,
        color: ColorSpec::Theme(ThemeToken::ElementText),
        value: &format!("Shader Canvas — {}", state.subtitle()),
        lod_min_px: 0,
    })
    .surface_with_radius(
        [pad, surf_y, surf_w, surf_h],
        SurfaceKind::WgslShader,
        SHADER_HANDLE,
        10,
        0,
    )
    .hit_region_prim(&HitRegionPrim {
        region_id: REGION_SURFACE,
        rect: [pad, surf_y, surf_w, surf_h],
        cursor: CursorKind::Default,
        hover_alpha: 0,
        flags: HIT_REGION_FLAG_WHEEL,
        tooltip: Some("Scroll to adjust shader speed"),
    });

    let play_lbl = if state.playing { "Pause" } else { "Play" };
    add_button(&mut dl, [pad, btn_y, bw, btn_h], REGION_PLAY, play_lbl);
    add_button(
        &mut dl,
        [pad + bw + 6.0, btn_y, bw, btn_h],
        REGION_PALETTE,
        "Palette",
    );
    add_button(
        &mut dl,
        [pad + (bw + 6.0) * 2.0, btn_y, bw, btn_h],
        REGION_SPEED,
        "Speed",
    );
    dl.finish()
}

pub(crate) fn handle_event(state_bytes: &[u8], event_str: &str) -> Vec<u8> {
    if event_str.contains(r#""type":"wheel""#) {
        let mut state = ShaderCanvasState::from_json(state_bytes);
        let dy = json_extract_f32(event_str, "delta_y").unwrap_or(0.0);
        let step = if dy < 0.0 {
            0.25
        } else if dy > 0.0 {
            -0.25
        } else {
            0.0
        };
        if step == 0.0 {
            return br#"{"handled":false}"#.to_vec();
        }
        state.speed = (state.speed + step).clamp(0.25, 3.0);
        let sub = state.subtitle();
        return format!(
            r#"{{"handled":true,"undo_label":"Shader Speed","new_state":{},"new_fallback":{{"title":"Shader Canvas","subtitle":"{sub}","searchable_text":"Shader Canvas {sub}"}}}}"#,
            state.to_json()
        )
        .into_bytes();
    }
    if !event_str.contains(r#""type":"click""#) {
        return br#"{"handled":false}"#.to_vec();
    }
    let region = json_extract_u32(event_str, "region_id").unwrap_or(0);
    let mut state = ShaderCanvasState::from_json(state_bytes);
    match region {
        REGION_PLAY => state.playing = !state.playing,
        REGION_PALETTE => state.palette = (state.palette + 1) % 3,
        REGION_SPEED => {
            state.speed = if state.speed < 0.75 {
                1.0
            } else if state.speed < 1.5 {
                2.0
            } else {
                0.5
            };
        }
        _ => return br#"{"handled":false}"#.to_vec(),
    }
    let sub = state.subtitle();
    format!(
        r#"{{"handled":true,"undo_label":"Shader Canvas Update","new_state":{},"new_fallback":{{"title":"Shader Canvas","subtitle":"{sub}","searchable_text":"Shader Canvas {sub}"}}}}"#,
        state.to_json()
    )
    .into_bytes()
}

pub(crate) fn build_shader_spec(state: &ShaderCanvasState) -> Vec<u8> {
    ShaderSpec {
        wgsl_source: NEBULA_WGSL,
        target_fps: if state.playing { 30 } else { 0 },
        params: [
            state.palette as f32,
            state.speed,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        cache_key: 1,
    }
    .to_json()
}

fn add_button(dl: &mut DisplayListBuilder, rect: [f32; 4], region_id: u32, label: &str) {
    dl.card_prim(&CardPrim {
        rect,
        corner_radius: 6.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: false,
        fill: ColorSpec::Rgba([255, 255, 255, 22]),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_px: 0,
    })
    .text_prim(&TextPrim {
        rect,
        font_size: 11.0,
        align: TextAlign::Center,
        valign: TextVAlign::Center,
        weight: 600,
        italic: false,
        color: ColorSpec::Theme(ThemeToken::ElementText),
        value: label,
        lod_min_px: 0,
    })
    .hit_region_prim(&HitRegionPrim {
        region_id,
        rect,
        cursor: CursorKind::Pointer,
        hover_alpha: 32,
        flags: 0,
        tooltip: Some(label),
    });
}
