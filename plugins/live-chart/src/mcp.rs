//! Dynamic MCP tool handler (`plot_series`): computes summary stats and emits a populated Chart.

use crate::json::{extract_f64, extract_f64_array, extract_str, push_f64, push_json_escaped};
use crate::state::{ChartMode, ChartState, MAX_POINTS};

pub(crate) fn handle_mcp_tool_call(req: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let tool = extract_str(req, b"\"tool_id\"").unwrap_or_default();
    if tool != "plot_series" {
        out.extend_from_slice(b"{\"ok\":false,\"error\":\"unknown mcp tool\"}");
        return;
    }
    let args = crate::json::find_key_value(req, b"\"args\"").unwrap_or(req);
    let title = extract_str(args, b"\"title\"")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "MCP Series".to_owned());
    let values = extract_f64_array(args, b"\"values\"", MAX_POINTS);
    if values.is_empty() {
        out.extend_from_slice(b"{\"ok\":false,\"error\":\"values must contain 1..=16 numbers\"}");
        return;
    }
    let mode = extract_str(args, b"\"mode\"").map_or(ChartMode::Bars, |s| ChartMode::from_str(&s));
    let x = extract_f64(args, b"\"x\"").unwrap_or(0.0);
    let y = extract_f64(args, b"\"y\"").unwrap_or(0.0);

    let count = values.len();
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut sum = 0.0;
    for &v in &values {
        lo = lo.min(v);
        hi = hi.max(v);
        sum += v;
    }
    let mean = sum / count as f64;
    let latest = values.last().copied().unwrap_or(0.0);
    let st = ChartState {
        title: title.clone(),
        mode,
        values,
    };

    out.extend_from_slice(b"{\"ok\":true,\"result_json\":{\"count\":");
    out.extend_from_slice(count.to_string().as_bytes());
    out.extend_from_slice(b",\"min\":");
    push_f64(out, lo);
    out.extend_from_slice(b",\"max\":");
    push_f64(out, hi);
    out.extend_from_slice(b",\"mean\":");
    push_f64(out, mean);
    out.extend_from_slice(b",\"latest\":");
    push_f64(out, latest);
    out.extend_from_slice(b"},\"undo_label\":\"Plot Chart Series\",\"board_ops\":[{\"kind\":\"create_plugin_element\",\"plugin_id\":\"com.singularity.live-chart\",\"element_type\":\"chart\",\"x\":");
    push_f64(out, x);
    out.extend_from_slice(b",\"y\":");
    push_f64(out, y);
    out.extend_from_slice(b",\"w\":320,\"h\":220,\"state\":");
    st.write_json(out);
    out.extend_from_slice(b",\"fallback\":{\"title\":");
    push_json_escaped(out, &title);
    out.extend_from_slice(b",\"subtitle\":");
    push_json_escaped(out, &st.fallback_subtitle());
    out.extend_from_slice(b",\"searchable_text\":");
    push_json_escaped(out, &title);
    out.extend_from_slice(b"}}]}");
}
