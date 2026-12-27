//! Apple-calm `SHDL` v1 inspector painter (`Adjust` / `Shades` segmented tabs + action row).

use singularity_plugin_sdk::CursorKind;
use singularity_plugin_sdk::kernel::{
    GradientStop, HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape, ShdlWriter,
    UiTextAlign,
};

use crate::color::{Oklch, Rgb};
use crate::harmony::PaletteState;
use crate::hud::InspectorTab;
use crate::layout::{
    BottomLayout, REGION_BOARD_STRIP, REGION_RAMP_BASE, REGION_SHUFFLE, REGION_SLIDER_C,
    REGION_SLIDER_H, REGION_SLIDER_L, REGION_TAB_ADJUST, REGION_TAB_SHADES,
};
use crate::paint_helpers::{
    btn_hit, paint_centered_text, paint_circle, paint_h_gradient_rect, paint_mono_text,
    paint_rounded_rect, paint_rounded_rect_corners, paint_ui_text,
};
use crate::theme::StudioTheme;

struct SliderRow<'a> {
    region_id: u32,
    label: &'static str,
    stops: &'a [GradientStop],
    frac: f32,
    val_txt: String,
    track: [f32; 4],
}

/// Paints the segmented control, active inspector tab (`Adjust` or `Shades`), and bottom actions.
#[must_use]
pub(crate) fn paint_bottom_surface(
    state: &PaletteState,
    tab: InspectorTab,
    size: [f32; 2],
    theme: &StudioTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let layout = BottomLayout::compute(size);
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(14);

    paint_segmented_control(&mut shdl, &mut hits, layout.segmented_rect, tab, theme);
    match tab {
        InspectorTab::Adjust => paint_sliders(&mut shdl, &mut hits, state, &layout, theme),
        InspectorTab::Shades => {
            paint_tonal_capsule(&mut shdl, &mut hits, state, layout.ramp_rect, theme);
            paint_contrast_card(&mut shdl, state, layout.contrast_card, theme);
        }
    }
    paint_footer_actions(&mut shdl, &mut hits, &layout, theme);
    (shdl.finish(), hits)
}

fn paint_segmented_control(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    rect: [f32; 4],
    active: InspectorTab,
    theme: &StudioTheme,
) {
    paint_rounded_rect(shdl, rect, 8.0, theme.segmented_track, None);
    let half_w = (rect[2] - 4.0) * 0.5;
    let tabs = [
        (InspectorTab::Adjust, REGION_TAB_ADJUST, "Adjust"),
        (InspectorTab::Shades, REGION_TAB_SHADES, "Shades"),
    ];
    for (i, (tab, rid, label)) in tabs.into_iter().enumerate() {
        let tr = [
            rect[0] + 2.0 + (i as f32) * half_w,
            rect[1] + 2.0,
            half_w,
            rect[3] - 4.0,
        ];
        let is_active = tab == active;
        if is_active {
            paint_rounded_rect(shdl, tr, 6.5, theme.segmented_thumb, Some(theme.hairline));
        }
        let fg = if is_active {
            theme.text_primary
        } else {
            theme.text_muted
        };
        paint_centered_text(shdl, tr, label, 11.0, if is_active { 600 } else { 500 }, fg);
        hits.push(btn_hit(rid, tr, 6.5, label, theme));
    }
}

