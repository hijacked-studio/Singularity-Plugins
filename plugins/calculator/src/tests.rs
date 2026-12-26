use std::collections::HashSet;

use crate::expr::{self, EvalEnv};
use crate::json::format_f64;
use crate::state::{AngleUnit, CalcApp, CalcMode};
use crate::ui;

fn click_event(node_id: u32) -> String {
    format!(
        r#"{{"type":"ui","panel_id":"calculator","node_id":{node_id},"kind":{{"event":"clicked"}}}}"#
    )
}

fn select_event(node_id: u32, index: u32) -> String {
    format!(
        r#"{{"type":"ui","panel_id":"calculator","node_id":{node_id},"kind":{{"event":"selected","index":{index}}}}}"#
    )
}

fn find_key_node(key: char) -> u32 {
    for idx in 0..20u32 {
        if ui::keypad_key_for_node(ui::NODE_KEY_BASE + idx) == Some(key) {
            return ui::NODE_KEY_BASE + idx;
        }
    }
    0
}

fn find_sci_node(key: &str) -> u32 {
    for idx in 0..15u32 {
        if ui::sci_key_for_node(ui::NODE_SCI_BASE + idx) == Some(key) {
            return ui::NODE_SCI_BASE + idx;
        }
    }
    0
}

#[test]
fn standard_arithmetic_ce_ac_and_div_by_zero() {
    let mut app = CalcApp::new();
    for ch in ['7', '+', '5', '='] {
        app.apply_key(ch);
    }
    assert_eq!(app.display, "12");
    assert_eq!(app.expr_line, "7 + 5 =");
    assert_eq!(app.history.len(), 1);

    // CE clears only the current entry while keeping pending op.
    app.apply_key('1');
    app.apply_key('0');
    app.apply_key('+');
    app.apply_key('9');
    assert_eq!(app.clear_label(), "CE");
    app.apply_key('C');
    assert_eq!(app.display, "0");
    assert_eq!(app.pending_op, Some('+'));
    app.apply_key('4');
    app.apply_key('=');
    assert_eq!(app.display, "14");

    // AC resets everything.
    assert_eq!(app.clear_label(), "AC");
    app.apply_key('C');
    assert_eq!(app.display, "0");
    assert!(app.expr_line.is_empty());

    // Division by zero surfaces an error cleanly.
    for ch in ['9', '/', '0', '='] {
        app.apply_key(ch);
    }
    assert_eq!(app.display, "Error");
    assert!(app.status.is_some());
}

#[test]
fn scientific_trig_deg_rad_and_memory() {
    let mut app = CalcApp::new();
    assert_eq!(app.angle, AngleUnit::Rad);
    app.mode = CalcMode::Scientific;
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 0));
    assert_eq!(app.angle, AngleUnit::Deg);
    app.handle_panel_event(&click_event(find_key_node('3')));
    app.handle_panel_event(&click_event(find_key_node('0')));
    app.handle_panel_event(&click_event(find_sci_node("sin")));
    assert_eq!(app.display, "0.5");

    // Switch to RAD via 2-option tabs and verify auto-recalculation of sin(30), then cos(pi).
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 1));
    assert_eq!(app.angle, AngleUnit::Rad);
    assert_ne!(app.display, "0.5");
    app.handle_panel_event(&click_event(find_sci_node("pi")));
    app.handle_panel_event(&click_event(find_sci_node("cos")));
    assert_eq!(app.display, "-1");

    // Memory MS -> M+ -> MR -> MC.
    app.handle_panel_event(&click_event(ui::NODE_MEM_MS));
    assert!(app.has_memory);
    app.handle_panel_event(&click_event(find_key_node('5')));
    app.handle_panel_event(&click_event(ui::NODE_MEM_MP));
    assert_eq!(format_f64(app.memory), "4");
    app.handle_panel_event(&click_event(find_key_node('9')));
    app.handle_panel_event(&click_event(ui::NODE_MEM_MR));
    assert_eq!(app.display, "4");
    app.handle_panel_event(&click_event(ui::NODE_MEM_MC));
    assert!(!app.has_memory);
}

