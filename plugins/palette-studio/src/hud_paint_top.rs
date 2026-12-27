//! Apple-calm `SHDL` v1 painters for the header bar, seamless 5-color ribbon, and identity row.

use singularity_plugin_sdk::CursorKind;
use singularity_plugin_sdk::kernel::{
    HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape, ShapedTextSpec,
    ShdlWriter, UiTextAlign,
};

use crate::color::{CvdMode, Rgb, color_name};
use crate::harmony::PaletteState;
use crate::layout::{
    PAD_X, REGION_ACTIONS_MENU, REGION_COPY_HEX, REGION_EYEDROP, REGION_HARMONY_MENU,
    REGION_LOCK_BASE, REGION_SWATCH_BASE, REGION_WCAG_PILL, TopLayout, ribbon_band_rects,
};
use crate::paint_helpers::{
    btn_hit, paint_chevron_down, paint_circle, paint_copy_icon, paint_eyedropper_icon,
    paint_lock_icon, paint_mono_text, paint_more_dots_icon, paint_rounded_rect,
    paint_rounded_rect_corners,
};
use crate::theme::{StudioTheme, lerp_rgb, with_alpha};

/// Computes the harmony pop-up button label and estimated pixel width (shared with popover anchor).
#[must_use]
pub(crate) fn harmony_menu_label(state: &PaletteState) -> (String, f32) {
    let text = if state.cvd == CvdMode::Normal {
        state.mode.label().to_owned()
    } else {
        format!("{} · {}", state.mode.label(), state.cvd.as_label())
    };
    let est_w = (text.chars().count() as f32) * 6.8 + 34.0;
    (text, est_w)
}

/// Paints the quiet header row (`Smart ▾`, Eyedropper, `···`) and unified 5-color hero ribbon.
#[must_use]
pub(crate) fn paint_top_surface(
    state: &PaletteState,
    size: [f32; 2],
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let (h_label, h_w) = harmony_menu_label(state);
    let layout = TopLayout::compute(size, h_w);
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(16);

    paint_header_bar(&mut shdl, &mut hits, &layout, &h_label, theme);
    paint_color_ribbon(&mut shdl, &mut hits, state, layout.ribbon_rect, theme);
    (shdl.finish(), hits)
}

fn paint_header_bar(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    layout: &TopLayout,
    harmony_label: &str,
    theme: &StudioTheme,
) {
    let hb = layout.harmony_btn;
    paint_rounded_rect(shdl, hb, 8.0, theme.control_bg, Some(theme.hairline));
    shdl.shaped_text(&ShapedTextSpec {
        pos: [hb[0] + 11.0, hb[1] + (hb[3] - 11.5) * 0.5],
        text: harmony_label,
        font_size: 11.5,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some((hb[2] - 28.0).max(24.0)),
        align: UiTextAlign::Left,
    });
    paint_chevron_down(
        shdl,
        [hb[0] + hb[2] - 12.0, hb[1] + hb[3] * 0.5 + 0.5],
        theme.text_muted,
    );
    hits.push(btn_hit(
        REGION_HARMONY_MENU,
        hb,
        8.0,
        "Harmony & vision simulation",
        theme,
    ));

    let eb = layout.eyedrop_btn;
    paint_rounded_rect(shdl, eb, 8.0, theme.control_bg, Some(theme.hairline));
    paint_eyedropper_icon(
        shdl,
        [eb[0] + eb[2] * 0.5, eb[1] + eb[3] * 0.5],
        theme.text_primary,
    );
    hits.push(btn_hit(
        REGION_EYEDROP,
        eb,
        8.0,
        "Pick color from screen",
        theme,
    ));

    let mb = layout.more_btn;
    paint_rounded_rect(shdl, mb, 8.0, theme.control_bg, Some(theme.hairline));
    paint_more_dots_icon(
        shdl,
        [mb[0] + mb[2] * 0.5, mb[1] + mb[3] * 0.5],
        theme.text_primary,
    );
    hits.push(btn_hit(
        REGION_ACTIONS_MENU,
        mb,
        8.0,
        "More actions & export",
        theme,
    ));
}

fn paint_color_ribbon(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    state: &PaletteState,
    ribbon: [f32; 4],
    theme: &StudioTheme,
) {
    const R: f32 = 14.0;
    let bands = ribbon_band_rects(ribbon, state.selected);
    for (i, sr) in bands.into_iter().enumerate() {
        let radii = match i {
            0 => [R, 0.0, 0.0, R],
            4 => [0.0, R, R, 0.0],
            _ => [0.0; 4],
        };
        let shown = state.display_color(i);
        let actual = state.swatches[i].color;
        let locked = state.swatches[i].locked;
        let selected = i == state.selected;
        let fg = shown.best_text_fg();

        paint_rounded_rect_corners(shdl, sr, radii, Some(shown.to_rgba(255)), None);
        // Register swatch body hit BEFORE lock button so reverse-Z prioritizes lock toggle.
        hits.push(
            HitRegionBuilder::new(REGION_SWATCH_BASE + i as u32, HitShape::Rect(sr))
                .role(HitRole::Interactive)
                .cursor(CursorKind::Grab)
                .hover_tint(with_alpha(fg, 16))
                .active_tint(with_alpha(fg, 34))
                .tooltip("Click select · Double-click copy · Right-click lock · Drag to canvas")
                .semantics(HitSemantics::labeled(
                    HitSemanticsRole::Button,
                    actual.to_hex(),
                )),
        );
        if selected {
            paint_selected_band_details(shdl, hits, state, i, sr);
        } else if locked {
            let lc = [sr[0] + sr[2] * 0.5, sr[1] + 15.0];
            paint_lock_icon(shdl, lc, true, with_alpha(fg, 220));
            hits.push(lock_hit(i, lc, true));
        }
    }
    paint_rounded_rect_corners(shdl, ribbon, [R; 4], None, Some(theme.hairline));
}

