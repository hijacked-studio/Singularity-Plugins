//! Singularity Reference Calculator Plugin (Core WASM Guest ABI v1, `permissions = []`).
//!
//! Compiles to a compact `< 16 KiB` `no_std` `.wasm` binary with zero external dependencies
//! and constant static arena memory.

#![cfg_attr(target_arch = "wasm32", no_std)]

#[cfg(any(target_arch = "wasm32", test))]
mod arena;
#[cfg(any(target_arch = "wasm32", test))]
mod calc;
#[cfg(any(target_arch = "wasm32", test))]
mod calc_input;
#[cfg(any(target_arch = "wasm32", test))]
mod calc_json;
#[cfg(any(target_arch = "wasm32", test))]
mod spdl;

#[cfg(any(target_arch = "wasm32", test))]
use arena::BufWriter;
#[cfg(any(target_arch = "wasm32", test))]
use calc::{CalcState, event_json_to_key};
#[cfg(any(target_arch = "wasm32", test))]
use spdl::encode_calculator_spdl;

const ABI_VERSION: i32 = 1;
#[cfg(any(target_arch = "wasm32", test))]
const OUT_CAP: usize = 8192;

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

/// Returns the guest ABI version supported by this plugin (`1`).
#[unsafe(no_mangle)]
pub extern "C" fn singularity_abi_version() -> i32 {
    ABI_VERSION
}

/// Allocates a bounded guest scratch slot for host-to-guest input bytes.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn singularity_alloc(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    arena::alloc(len as usize) as i32
}

/// Releases a previously allocated guest scratch slot.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
    if ptr == 0 || len <= 0 {
        return;
    }
    arena::dealloc(ptr as *mut u8, len as usize);
}

/// Renders the retained Tier-1 `SPDL` binary DisplayList for a Calculator element.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_element_render(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    width: f32,
    height: f32,
) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let state_bytes = unsafe { read_guest_slice(state_ptr, state_len) };
    let state = CalcState::from_state_json(state_bytes);
    let mut out = BufWriter::<OUT_CAP>::new();
    encode_calculator_spdl(&state, width, height, &mut out);
    if out.is_overflow() {
        return 0;
    }
    arena::publish_output(out.as_slice())
}

/// Handles a `Click`, `KeyDown`, or `ConnectorAttached` event and returns JSON `PluginElementEventResult`.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_element_event(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    event_ptr: i32,
    event_len: i32,
) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let state_bytes = unsafe { read_guest_slice(state_ptr, state_len) };
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let event_bytes = unsafe { read_guest_slice(event_ptr, event_len) };
    let mut out = BufWriter::<OUT_CAP>::new();
    handle_event_json(state_bytes, event_bytes, &mut out);
    if out.is_overflow() {
        return 0;
    }
    arena::publish_output(out.as_slice())
}

/// Handles a reactive connector input delivered to the `"input"` port.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_port_input(
    _elem_id: i64,
    state_ptr: i32,
    state_len: i32,
    port_ptr: i32,
    port_len: i32,
) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let state_bytes = unsafe { read_guest_slice(state_ptr, state_len) };
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let port_bytes = unsafe { read_guest_slice(port_ptr, port_len) };
    let mut out = BufWriter::<OUT_CAP>::new();
    handle_port_input_json(state_bytes, port_bytes, &mut out);
    if out.is_overflow() {
        return 0;
    }
    arena::publish_output(out.as_slice())
}

/// Migrates persisted `v1` calculator element state to `schema_version = 2`.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_state_migrate(
    _elem_id: i64,
    _from_ver: i32,
    _to_ver: i32,
    state_ptr: i32,
    state_len: i32,
) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let state_bytes = unsafe { read_guest_slice(state_ptr, state_len) };
    let mut out = BufWriter::<OUT_CAP>::new();
    handle_state_migrate_json(state_bytes, &mut out);
    if out.is_overflow() {
        return 0;
    }
    arena::publish_output(out.as_slice())
}

/// Handles declarative `summarize_result` action (zero capabilities required).
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(req_ptr: i32, req_len: i32) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let req_bytes = unsafe { read_guest_slice(req_ptr, req_len) };
    let mut out = BufWriter::<OUT_CAP>::new();
    handle_action_json(req_bytes, &mut out);
    if out.is_overflow() {
        return 0;
    }
    arena::publish_output(out.as_slice())
}

