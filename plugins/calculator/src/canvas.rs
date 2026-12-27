//! Pure Flyweight canvas element renderer (`SPDL` v1) and event handler.

use singularity_plugin_sdk::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DisplayListBuilder, ElementEventResultBuilder,
    HitRegionPrim, ImposterPrim, TEXT_FLAG_MONOSPACE, TEXT_FLAG_NO_WRAP, TextAlign, TextPrim,
    TextVAlign, ThemeToken, json_extract_str, json_extract_str_unescaped, json_extract_u32,
};

use crate::state::{CalcKey, CalcState};
use crate::theme::truncate_left;

const REGION_HUD_OPEN: u32 = 99;
const COLS: usize = 4;
const ROWS: usize = 5;

#[derive(Debug, Clone, Copy)]
struct CanvasKeyDef {
    label: &'static str,
    key: CalcKey,
    accent: bool,
}

const fn ck(label: &'static str, key: CalcKey, accent: bool) -> CanvasKeyDef {
    CanvasKeyDef { label, key, accent }
}

const CANVAS_KEYS: &[CanvasKeyDef] = &[
    ck("C", CalcKey::Clear, false),
    ck("(", CalcKey::LParen, false),
    ck(")", CalcKey::RParen, false),
    ck("⌫", CalcKey::Backspace, false),
    ck("7", CalcKey::Digit('7'), false),
    ck("8", CalcKey::Digit('8'), false),
    ck("9", CalcKey::Digit('9'), false),
    ck("÷", CalcKey::Div, false),
    ck("4", CalcKey::Digit('4'), false),
    ck("5", CalcKey::Digit('5'), false),
    ck("6", CalcKey::Digit('6'), false),
    ck("×", CalcKey::Mul, false),
    ck("1", CalcKey::Digit('1'), false),
    ck("2", CalcKey::Digit('2'), false),
    ck("3", CalcKey::Digit('3'), false),
    ck("−", CalcKey::Sub, false),
    ck("0", CalcKey::Digit('0'), false),
    ck(".", CalcKey::Dot, false),
    ck("=", CalcKey::Equals, true),
    ck("+", CalcKey::Add, false),
];

/// Renders a persisted canvas calculator card into binary `SPDL` v1.
#[must_use]
pub(crate) fn render_canvas_element(state_json: &[u8], width: f32, height: f32) -> Vec<u8> {
    let state_str = std::str::from_utf8(state_json).unwrap_or("{}");
    let calc = CalcState::from_element_state_json(state_str);
    let w = width.max(180.0);
    let h = height.max(220.0);
    let pad = 10.0;
    let inner_w = w - pad * 2.0;
    let disp_h = (h * 0.25).clamp(58.0, 86.0);
    let bg = ColorSpec::Theme(ThemeToken::ElementBg);
    let border = ColorSpec::Theme(ThemeToken::UiBorder);

    let mut dl = DisplayListBuilder::new();
    dl.imposter_prim(&ImposterPrim {
        rect: [0.0, 0.0, w, h],
        corner_radius: 12.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: bg,
        border,
        lod_min_screen_px: 32.0,
    })
    .card_prim(&CardPrim {
        rect: [0.0, 0.0, w, h],
        corner_radius: 12.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: true,
        fill: bg,
        border,
        lod_min_px: 0,
    });
    paint_canvas_display(&mut dl, &calc, state_str, [pad, pad, inner_w, disp_h]);
    let grid_y = pad + disp_h + 8.0;
    paint_canvas_keypad(
        &mut dl,
        [pad, grid_y, inner_w, (h - grid_y - pad).max(120.0)],
    );
    dl.finish()
}

