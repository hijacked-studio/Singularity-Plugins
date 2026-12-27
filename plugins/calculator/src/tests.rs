use singularity_plugin_sdk::DISPLAY_LIST_MAGIC;
use singularity_plugin_sdk::kernel::{SHDL_MAGIC, SHFE_MAGIC};

use crate::canvas::{handle_canvas_event, render_canvas_element};
use crate::expr::{EvalError, eval_expr, eval_preview, format_number};
use crate::hud::HudState;
use crate::hud_keys::region_to_key;
use crate::state::{CalcKey, CalcState};

fn press_seq(calc: &mut CalcState, keys: &[CalcKey]) {
    for &k in keys {
        calc.press_key(k);
    }
}

#[test]
fn expr_precedence_implicit_mul_postfix_and_power() {
    assert_eq!(eval_expr("2+3*4", 0.0, true), Ok(14.0));
    assert_eq!(eval_expr("2(3+4)", 0.0, true), Ok(14.0));
    assert_eq!(eval_expr("(1+2)(3+4)", 0.0, true), Ok(21.0));
    assert_eq!(eval_expr("2^3^2", 0.0, true), Ok(512.0));
    assert_eq!(eval_expr("-2^2", 0.0, true), Ok(-4.0));
    assert_eq!(eval_expr("50%", 0.0, true), Ok(0.5));
    assert_eq!(eval_expr("5!", 0.0, true), Ok(120.0));
    assert_eq!(eval_expr("0!", 0.0, true), Ok(1.0));
    assert_eq!(eval_expr("6×7÷2−1", 0.0, true), Ok(20.0));
    assert_eq!(eval_expr("ans*2", 21.0, true), Ok(42.0));
}

#[test]
fn expr_scientific_deg_rad_constants_and_formatting() {
    let sin30 = eval_expr("sin(30)", 0.0, true).expect("sin 30");
    assert!((sin30 - 0.5).abs() < 1e-12);
    assert_eq!(eval_expr("cos(90)", 0.0, true), Ok(0.0));
    assert_eq!(eval_expr("tan(90)", 0.0, true), Err(EvalError::Domain));
    let pi_rad = eval_expr("sin(pi/2)", 0.0, false).expect("sin pi/2");
    assert!((pi_rad - 1.0).abs() < 1e-12);
    assert_eq!(eval_expr("log(1000)", 0.0, true), Ok(3.0));
    assert_eq!(eval_expr("sqrt(81)", 0.0, true), Ok(9.0));
    assert_eq!(format_number(0.1 + 0.2), "0.3");
    assert_eq!(format_number(-0.0), "0");
    assert_eq!(format_number(1e13), "1e13");
    assert_eq!(format_number(1e-8), "1e-8");
    assert_eq!(
        eval_preview("sin(30", 0.0, true)
            .map(format_number)
            .as_deref(),
        Some("0.5")
    );
}

#[test]
fn expr_errors_and_deep_recursion_are_guarded() {
    assert_eq!(eval_expr("", 0.0, true), Err(EvalError::Empty));
    assert_eq!(eval_expr("1/0", 0.0, true), Err(EvalError::DivByZero));
    assert_eq!(eval_expr("sqrt(-1)", 0.0, true), Err(EvalError::Domain));
    assert_eq!(eval_expr("171!", 0.0, true), Err(EvalError::Overflow));
    assert_eq!(eval_expr("(-1)^0.5", 0.0, true), Err(EvalError::Domain));
    let deep = format!("{}1{}", "(".repeat(40), ")".repeat(40));
    assert_eq!(eval_expr(&deep, 0.0, true), Err(EvalError::Syntax));
}

