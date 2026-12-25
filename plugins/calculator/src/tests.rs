use crate::expr::{self, EvalEnv};
use crate::json::format_f64;
use crate::state::{AngleUnit, CalcApp, CalcMode};
use crate::ui;

fn click_event(node_id: u32) -> String {
    format!(
        r#"{{"type":"ui","panel_id":"calculator","node_id":{node_id},"kind":{{"event":"clicked"}}}}"#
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
    app.mode = CalcMode::Scientific;
    app.angle = AngleUnit::Deg;
    app.handle_panel_event(&click_event(find_key_node('3')));
    app.handle_panel_event(&click_event(find_key_node('0')));
    app.handle_panel_event(&click_event(find_sci_node("sin")));
    assert_eq!(app.display, "0.5");

    // Switch to RAD and evaluate cos(pi).
    app.handle_panel_event(&click_event(ui::NODE_BTN_ANGLE));
    assert_eq!(app.angle, AngleUnit::Rad);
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
fn expression_evaluator_precedence_implicit_mul_and_errors() {
    let env = EvalEnv {
        angle: AngleUnit::Deg,
        ans: 10.0,
        mem: 2.5,
    };
    assert_eq!(format_f64(expr::eval("(12 + 8) * 3.5", env).unwrap()), "70");
    assert_eq!(format_f64(expr::eval("2(3 + 4)", env).unwrap()), "14");
    assert_eq!(format_f64(expr::eval("2^3^2", env).unwrap()), "512");
    assert_eq!(format_f64(expr::eval("5!", env).unwrap()), "120");
    assert_eq!(
        format_f64(expr::eval("sin(30) + cos(60)", env).unwrap()),
        "1"
    );
    assert_eq!(format_f64(expr::eval("ans * mem", env).unwrap()), "25");
    assert_eq!(format_f64(expr::eval("0.1 + 0.2", env).unwrap()), "0.3");
    assert!(expr::eval("1 / 0", env).is_err());
    assert!(expr::eval("tan(90)", env).is_err());
    assert!(expr::eval("sqrt(-4)", env).is_err());
    let deep = "(".repeat(40) + "1" + &")".repeat(40);
    assert!(expr::eval(&deep, env).is_err());
}

#[test]
fn text_changed_preserves_focus_submitted_evaluates_and_kv_roundtrips() {
    let mut app = CalcApp::new();
    let mount = app.handle_panel_event(r#"{"type":"mount","has_secret_slots":{}}"#);
    assert!(mount.contains(r#""op":"kv_get""#));
    assert!(mount.contains(r#""equal_columns":true"#));
    assert!(mount.contains(r#""align":"right""#));

    let typing = app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"text_changed","value":"(2+3)*4"}}"#,
    );
    assert_eq!(typing, "{}");

    let submitted = app.handle_panel_event(
        r#"{"type":"ui","panel_id":"calculator","node_id":20,"kind":{"event":"submitted","value":"(2+3)*4"}}"#,
    );
    assert!(submitted.contains(r#""text":"20""#));
    assert!(submitted.contains(r#""op":"kv_set""#));
    assert_eq!(app.display, "20");
    assert!(app.expr_draft.is_empty());

    let pin = app.handle_panel_event(&click_event(ui::NODE_BTN_PIN));
    assert!(pin.contains(r#""op":"commit_board_ops""#));
    assert!(pin.contains(r#""kind":"create_sticky_note""#));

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
}
