//! Responsive `SHDL` v1 painting and hit-region layout for the main Calculator HUD surface.

use singularity_plugin_sdk::CursorKind;
use singularity_plugin_sdk::kernel::{
    HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape, SHDL_TEXT_FLAG_MONOSPACE,
    ShapedTextSpec, ShdlWriter, UiTextAlign,
};

use crate::hud_keys::{
    KeyDef, KeyStyle, MEM_KEYS, REGION_COPY, REGION_DEG_TOGGLE, REGION_KEY_BASE, REGION_MEM_BASE,
    REGION_PIN_STICKY, REGION_SCI_TOGGLE, SCI_COLS, SCI_KEYS, STD_COLS, STD_KEYS,
};
use crate::state::{CalcKey, CalcState};
use crate::theme::{CalcPalette, paint_gradient_rounded_rect, paint_rounded_rect, truncate_left};

/// Descriptor for a small rounded action chip with hit region.
pub(crate) struct ChipSpec<'a> {
    pub(crate) region_id: u32,
    pub(crate) rect: [f32; 4],
    pub(crate) label: &'a str,
    pub(crate) tooltip: &'a str,
    pub(crate) active: bool,
}

/// Renders the main calculator display, memory strip, and keypad as `SHDL` v1 + hit regions.
#[must_use]
pub(crate) fn paint_calculator_surface(
    calc: &CalcState,
    scientific: bool,
    size: [f32; 2],
    palette: &CalcPalette,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let w = size[0].max(120.0);
    let h = size[1].max(160.0);
    let pad = if h < 340.0 { 4.0 } else { 6.0 };
    let inner_w = (w - pad * 2.0).max(100.0);
    let display_h = (h * 0.25).clamp(76.0, 130.0);
    let mem_h = (h * 0.065).clamp(20.0, 26.0);
    let gap = if h < 340.0 { 5.0 } else { 7.0 };

    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(48);

    let disp_rect = [pad, pad, inner_w, display_h];
    paint_rounded_rect(
        &mut shdl,
        disp_rect,
        10.0,
        palette.display_bg,
        Some(palette.display_border),
    );
    paint_display_toolbar(&mut shdl, &mut hits, calc, scientific, disp_rect, palette);
    paint_display_readout(&mut shdl, calc, disp_rect, palette);

    let mem_y = pad + display_h + gap;
    paint_memory_bar(
        &mut shdl,
        &mut hits,
        calc,
        [pad, mem_y, inner_w, mem_h],
        palette,
    );
    let grid_y = mem_y + mem_h + gap;
    let (keys, cols) = if scientific {
        (SCI_KEYS, SCI_COLS)
    } else {
        (STD_KEYS, STD_COLS)
    };
    paint_keypad(
        &mut shdl,
        &mut hits,
        keys,
        cols,
        [pad, grid_y, inner_w, (h - grid_y - pad).max(96.0)],
        palette,
    );
    (shdl.finish(), hits)
}

fn paint_display_toolbar(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    calc: &CalcState,
    scientific: bool,
    rect: [f32; 4],
    palette: &CalcPalette,
) {
    let [x, y, w, _] = rect;
    if calc.memory != 0.0 && w >= 210.0 {
        let m_rect = [x + 52.0, y + 7.0, 20.0, 18.0];
        paint_rounded_rect(shdl, m_rect, 5.0, palette.chip_bg, None);
        paint_centered_text(shdl, m_rect, "M", 10.0, 700, palette.text_accent);
    }
    let mut put = |region_id, rect, label, tooltip, active| {
        let spec = ChipSpec {
            region_id,
            rect,
            label,
            tooltip,
            active,
        };
        paint_chip(shdl, hits, &spec, palette);
    };
    put(
        REGION_DEG_TOGGLE,
        [x + 8.0, y + 7.0, 40.0, 18.0],
        if calc.deg_mode { "DEG" } else { "RAD" },
        "Toggle degrees / radians",
        true,
    );
    let (pin_x, copy_x) = (x + w - 46.0, x + w - 88.0);
    let (sci_w, sci_label) = match (w >= 232.0, scientific) {
        (true, true) => (64.0, "Scientific"),
        (true, false) => (64.0, "Standard"),
        (false, true) => (34.0, "Sci"),
        (false, false) => (34.0, "Std"),
    };
    let sci_tip = if scientific {
        "Switch to Standard keypad"
    } else {
        "Switch to Scientific keypad"
    };
    put(
        REGION_SCI_TOGGLE,
        [copy_x - sci_w - 4.0, y + 7.0, sci_w, 18.0],
        sci_label,
        sci_tip,
        scientific,
    );
    put(
        REGION_COPY,
        [copy_x, y + 7.0, 38.0, 18.0],
        "Copy",
        "Copy result",
        false,
    );
    put(
        REGION_PIN_STICKY,
        [pin_x, y + 7.0, 38.0, 18.0],
        "Pin",
        "Pin as sticky note",
        false,
    );
}