fn paint_selected_band_details(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    state: &PaletteState,
    idx: usize,
    sr: [f32; 4],
) {
    let actual = state.swatches[idx].color;
    let locked = state.swatches[idx].locked;
    let fg = state.display_color(idx).best_text_fg();
    let mid_x = sr[0] + sr[2] * 0.5;
    let bar = [mid_x - 11.0, sr[1] + 7.0, 22.0, 3.0];
    paint_rounded_rect(shdl, bar, 1.5, with_alpha(fg, 165), None);

    let lc = [sr[0] + sr[2] - 14.0, sr[1] + 18.0];
    let lock_col = if locked { fg } else { with_alpha(fg, 145) };
    paint_lock_icon(shdl, lc, locked, lock_col);
    hits.push(lock_hit(idx, lc, locked));

    let hex = actual.to_hex();
    paint_mono_text(
        shdl,
        [mid_x, sr[1] + sr[3] - 31.0],
        &hex,
        if sr[2] < 72.0 { 9.5 } else { 10.5 },
        fg,
        UiTextAlign::Center,
    );
    shdl.shaped_text(&ShapedTextSpec {
        pos: [mid_x, sr[1] + sr[3] - 16.5],
        text: color_name(actual),
        font_size: 9.5,
        weight: 500,
        flags: 0,
        font_asset: None,
        color: lerp_rgb(actual.to_rgba(255), fg, 0.72),
        max_width: Some((sr[2] - 10.0).max(28.0)),
        align: UiTextAlign::Center,
    });
}

fn lock_hit(idx: usize, center: [f32; 2], locked: bool) -> HitRegionBuilder {
    HitRegionBuilder::new(
        REGION_LOCK_BASE + idx as u32,
        HitShape::Rect([center[0] - 12.0, center[1] - 12.0, 24.0, 24.0]),
    )
    .role(HitRole::Interactive)
    .cursor(CursorKind::Pointer)
    .tooltip(if locked {
        "Unlock swatch"
    } else {
        "Lock swatch"
    })
    .semantics(HitSemantics::labeled(
        HitSemanticsRole::Button,
        if locked { "Unlock" } else { "Lock" },
    ))
}

/// Paints active color well, friendly name, and quiet clickable WCAG grade pill.
#[must_use]
pub(crate) fn paint_identity_surface(
    state: &PaletteState,
    size: [f32; 2],
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(1);
    let w = size[0].max(140.0);
    let h = size[1].max(26.0);
    let active = state.active_color();
    let cy = h * 0.5;

    paint_circle(
        &mut shdl,
        [PAD_X + 8.0, cy],
        8.0,
        active.to_rgba(255),
        Some((theme.hairline, 1.0)),
    );
    shdl.shaped_text(&ShapedTextSpec {
        pos: [PAD_X + 24.0, (h - 13.5) * 0.5],
        text: color_name(active),
        font_size: 13.5,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some((w - PAD_X - 94.0).max(40.0)),
        align: UiTextAlign::Left,
    });

    let white_r = active.contrast_ratio(Rgb::new(255, 255, 255));
    let dark_r = active.contrast_ratio(Rgb::new(20, 20, 26));
    let best_r = white_r.max(dark_r);
    let (grade, dot_col) = if best_r >= 7.0 {
        ("AAA", theme.success)
    } else if best_r >= 4.5 {
        ("AA", theme.success)
    } else if best_r >= 3.0 {
        ("AA+", theme.warning)
    } else {
        ("Low", theme.danger)
    };
    let pill = [w - 60.0, (h - 20.0) * 0.5, 52.0, 20.0];
    paint_rounded_rect(
        &mut shdl,
        pill,
        10.0,
        theme.control_bg,
        Some(theme.hairline),
    );
    paint_circle(&mut shdl, [pill[0] + 11.0, cy], 3.0, dot_col, None);
    shdl.shaped_text(&ShapedTextSpec {
        pos: [pill[0] + 32.0, (h - 9.5) * 0.5],
        text: grade,
        font_size: 9.5,
        weight: 700,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some(32.0),
        align: UiTextAlign::Center,
    });
    hits.push(btn_hit(
        REGION_WCAG_PILL,
        pill,
        10.0,
        &format!("Contrast {best_r:.1}:1 · View Shades & WCAG"),
        theme,
    ));
    (shdl.finish(), hits)
}

/// Paints the recessed rounded pill behind the inline hex `RawTextField`.
#[must_use]
pub(crate) fn paint_hex_bg_surface(size: [f32; 2], theme: &StudioTheme) -> Vec<u8> {
    let mut shdl = ShdlWriter::new();
    paint_rounded_rect(
        &mut shdl,
        [0.0, 3.0, size[0].max(60.0), (size[1] - 6.0).max(20.0)],
        8.0,
        theme.input_bg,
        Some(theme.hairline),
    );
    shdl.finish()
}

/// Paints the minimal copy-icon button beside the inline hex field.
#[must_use]
pub(crate) fn paint_hex_copy_surface(
    size: [f32; 2],
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let mut shdl = ShdlWriter::new();
    let br = [4.0, (size[1] - 28.0) * 0.5, 28.0, 28.0];
    paint_rounded_rect(&mut shdl, br, 8.0, theme.control_bg, Some(theme.hairline));
    paint_copy_icon(
        &mut shdl,
        [br[0] + br[2] * 0.5, br[1] + br[3] * 0.5],
        theme.text_primary,
    );
    let hit = btn_hit(REGION_COPY_HEX, br, 8.0, "Copy active hex", theme);
    (shdl.finish(), vec![hit])
}
