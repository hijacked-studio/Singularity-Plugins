//! Apple sidebar-styled scrollable Library drawer (`SHDL` v1) with seamless 5-color capsules.

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShapedTextSpec, ShdlWriter, UiTextAlign};

use crate::harmony::SavedPalette;
use crate::layout::{
    LIB_HEADER_H, LIB_ROW_H, LIB_SECTION_H, REGION_LIB_DEL_BASE, REGION_LIB_LOAD_BASE,
    REGION_LIB_SAVE,
};
use crate::paint_helpers::{btn_hit, paint_centered_text, paint_rounded_rect_corners};
use crate::theme::StudioTheme;

/// Renders the scrollable Library sidebar (saved KV palettes + curated presets).
#[must_use]
pub(crate) fn paint_library_surface(
    saved: &[SavedPalette],
    presets: &[SavedPalette],
    dims: [f32; 2],
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let w = dims[0].max(180.0);
    let total_h = (LIB_HEADER_H
        + LIB_SECTION_H
        + saved.len().max(1) as f32 * LIB_ROW_H
        + LIB_SECTION_H
        + presets.len() as f32 * LIB_ROW_H
        + 12.0)
        .max(dims[1]);
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(saved.len() * 2 + presets.len() + 1);
    shdl.fill_rect([0.0, 0.0, 1.0, total_h], theme.divider);
    shdl.fill_rect([0.0, LIB_HEADER_H - 1.0, w, 1.0], theme.divider);
    shdl.shaped_text(&ShapedTextSpec {
        pos: [12.0, (LIB_HEADER_H - 12.0) * 0.5],
        text: "Library",
        font_size: 12.0,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: None,
        align: UiTextAlign::Left,
    });
    let save_r = [w - 58.0, (LIB_HEADER_H - 22.0) * 0.5, 48.0, 22.0];
    paint_centered_text(&mut shdl, save_r, "+ Save", 10.5, 600, theme.text_accent);
    hits.push(btn_hit(
        REGION_LIB_SAVE,
        save_r,
        6.0,
        "Save palette to library",
        theme,
    ));

    let mut y = LIB_HEADER_H + 2.0;
    paint_lib_section_label(&mut shdl, y, "SAVED", theme);
    y += LIB_SECTION_H;
    if saved.is_empty() {
        shdl.shaped_text(&ShapedTextSpec {
            pos: [w * 0.5, y + 15.0],
            text: "No saved palettes",
            font_size: 10.5,
            weight: 400,
            flags: 0,
            font_asset: None,
            color: theme.text_muted,
            max_width: None,
            align: UiTextAlign::Center,
        });
        y += LIB_ROW_H;
    } else {
        for (i, p) in saved.iter().enumerate() {
            paint_lib_row(&mut shdl, &mut hits, [y, w], i, p, true, theme);
            y += LIB_ROW_H;
        }
    }
    paint_lib_section_label(&mut shdl, y, "PRESETS", theme);
    y += LIB_SECTION_H;
    for (j, p) in presets.iter().enumerate() {
        paint_lib_row(
            &mut shdl,
            &mut hits,
            [y, w],
            saved.len() + j,
            p,
            false,
            theme,
        );
        y += LIB_ROW_H;
    }
    (shdl.finish(), hits, total_h)
}

fn paint_lib_section_label(shdl: &mut ShdlWriter, y: f32, text: &str, theme: &StudioTheme) {
    shdl.shaped_text(&ShapedTextSpec {
        pos: [12.0, y + 6.0],
        text,
        font_size: 9.0,
        weight: 700,
        flags: 0,
        font_asset: None,
        color: theme.text_muted,
        max_width: None,
        align: UiTextAlign::Left,
    });
}

#[expect(
    clippy::too_many_arguments,
    reason = "Row painter takes bounds, index, palette entry, removable flag, and theme"
)]
fn paint_lib_row(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    bounds: [f32; 2],
    load_idx: usize,
    palette: &SavedPalette,
    removable: bool,
    theme: &StudioTheme,
) {
    let [y, w] = bounds;
    if load_idx % 2 == 1 {
        shdl.fill_rect([1.0, y, w - 1.0, LIB_ROW_H], theme.row_alt);
    }
    let name_max = if removable { w - 92.0 } else { w - 70.0 };
    shdl.shaped_text(&ShapedTextSpec {
        pos: [12.0, y + 6.0],
        text: &palette.name,
        font_size: 11.0,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some(name_max.max(40.0)),
        align: UiTextAlign::Left,
    });
    shdl.shaped_text(&ShapedTextSpec {
        pos: [w - if removable { 30.0 } else { 12.0 }, y + 7.5],
        text: palette.mode.label(),
        font_size: 9.0,
        weight: 500,
        flags: 0,
        font_asset: None,
        color: theme.text_muted,
        max_width: None,
        align: UiTextAlign::Right,
    });

    // Unified seamless 5-color mini capsule.
    let cap = [12.0, y + 23.0, (w - 24.0).max(80.0), 13.0];
    paint_mini_capsule(shdl, cap, &palette.colors, theme.hairline);

    hits.push(btn_hit(
        REGION_LIB_LOAD_BASE + load_idx as u32,
        [1.0, y, w - 1.0, LIB_ROW_H],
        0.0,
        &format!("Load {}", palette.name),
        theme,
    ));
    if removable {
        let del_r = [w - 24.0, y + 4.0, 16.0, 16.0];
        paint_centered_text(shdl, del_r, "×", 11.5, 600, theme.text_muted);
        hits.push(btn_hit(
            REGION_LIB_DEL_BASE + load_idx as u32,
            del_r,
            4.0,
            "Delete saved palette",
            theme,
        ));
    }
}

fn paint_mini_capsule(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    colors: &[crate::color::Rgb; 5],
    hairline: [u8; 4],
) {
    const R: f32 = 4.0;
    let mut prev_x = rect[0];
    for (i, &col) in colors.iter().enumerate() {
        let next_x = if i == 4 {
            rect[0] + rect[2]
        } else {
            (rect[0] + rect[2] * ((i + 1) as f32 / 5.0)).round()
        };
        let sr = [prev_x, rect[1], (next_x - prev_x).max(1.0), rect[3]];
        prev_x = next_x;
        let radii = match i {
            0 => [R, 0.0, 0.0, R],
            4 => [0.0, R, R, 0.0],
            _ => [0.0; 4],
        };
        paint_rounded_rect_corners(shdl, sr, radii, Some(col.to_rgba(255)), None);
    }
    paint_rounded_rect_corners(shdl, rect, [R; 4], None, Some(hairline));
}
