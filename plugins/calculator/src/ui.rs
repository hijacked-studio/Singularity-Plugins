//! Tier-4 `PluginUiTree` builder for the Calculator v2.1.0 floating HUD overlay.

use crate::json::{format_f64, push_escaped};
use crate::state::{AngleUnit, CalcApp, CalcMode};
pub(crate) use crate::ui_keys::{
    KEYPAD_ROWS, NODE_KEY_BASE, NODE_SCI_BASE, SCI_ROWS, keypad_key_for_node, sci_key_for_node,
    truncate_chars, truncate_utf8,
};

pub(crate) const NODE_ROOT: u32 = 1;
pub(crate) const NODE_TABS: u32 = 10;
pub(crate) const NODE_ANGLE_TABS: u32 = 11;
pub(crate) const NODE_BTN_COPY: u32 = 12;
pub(crate) const NODE_BTN_PIN: u32 = 13;
pub(crate) const NODE_EXPR_INPUT: u32 = 20;
pub(crate) const NODE_MEM_MC: u32 = 30;
pub(crate) const NODE_MEM_MR: u32 = 31;
pub(crate) const NODE_MEM_MP: u32 = 32;
pub(crate) const NODE_MEM_MM: u32 = 33;
pub(crate) const NODE_MEM_MS: u32 = 34;
pub(crate) const NODE_HISTORY_COLLAPSIBLE: u32 = 300;
pub(crate) const NODE_HISTORY_CLEAR: u32 = 301;
pub(crate) const NODE_HISTORY_ROW_BASE: u32 = 310;
pub(crate) const NODE_HISTORY_EDIT_BASE: u32 = 340;
pub(crate) const NODE_HISTORY_WRAP_BASE: u32 = 370;

struct LabelSpec<'a> {
    id: u32,
    text: &'a str,
    role: &'a str,
    font_size: Option<f32>,
    align: &'a str,
    truncate: bool,
}

pub(crate) fn build_tree(app: &CalcApp) -> String {
    let mut out = String::with_capacity(4096);
    out.push_str(r#"{"panel_id":"calculator","title":"Calculator""#);
    if app.display != "0" {
        let badge = truncate_utf8(&app.display, 24);
        out.push_str(r#","pill_badge":"#);
        push_escaped(&mut out, &badge);
    }
    out.push_str(&format!(
        r#","root":{{"id":{NODE_ROOT},"kind":{{"type":"column","spacing":6.0}},"children":["#
    ));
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
            &LabelSpec {
                id: 290,
                text: msg,
                role: if *is_err { "danger" } else { "caption" },
                font_size: None,
                align: "center",
                truncate: true,
            },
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
        r#"{"id":14,"kind":{"type":"card","variant":"well","padding":10.0,"spacing":4.0},"children":["#,
    );
    if app.mode == CalcMode::Scientific || app.has_memory {
        out.push_str(r#"{"id":15,"kind":{"type":"toolbar","spacing":4.0},"children":["#);
        if app.mode == CalcMode::Scientific {
            let angle_idx = usize::from(app.angle == AngleUnit::Rad);
            out.push_str(&format!(
                r#"{{"id":{NODE_ANGLE_TABS},"kind":{{"type":"tabs","items":["DEG","RAD"],"selected_index":{angle_idx}}}}}"#
            ));
            if app.has_memory {
                out.push(',');
            }
        }
        if app.has_memory {
            out.push_str(r#"{"id":17,"kind":{"type":"flex_spacer"}},"#);
            let mem_lbl = format!("M {}", format_f64(app.memory));
            out.push_str(r#"{"id":16,"kind":{"type":"badge","text":"#);
            push_escaped(out, &mem_lbl);
            out.push_str(r#","tone":"accent"}}"#);
        }
        out.push_str("]},");
    }
    let expr = if app.expr_line.is_empty() {
        " "
    } else {
        &app.expr_line
    };
    push_label(
        out,
        &LabelSpec {
            id: 18,
            text: expr,
            role: "muted",
            font_size: None,
            align: "right",
            truncate: true,
        },
    );
    out.push(',');
    let len = app.display.chars().count();
    let font_sz = if len > 18 {
        16.0
    } else if len > 14 {
        18.0
    } else if len > 10 {
        22.0
    } else {
        28.0
    };
    push_label(
        out,
        &LabelSpec {
            id: 19,
            text: &app.display,
            role: "title",
            font_size: Some(font_sz),
            align: "right",
            truncate: true,
        },
    );
    out.push_str("]}");
}

fn push_expr_input(out: &mut String, app: &CalcApp) {
    out.push_str(&format!(
        r#"{{"id":{NODE_EXPR_INPUT},"kind":{{"type":"text_input","value":"#
    ));
    push_escaped(out, &app.expr_draft);
    out.push_str(
        r#","placeholder":"Expression, e.g. 2^3^2 + log10(1000)","multiline":false,"submit_on_enter":true,"monospace":true}}"#,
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
        push_label(
            out,
            &LabelSpec {
                id: 302,
                text: "No calculations yet",
                role: "muted",
                font_size: None,
                align: "left",
                truncate: false,
            },
        );
    } else {
        out.push_str(
            r#"{"id":303,"kind":{"type":"scroll_area","stick_to_bottom":false,"max_height":112.0},"children":["#,
        );
        for (idx, entry) in app.history.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let full_tip = format!("{} = {}", entry.expr, entry.result);
            let short_expr = truncate_chars(&entry.expr, 20);
            let lbl = format!("{short_expr} = {}", entry.result);
            let wrap_id = NODE_HISTORY_WRAP_BASE + idx as u32;
            out.push_str(&format!(
                r#"{{"id":{wrap_id},"kind":{{"type":"row","spacing":4.0,"wrap":false}},"children":["#
            ));
            push_btn_flex(
                out,
                NODE_HISTORY_ROW_BASE + idx as u32,
                &lbl,
                "ghost",
                Some(&full_tip),
            );
            out.push(',');
            push_icon_btn(
                out,
                NODE_HISTORY_EDIT_BASE + idx as u32,
                "edit",
                "Load expression into input",
                None,
            );
            out.push_str("]}");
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

fn push_label(out: &mut String, spec: &LabelSpec<'_>) {
    let muted = if spec.role == "muted" {
        "true"
    } else {
        "false"
    };
    out.push_str(&format!(
        r#"{{"id":{},"kind":{{"type":"label","text":"#,
        spec.id
    ));
    push_escaped(out, spec.text);
    out.push_str(&format!(
        r#","muted":{muted},"role":"{}","align":"{}""#,
        spec.role, spec.align
    ));
    if let Some(sz) = spec.font_size {
        out.push_str(&format!(r#","font_size":{sz:.1}"#));
    }
    if spec.truncate {
        out.push_str(r#","truncate":true"#);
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

fn push_btn_flex(out: &mut String, id: u32, label: &str, variant: &str, tooltip: Option<&str>) {
    out.push_str(&format!(
        r#"{{"id":{id},"flex":1.0,"kind":{{"type":"button","label":"#
    ));
    push_escaped(out, label);
    out.push_str(&format!(r#","primary":false,"variant":"{variant}""#));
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