fn paint_display_readout(
    shdl: &mut ShdlWriter,
    calc: &CalcState,
    rect: [f32; 4],
    palette: &CalcPalette,
) {
    let [x, y, w, h] = rect;
    let right_x = x + w - 10.0;
    let max_w = Some((w - 20.0).max(40.0));
    let mut mono = |pos_y: f32, text: &str, font_size: f32, weight: u16, color: [u8; 4]| {
        shdl.shaped_text(&ShapedTextSpec {
            pos: [right_x, pos_y],
            text,
            font_size,
            weight,
            flags: SHDL_TEXT_FLAG_MONOSPACE,
            font_asset: None,
            color,
            max_width: max_w,
            align: UiTextAlign::Right,
        });
    };
    let expr_raw = if calc.just_evaluated && !calc.last_expr.is_empty() {
        format!("{} =", calc.last_expr)
    } else {
        CalcState::pretty_text(&calc.expr)
    };
    let expr_str = truncate_left(&expr_raw, ((w - 20.0) / 7.2).max(12.0) as usize);
    mono(y + 26.0, &expr_str, 12.0, 400, palette.text_muted);
    let main_text = if calc.error.is_some() {
        "Error".to_owned()
    } else if !calc.expr.is_empty() && !calc.just_evaluated {
        CalcState::pretty_text(&calc.expr)
    } else {
        calc.display.clone()
    };
    let font_sz = match main_text.chars().count() {
        0..=10 => 28.0,
        11..=14 => 23.0,
        15..=19 => 19.0,
        _ => 15.0,
    };
    let shown = truncate_left(
        &main_text,
        ((w - 20.0) / (font_sz * 0.62)).max(8.0) as usize,
    );
    let main_y = y + 36.0 + ((h - 56.0) - font_sz).max(0.0) * 0.45;
    let main_color = if calc.error.is_some() {
        palette.text_danger
    } else {
        palette.text_primary
    };
    mono(main_y, &shown, font_sz, 700, main_color);
    let (footer, color) = match calc.error {
        Some(err) => (Some(err.to_owned()), palette.text_danger),
        None => (
            calc.live_preview().map(|p| format!("= {p}")),
            palette.text_accent,
        ),
    };
    if let Some(line) = footer {
        mono(y + h - 18.0, &line, 11.5, 500, color);
    }
}

pub(crate) fn paint_chip(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    spec: &ChipSpec<'_>,
    palette: &CalcPalette,
) {
    let (bg, fg, weight) = if spec.active {
        (palette.chip_active_bg, palette.text_accent, 700)
    } else {
        (palette.chip_bg, palette.text_muted, 600)
    };
    paint_rounded_rect(shdl, spec.rect, 5.0, bg, None);
    paint_centered_text(shdl, spec.rect, spec.label, 10.0, weight, fg);
    hits.push(btn_hit(
        spec.region_id,
        spec.rect,
        5.0,
        spec.tooltip,
        palette,
    ));
}

fn paint_centered_text(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    text: &str,
    font_size: f32,
    weight: u16,
    color: [u8; 4],
) {
    shdl.shaped_text(&ShapedTextSpec {
        pos: [
            rect[0] + rect[2] * 0.5,
            rect[1] + (rect[3] - font_size) * 0.5,
        ],
        text,
        font_size,
        weight,
        flags: 0,
        font_asset: None,
        color,
        max_width: Some((rect[2] - 4.0).max(16.0)),
        align: UiTextAlign::Center,
    });
}