#[test]
fn angle_switch_auto_recalculates_expression_and_recovers_errors() {
    let expr = "((2^3^2 + -2^2 - sqrt(16) * 2.5e1) / (sin(pi / 2) + cos(0))) / (ln(e^3) * log10(1000) + abs(-5 - 3))";
    let mut app = CalcApp::new();
    app.mode = CalcMode::Scientific;
    // Defaults to RAD -> exact 12, and DEG/RAD switch remains in its own toolbar row.
    let eval_out = app.handle_panel_event(&format!(
        r#"{{"type":"ui","panel_id":"calculator","node_id":20,"kind":{{"event":"submitted","value":"{expr}"}}}}"#
    ));
    assert_eq!(app.display, "12");
    assert_eq!(app.history.len(), 1);
    assert!(
        eval_out
            .contains(r#""id":11,"kind":{"type":"tabs","items":["DEG","RAD"],"selected_index":1}"#)
    );
    assert!(eval_out.contains(r#""id":15,"kind":{"type":"toolbar","spacing":4.0},"children":[{"id":11,"kind":{"type":"tabs","items":["DEG","RAD"],"selected_index":1}}]},"#));

    // Switch RAD -> DEG: auto-recalculates in place without duplicating history.
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 0));
    assert_eq!(app.display, "23.3596618293");
    assert_eq!(app.history.len(), 1);
    assert_eq!(app.history[0].result, "23.3596618293");

    // Switch DEG -> RAD: immediately returns to 12.
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 1));
    assert_eq!(app.display, "12");
    assert_eq!(app.history.len(), 1);

    // Error in DEG (tan(90)) recovers cleanly when switching to RAD.
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 0));
    app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"submitted","value":"tan(90)"}}"#,
    );
    assert_eq!(app.display, "Error");
    assert!(app.status.is_some());
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 1));
    assert_ne!(app.display, "Error");
    assert!(app.status.is_none());

    // Mid-entry digits are not clobbered by toggling DEG/RAD.
    app.handle_panel_event(&click_event(find_key_node('4')));
    app.handle_panel_event(&click_event(find_key_node('5')));
    app.handle_panel_event(&select_event(ui::NODE_ANGLE_TABS, 0));
    assert_eq!(app.display, "45");
}

#[test]
fn complex_scientific_torture_expression_rad_and_deg() {
    let expr = "((2^3^2 + -2^2 - sqrt(16) * 2.5e1) / (sin(pi / 2) + cos(0))) / (ln(e^3) * log10(1000) + abs(-5 - 3))";
    let rad_env = EvalEnv {
        angle: AngleUnit::Rad,
        ans: 0.0,
        mem: 0.0,
    };
    assert_eq!(format_f64(expr::eval(expr, rad_env).unwrap()), "12");

    let deg_env = EvalEnv {
        angle: AngleUnit::Deg,
        ans: 0.0,
        mem: 0.0,
    };
    let deg_val = expr::eval(expr, deg_env).unwrap();
    assert!((deg_val - 23.359_661_963_9).abs() < 1e-6);
}

#[test]
fn expression_evaluator_precedence_and_operators() {
    let deg = EvalEnv {
        angle: AngleUnit::Deg,
        ans: 10.0,
        mem: 2.5,
    };
    let rad = EvalEnv {
        angle: AngleUnit::Rad,
        ans: 10.0,
        mem: 2.5,
    };
    let cases = [
        ("(12 + 8) * 3.5", deg, "70"),
        ("2(3 + 4)", deg, "14"),
        ("2^3^2", deg, "512"),
        ("2**3**2", deg, "512"),
        ("-2^2", deg, "-4"),
        ("(-2)^2", deg, "4"),
        ("2^-3", deg, "0.125"),
        ("5!", deg, "120"),
        ("sin(30) + cos(60)", deg, "1"),
        ("sin(30°)", rad, "0.5"),
        ("sin(30°)", deg, "0.5"),
        ("ans * mem", deg, "25"),
        ("0.1 + 0.2", deg, "0.3"),
        ("2e / e", deg, "2"),
        ("ln(2e^3 / 2)", deg, "3"),
        ("2exp(0)", deg, "2"),
        ("50% + 25%", deg, "0.75"),
        ("200 * 15%", deg, "30"),
        ("10 % 3", deg, "1"),
        ("10 mod 3", deg, "1"),
        ("(5)² + 2³", deg, "33"),
        ("((((((1 + 2))))))", deg, "3"),
    ];
    for (src, env, expected) in cases {
        assert_eq!(format_f64(expr::eval(src, env).unwrap()), expected, "{src}");
    }
}

#[test]
fn expression_evaluator_scientific_functions_and_errors() {
    let deg = EvalEnv {
        angle: AngleUnit::Deg,
        ans: 10.0,
        mem: 2.5,
    };
    let cases = [
        ("log10(1000)", "3"),
        ("log2(1024)", "10"),
        ("log(8, 2)", "3"),
        ("cbrt(-27)", "-3"),
        ("pow(2, 10)", "1024"),
        ("hypot(3, 4)", "5"),
        ("min(9, 2, 7)", "2"),
        ("max(9, 2, 7)", "9"),
        ("ncr(5, 2)", "10"),
        ("npr(5, 2)", "20"),
        ("gcd(12, 18)", "6"),
        ("lcm(12, 18)", "36"),
        ("round(3.14159, 2)", "3.14"),
        ("clamp(15, 0, 10)", "10"),
        ("deg(pi)", "180"),
        ("phi - (1 + sqrt(5)) / 2", "0"),
    ];
    for (src, expected) in cases {
        assert_eq!(format_f64(expr::eval(src, deg).unwrap()), expected, "{src}");
    }
    let bad = ["1 / 0", "0^-1", "tan(90)", "sqrt(-4)", "2 3", "1,000"];
    for src in bad {
        assert!(expr::eval(src, deg).is_err(), "{src}");
    }
    let deep = "(".repeat(40) + "1" + &")".repeat(40);
    assert!(expr::eval(&deep, deg).is_err());
}

