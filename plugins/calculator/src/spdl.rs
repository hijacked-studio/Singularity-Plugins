//! Binary `SPDL` v1 DisplayList encoder matching `crates/plugin-api/src/display_list/` byte-for-byte.

use crate::arena::BufWriter;
use crate::calc::{BUTTONS, CalcState};

const SPDL_MAGIC: u32 = 0x5350_444C;
const SPDL_VERSION: u16 = 1;
const HEADER_BYTES: u16 = 16;

const TAG_CARD: u8 = 0x01;
const TAG_TEXT: u8 = 0x03;

const TOK_CANVAS_BG: u16 = 0;
const TOK_ELEMENT_BG: u16 = 1;
const TOK_ELEMENT_TEXT: u16 = 2;
const TOK_UI_ACCENT: u16 = 3;
const TOK_UI_BORDER: u16 = 4;
const TOK_UI_ICON: u16 = 5;
const TOK_ELEMENT_HIGHLIGHT: u16 = 6;

const ALIGN_CENTER: u8 = 1;
const ALIGN_RIGHT: u8 = 2;

const CURSOR_POINTER: u8 = 1;

const MAX_STRINGS: usize = 2048;

struct CardSpec {
    rect: [f32; 4],
    radius: f32,
    border_w: f32,
    has_shadow: bool,
    fill_tok: u16,
    border_tok: u16,
}

struct TextPrimSpec<'a> {
    rect: [f32; 4],
    font_size: f32,
    align: u8,
    weight: u16,
    flags: u16,
    color_tok: u16,
    text: &'a str,
}

struct GridLayout {
    pad: f32,
    grid_top: f32,
    cell_w: f32,
    cell_h: f32,
    gap: f32,
    btn_font: f32,
}

struct DisplayLayout {
    w: f32,
    h: f32,
    pad: f32,
    disp_h: f32,
}

pub(crate) fn encode_calculator_spdl<const N: usize>(
    state: &CalcState,
    width: f32,
    height: f32,
    out: &mut BufWriter<N>,
) {
    let w = if width.is_finite() && width >= 120.0 {
        width
    } else {
        260.0
    };
    let h = if height.is_finite() && height >= 160.0 {
        height
    } else {
        360.0
    };
    let mut strings = BufWriter::<MAX_STRINGS>::new();
    let has_expr = !state.expr_str().is_empty();
    let prim_count: u16 = 43 + u16::from(has_expr);
    write_spdl_header(out, w, h, prim_count, 20);

    let pad = 12.0_f32;
    let disp_h = (h * 0.22).clamp(58.0, 88.0);
    let disp = DisplayLayout { w, h, pad, disp_h };
    write_display_well(out, &mut strings, state, &disp);

    let grid_top = pad + disp_h + 10.0;
    let grid_h = (h - grid_top - pad).max(40.0);
    let grid_w = (w - pad * 2.0).max(40.0);
    let gap = 6.0_f32;
    let cell_w = ((grid_w - gap * 3.0) / 4.0).max(8.0);
    let cell_h = ((grid_h - gap * 4.0) / 5.0).max(8.0);
    let grid = GridLayout {
        pad,
        grid_top,
        cell_w,
        cell_h,
        gap,
        btn_font: (cell_h * 0.40).clamp(12.0, 20.0),
    };
    write_keypad(out, &mut strings, &grid);

    let str_bytes = strings.as_slice();
    out.push_u32_le(str_bytes.len() as u32);
    out.push_bytes(str_bytes);
}

fn write_spdl_header<const N: usize>(
    out: &mut BufWriter<N>,
    w: f32,
    h: f32,
    prim_count: u16,
    hit_count: u16,
) {
    out.push_u32_le(SPDL_MAGIC);
    out.push_u16_le(SPDL_VERSION);
    out.push_u16_le(prim_count);
    out.push_u16_le(hit_count);
    out.push_u16_le(HEADER_BYTES);
    out.push_u32_le(0);

    // Mandatory 48-byte ImposterCard (LOD threshold: 32px)
    write_card_body(
        out,
        &CardSpec {
            rect: [0.0, 0.0, w, h],
            radius: 14.0,
            border_w: 1.5,
            has_shadow: true,
            fill_tok: TOK_ELEMENT_BG,
            border_tok: TOK_UI_BORDER,
        },
    );
    out.push_f32_le(32.0);
}

fn write_display_well<const N: usize, const S: usize>(
    out: &mut BufWriter<N>,
    strings: &mut BufWriter<S>,
    state: &CalcState,
    layout: &DisplayLayout,
) {
    let DisplayLayout { w, h, pad, disp_h } = *layout;
    let has_expr = !state.expr_str().is_empty();
    write_card_prim(
        out,
        &CardSpec {
            rect: [0.0, 0.0, w, h],
            radius: 14.0,
            border_w: 1.5,
            has_shadow: true,
            fill_tok: TOK_ELEMENT_BG,
            border_tok: TOK_UI_BORDER,
        },
    );
    write_card_prim(
        out,
        &CardSpec {
            rect: [pad, pad, (w - pad * 2.0).max(20.0), disp_h],
            radius: 10.0,
            border_w: 1.0,
            has_shadow: false,
            fill_tok: TOK_CANVAS_BG,
            border_tok: TOK_UI_BORDER,
        },
    );
    if has_expr {
        write_text_prim(
            out,
            strings,
            &TextPrimSpec {
                rect: [
                    pad + 10.0,
                    pad + 8.0,
                    (w - pad * 2.0 - 20.0).max(12.0),
                    18.0,
                ],
                font_size: 12.0,
                align: ALIGN_RIGHT,
                weight: 400,
                flags: 4,
                color_tok: TOK_UI_ICON,
                text: state.expr_str(),
            },
        );
    }
    let disp_len = state.display_str().len();
    let base_font = (disp_h * 0.42).clamp(20.0, 34.0);
    let main_font = if disp_len > 12 {
        (base_font * 0.66).max(15.0)
    } else if disp_len > 8 {
        (base_font * 0.80).max(18.0)
    } else {
        base_font
    };
    let main_y = pad
        + if has_expr {
            disp_h * 0.40
        } else {
            disp_h * 0.24
        };
    write_text_prim(
        out,
        strings,
        &TextPrimSpec {
            rect: [
                pad + 10.0,
                main_y,
                (w - pad * 2.0 - 20.0).max(12.0),
                (disp_h * 0.56).max(20.0),
            ],
            font_size: main_font,
            align: ALIGN_RIGHT,
            weight: 700,
            flags: 0,
            color_tok: TOK_ELEMENT_TEXT,
            text: state.display_str(),
        },
    );
}

