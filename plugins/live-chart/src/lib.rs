//! Singularity Built-In Live Chart Plugin (Core WASM Guest ABI v1, Phase 4 reference).
//! Demonstrates reactive connector ports, custom canvas tool, file importers (`.series`, `.mmd`),
//! board CSV exporter, GitHub smart URL unfurler, and dynamic MCP tool (`plot_series`).

mod io_hooks;
mod json;
mod mcp;
mod spdl;
mod state;
mod tool;

use std::alloc::{Layout, alloc, dealloc};
use std::cell::RefCell;

use json::{contains_bytes, extract_f64, extract_str, push_f64, push_json_escaped};
use spdl::{encode_chart_spdl, region_clear, region_toggle_mode};
use state::{ChartMode, ChartState};

const ABI_VERSION: i32 = 1;

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn publish_buf(out: &[u8]) -> i64 {
    if out.is_empty() {
        return 0;
    }
    OUT_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        buf.extend_from_slice(out);
        let ptr = buf.as_ptr() as u32 as u64;
        let len = buf.len() as u32 as u64;
        (ptr | (len << 32)) as i64
    })
}

fn read_slice<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    // SAFETY: Host allocates input buffers via `singularity_alloc` and keeps them valid for call duration.
    unsafe { core::slice::from_raw_parts(ptr as u32 as *const u8, len as usize) }
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_abi_version() -> i32 {
    ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_alloc(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let Ok(layout) = Layout::from_size_align(len as usize, 1) else {
        return 0;
    };
    // SAFETY: layout size > 0 and align is 1.
    unsafe { alloc(layout) as i32 }
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
    if ptr == 0 || len <= 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len as usize, 1) {
        // SAFETY: pointer was created by `singularity_alloc` with identical size and align 1.
        unsafe { dealloc(ptr as u32 as *mut u8, layout) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn on_element_render(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    width: f32,
    height: f32,
) -> i64 {
    let state = ChartState::from_json(read_slice(state_ptr, state_len));
    let mut out = Vec::with_capacity(2048);
    encode_chart_spdl(&state, width, height, &mut out);
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_element_event(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    event_ptr: i32,
    event_len: i32,
) -> i64 {
    let mut out = Vec::with_capacity(512);
    handle_element_event(
        read_slice(state_ptr, state_len),
        read_slice(event_ptr, event_len),
        &mut out,
    );
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_port_input(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    port_ptr: i32,
    port_len: i32,
) -> i64 {
    let mut out = Vec::with_capacity(512);
    handle_port_input(
        read_slice(state_ptr, state_len),
        read_slice(port_ptr, port_len),
        &mut out,
    );
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_tool_event(
    tool_ptr: i32,
    tool_len: i32,
    event_ptr: i32,
    event_len: i32,
) -> i64 {
    let mut out = Vec::with_capacity(1024);
    tool::handle_tool_event(
        read_slice(tool_ptr, tool_len),
        read_slice(event_ptr, event_len),
        &mut out,
    );
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_import_file(req_ptr: i32, req_len: i32) -> i64 {
    let mut out = Vec::with_capacity(2048);
    io_hooks::handle_import_file(read_slice(req_ptr, req_len), &mut out);
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_export_board(req_ptr: i32, req_len: i32) -> i64 {
    let mut out = Vec::with_capacity(4096);
    io_hooks::handle_export_board(read_slice(req_ptr, req_len), &mut out);
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_unfurl_url(req_ptr: i32, req_len: i32) -> i64 {
    let mut out = Vec::with_capacity(1024);
    io_hooks::handle_unfurl_url(read_slice(req_ptr, req_len), &mut out);
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_mcp_tool_call(req_ptr: i32, req_len: i32) -> i64 {
    let mut out = Vec::with_capacity(1024);
    mcp::handle_mcp_tool_call(read_slice(req_ptr, req_len), &mut out);
    publish_buf(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(req_ptr: i32, req_len: i32) -> i64 {
    let mut out = Vec::with_capacity(512);
    handle_action_triggered(read_slice(req_ptr, req_len), &mut out);
    publish_buf(&out)
}

fn handle_action_triggered(req_bytes: &[u8], out: &mut Vec<u8>) {
    let action_id = extract_str(req_bytes, b"\"action_id\"").unwrap_or_default();
    if action_id != "clear_series" {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    let target_id = extract_f64(req_bytes, b"\"target_element_id\"")
        .or_else(|| extract_f64(req_bytes, b"\"element_id\""))
        .map(|n| n as u64)
        .filter(|&id| id != 0);
    let Some(elem_id) = target_id else {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    };
    let title = extract_str(req_bytes, b"\"title\"").unwrap_or_else(|| "Live Chart".to_owned());
    let mode = extract_str(req_bytes, b"\"mode\"").unwrap_or_else(|| "bars".to_owned());
    let state = ChartState {
        mode: if mode == "line" {
            ChartMode::Line
        } else {
            ChartMode::Bars
        },
        title,
        values: Vec::new(),
    };
    out.extend_from_slice(b"{\"handled\":true,\"undo_label\":\"Clear Chart Data\",\"ops\":[{\"kind\":\"update_element\",\"element_id\":");
    out.extend_from_slice(elem_id.to_string().as_bytes());
    out.extend_from_slice(b",\"plugin_state\":");
    state.write_json(out);
    out.extend_from_slice(b",\"plugin_fallback\":{\"title\":");
    push_json_escaped(out, &state.title);
    out.extend_from_slice(b",\"subtitle\":\"No data yet\",\"searchable_text\":");
    push_json_escaped(out, &state.title);
    out.extend_from_slice(b"}}],\"notice\":\"Chart data cleared\"}");
}

fn handle_element_event(state_bytes: &[u8], event_bytes: &[u8], out: &mut Vec<u8>) {
    if !contains_bytes(event_bytes, b"\"click\"") {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    let rid = extract_f64(event_bytes, b"\"region_id\"").unwrap_or(0.0) as u32;
    let mut state = ChartState::from_json(state_bytes);
    let undo = if rid == region_toggle_mode() {
        state.mode = match state.mode {
            ChartMode::Bars => ChartMode::Line,
            ChartMode::Line => ChartMode::Bars,
        };
        "Toggle Chart Mode"
    } else if rid == region_clear() {
        state.values.clear();
        "Clear Chart Data"
    } else {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    };
    write_state_result(&state, undo, out);
}

fn handle_port_input(state_bytes: &[u8], port_bytes: &[u8], out: &mut Vec<u8>) {
    let port = extract_str(port_bytes, b"\"port\"").unwrap_or_default();
    if port != "value" {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    let Some(val) = extract_f64(port_bytes, b"\"value\"") else {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    };
    let mut state = ChartState::from_json(state_bytes);
    if !state.push_value(val) {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    write_state_result(&state, "Update Chart Data", out);
}

fn write_state_result(state: &ChartState, undo_label: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(b"{\"handled\":true,\"undo_label\":");
    push_json_escaped(out, undo_label);
    out.extend_from_slice(b",\"new_state\":");
    state.write_json(out);
    out.extend_from_slice(b",\"new_fallback\":{\"title\":");
    push_json_escaped(out, &state.title);
    out.extend_from_slice(b",\"subtitle\":");
    push_json_escaped(out, &state.fallback_subtitle());
    out.extend_from_slice(b",\"searchable_text\":");
    push_json_escaped(out, &state.title);
    out.push(b'}');
    if let Some(last) = state.latest() {
        out.extend_from_slice(b",\"port_outputs\":[{\"port\":\"latest\",\"value\":");
        push_f64(out, last);
        out.extend_from_slice(b"}]");
    }
    out.push(b'}');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_port_input_spdl_and_hooks() {
        let mut out = Vec::new();
        handle_port_input(
            br#"{"mode":"bars","title":"Sales","values":[4,8]}"#,
            br#"{"port":"value","source_element_id":1,"source_port":"result","value":12}"#,
            &mut out,
        );
        let s = core::str::from_utf8(&out).unwrap();
        assert!(s.contains("[4,8,12]"), "got {s}");
        assert!(s.contains("\"latest\",\"value\":12"), "got {s}");

        let st = ChartState::from_json(br#"{"mode":"line","title":"Sales","values":[4,8,12]}"#);
        let mut spdl = Vec::new();
        encode_chart_spdl(&st, 320.0, 220.0, &mut spdl);
        assert_eq!(&spdl[0..4], &0x5350_444C_u32.to_le_bytes());

        io_hooks::handle_import_file(
            br#"{"importer_id":"mermaid_importer","file_name":"flow.mmd","extension":"mmd","content_utf8":"A[Start] --> B[End]","world_x":0,"world_y":0}"#,
            &mut out,
        );
        let mmd = core::str::from_utf8(&out).unwrap();
        assert!(mmd.contains("create_shape_card") && mmd.contains("connect_created"));

        io_hooks::handle_unfurl_url(
            br#"{"unfurler_id":"github_card","url":"https://github.com/org/repo/issues/42","domain":"github.com","world_x":0,"world_y":0}"#,
            &mut out,
        );
        let unf = core::str::from_utf8(&out).unwrap();
        assert!(unf.contains("org/repo #42") && unf.contains("GitHub Issue"));

        mcp::handle_mcp_tool_call(
            br#"{"tool_id":"plot_series","args":{"title":"Latency","values":[2,4,6]}}"#,
            &mut out,
        );
        let mcp = core::str::from_utf8(&out).unwrap();
        assert!(mcp.contains("\"mean\":4") && mcp.contains("create_plugin_element"));

        out.clear();
        handle_action_triggered(
            br#"{"action_id":"clear_series","target_element_id":99,"selected_elements":[{"element_id":99,"plugin_state":{"title":"Revenue","mode":"line","values":[1,2,3]}}]}"#,
            &mut out,
        );
        let cleared = core::str::from_utf8(&out).unwrap();
        assert!(
            cleared.contains("\"update_element\"") && cleared.contains("\"element_id\":99"),
            "got {cleared}"
        );
        assert!(
            cleared.contains("\"values\":[]") && cleared.contains("Revenue"),
            "got {cleared}"
        );
    }
}