#[test]
fn sci_parens_keypad_builds_and_evaluates_expression() {
    let mut app = CalcApp::new();
    app.mode = CalcMode::Scientific;
    app.handle_panel_event(&click_event(find_sci_node("(")));
    app.handle_panel_event(&click_event(find_key_node('2')));
    app.handle_panel_event(&click_event(find_key_node('+')));
    app.handle_panel_event(&click_event(find_key_node('3')));
    app.handle_panel_event(&click_event(find_sci_node(")")));
    app.handle_panel_event(&click_event(find_key_node('*')));
    app.handle_panel_event(&click_event(find_key_node('4')));
    app.handle_panel_event(&click_event(find_key_node('=')));
    assert_eq!(app.display, "20");
    assert!(app.expr_draft.is_empty());

    // Prefix number before '(' triggers implicit multiplication: 2(3+4) = 14.
    app.handle_panel_event(&click_event(find_key_node('2')));
    app.handle_panel_event(&click_event(find_sci_node("(")));
    app.handle_panel_event(&click_event(find_key_node('3')));
    app.handle_panel_event(&click_event(find_key_node('+')));
    app.handle_panel_event(&click_event(find_key_node('4')));
    app.handle_panel_event(&click_event(find_sci_node(")")));
    app.handle_panel_event(&click_event(find_key_node('=')));
    assert_eq!(app.display, "14");
}

#[test]
fn text_changed_preserves_focus_and_submitted_clears_error() {
    let mut app = CalcApp::new();
    let mount = app.handle_panel_event(r#"{"type":"mount","has_secret_slots":{}}"#);
    assert!(mount.contains(r#""op":"kv_get""#));
    assert!(mount.contains(r#""equal_columns":true"#));
    assert!(mount.contains(r#""monospace":true"#));

    let err_out = app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"submitted","value":"1/0"}}"#,
    );
    assert!(err_out.contains("Division by zero"));
    assert!(app.status.is_some());

    let typing = app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"text_changed","value":"(2+3)*4"}}"#,
    );
    assert_eq!(typing, "{}");

    let submitted = app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"submitted","value":"(2+3)*4"}}"#,
    );
    assert!(submitted.contains(r#""text":"20""#));
    assert!(submitted.contains(r#""pill_badge":"20""#));
    assert!(submitted.contains(r#""op":"kv_set""#));
    assert_eq!(app.display, "20");
    assert!(app.status.is_none());
    assert!(app.expr_draft.is_empty());

    let pin = app.handle_panel_event(&click_event(ui::NODE_BTN_PIN));
    assert!(pin.contains(r#""op":"commit_board_ops""#));
    assert!(pin.contains(r#""kind":"create_sticky_note""#));
}

#[test]
fn kv_restore_and_string_aware_json_extract() {
    let mut restored = CalcApp::new();
    restored.restore_from_kv(
        r#"{"mode":"scientific","angle":"rad","display":"42","expr_line":"6 * 7 =","last_ans":42,"memory":3,"has_memory":true,"history":[{"expr":"6 * 7","result":"42"}]}"#,
    );
    assert_eq!(restored.mode, CalcMode::Scientific);
    assert_eq!(restored.angle, AngleUnit::Rad);
    assert_eq!(restored.display, "42");
    assert!(restored.has_memory);
    assert_eq!(restored.history.len(), 1);
}

#[test]
fn ui_tree_has_unique_node_ids_in_scientific_mode() {
    let mut app = CalcApp::new();
    app.mode = CalcMode::Scientific;
    app.has_memory = true;
    app.memory = 5.0;
    app.history_open = true;
    app.expr_draft = "log10(1000)".to_owned();
    app.handle_panel_event(&click_event(find_key_node('=')));
    let tree = ui::build_tree(&app);
    let mut ids = HashSet::new();
    let mut rest = tree.as_str();
    while let Some(pos) = rest.find(r#""id":"#) {
        let after = &rest[pos + 5..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        let id: u32 = digits.parse().unwrap();
        assert!(ids.insert(id), "duplicate UI node id {id}");
        rest = after;
    }
    assert!(!ids.is_empty());
    // Verify emitted JSON has balanced braces and brackets outside strings.
    let mut stack = Vec::new();
    let mut in_str = false;
    let mut esc = false;
    for ch in tree.chars() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' | '[' => stack.push(ch),
            '}' => assert_eq!(stack.pop(), Some('{')),
            ']' => assert_eq!(stack.pop(), Some('[')),
            _ => {}
        }
    }
    assert!(!in_str && stack.is_empty(), "unbalanced JSON: {stack:?}");
}

#[test]
fn history_caps_at_twenty_and_recalls_entry() {
    let mut app = CalcApp::new();
    for i in 1..=25u32 {
        app.expr_draft = format!("{i} + 1");
        app.handle_panel_event(&click_event(find_key_node('=')));
    }
    assert_eq!(app.history.len(), 20);
    assert_eq!(app.history[0].result, "26");

    app.handle_panel_event(&click_event(ui::NODE_HISTORY_ROW_BASE + 1));
    assert_eq!(app.display, "25");

    app.handle_panel_event(&click_event(ui::NODE_HISTORY_EDIT_BASE + 1));
    assert_eq!(app.expr_draft, "24 + 1");
}