#[cfg(any(target_arch = "wasm32", test))]
fn write_result_port_output<const N: usize>(state: &CalcState, out: &mut BufWriter<N>) {
    if let Some(val) = calc_json::parse_f64_ascii(state.display_bytes())
        && val.is_finite()
    {
        out.push_str(",\"port_outputs\":[{\"port\":\"result\",\"value\":");
        calc_json::write_f64(out, val);
        out.push_str("}]");
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn handle_event_json<const N: usize>(
    state_bytes: &[u8],
    event_bytes: &[u8],
    out: &mut BufWriter<N>,
) {
    if calc_json::contains_bytes(event_bytes, b"\"type\":\"connector_attached\"")
        || calc_json::contains_bytes(event_bytes, b"\"type\": \"connector_attached\"")
    {
        let state = CalcState::from_state_json(state_bytes);
        out.push_str("{\"handled\":true");
        write_result_port_output(&state, out);
        out.push_u8(b'}');
        return;
    }
    let Some(key) = event_json_to_key(event_bytes) else {
        out.push_str("{\"handled\":false}");
        return;
    };
    let mut state = CalcState::from_state_json(state_bytes);
    if !state.apply_button_key(key) {
        out.push_str("{\"handled\":false}");
        return;
    }
    out.push_str("{\"handled\":true,\"undo_label\":\"Calculator Input\",\"new_state\":");
    state.write_state_json(out);
    out.push_str(",\"new_fallback\":{\"title\":\"Calculator\",\"subtitle\":");
    out.push_json_escaped(state.display_bytes());
    out.push_str(",\"searchable_text\":");
    out.push_json_escaped(state.display_bytes());
    out.push_u8(b'}');
    write_result_port_output(&state, out);
    out.push_u8(b'}');
}

#[cfg(any(target_arch = "wasm32", test))]
fn handle_port_input_json<const N: usize>(
    state_bytes: &[u8],
    port_bytes: &[u8],
    out: &mut BufWriter<N>,
) {
    let port = calc_json::extract_json_str(port_bytes, b"\"port\"").unwrap_or(b"");
    if port != b"input" {
        out.push_str("{\"handled\":false}");
        return;
    }
    let Some(val) = calc_json::extract_json_number(port_bytes, b"\"value\"") else {
        out.push_str("{\"handled\":false}");
        return;
    };
    if !val.is_finite() {
        out.push_str("{\"handled\":false}");
        return;
    }
    let mut state = CalcState::from_state_json(state_bytes);
    if !state.apply_port_value(val) {
        out.push_str("{\"handled\":false}");
        return;
    }
    out.push_str("{\"handled\":true,\"undo_label\":\"Calculator Port Input\",\"new_state\":");
    state.write_state_json(out);
    out.push_str(",\"new_fallback\":{\"title\":\"Calculator\",\"subtitle\":");
    out.push_json_escaped(state.display_bytes());
    out.push_str(",\"searchable_text\":");
    out.push_json_escaped(state.display_bytes());
    out.push_u8(b'}');
    write_result_port_output(&state, out);
    out.push_u8(b'}');
}

#[cfg(any(target_arch = "wasm32", test))]
fn handle_state_migrate_json<const N: usize>(state_bytes: &[u8], out: &mut BufWriter<N>) {
    let state = CalcState::from_state_json(state_bytes);
    out.push_str("{\"state\":");
    state.write_state_json(out);
    out.push_str(",\"fallback\":{\"title\":\"Calculator\",\"subtitle\":");
    out.push_json_escaped(state.display_bytes());
    out.push_str(",\"searchable_text\":");
    out.push_json_escaped(state.display_bytes());
    out.push_str("}}");
}

#[cfg(any(target_arch = "wasm32", test))]
fn handle_action_json<const N: usize>(req_bytes: &[u8], out: &mut BufWriter<N>) {
    let action_id = calc_json::extract_json_str(req_bytes, b"\"action_id\"").unwrap_or(b"");
    if action_id != b"summarize_result" {
        out.push_str("{\"handled\":false}");
        return;
    }
    let disp = calc_json::extract_json_str(req_bytes, b"\"disp\"")
        .or_else(|| calc_json::extract_json_str(req_bytes, b"\"subtitle\""))
        .unwrap_or(b"0");
    out.push_str(
        "{\"handled\":true,\"undo_label\":\"Calculator Summary\",\"ops\":[],\"notice\":\"Calculator: ",
    );
    for &b in disp {
        if matches!(b, b'"' | b'\\') {
            out.push_u8(b'\\');
        }
        if b >= 0x20 {
            out.push_u8(b);
        }
    }
    out.push_str("\"}");
}

#[cfg(target_arch = "wasm32")]
unsafe fn read_guest_slice<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 || len > arena::SLOT_SIZE as i32 {
        return &[];
    }
    // SAFETY: Host allocates input buffers via `singularity_alloc` and keeps them valid for call duration.
    unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_arithmetic_and_spdl_encoding() {
        let mut st = CalcState::initial();
        for k in *b"7+5=" {
            assert!(st.apply_button_key(k));
        }
        assert_eq!(st.display_str(), "12");
        assert_eq!(st.expr_str(), "7 + 5 =");

        let mut json = BufWriter::<512>::new();
        st.write_state_json(&mut json);
        let decoded = CalcState::from_state_json(json.as_slice());
        assert_eq!(decoded.display_str(), "12");

        // Division by zero produces Error cleanly
        let mut div0 = CalcState::initial();
        for k in *b"9/0=" {
            div0.apply_button_key(k);
        }
        assert_eq!(div0.display_str(), "Error");

        // Encodes valid SPDL header magic + version
        let mut spdl = BufWriter::<OUT_CAP>::new();
        encode_calculator_spdl(&decoded, 260.0, 360.0, &mut spdl);
        assert!(!spdl.is_overflow());
        assert_eq!(&spdl.as_slice()[0..4], &0x5350_444C_u32.to_le_bytes());
        assert_eq!(&spdl.as_slice()[4..6], &1_u16.to_le_bytes());
    }

    #[test]
    fn handle_event_json_click_updates_state_and_fallback() {
        let mut out = BufWriter::<1024>::new();
        handle_event_json(
            br#"{"acc":0,"disp":"0","expr":"","fresh":true,"op":""}"#,
            br#"{"type":"click","region_id":5,"local_x":20,"local_y":20,"click_count":1}"#,
            &mut out,
        );
        let s = core::str::from_utf8(out.as_slice()).unwrap();
        assert!(s.contains("\"handled\":true"));
        assert!(s.contains("\"disp\":\"7\""));
        assert!(s.contains("\"subtitle\":\"7\""));
        assert!(s.contains("\"port_outputs\":[{\"port\":\"result\",\"value\":7}]"));

        let mut port_out = BufWriter::<1024>::new();
        handle_port_input_json(
            br#"{"acc":10,"disp":"10","expr":"10 +","fresh":true,"op":"+"}"#,
            br#"{"port":"input","source_element_id":1,"source_port":"result","value":5}"#,
            &mut port_out,
        );
        let ps = core::str::from_utf8(port_out.as_slice()).unwrap();
        assert!(ps.contains("\"disp\":\"15\""));
        assert!(ps.contains("\"port_outputs\":[{\"port\":\"result\",\"value\":15}]"));

        let mut att = BufWriter::<512>::new();
        handle_event_json(
            br#"{"acc":0,"disp":"42","expr":"","fresh":true,"op":""}"#,
            br#"{"type":"connector_attached","connector_id":1,"peer_element_id":2}"#,
            &mut att,
        );
        let ats = core::str::from_utf8(att.as_slice()).unwrap();
        assert!(ats.contains("\"handled\":true"));
        assert!(ats.contains("\"value\":42"));
        assert!(!ats.contains("new_state"));
    }

    #[test]
    fn state_migrate_and_summarize_action_work_without_permissions() {
        let mut mig = BufWriter::<512>::new();
        handle_state_migrate_json(
            br#"{"acc":0,"disp":"99","expr":"","fresh":true,"op":""}"#,
            &mut mig,
        );
        let ms = core::str::from_utf8(mig.as_slice()).unwrap();
        assert!(ms.contains("\"state\":") && ms.contains("\"disp\":\"99\""));

        let mut act = BufWriter::<512>::new();
        handle_action_json(
            br#"{"action_id":"summarize_result","selected_elements":[{"element_id":1,"plugin_state":{"disp":"123"}}]}"#,
            &mut act,
        );
        let acts = core::str::from_utf8(act.as_slice()).unwrap();
        assert!(acts.contains("\"handled\":true") && acts.contains("Calculator: 123"));
    }
}