fn write_keypad<const N: usize, const S: usize>(
    out: &mut BufWriter<N>,
    strings: &mut BufWriter<S>,
    grid: &GridLayout,
) {
    let mut idx = 0usize;
    // BOUNDED: idx increments strictly to BUTTONS.len() (20).
    while idx < BUTTONS.len() {
        let btn = BUTTONS[idx];
        let bx = grid.pad + (idx % 4) as f32 * (grid.cell_w + grid.gap);
        let by = grid.grid_top + (idx / 4) as f32 * (grid.cell_h + grid.gap);
        let is_equals = btn.key == b'=';
        let is_func = matches!(btn.key, b'C' | b'S' | b'%');
        let (fill_tok, border_tok, color_tok) = if is_equals {
            (TOK_UI_ACCENT, TOK_UI_ACCENT, TOK_CANVAS_BG)
        } else if btn.accent {
            (TOK_ELEMENT_HIGHLIGHT, TOK_UI_ACCENT, TOK_UI_ACCENT)
        } else if is_func {
            (TOK_ELEMENT_HIGHLIGHT, TOK_UI_BORDER, TOK_ELEMENT_TEXT)
        } else {
            (TOK_CANVAS_BG, TOK_UI_BORDER, TOK_ELEMENT_TEXT)
        };
        write_card_prim(
            out,
            &CardSpec {
                rect: [bx, by, grid.cell_w, grid.cell_h],
                radius: 8.0,
                border_w: 1.0,
                has_shadow: false,
                fill_tok,
                border_tok,
            },
        );
        write_text_prim(
            out,
            strings,
            &TextPrimSpec {
                rect: [bx + 2.0, by, (grid.cell_w - 4.0).max(4.0), grid.cell_h],
                font_size: grid.btn_font,
                align: ALIGN_CENTER,
                weight: 600,
                flags: 0,
                color_tok,
                text: btn.label,
            },
        );
        idx += 1;
    }

    idx = 0;
    // BOUNDED: idx increments strictly to BUTTONS.len() (20).
    while idx < BUTTONS.len() {
        let btn = BUTTONS[idx];
        let bx = grid.pad + (idx % 4) as f32 * (grid.cell_w + grid.gap);
        let by = grid.grid_top + (idx / 4) as f32 * (grid.cell_h + grid.gap);
        let off = strings.as_slice().len() as u32;
        strings.push_str(btn.tooltip);
        let len = btn.tooltip.len() as u32;
        out.push_u32_le(btn.region_id);
        write_rect(out, [bx, by, grid.cell_w, grid.cell_h]);
        out.push_u8(CURSOR_POINTER);
        out.push_u8(36);
        out.push_u16_le(0);
        out.push_u32_le(off);
        out.push_u32_le(len);
        idx += 1;
    }
}

fn write_card_prim<const N: usize>(out: &mut BufWriter<N>, spec: &CardSpec) {
    out.push_u8(TAG_CARD);
    out.push_u8(0);
    out.push_u16_le(0);
    write_card_body(out, spec);
}

fn write_card_body<const N: usize>(out: &mut BufWriter<N>, spec: &CardSpec) {
    write_rect(out, spec.rect);
    out.push_f32_le(spec.radius);
    out.push_f32_le(spec.border_w);
    out.push_u8(0);
    out.push_u8(u8::from(spec.has_shadow));
    out.push_u16_le(0);
    write_token_color(out, spec.fill_tok);
    write_token_color(out, spec.border_tok);
}

fn write_text_prim<const N: usize, const S: usize>(
    out: &mut BufWriter<N>,
    strings: &mut BufWriter<S>,
    spec: &TextPrimSpec<'_>,
) {
    let off = strings.as_slice().len() as u32;
    strings.push_str(spec.text);
    let len = spec.text.len() as u32;
    out.push_u8(TAG_TEXT);
    out.push_u8(0);
    out.push_u16_le(spec.flags);
    write_rect(out, spec.rect);
    out.push_f32_le(spec.font_size);
    out.push_u8(spec.align);
    out.push_u8(0);
    out.push_u16_le(spec.weight);
    write_token_color(out, spec.color_tok);
    out.push_u32_le(off);
    out.push_u32_le(len);
}

fn write_rect<const N: usize>(out: &mut BufWriter<N>, rect: [f32; 4]) {
    out.push_f32_le(rect[0]);
    out.push_f32_le(rect[1]);
    out.push_f32_le(rect[2]);
    out.push_f32_le(rect[3]);
}

fn write_token_color<const N: usize>(out: &mut BufWriter<N>, token: u16) {
    let [lo, hi] = token.to_le_bytes();
    out.push_bytes(&[1, lo, hi, 0, 0, 0, 0, 0]);
}