fn paint_sliders(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    state: &PaletteState,
    layout: &BottomLayout,
    theme: &StudioTheme,
) {
    let ok = state.active_color().to_oklch();
    let max_c = Oklch::max_chroma_for(ok.l, ok.h).max(0.08);
    let h_stops = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0, 360.0].map(|deg| GradientStop {
        offset: deg / 360.0,
        rgba: Oklch {
            l: 0.68,
            c: 0.19,
            h: deg,
        }
        .to_rgb_clamped()
        .to_rgba(255),
    });
    let c_stops = [0.0, 0.5, 1.0].map(|t| GradientStop {
        offset: t,
        rgba: Oklch {
            l: ok.l,
            c: max_c * t,
            h: ok.h,
        }
        .to_rgb_clamped()
        .to_rgba(255),
    });
    let l_stops = [0.05, 0.5, 0.96].map(|lv| GradientStop {
        offset: (lv - 0.05) / 0.91,
        rgba: Oklch {
            l: lv,
            c: ok.c * 0.75,
            h: ok.h,
        }
        .to_rgb_clamped()
        .to_rgba(255),
    });
    let rows = [
        SliderRow {
            region_id: REGION_SLIDER_H,
            label: "Hue",
            stops: &h_stops,
            frac: ok.h / 360.0,
            val_txt: format!("{:.0}°", ok.h),
            track: layout.tracks[0],
        },
        SliderRow {
            region_id: REGION_SLIDER_C,
            label: "Chroma",
            stops: &c_stops,
            frac: (ok.c / max_c).clamp(0.0, 1.0),
            val_txt: format!("{:.2}", ok.c),
            track: layout.tracks[1],
        },
        SliderRow {
            region_id: REGION_SLIDER_L,
            label: "Lightness",
            stops: &l_stops,
            frac: ((ok.l - 0.05) / 0.91).clamp(0.0, 1.0),
            val_txt: format!("{:.0}%", ok.l * 100.0),
            track: layout.tracks[2],
        },
    ];
    for row in &rows {
        paint_slider_row(shdl, hits, row, theme);
    }
}

fn paint_slider_row(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    row: &SliderRow<'_>,
    theme: &StudioTheme,
) {
    let tr = row.track;
    let label_y = tr[1] - 15.0;
    paint_ui_text(
        shdl,
        [tr[0], label_y],
        row.label,
        10.5,
        500,
        theme.text_muted,
        UiTextAlign::Left,
    );
    paint_mono_text(
        shdl,
        [tr[0] + tr[2], label_y],
        &row.val_txt,
        10.5,
        theme.text_primary,
        UiTextAlign::Right,
    );
    paint_h_gradient_rect(shdl, tr, 3.5, row.stops, Some(theme.hairline));
    let cy = tr[1] + tr[3] * 0.5;
    let tx = (tr[0] + tr[2] * row.frac.clamp(0.0, 1.0)).clamp(tr[0] + 6.0, tr[0] + tr[2] - 6.0);
    paint_circle(
        shdl,
        [tx, cy],
        7.5,
        [255, 255, 255, 255],
        Some(([0, 0, 0, 85], 1.2)),
    );
    let hit_r = [tr[0] - 4.0, cy - 12.0, tr[2] + 8.0, 24.0];
    hits.push(
        HitRegionBuilder::new(row.region_id, HitShape::Rect(hit_r))
            .role(HitRole::Interactive)
            .cursor(CursorKind::ResizeHorizontal)
            .semantics(HitSemantics {
                role: HitSemanticsRole::Slider,
                label: row.label.to_owned(),
                value: Some(row.val_txt.clone()),
                checked: None,
            }),
    );
}

fn paint_tonal_capsule(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    state: &PaletteState,
    rect: [f32; 4],
    theme: &StudioTheme,
) {
    const LABELS: [&str; 7] = ["100", "200", "300", "500", "600", "700", "900"];
    const R: f32 = 10.0;
    let ramp = state.tonal_ramp();
    let mut prev_x = rect[0];
    for (i, &c) in ramp.iter().enumerate() {
        let next_x = if i == 6 {
            rect[0] + rect[2]
        } else {
            (rect[0] + rect[2] * ((i + 1) as f32 / 7.0)).round()
        };
        let cr = [prev_x, rect[1], (next_x - prev_x).max(1.0), rect[3]];
        prev_x = next_x;
        let radii = match i {
            0 => [R, 0.0, 0.0, R],
            6 => [0.0, R, R, 0.0],
            _ => [0.0; 4],
        };
        let shown = state.cvd.simulate(c);
        paint_rounded_rect_corners(shdl, cr, radii, Some(shown.to_rgba(255)), None);
        paint_centered_text(shdl, cr, LABELS[i], 9.0, 600, shown.best_text_fg());
        hits.push(btn_hit(
            REGION_RAMP_BASE + i as u32,
            cr,
            0.0,
            &format!("Apply {} (double-click copy)", c.to_hex()),
            theme,
        ));
    }
    paint_rounded_rect_corners(shdl, rect, [R; 4], None, Some(theme.hairline));
}