fn paint_canvas_display(
    dl: &mut DisplayListBuilder,
    calc: &CalcState,
    state_str: &str,
    rect: [f32; 4],
) {
    let [x, y, w, h] = rect;
    let border = ColorSpec::Theme(ThemeToken::UiBorder);
    dl.card_prim(&CardPrim {
        rect,
        corner_radius: 8.0,
        border_width: 1.0,
        border_style: BorderStyle::Solid,
        has_shadow: false,
        fill: ColorSpec::Theme(ThemeToken::CanvasBg),
        border,
        lod_min_px: 16,
    });
    paint_hud_open_chip(dl, [x + 6.0, y + 6.0, 42.0, 18.0]);
    let shown = if !calc.expr.is_empty() && !calc.just_evaluated {
        truncate_left(&CalcState::pretty_text(&calc.expr), 16)
    } else {
        truncate_left(&calc.display, 14)
    };
    let err_label = json_extract_str(state_str, "error");
    let color = if err_label.is_some() {
        ColorSpec::Rgba([255, 130, 145, 255])
    } else {
        ColorSpec::Theme(ThemeToken::ElementText)
    };
    dl.text_with_flags(
        &TextPrim {
            rect: [x + 8.0, y + 26.0, w - 16.0, h - 32.0],
            font_size: 21.0,
            align: TextAlign::Right,
            valign: TextVAlign::Bottom,
            weight: 700,
            italic: false,
            color,
            value: err_label.unwrap_or(&shown),
            lod_min_px: 12,
        },
        TEXT_FLAG_MONOSPACE | TEXT_FLAG_NO_WRAP,
    );
    if !calc.expr.is_empty() && calc.just_evaluated {
        dl.text_with_flags(
            &TextPrim {
                rect: [x + 54.0, y + 6.0, w - 62.0, 18.0],
                font_size: 10.5,
                align: TextAlign::Right,
                valign: TextVAlign::Center,
                weight: 400,
                italic: false,
                color: ColorSpec::Rgba([144, 144, 148, 255]),
                value: &truncate_left(&CalcState::pretty_text(&calc.expr), 14),
                lod_min_px: 20,
            },
            TEXT_FLAG_MONOSPACE | TEXT_FLAG_NO_WRAP,
        );
    }
}

fn paint_hud_open_chip(dl: &mut DisplayListBuilder, hud_rect: [f32; 4]) {
    dl.card_prim(&CardPrim {
        rect: hud_rect,
        corner_radius: 4.0,
        border_width: 0.0,
        border_style: BorderStyle::Solid,
        has_shadow: false,
        fill: ColorSpec::Theme(ThemeToken::UiAccent),
        border: ColorSpec::Theme(ThemeToken::UiBorder),
        lod_min_px: 20,
    })
    .text_with_flags(
        &TextPrim {
            rect: hud_rect,
            font_size: 10.0,
            align: TextAlign::Center,
            valign: TextVAlign::Center,
            weight: 700,
            italic: false,
            color: ColorSpec::Rgba([255, 255, 255, 255]),
            value: "HUD",
            lod_min_px: 20,
        },
        TEXT_FLAG_NO_WRAP,
    )
    .hit_region_prim(&HitRegionPrim {
        region_id: REGION_HUD_OPEN,
        rect: hud_rect,
        cursor: CursorKind::Pointer,
        hover_alpha: 28,
        flags: 0,
        tooltip: Some("Open Calculator HUD"),
    });
}

