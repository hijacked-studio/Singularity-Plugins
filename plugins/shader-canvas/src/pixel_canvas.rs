//! Tier-2 `256x256` procedural RGBA8 surface (`Plasma` / `Julia` + click-to-paint dirty sub-rect).

use singularity_plugin_sdk::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DisplayListBuilder, HIT_REGION_FLAG_DRAG,
    HitRegionPrim, ImposterPrim, PixelSurfaceFrame, SurfaceKind, TextAlign, TextPrim, TextVAlign,
    ThemeToken, json_extract_f32, json_extract_u32,
};

use crate::state::PixelCanvasState;

pub(crate) const SURFACE_DIM: u32 = 256;
pub(crate) const SURFACE_HANDLE: u64 = 1;
const REGION_CANVAS: u32 = 1;
const REGION_MODE: u32 = 2;
const REGION_PALETTE: u32 = 3;
const REGION_RESET: u32 = 4;

pub(crate) fn render_display_list(state: &PixelCanvasState, w: f32, h: f32) -> Vec<u8> {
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
        value: &format!("Pixel Canvas — {}", state.subtitle()),
        lod_min_px: 0,
    })
    .surface_with_radius(
        [pad, surf_y, surf_w, surf_h],
        SurfaceKind::PixelSurface,
        SURFACE_HANDLE,
        10,
        0,
    )
    .hit_region_prim(&HitRegionPrim {
        region_id: REGION_CANVAS,
        rect: [pad, surf_y, surf_w, surf_h],
        cursor: CursorKind::Crosshair,
        hover_alpha: 12,
        flags: HIT_REGION_FLAG_DRAG,
        tooltip: Some("Click or drag to stamp radial brush"),
    });

    let mode_lbl = if state.mode == 0 { "Julia" } else { "Plasma" };
    add_button(&mut dl, [pad, btn_y, bw, btn_h], REGION_MODE, mode_lbl);
    add_button(
        &mut dl,
        [pad + bw + 6.0, btn_y, bw, btn_h],
        REGION_PALETTE,
        "Palette",
    );
    add_button(
        &mut dl,
        [pad + (bw + 6.0) * 2.0, btn_y, bw, btn_h],
        REGION_RESET,
        "Reset",
    );
    dl.finish()
}

