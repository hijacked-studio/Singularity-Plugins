//! Dynamic MCP tool handlers (`evaluate`, `get_state`) for `com.singularity.calculator`.

use singularity_plugin_sdk::{
    BoardOp, HostRequest, JsonWriter, McpToolOutcomeBuilder, PluginElementCreateSpec,
    json_extract_bool, json_extract_f32, json_extract_raw, json_extract_str,
    json_extract_str_unescaped,
};

use crate::calc_types::TapeEntry;
use crate::expr::{eval_expr, format_number};
use crate::hud::HudState;
use crate::state::{CalcState, MAX_TAPE_ENTRIES};

const MAX_RETURNED_TAPE: usize = 16;

/// Routes `on_mcp_tool_call` requests to Calculator's declared `[[mcp_tools]]`.
pub(crate) fn handle_mcp_tool_call(hud: &mut HudState, req_json: &[u8]) -> Vec<u8> {
    let Ok(raw) = std::str::from_utf8(req_json) else {
        return McpToolOutcomeBuilder::err("invalid UTF-8 MCP request").finish();
    };
    let tool_id = json_extract_str(raw, "tool_id").unwrap_or("");
    let args = json_extract_raw(raw, "args").unwrap_or("{}");
    match tool_id {
        "evaluate" => handle_evaluate(hud, args),
        "get_state" => handle_get_state(hud),
        _ => McpToolOutcomeBuilder::err("unknown calculator MCP tool").finish(),
    }
}

fn handle_evaluate(hud: &mut HudState, args: &str) -> Vec<u8> {
    let Some(expr) = json_extract_str_unescaped(args, "expr") else {
        return McpToolOutcomeBuilder::err("missing required string argument 'expr'").finish();
    };
    if expr.trim().is_empty() {
        return McpToolOutcomeBuilder::err("argument 'expr' must not be empty").finish();
    }
    if let Some(deg) = json_extract_bool(args, "deg") {
        hud.calc.deg_mode = deg;
    }
    let val = match eval_expr(&expr, hud.calc.last_value, hud.calc.deg_mode) {
        Ok(v) if v.is_finite() => v,
        Ok(_) => {
            return McpToolOutcomeBuilder::err("expression produced non-finite value").finish();
        }
        Err(err) => return McpToolOutcomeBuilder::err(err.message()).finish(),
    };

    let formatted = format_number(val);
    let pretty = CalcState::pretty_text(&expr);
    hud.calc.last_expr.clone_from(&pretty);
    hud.calc.last_value = val;
    hud.calc.display.clone_from(&formatted);
    hud.calc.expr.clone_from(&formatted);
    hud.calc.just_evaluated = true;
    hud.calc.error = None;
    hud.calc.tape.insert(
        0,
        TapeEntry {
            expr: pretty.clone(),
            result: formatted.clone(),
            value: val,
        },
    );
    hud.calc.tape.truncate(MAX_TAPE_ENTRIES);
    hud.revision = hud.revision.saturating_add(1);

    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&encode_eval_result(hud, &expr, &pretty, &formatted, val));
    apply_eval_effects(hud, args, &pretty, &formatted, &mut out);
    out.host_request_raw(&HostRequest::request_repaint_after(Some("main"), 0));
    out.finish()
}

fn apply_eval_effects(
    hud: &HudState,
    args: &str,
    pretty: &str,
    formatted: &str,
    out: &mut McpToolOutcomeBuilder,
) {
    let x = finite_or_zero(json_extract_f32(args, "x"));
    let y = finite_or_zero(json_extract_f32(args, "y"));
    let mut undo_label: Option<&'static str> = None;

    if json_extract_bool(args, "insert_card") == Some(true) {
        let state_json = hud.calc.export_element_state_json();
        let searchable = format!("Calculator {formatted}");
        let mut fw = JsonWriter::new();
        fw.begin_object()
            .field_str("title", "Calculator")
            .field_str("subtitle", formatted)
            .field_str("searchable_text", &searchable)
            .end_object();
        let op = BoardOp::create_plugin_element(&PluginElementCreateSpec {
            plugin_id: &hud.runtime_plugin_id,
            element_type: "calculator",
            rect: [x, y, 260.0, 320.0],
            state_json: &state_json,
            fallback_json: &fw.finish_string(),
            caps_json: None,
        });
        out.board_op_raw(&op);
        undo_label = Some("Insert Calculator card");
    }

    if json_extract_bool(args, "pin_sticky") == Some(true) {
        let note = format!("{pretty} = {formatted}");
        out.board_op_raw(&BoardOp::create_sticky_note(&note, x, y));
        if undo_label.is_none() {
            undo_label = Some("Pin calculation");
        }
    }

    if let Some(label) = undo_label {
        out.undo_label(label);
    }
    if json_extract_bool(args, "open_panel") == Some(true) {
        out.open_panel("main");
    }
}

fn handle_get_state(hud: &HudState) -> Vec<u8> {
    let mut w = JsonWriter::with_capacity(256);
    w.begin_object()
        .field_str("expr", &hud.calc.expr)
        .field_str("display", &hud.calc.display)
        .field_str("last_expr", &hud.calc.last_expr);
    write_finite_f64(&mut w, "last_value", hud.calc.last_value);
    write_finite_f64(&mut w, "memory", hud.calc.memory);
    w.field_bool("deg_mode", hud.calc.deg_mode)
        .field_bool("scientific", hud.scientific)
        .begin_field_array("tape");
    for entry in hud.calc.tape.iter().take(MAX_RETURNED_TAPE) {
        w.begin_object()
            .field_str("expr", &entry.expr)
            .field_str("result", &entry.result);
        write_finite_f64(&mut w, "value", entry.value);
        w.end_object();
    }
    w.end_array().end_object();

    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&w.finish_string());
    out.finish()
}

fn encode_eval_result(
    hud: &HudState,
    raw_expr: &str,
    pretty: &str,
    formatted: &str,
    val: f64,
) -> String {
    let mut w = JsonWriter::with_capacity(192);
    w.begin_object()
        .field_str("expr", raw_expr)
        .field_str("pretty_expr", pretty)
        .field_str("result", formatted);
    write_finite_f64(&mut w, "value", val);
    w.field_bool("deg", hud.calc.deg_mode)
        .field_u64("tape_len", hud.calc.tape.len() as u64)
        .end_object();
    w.finish_string()
}

fn write_finite_f64(w: &mut JsonWriter, key: &str, val: f64) {
    if val.is_finite() {
        w.field_raw(key, &format!("{val}"));
    } else {
        w.field_raw(key, "0");
    }
}

fn finite_or_zero(v: Option<f32>) -> f32 {
    v.filter(|x| x.is_finite()).unwrap_or(0.0)
}