fn paint_canvas_keypad(dl: &mut DisplayListBuilder, rect: [f32; 4]) {
    let [x, y, w, h] = rect;
    let gap = 5.0;
    let kw = ((w - gap * ((COLS - 1) as f32)) / (COLS as f32)).max(24.0);
    let kh = ((h - gap * ((ROWS - 1) as f32)) / (ROWS as f32)).max(24.0);
    let border = ColorSpec::Theme(ThemeToken::UiBorder);
    let screen_bg = ColorSpec::Theme(ThemeToken::CanvasBg);
    let fg = ColorSpec::Theme(ThemeToken::ElementText);
    let accent = ColorSpec::Theme(ThemeToken::UiAccent);
    for (i, def) in CANVAS_KEYS.iter().enumerate() {
        let kr = [
            x + ((i % COLS) as f32) * (kw + gap),
            y + ((i / COLS) as f32) * (kh + gap),
            kw,
            kh,
        ];
        let (fill, text_color) = if def.accent {
            (accent, ColorSpec::Rgba([255, 255, 255, 255]))
        } else {
            (screen_bg, fg)
        };
        dl.card_prim(&CardPrim {
            rect: kr,
            corner_radius: 7.0,
            border_width: 1.0,
            border_style: BorderStyle::Solid,
            has_shadow: false,
            fill,
            border,
            lod_min_px: 20,
        })
        .text_with_flags(
            &TextPrim {
                rect: kr,
                font_size: 15.0,
                align: TextAlign::Center,
                valign: TextVAlign::Center,
                weight: 600,
                italic: false,
                color: text_color,
                value: def.label,
                lod_min_px: 20,
            },
            TEXT_FLAG_NO_WRAP,
        )
        .hit_region_prim(&HitRegionPrim {
            region_id: (i as u32) + 1,
            rect: kr,
            cursor: CursorKind::Pointer,
            hover_alpha: 24,
            flags: 0,
            tooltip: None,
        });
    }
}

/// Processes canvas element clicks and key presses atomically with Undo metadata + port output.
#[must_use]
pub(crate) fn handle_canvas_event(state_json: &[u8], event_json: &[u8]) -> Vec<u8> {
    let state_str = std::str::from_utf8(state_json).unwrap_or("{}");
    let ev_str = std::str::from_utf8(event_json).unwrap_or("{}");
    let kind = json_extract_str(ev_str, "type").unwrap_or("");
    let mut calc = CalcState::from_element_state_json(state_str);
    let key = match kind {
        "click" => {
            let Some(rid) = json_extract_u32(ev_str, "region_id") else {
                return br#"{"handled":false}"#.to_vec();
            };
            if rid == REGION_HUD_OPEN {
                let mut res = ElementEventResultBuilder::handled(true);
                res.open_panel("main");
                return res.finish();
            }
            let Some(def) = rid.checked_sub(1).and_then(|i| CANVAS_KEYS.get(i as usize)) else {
                return br#"{"handled":false}"#.to_vec();
            };
            def.key
        }
        "key_down" => {
            let raw_key = json_extract_str_unescaped(ev_str, "key").unwrap_or_default();
            let Some(k) = element_key_to_calc_key(&raw_key) else {
                return br#"{"handled":false}"#.to_vec();
            };
            k
        }
        _ => return br#"{"handled":false}"#.to_vec(),
    };
    calc.press_key(key);
    let new_state = calc.export_element_state_json();
    let searchable = format!("Calculator {}", calc.display);
    let mut res = ElementEventResultBuilder::handled(true);
    res.undo_label("Calculate")
        .new_state_raw(&new_state)
        .fallback("Calculator", &calc.display, &searchable, None);
    if let Some(num) = calc.active_number() {
        res.port_output_raw("result", &num.to_string());
    }
    res.finish()
}

fn element_key_to_calc_key(key: &str) -> Option<CalcKey> {
    match key {
        "Enter" | "=" => Some(CalcKey::Equals),
        "Backspace" => Some(CalcKey::Backspace),
        "Escape" | "Delete" => Some(CalcKey::Clear),
        s if s.chars().count() == 1 => match s.chars().next()? {
            d @ '0'..='9' => Some(CalcKey::Digit(d)),
            '.' => Some(CalcKey::Dot),
            '+' => Some(CalcKey::Add),
            '-' | '−' => Some(CalcKey::Sub),
            '*' | '×' => Some(CalcKey::Mul),
            '/' | '÷' => Some(CalcKey::Div),
            '(' => Some(CalcKey::LParen),
            ')' => Some(CalcKey::RParen),
            _ => None,
        },
        _ => None,
    }
}