fn paint_contrast_card(
    shdl: &mut ShdlWriter,
    state: &PaletteState,
    rect: [f32; 4],
    theme: &StudioTheme,
) {
    paint_rounded_rect(shdl, rect, 10.0, theme.group_bg, Some(theme.hairline));
    let active = state.active_color();
    let white_r = active.contrast_ratio(Rgb::new(255, 255, 255));
    let dark_r = active.contrast_ratio(Rgb::new(20, 20, 26));
    let (pair_idx, pair_r) = state.best_pair_contrast();
    let pair_col = state.swatches[pair_idx].color.to_rgba(255);
    let rows = [
        ("On White", white_r, None),
        ("On Dark", dark_r, None),
        (
            "Best Pair",
            pair_r,
            Some((pair_col, format!("#{}", pair_idx + 1))),
        ),
    ];
    let row_h = rect[3] / 3.0;
    for (i, (label, ratio, dot)) in rows.into_iter().enumerate() {
        let ry = rect[1] + (i as f32) * row_h;
        if i > 0 {
            shdl.fill_rect([rect[0] + 10.0, ry, rect[2] - 20.0, 1.0], theme.divider);
        }
        paint_contrast_row(
            shdl,
            [rect[0], ry, rect[2], row_h],
            label,
            ratio,
            dot,
            theme,
        );
    }
}

fn paint_contrast_row(
    shdl: &mut ShdlWriter,
    row: [f32; 4],
    label: &str,
    ratio: f32,
    dot: Option<([u8; 4], String)>,
    theme: &StudioTheme,
) {
    let [rx, ry, rw, rh] = row;
    let ty = ry + (rh - 10.0) * 0.5;
    let lx = rx + 12.0;
    paint_ui_text(
        shdl,
        [lx, ty],
        label,
        10.0,
        500,
        theme.text_primary,
        UiTextAlign::Left,
    );
    if let Some((col, tag)) = dot {
        let stroke = Some((theme.hairline, 0.8));
        paint_circle(shdl, [lx + 56.0, ry + rh * 0.5], 4.5, col, stroke);
        paint_ui_text(
            shdl,
            [lx + 65.0, ty],
            &tag,
            9.5,
            500,
            theme.text_muted,
            UiTextAlign::Left,
        );
    }
    let tone = if ratio >= 4.5 {
        theme.success
    } else if ratio >= 3.0 {
        theme.warning
    } else {
        theme.danger
    };
    let rx_mono = [rx + rw - 46.0, ty];
    paint_mono_text(
        shdl,
        rx_mono,
        &format!("{ratio:.1}:1"),
        10.0,
        theme.text_muted,
        UiTextAlign::Right,
    );
    let rx_grade = [rx + rw - 12.0, ty];
    paint_ui_text(
        shdl,
        rx_grade,
        Rgb::contrast_grade(ratio),
        9.5,
        700,
        tone,
        UiTextAlign::Right,
    );
}

fn paint_footer_actions(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    layout: &BottomLayout,
    theme: &StudioTheme,
) {
    let stops = [
        GradientStop {
            offset: 0.0,
            rgba: theme.accent_hover_top,
        },
        GradientStop {
            offset: 1.0,
            rgba: theme.accent_bot,
        },
    ];
    paint_h_gradient_rect(shdl, layout.gen_btn, 9.0, &stops, None);
    paint_centered_text(
        shdl,
        layout.gen_btn,
        "Generate",
        12.0,
        600,
        theme.text_on_accent,
    );
    hits.push(btn_hit(
        REGION_SHUFFLE,
        layout.gen_btn,
        9.0,
        "Generate harmony (Space)",
        theme,
    ));

    paint_rounded_rect(
        shdl,
        layout.board_btn,
        9.0,
        theme.control_bg,
        Some(theme.hairline),
    );
    paint_centered_text(
        shdl,
        layout.board_btn,
        "Add to Board",
        11.5,
        500,
        theme.text_primary,
    );
    hits.push(btn_hit(
        REGION_BOARD_STRIP,
        layout.board_btn,
        9.0,
        "Insert swatch strip on board",
        theme,
    ));
}
