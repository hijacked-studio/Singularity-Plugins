//! Tier-4 `PluginUiTree` builder for the Calculator v2.0.0 floating HUD overlay.

use crate::json::{format_f64, push_escaped};
use crate::state::{AngleUnit, CalcApp, CalcMode};

pub(crate) const NODE_ROOT: u32 = 1;
pub(crate) const NODE_TABS: u32 = 10;
pub(crate) const NODE_BTN_ANGLE: u32 = 11;
pub(crate) const NODE_BTN_COPY: u32 = 12;
pub(crate) const NODE_BTN_PIN: u32 = 13;
pub(crate) const NODE_EXPR_INPUT: u32 = 20;
pub(crate) const NODE_MEM_MC: u32 = 30;
pub(crate) const NODE_MEM_MR: u32 = 31;
pub(crate) const NODE_MEM_MP: u32 = 32;
pub(crate) const NODE_MEM_MM: u32 = 33;
pub(crate) const NODE_MEM_MS: u32 = 34;
pub(crate) const NODE_SCI_BASE: u32 = 100;
pub(crate) const NODE_KEY_BASE: u32 = 200;
pub(crate) const NODE_HISTORY_COLLAPSIBLE: u32 = 300;
pub(crate) const NODE_HISTORY_CLEAR: u32 = 301;
pub(crate) const NODE_HISTORY_ROW_BASE: u32 = 310;

struct SciButton {
    label: &'static str,
    key: &'static str,
    tooltip: &'static str,
}

struct KeypadButton {
    label: &'static str,
    key: char,
    tooltip: &'static str,
}

const fn sci(label: &'static str, key: &'static str, tooltip: &'static str) -> SciButton {
    SciButton {
        label,
        key,
        tooltip,
    }
}

const fn key_btn(label: &'static str, key: char, tooltip: &'static str) -> KeypadButton {
    KeypadButton {
        label,
        key,
        tooltip,
    }
}

const SCI_ROWS: [[SciButton; 5]; 3] = [
    [
        sci("sin", "sin", "Sine"),
        sci("cos", "cos", "Cosine"),
        sci("tan", "tan", "Tangent"),
        sci("π", "pi", "Pi constant"),
        sci("e", "e", "Euler's constant"),
    ],
    [
        sci("√", "sqrt", "Square root"),
        sci("x²", "sq", "Square"),
        sci("xʸ", "pow", "Power"),
        sci("1/x", "inv", "Reciprocal"),
        sci("|x|", "abs", "Absolute value"),
    ],
    [
        sci("ln", "ln", "Natural log"),
        sci("log", "log", "Log base 10"),
        sci("n!", "fact", "Factorial"),
        sci("(", "(", "Open parenthesis"),
        sci(")", ")", "Close parenthesis"),
    ],
];

const KEYPAD_ROWS: [[KeypadButton; 4]; 5] = [
    [
        key_btn("AC", 'C', "Clear"),
        key_btn("±", 'S', "Toggle sign"),
        key_btn("%", '%', "Percent"),
        key_btn("÷", '/', "Divide"),
    ],
    [
        key_btn("7", '7', "7"),
        key_btn("8", '8', "8"),
        key_btn("9", '9', "9"),
        key_btn("×", '*', "Multiply"),
    ],
    [
        key_btn("4", '4', "4"),
        key_btn("5", '5', "5"),
        key_btn("6", '6', "6"),
        key_btn("−", '-', "Subtract"),
    ],
    [
        key_btn("1", '1', "1"),
        key_btn("2", '2', "2"),
        key_btn("3", '3', "3"),
        key_btn("+", '+', "Add"),
    ],
    [
        key_btn("0", '0', "0"),
        key_btn(".", '.', "Decimal point"),
        key_btn("⌫", 'B', "Backspace"),
        key_btn("=", '=', "Evaluate"),
    ],
];

pub(crate) fn sci_key_for_node(node_id: u32) -> Option<&'static str> {
    let idx = node_id.checked_sub(NODE_SCI_BASE)? as usize;
    Some(SCI_ROWS.get(idx / 5)?.get(idx % 5)?.key)
}

pub(crate) fn keypad_key_for_node(node_id: u32) -> Option<char> {
    let idx = node_id.checked_sub(NODE_KEY_BASE)? as usize;
    Some(KEYPAD_ROWS.get(idx / 4)?.get(idx % 4)?.key)
}