#[test]
fn state_memory_tape_recall_and_cap() {
    let mut calc = CalcState::default();
    let seq = [
        CalcKey::Digit('7'),
        CalcKey::Add,
        CalcKey::Digit('5'),
        CalcKey::Equals,
    ];
    press_seq(&mut calc, &seq);
    assert_eq!(calc.display, "12");
    assert_eq!(calc.tape.len(), 1);
    calc.press_key(CalcKey::MemAdd);
    assert_eq!(calc.memory, 12.0);
    calc.press_key(CalcKey::Clear);
    calc.press_key(CalcKey::MemRecall);
    assert_eq!(calc.expr, "12");
    calc.press_key(CalcKey::MemSub);
    assert_eq!(calc.memory, 0.0);

    for i in 0..70 {
        calc.expr = format!("{i}+1");
        calc.just_evaluated = false;
        calc.press_key(CalcKey::Equals);
    }
    assert_eq!(calc.tape.len(), 64);
    assert_eq!(calc.tape[0].result, "70");
    calc.recall_tape(0);
    assert_eq!(calc.display, "70");
}

#[test]
fn hud_mount_batch_pointer_keyboard_clipboard_and_header_actions() {
    let mut hud = HudState::default();
    let mount = hud.handle_panel_event(
        "main",
        br#"{"type":"mount","plugin_id":"dev.singularity.calculator","is_dark":true,"panel_size":[320,470]}"#,
    );
    assert_eq!(&mount[0..4], &SHFE_MAGIC.to_le_bytes());
    assert_eq!(hud.runtime_plugin_id, "dev.singularity.calculator");

    let batch = hud.handle_panel_event(
        "main",
        br#"{"type":"batch","events":[{"type":"pointer_down","surface_id":1,"region_id":104,"button":"primary"},{"type":"pointer_up","surface_id":1,"region_id":104,"button":"primary"},{"type":"key_down","key":"+","text":"+"},{"type":"key_down","key":"3","text":"3"},{"type":"key_down","key":"Enter"}]}"#,
    );
    assert_eq!(&batch[0..4], &SHFE_MAGIC.to_le_bytes());
    assert_eq!(hud.calc.display, "10");
    assert_eq!(region_to_key(104, false), Some(CalcKey::Digit('7')));

    let down = br#"{"type":"pointer_down","surface_id":1,"region_id":104,"button":"primary"}"#;
    let up = br#"{"type":"pointer_up","surface_id":1,"region_id":104,"button":"primary"}"#;
    let _ = hud.handle_panel_event("main", down);
    let _ = hud.handle_panel_event("main", br#"{"type":"pointer_cancel"}"#);
    assert_eq!(hud.handle_panel_event("main", up), br#"{}"#);
    assert_eq!(hud.calc.display, "10");

    // Copy action returns clipboard_write host request without mutating scene.
    let copy_msg = br#"{"type":"clipboard_action","action":"copy"}"#;
    let copy_out = hud.handle_panel_event("main", copy_msg);
    let copy_s = std::str::from_utf8(&copy_out).expect("utf8");
    assert!(copy_s.contains(r#""op":"clipboard_write""#));
    assert!(copy_s.contains(r#""text":"10""#));
}

#[test]
fn hud_header_actions_auto_resize_sci_preserve_tape_height_and_drop_card() {
    let mut hud = HudState::default();
    let _ = hud.handle_panel_event(
        "main",
        br#"{"type":"mount","plugin_id":"dev.singularity.calculator","is_dark":true,"panel_size":[320,436]}"#,
    );
    let scene_json = |shfe: &[u8]| -> String {
        let len = u32::from_le_bytes(shfe[8..12].try_into().expect("len")) as usize;
        std::str::from_utf8(&shfe[16..16 + len])
            .expect("utf8")
            .to_owned()
    };
    let host_reqs = |shfe: &[u8]| -> String {
        let json = scene_json(shfe);
        let idx = json.find(r#""host_requests""#).expect("host_requests");
        json[idx..].to_owned()
    };
    let toggle_sci = |hud: &mut HudState| -> Vec<u8> {
        let _ = hud.handle_panel_event(
            "main",
            br#"{"type":"pointer_down","surface_id":1,"region_id":303,"button":"primary"}"#,
        );
        hud.handle_panel_event(
            "main",
            br#"{"type":"pointer_up","surface_id":1,"region_id":303,"button":"primary"}"#,
        )
    };

    let sci = toggle_sci(&mut hud);
    assert!(hud.scientific);
    assert_eq!(&sci[0..4], &SHFE_MAGIC.to_le_bytes());
    assert!(!scene_json(&sci).contains(r#""id":901"#));
    let sci_reqs = host_reqs(&sci);
    assert!(sci_reqs.contains(r#""op":"resize_panel""#));
    assert!(sci_reqs.contains(r#""width":414"#));
    assert!(sci_reqs.contains(r#""height":580"#));

    let tape = hud.handle_panel_event(
        "main",
        br#"{"type":"header_action_clicked","action_id":902}"#,
    );
    assert!(hud.show_tape);
    assert_eq!(&tape[0..4], &SHFE_MAGIC.to_le_bytes());
    assert_eq!(u16::from_le_bytes([tape[6], tape[7]]), 2);
    let tape_reqs = host_reqs(&tape);
    assert!(tape_reqs.contains(r#""op":"resize_panel""#));
    assert!(!tape_reqs.contains(r#""height""#));

    let std_back = toggle_sci(&mut hud);
    assert!(!hud.scientific);
    let std_reqs = host_reqs(&std_back);
    assert!(std_reqs.contains(r#""width":520"#));
    assert!(std_reqs.contains(r#""height":520"#));

    let drop = hud.handle_panel_event(
        "main",
        br#"{"type":"header_action_clicked","action_id":903}"#,
    );
    let drop_s = std::str::from_utf8(&drop).expect("utf8");
    assert!(drop_s.contains("dev.singularity.calculator"));
    assert!(drop_s.contains(r#""kind":"create_plugin_element""#));

    let dl = hud.render_drawlist_pull(1, 320.0, 436.0);
    assert_eq!(&dl[0..4], &SHDL_MAGIC.to_le_bytes());
}

fn parse_hit_rect(line: &str) -> Option<(u32, [f32; 4])> {
    let id_idx = line.find(r#""region_id":"#)?;
    let id_rest = &line[id_idx + 12..];
    let id_end = id_rest.find([',', '}'])?;
    let id = id_rest[..id_end].parse::<u32>().ok()?;
    let rect_idx = line.find(r#""rect":["#)?;
    let rest = &line[rect_idx + 8..];
    let end = rest.find(']')?;
    let nums: Vec<f32> = rest[..end]
        .split(',')
        .map(|s| s.parse::<f32>().expect("f32"))
        .collect();
    Some((id, [nums[0], nums[1], nums[2], nums[3]]))
}

fn assert_toolbar_ordered(rects: &[(u32, [f32; 4])], label: &str) {
    let find = |id: u32| -> [f32; 4] {
        rects
            .iter()
            .find(|(rid, _)| *rid == id)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("missing region {id} at {label}"))
    };
    let (deg, sci, copy, pin) = (find(300), find(303), find(301), find(302));
    assert!(
        deg[0] + deg[2] <= sci[0],
        "{label}: deg/sci {deg:?} {sci:?}"
    );
    assert!(
        sci[0] + sci[2] <= copy[0],
        "{label}: sci/copy {sci:?} {copy:?}"
    );
    assert!(
        copy[0] + copy[2] <= pin[0],
        "{label}: copy/pin {copy:?} {pin:?}"
    );
}

#[test]
fn keypad_hit_regions_fit_inside_bounds_at_default_and_compact_sizes() {
    use crate::hud_paint::paint_calculator_surface;
    use crate::theme::CalcPalette;
    let calc = CalcState::default();
    let pal = CalcPalette::dark();
    for sci in [false, true] {
        for [w, h] in [[320.0, 436.0], [256.0, 336.0], [200.0, 336.0]] {
            let (_shdl, hits) = paint_calculator_surface(&calc, sci, [w, h], &pal);
            assert!(!hits.is_empty());
            let mut parsed = Vec::with_capacity(hits.len());
            for hr in &hits {
                let line = hr.to_json();
                let Some((id, rect)) = parse_hit_rect(&line) else {
                    continue;
                };
                assert!(rect[0] >= 0.0 && rect[1] >= 0.0, "negative origin {rect:?}");
                assert!(
                    rect[0] + rect[2] <= w + 0.1,
                    "right overflow at {w}x{h} sci={sci}: {rect:?}"
                );
                assert!(
                    rect[1] + rect[3] <= h + 0.1,
                    "bottom overflow at {w}x{h} sci={sci}: {rect:?}"
                );
                parsed.push((id, rect));
            }
            assert_toolbar_ordered(&parsed, &format!("{w}x{h} sci={sci}"));
        }
    }
}

#[test]
fn canvas_spdl_click_port_output_and_open_panel() {
    let spdl = render_canvas_element(br#"{"expr":"2+3","result":"5","deg":true}"#, 260.0, 320.0);
    assert_eq!(&spdl[0..4], &DISPLAY_LIST_MAGIC.to_le_bytes());

    let open = handle_canvas_event(
        br#"{"expr":"","result":"0"}"#,
        br#"{"type":"click","region_id":99}"#,
    );
    assert!(
        std::str::from_utf8(&open)
            .expect("utf8")
            .contains(r#""open_panel_id":"main""#)
    );
    let eq = handle_canvas_event(
        br#"{"expr":"6*7","result":"0","deg":true}"#,
        br#"{"type":"click","region_id":19}"#,
    );
    let eq_s = std::str::from_utf8(&eq).expect("utf8");
    assert!(eq_s.contains(r#""result":"42""#) && eq_s.contains(r#""port":"result","value":42"#));
    assert!(eq_s.contains(r#""undo_label":"Calculate""#));
    let kd = handle_canvas_event(
        br#"{"expr":"9","result":"0"}"#,
        br#"{"type":"key_down","key":"+"}"#,
    );
    assert!(
        std::str::from_utf8(&kd)
            .expect("utf8")
            .contains(r#""expr":"9+""#)
    );
}

#[test]
fn expr_pasted_complex_scientific_and_alnum_functions() {
    let expr = "((2^3^2 + -2^2 - sqrt(16) * 2.5e1) / (sin(pi / 2) + cos(0))) / (ln(e^3) * log10(1000) + abs(-5 - 3))";
    let rad_val = eval_expr(expr, 0.0, false).expect("rad eval");
    assert!((rad_val - 12.0).abs() < 1e-12);
    assert_eq!(format_number(rad_val), "12");
    let deg_val = eval_expr(expr, 0.0, true).expect("deg eval");
    assert!(deg_val.is_finite());
    assert!((deg_val - 23.359_661_350_5).abs() < 1e-6);

    let mut hud = HudState::default();
    let paste_ev = format!(r#"{{"type":"clipboard_action","action":"paste","text":"{expr}"}}"#);
    // RAD mode paste + live preview + Enter.
    let _ = hud.handle_panel_event(
        "main",
        br#"{"type":"pointer_down","surface_id":1,"region_id":300,"button":"primary"}"#,
    );
    let _ = hud.handle_panel_event(
        "main",
        br#"{"type":"pointer_up","surface_id":1,"region_id":300,"button":"primary"}"#,
    );
    assert!(!hud.calc.deg_mode);
    let _ = hud.handle_panel_event("main", paste_ev.as_bytes());
    assert_eq!(hud.calc.live_preview().as_deref(), Some("12"));
    let _ = hud.handle_panel_event("main", br#"{"type":"key_down","key":"Enter"}"#);
    assert_eq!(hud.calc.error, None);
    assert_eq!(hud.calc.display, "12");

    // Default DEG mode paste + Enter.
    let mut hud_deg = HudState::default();
    let _ = hud_deg.handle_panel_event("main", paste_ev.as_bytes());
    let _ = hud_deg.handle_panel_event("main", br#"{"type":"key_down","key":"Enter"}"#);
    assert_eq!(hud_deg.calc.error, None);
    assert!(
        hud_deg.calc.display.starts_with("23.359"),
        "unexpected deg display: {}",
        hud_deg.calc.display
    );
}

#[test]
fn expr_alnum_funcs_guards_and_paste_spacing() {
    assert_eq!(eval_expr("log10(1000)", 0.0, true), Ok(3.0));
    assert_eq!(eval_expr("log2(8)", 0.0, true), Ok(3.0));
    assert_eq!(eval_expr("exp2(4)", 0.0, true), Ok(16.0));
    assert_eq!(eval_expr("cbrt(-27)", 0.0, true), Ok(-3.0));
    assert_eq!(eval_expr("2**3**2", 0.0, true), Ok(512.0));
    assert_eq!(eval_expr("tau / pi", 0.0, false), Ok(2.0));
    let e2 = eval_expr("e2", 0.0, true).expect("e2 implicit mul");
    assert!((e2 - 2.0 * std::f64::consts::E).abs() < 1e-12);
    assert_eq!(eval_expr("1..2", 0.0, true), Err(EvalError::Syntax));
    assert_eq!(eval_expr("1.2.3", 0.0, true), Err(EvalError::Syntax));
    assert_eq!(eval_expr("0^-1", 0.0, true), Err(EvalError::DivByZero));

    let mut paste_calc = CalcState::default();
    paste_calc.apply_text_paste("pi e");
    assert_eq!(paste_calc.expr, "pi e");
    let pi_e = eval_expr(&paste_calc.expr, 0.0, false).expect("pi e");
    assert!((pi_e - std::f64::consts::PI * std::f64::consts::E).abs() < 1e-12);

    paste_calc.press_key(CalcKey::Clear);
    paste_calc.apply_text_paste("2e + 1");
    assert_eq!(paste_calc.expr, "2e +1");
    let two_e_plus_1 = eval_expr(&paste_calc.expr, 0.0, false).expect("2e + 1");
    assert!((two_e_plus_1 - (2.0 * std::f64::consts::E + 1.0)).abs() < 1e-12);

    paste_calc.press_key(CalcKey::Clear);
    paste_calc.apply_text_paste("2.5e-1");
    assert_eq!(paste_calc.expr, "2.5e-1");
    assert_eq!(eval_expr(&paste_calc.expr, 0.0, false), Ok(0.25));
}

#[test]
fn hud_palette_tracks_host_theme_colors_on_mount_and_theme_changed() {
    let mut hud = HudState::default();
    let mount = br#"{"type":"mount","is_dark":true,"panel_size":[320,436],"theme_colors":{"panel_bg":[23,32,46,255],"input_bg":[18,25,36,255],"accent":[10,132,255,255],"accent_fg":[255,255,255,255],"hover_bg":[32,44,61,255]}}"#;
    let _ = hud.handle_panel_event("main", mount);
    let p = hud.palette();
    assert_eq!(p.panel_bg, [23, 32, 46, 255]);
    assert_eq!(p.display_bg, [18, 25, 36, 255]);
    assert!(p.hover_tint[3] < 40);
    assert!(p.key_eq_top[2] > p.key_eq_top[0]);

    let changed = br#"{"type":"theme_changed","preset_id":"studio","is_dark":true,"theme_colors":{"panel_bg":[32,35,37,255],"accent":[44,197,188,255],"accent_fg":[20,24,26,255]}}"#;
    let out = hud.handle_panel_event("main", changed);
    assert_eq!(&out[0..4], &SHFE_MAGIC.to_le_bytes());
    let p2 = hud.palette();
    assert_eq!(p2.panel_bg, [32, 35, 37, 255]);
    assert_eq!(p2.text_on_accent, [20, 24, 26, 255]);

    let _ = hud.handle_panel_event(
        "main",
        br#"{"type":"theme_changed","preset_id":"daylight","is_dark":false}"#,
    );
    assert_eq!(hud.host_theme, None);
    assert_eq!(
        hud.palette().panel_bg,
        crate::theme::CalcPalette::light().panel_bg
    );
}
