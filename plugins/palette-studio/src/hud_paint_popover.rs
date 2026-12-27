//! Floating macOS-style menu popovers (`Harmony` & `Actions`) painted onto `SHDL` v1.

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShapedTextSpec, ShdlWriter, UiTextAlign};

use crate::color::CvdMode;
use crate::harmony::{HarmonyMode, PaletteState};
use crate::layout::{
    POPOVER_W, REGION_POP_BOARD_APPLY, REGION_POP_BOARD_EXTRACT, REGION_POP_BOARD_STRIP,
    REGION_POP_CVD_BASE, REGION_POP_EXPORT_CSS, REGION_POP_EXPORT_HEX, REGION_POP_EXPORT_OKLCH,
    REGION_POP_EXPORT_TW, REGION_POP_HARMONIZE, REGION_POP_HARMONY_BASE, REGION_POP_SAVE,
};
use crate::paint_helpers::{btn_hit, paint_checkmark_icon, paint_rounded_rect};
use crate::theme::StudioTheme;

const HARMONY_NAMES: [(&str, HarmonyMode); 7] = [
    ("Smart", HarmonyMode::Smart),
    ("Analogous", HarmonyMode::Analogous),
    ("Complementary", HarmonyMode::Complementary),
    ("Split Comp", HarmonyMode::Split),
    ("Triadic", HarmonyMode::Triadic),
    ("Tetradic", HarmonyMode::Tetradic),
    ("Monochrome", HarmonyMode::Mono),
];

const CVD_NAMES: [(&str, CvdMode); 4] = [
    ("Normal", CvdMode::Normal),
    ("Protanopia", CvdMode::Protan),
    ("Deuteranopia", CvdMode::Deutan),
    ("Tritanopia", CvdMode::Tritan),
];

/// Paints the Harmony & Vision Simulation floating menu (`width = POPOVER_W`).
#[must_use]
pub(crate) fn paint_harmony_popover(
    state: &PaletteState,
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let total_h = 6.0 + 18.0 + 7.0 * 24.0 + 9.0 + 18.0 + 4.0 * 23.0 + 9.0 + 26.0 + 6.0;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(12);
    paint_rounded_rect(
        &mut shdl,
        [0.0, 0.0, POPOVER_W, total_h],
        11.0,
        theme.popover_bg,
        Some(theme.popover_border),
    );

    let mut y = 6.0;
    paint_section(&mut shdl, y, "HARMONY", theme);
    y += 18.0;
    for (i, &(label, mode)) in HARMONY_NAMES.iter().enumerate() {
        paint_menu_row(
            &mut shdl,
            &mut hits,
            [y, 24.0],
            REGION_POP_HARMONY_BASE + i as u32,
            label,
            state.mode == mode,
            theme,
        );
        y += 24.0;
    }
    paint_divider(&mut shdl, y + 4.0, theme);
    y += 9.0;
    paint_section(&mut shdl, y, "VISION", theme);
    y += 18.0;
    for (i, &(label, cvd)) in CVD_NAMES.iter().enumerate() {
        paint_menu_row(
            &mut shdl,
            &mut hits,
            [y, 23.0],
            REGION_POP_CVD_BASE + i as u32,
            label,
            state.cvd == cvd,
            theme,
        );
        y += 23.0;
    }
    paint_divider(&mut shdl, y + 4.0, theme);
    y += 9.0;
    paint_menu_row(
        &mut shdl,
        &mut hits,
        [y, 26.0],
        REGION_POP_HARMONIZE,
        "Match from Selected",
        false,
        theme,
    );
    (shdl.finish(), hits, total_h)
}

/// Paints the Board Actions, Copy Formats & Library Save floating menu (`width = POPOVER_W`).
#[must_use]
pub(crate) fn paint_actions_popover(theme: &StudioTheme) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let total_h = 6.0 + 18.0 + 3.0 * 24.0 + 9.0 + 18.0 + 4.0 * 24.0 + 9.0 + 26.0 + 6.0;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(9);
    paint_rounded_rect(
        &mut shdl,
        [0.0, 0.0, POPOVER_W, total_h],
        11.0,
        theme.popover_bg,
        Some(theme.popover_border),
    );

    let mut y = 6.0;
    paint_section(&mut shdl, y, "BOARD", theme);
    y += 18.0;
    for (rid, label) in [
        (REGION_POP_BOARD_STRIP, "Insert Swatch Strip"),
        (REGION_POP_BOARD_APPLY, "Apply to Selection"),
        (REGION_POP_BOARD_EXTRACT, "Sample from Selection"),
    ] {
        paint_menu_row(&mut shdl, &mut hits, [y, 24.0], rid, label, false, theme);
        y += 24.0;
    }
    paint_divider(&mut shdl, y + 4.0, theme);
    y += 9.0;
    paint_section(&mut shdl, y, "COPY AS", theme);
    y += 18.0;
    for (rid, label) in [
        (REGION_POP_EXPORT_HEX, "HEX List"),
        (REGION_POP_EXPORT_CSS, "CSS Variables"),
        (REGION_POP_EXPORT_OKLCH, "OKLCH CSS"),
        (REGION_POP_EXPORT_TW, "Tailwind JSON"),
    ] {
        paint_menu_row(&mut shdl, &mut hits, [y, 24.0], rid, label, false, theme);
        y += 24.0;
    }
    paint_divider(&mut shdl, y + 4.0, theme);
    y += 9.0;
    paint_menu_row(
        &mut shdl,
        &mut hits,
        [y, 26.0],
        REGION_POP_SAVE,
        "Save to Library",
        false,
        theme,
    );
    (shdl.finish(), hits, total_h)
}

fn paint_section(shdl: &mut ShdlWriter, y: f32, label: &str, theme: &StudioTheme) {
    shdl.shaped_text(&ShapedTextSpec {
        pos: [12.0, y + 5.0],
        text: label,
        font_size: 9.0,
        weight: 700,
        flags: 0,
        font_asset: None,
        color: theme.text_muted,
        max_width: None,
        align: UiTextAlign::Left,
    });
}

fn paint_divider(shdl: &mut ShdlWriter, y: f32, theme: &StudioTheme) {
    shdl.fill_rect([10.0, y, POPOVER_W - 20.0, 1.0], theme.divider);
}

#[expect(
    clippy::too_many_arguments,
    reason = "Menu row painter takes buffer, hits, bounds, ID, label, check flag, and theme"
)]
fn paint_menu_row(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    bounds: [f32; 2],
    region_id: u32,
    label: &str,
    checked: bool,
    theme: &StudioTheme,
) {
    let [y, h] = bounds;
    let r = [5.0, y, POPOVER_W - 10.0, h];
    let text_x = if checked { 26.0 } else { 12.0 };
    if checked {
        paint_checkmark_icon(shdl, [15.5, y + h * 0.5], theme.accent);
    }
    shdl.shaped_text(&ShapedTextSpec {
        pos: [text_x, y + (h - 11.5) * 0.5],
        text: label,
        font_size: 11.5,
        weight: if checked { 600 } else { 500 },
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some(POPOVER_W - text_x - 12.0),
        align: UiTextAlign::Left,
    });
    hits.push(btn_hit(region_id, r, 6.0, label, theme));
}