fn paint_memory_bar(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    calc: &CalcState,
    rect: [f32; 4],
    palette: &CalcPalette,
) {
    let gap = 5.0;
    let count = MEM_KEYS.len();
    let btn_w = ((rect[2] - gap * ((count - 1) as f32)) / (count as f32)).max(24.0);
    for (i, &(label, tooltip, key)) in MEM_KEYS.iter().enumerate() {
        let bx = rect[0] + (i as f32) * (btn_w + gap);
        let br = [bx, rect[1], btn_w, rect[3]];
        let active = matches!(key, CalcKey::MemRecall | CalcKey::MemClear) && calc.memory != 0.0;
        let bg = if active {
            palette.chip_active_bg
        } else {
            palette.chip_bg
        };
        paint_rounded_rect(shdl, br, 6.0, bg, None);
        let fg = if active {
            palette.text_accent
        } else {
            palette.text_muted
        };
        paint_centered_text(shdl, br, label, 10.5, 600, fg);
        hits.push(btn_hit(
            REGION_MEM_BASE + i as u32,
            br,
            6.0,
            tooltip,
            palette,
        ));
    }
}

fn paint_keypad(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    keys: &[KeyDef],
    cols: usize,
    rect: [f32; 4],
    palette: &CalcPalette,
) {
    let rows = keys.len().div_ceil(cols).max(1);
    let gap = 5.0;
    let kw = ((rect[2] - gap * ((cols - 1) as f32)) / (cols as f32)).max(24.0);
    let kh = ((rect[3] - gap * ((rows - 1) as f32)) / (rows as f32)).max(16.0);
    let radius = (kw.min(kh) * 0.2).clamp(6.0, 10.0);
    for (i, def) in keys.iter().enumerate() {
        let kx = rect[0] + ((i % cols) as f32) * (kw + gap);
        let ky = rect[1] + ((i / cols) as f32) * (kh + gap);
        let kr = [kx, ky, kw, kh];
        let fg = match def.style {
            KeyStyle::Equals => {
                paint_gradient_rounded_rect(
                    shdl,
                    kr,
                    radius,
                    palette.key_eq_top,
                    palette.key_eq_bot,
                );
                palette.text_on_accent
            }
            KeyStyle::Num => {
                paint_rounded_rect(
                    shdl,
                    kr,
                    radius,
                    palette.key_num,
                    Some(palette.key_num_border),
                );
                palette.text_primary
            }
            KeyStyle::Op => {
                paint_rounded_rect(shdl, kr, radius, palette.key_op, None);
                palette.text_accent
            }
            KeyStyle::Clear => {
                paint_rounded_rect(shdl, kr, radius, palette.key_clear, None);
                palette.text_danger
            }
            KeyStyle::Fn => {
                paint_rounded_rect(shdl, kr, radius, palette.key_fn, None);
                palette.text_muted
            }
        };
        let font_sz = if def.label.chars().count() >= 3 {
            (kh * 0.30).clamp(10.5, 13.0)
        } else if matches!(def.style, KeyStyle::Op | KeyStyle::Equals) {
            (kh * 0.44).clamp(14.0, 20.0)
        } else {
            (kh * 0.38).clamp(12.5, 17.0)
        };
        let weight = if matches!(def.style, KeyStyle::Num | KeyStyle::Equals) {
            600
        } else {
            500
        };
        paint_centered_text(shdl, kr, def.label, font_sz, weight, fg);
        hits.push(btn_hit(
            REGION_KEY_BASE + i as u32,
            kr,
            radius,
            def.tooltip,
            palette,
        ));
    }
}

pub(crate) fn btn_hit(
    region_id: u32,
    rect: [f32; 4],
    radius: f32,
    tooltip: &str,
    palette: &CalcPalette,
) -> HitRegionBuilder {
    let shape = if radius > 0.1 {
        HitShape::RoundedRect { rect, radius }
    } else {
        HitShape::Rect(rect)
    };
    HitRegionBuilder::new(region_id, shape)
        .role(HitRole::Interactive)
        .cursor(CursorKind::Pointer)
        .hover_tint(palette.hover_tint)
        .active_tint(palette.active_tint)
        .tooltip(tooltip)
        .semantics(HitSemantics::labeled(HitSemanticsRole::Button, tooltip))
}