pub(crate) fn build_tree(app: &CalcApp) -> String {
    let mut out = String::with_capacity(4096);
    out.push_str(r#"{"panel_id":"calculator","title":"Calculator","root":{"id":"#);
    out.push_str(&NODE_ROOT.to_string());
    out.push_str(r#","kind":{"type":"column","spacing":6.0},"children":["#);
    push_top_toolbar(&mut out, app);
    out.push(',');
    push_display_card(&mut out, app);
    out.push(',');
    push_expr_input(&mut out, app);
    out.push(',');
    push_memory_row(&mut out, app);
    if app.mode == CalcMode::Scientific {
        push_sci_rows(&mut out);
    }
    push_keypad_rows(&mut out, app);
    if let Some((msg, is_err)) = app.status.as_ref() {
        out.push(',');
        push_label(
            &mut out,
            290,
            msg,
            if *is_err { "danger" } else { "caption" },
            None,
            "center",
        );
    }
    out.push(',');
    push_history_section(&mut out, app);
    out.push_str("]}}");
    out
}

fn push_top_toolbar(out: &mut String, app: &CalcApp) {
    let tab_idx = usize::from(app.mode == CalcMode::Scientific);
    out.push_str(&format!(
        r#"{{"id":2,"kind":{{"type":"toolbar","spacing":4.0}},"children":[{{"id":{NODE_TABS},"kind":{{"type":"tabs","items":["Standard","Scientific"],"selected_index":{tab_idx}}}}},{{"id":3,"kind":{{"type":"flex_spacer"}}}}"#
    ));
    if app.mode == CalcMode::Scientific {
        let lbl = match app.angle {
            AngleUnit::Deg => "DEG",
            AngleUnit::Rad => "RAD",
        };
        out.push(',');
        push_btn(
            out,
            NODE_BTN_ANGLE,
            lbl,
            "ghost",
            false,
            Some("Toggle Degrees / Radians"),
        );
    }
    out.push(',');
    push_icon_btn(
        out,
        NODE_BTN_COPY,
        "copy",
        "Copy result",
        Some(&app.display),
    );
    out.push(',');
    push_icon_btn(out, NODE_BTN_PIN, "pin", "Pin result to canvas", None);
    out.push_str("]}");
}

fn push_display_card(out: &mut String, app: &CalcApp) {
    out.push_str(
        r#"{"id":14,"kind":{"type":"card","variant":"well","padding":10.0,"spacing":2.0},"children":["#,
    );
    out.push_str(r#"{"id":15,"kind":{"type":"toolbar","spacing":4.0},"children":["#);
    if app.has_memory {
        let mem_lbl = format!("M {}", format_f64(app.memory));
        out.push_str(r#"{"id":16,"kind":{"type":"badge","text":"#);
        push_escaped(out, &mem_lbl);
        out.push_str(r#","tone":"accent"}},"#);
    }
    out.push_str(r#"{"id":17,"kind":{"type":"flex_spacer"}},"#);
    let expr = if app.expr_line.is_empty() {
        " "
    } else {
        &app.expr_line
    };
    push_label(out, 18, expr, "muted", None, "right");
    out.push_str("]},");
    let len = app.display.chars().count();
    let font_sz = if len > 14 {
        18.0
    } else if len > 10 {
        22.0
    } else {
        28.0
    };
    push_label(out, 19, &app.display, "title", Some(font_sz), "right");
    out.push_str("]}");
}

fn push_expr_input(out: &mut String, app: &CalcApp) {
    out.push_str(&format!(
        r#"{{"id":{NODE_EXPR_INPUT},"kind":{{"type":"text_input","value":"#
    ));
    push_escaped(out, &app.expr_draft);
    out.push_str(
        r#","placeholder":"Expression, e.g. (12 + 8) * 3.5","multiline":false,"submit_on_enter":true}}"#,
    );
}

fn push_memory_row(out: &mut String, app: &CalcApp) {
    let mem_items = [
        (NODE_MEM_MC, "MC", "Memory clear", !app.has_memory),
        (NODE_MEM_MR, "MR", "Memory recall", !app.has_memory),
        (NODE_MEM_MP, "M+", "Memory add", false),
        (NODE_MEM_MM, "M−", "Memory subtract", false),
        (NODE_MEM_MS, "MS", "Memory store", false),
    ];
    out.push_str(
        r#"{"id":29,"kind":{"type":"row","spacing":4.0,"wrap":false,"equal_columns":true,"item_height":24.0},"children":["#,
    );
    for (idx, (id, lbl, tip, disabled)) in mem_items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        push_btn(out, *id, lbl, "ghost", *disabled, Some(tip));
    }
    out.push_str("]}");
}

fn push_sci_rows(out: &mut String) {
    for (r, row) in SCI_ROWS.iter().enumerate() {
        out.push_str(&format!(
            r#",{{"id":{},"kind":{{"type":"row","spacing":4.0,"wrap":false,"equal_columns":true,"item_height":30.0}},"children":["#,
            90 + r
        ));
        for (c, btn) in row.iter().enumerate() {
            if c > 0 {
                out.push(',');
            }
            let id = NODE_SCI_BASE + (r * 5 + c) as u32;
            push_btn(out, id, btn.label, "secondary", false, Some(btn.tooltip));
        }
        out.push_str("]}");
    }
}

fn push_keypad_rows(out: &mut String, app: &CalcApp) {
    for (r, row) in KEYPAD_ROWS.iter().enumerate() {
        out.push_str(&format!(
            r#",{{"id":{},"kind":{{"type":"row","spacing":5.0,"wrap":false,"equal_columns":true,"item_height":36.0}},"children":["#,
            190 + r
        ));
        for (c, btn) in row.iter().enumerate() {
            if c > 0 {
                out.push(',');
            }
            let id = NODE_KEY_BASE + (r * 4 + c) as u32;
            let text = if btn.key == 'C' {
                app.clear_label()
            } else {
                btn.label
            };
            let variant = if btn.key == '=' || app.pending_op == Some(btn.key) {
                "primary"
            } else if matches!(btn.key, 'C' | 'S' | '%') {
                "ghost"
            } else {
                "secondary"
            };
            push_btn(out, id, text, variant, false, Some(btn.tooltip));
        }
        out.push_str("]}");
    }
}

fn push_history_section(out: &mut String, app: &CalcApp) {
    let badge = app.history.len().to_string();
    let expanded = if app.history_open { "true" } else { "false" };
    out.push_str(&format!(
        r#"{{"id":{NODE_HISTORY_COLLAPSIBLE},"kind":{{"type":"collapsible","title":"History","expanded":{expanded},"badge":"{badge}"}},"children":["#
    ));
    if app.history.is_empty() {
        push_label(out, 302, "No calculations yet", "muted", None, "left");
    } else {
        out.push_str(
            r#"{"id":303,"kind":{"type":"scroll_area","stick_to_bottom":false,"max_height":112.0},"children":["#,
        );
        for (idx, entry) in app.history.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let lbl = format!("{} = {}", entry.expr, entry.result);
            push_btn(
                out,
                NODE_HISTORY_ROW_BASE + idx as u32,
                &lbl,
                "ghost",
                false,
                Some("Click to recall result"),
            );
        }
        out.push_str("]},");
        push_btn(
            out,
            NODE_HISTORY_CLEAR,
            "Clear History",
            "ghost",
            false,
            None,
        );
    }
    out.push_str("]}");
}

fn push_label(
    out: &mut String,
    id: u32,
    text: &str,
    role: &str,
    font_size: Option<f32>,
    align: &str,
) {
    let muted = if role == "muted" { "true" } else { "false" };
    out.push_str(&format!(r#"{{"id":{id},"kind":{{"type":"label","text":"#));
    push_escaped(out, text);
    out.push_str(&format!(
        r#","muted":{muted},"role":"{role}","align":"{align}""#
    ));
    if let Some(sz) = font_size {
        out.push_str(&format!(r#","font_size":{sz:.1}"#));
    }
    out.push_str("}}");
}

fn push_btn(
    out: &mut String,
    id: u32,
    label: &str,
    variant: &str,
    disabled: bool,
    tooltip: Option<&str>,
) {
    let primary = if variant == "primary" {
        "true"
    } else {
        "false"
    };
    let dis = if disabled { "true" } else { "false" };
    out.push_str(&format!(r#"{{"id":{id},"kind":{{"type":"button","label":"#));
    push_escaped(out, label);
    out.push_str(&format!(
        r#","primary":{primary},"variant":"{variant}","disabled":{dis}"#
    ));
    if let Some(tip) = tooltip {
        out.push_str(r#","tooltip":"#);
        push_escaped(out, tip);
    }
    out.push_str("}}");
}

fn push_icon_btn(out: &mut String, id: u32, icon: &str, tooltip: &str, copy_text: Option<&str>) {
    out.push_str(&format!(
        r#"{{"id":{id},"kind":{{"type":"icon_button","icon":"{icon}","tooltip":"#
    ));
    push_escaped(out, tooltip);
    out.push_str(r#","variant":"ghost""#);
    if let Some(text) = copy_text {
        out.push_str(r#","copy_text":"#);
        push_escaped(out, text);
    }
    out.push_str("}}");
}