pub(crate) fn handle_event(state_bytes: &[u8], event_str: &str) -> Vec<u8> {
    let is_click = event_str.contains(r#""type":"click""#);
    let is_drag = event_str.contains(r#""type":"pointer_down""#)
        || event_str.contains(r#""type":"pointer_move""#);
    if !is_click && !is_drag {
        return br#"{"handled":false}"#.to_vec();
    }
    let region = json_extract_u32(event_str, "region_id").unwrap_or(0);
    let mut state = PixelCanvasState::from_json(state_bytes);
    match region {
        REGION_CANVAS => {
            let lx = json_extract_f32(event_str, "local_x").unwrap_or(140.0);
            let ly = json_extract_f32(event_str, "local_y").unwrap_or(140.0);
            state.brush_x = ((lx / 300.0).clamp(0.0, 1.0) * 255.0) as u32;
            state.brush_y = ((ly / 300.0).clamp(0.0, 1.0) * 255.0) as u32;
            state.brush_gen = state.brush_gen.saturating_add(1);
        }
        REGION_MODE if is_click => {
            state.mode = (state.mode + 1) % 2;
            state.brush_gen = 0;
        }
        REGION_PALETTE if is_click => {
            state.palette = (state.palette + 1) % 3;
            state.brush_gen = 0;
        }
        REGION_RESET if is_click => {
            state.brush_gen = 0;
        }
        _ => return br#"{"handled":false}"#.to_vec(),
    }
    let sub = state.subtitle();
    format!(
        r#"{{"handled":true,"undo_label":"Pixel Canvas Update","new_state":{},"new_fallback":{{"title":"Pixel Canvas","subtitle":"{sub}","searchable_text":"Pixel Canvas {sub}"}},"dirty_surfaces":[{SURFACE_HANDLE}]}}"#,
        state.to_json()
    )
    .into_bytes()
}

pub(crate) fn render_surface_frame(
    state: &PixelCanvasState,
    max_width: u32,
    max_height: u32,
) -> Vec<u8> {
    let dim = SURFACE_DIM.min(max_width.max(1)).min(max_height.max(1));
    if state.brush_gen > 0 {
        let r = 16i32;
        let cx = state.brush_x.min(dim.saturating_sub(1)) as i32;
        let cy = state.brush_y.min(dim.saturating_sub(1)) as i32;
        let x0 = (cx - r).max(0) as u32;
        let y0 = (cy - r).max(0) as u32;
        let x1 = (cx + r).min(dim as i32) as u32;
        let y1 = (cy + r).min(dim as i32) as u32;
        let dw = (x1 - x0).max(1);
        let dh = (y1 - y0).max(1);
        let mut frame = PixelSurfaceFrame::sub_rect(dim, dim, x0, y0, dw, dh);
        for dy in 0..dh {
            for dx in 0..dw {
                let fx = (x0 + dx) as f32 - cx as f32;
                let fy = (y0 + dy) as f32 - cy as f32;
                let dist = (fx * fx + fy * fy).sqrt() / r as f32;
                if dist <= 1.0 {
                    let t = (1.0 - dist).clamp(0.0, 1.0);
                    frame.set_pixel(dx, dy, palette_color(t, state.palette));
                } else {
                    let px = sample_pixel(x0 + dx, y0 + dy, dim, state);
                    frame.set_pixel(dx, dy, px);
                }
            }
        }
        return frame.encode();
    }
    let mut frame = PixelSurfaceFrame::full(dim, dim, true);
    for y in 0..dim {
        for x in 0..dim {
            frame.set_pixel(x, y, sample_pixel(x, y, dim, state));
        }
    }
    frame.encode()
}

fn sample_pixel(x: u32, y: u32, dim: u32, state: &PixelCanvasState) -> [u8; 4] {
    let u = x as f32 / dim.max(1) as f32;
    let v = y as f32 / dim.max(1) as f32;
    let t = if state.mode == 0 {
        let a = (u * 10.0).sin();
        let b = (v * 10.0).cos();
        let c = ((u + v) * 8.0).sin();
        ((a + b + c) / 3.0 * 0.5 + 0.5).clamp(0.0, 1.0)
    } else {
        let mut zx = u * 3.0 - 1.5;
        let mut zy = v * 3.0 - 1.5;
        let mut iter = 0u32;
        while iter < 24 && zx * zx + zy * zy <= 4.0 {
            let nx = zx * zx - zy * zy - 0.7;
            zy = 2.0 * zx * zy + 0.27015;
            zx = nx;
            iter += 1;
        }
        (iter as f32 / 24.0).clamp(0.0, 1.0)
    };
    palette_color(t, state.palette)
}

fn palette_color(t: f32, palette: u32) -> [u8; 4] {
    let pi = core::f32::consts::PI;
    let (r, g, b) = match palette % 3 {
        0 => (
            0.2 + 0.75 * t,
            0.1 + 0.45 * (t * pi).sin().abs(),
            0.55 + 0.45 * (1.0 - t),
        ),
        1 => (
            0.05 + 0.3 * t,
            0.35 + 0.6 * t,
            0.45 + 0.5 * (t * pi).sin().abs(),
        ),
        _ => (
            0.45 + 0.55 * t,
            0.18 + 0.55 * (t * t),
            0.12 + 0.3 * (1.0 - t),
        ),
    };
    [
        (r.clamp(0.0, 1.0) * 255.0) as u8,
        (g.clamp(0.0, 1.0) * 255.0) as u8,
        (b.clamp(0.0, 1.0) * 255.0) as u8,
        255,
    ]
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
