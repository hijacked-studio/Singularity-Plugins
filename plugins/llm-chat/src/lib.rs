//! Singularity Reference LLM Chat Plugin (Core WASM Guest ABI v1, Tier-4 Floating HUD).
//!
//! Zero external dependencies, blind secret injection via `secrets.inject`, streaming SSE
//! transcript updates via `UiPatchOp::AppendText`, and 1-Undo Mindmap synthesis via
//! `CommitBoardOps`.

#[cfg(any(target_arch = "wasm32", test))]
mod actions;
#[cfg(any(target_arch = "wasm32", test))]
mod history;
#[cfg(any(target_arch = "wasm32", test))]
mod json;
#[cfg(any(target_arch = "wasm32", test))]
mod mindmap;
#[cfg(any(target_arch = "wasm32", test))]
mod providers;
#[cfg(any(target_arch = "wasm32", test))]
mod sse;
#[cfg(any(target_arch = "wasm32", test))]
mod state;
#[cfg(any(target_arch = "wasm32", test))]
mod ui_json;
#[cfg(any(target_arch = "wasm32", test))]
mod ui_widgets;

#[cfg(any(target_arch = "wasm32", test))]
use std::cell::RefCell;

const ABI_VERSION: i32 = 1;
#[cfg(target_arch = "wasm32")]
const MAX_OUTPUT_BYTES: usize = 256 * 1024;

#[cfg(any(target_arch = "wasm32", test))]
thread_local! {
    static OUTPUT_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CHAT_STATE: RefCell<state::ChatState> = RefCell::new(state::ChatState::new());
}

/// Returns the guest ABI version supported by this plugin (`1`).
#[unsafe(no_mangle)]
pub extern "C" fn singularity_abi_version() -> i32 {
    ABI_VERSION
}

/// Allocates a writable guest buffer for host-to-guest input bytes.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn singularity_alloc(len: i32) -> i32 {
    if len <= 0 || len as usize > 2 * 1024 * 1024 {
        return 0;
    }
    let mut buf = vec![0u8; len as usize];
    let ptr = buf.as_mut_ptr();
    core::mem::forget(buf);
    ptr as i32
}

/// Releases a buffer previously allocated by [`singularity_alloc`].
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
    if ptr == 0 || len <= 0 {
        return;
    }
    let count = len as usize;
    // SAFETY: pointer and length match an exact `Vec<u8>` allocated by `singularity_alloc`.
    let _ = unsafe { Vec::from_raw_parts(ptr as *mut u8, count, count) };
}

/// Handles a Tier-4 floating HUD panel event and returns a JSON `PluginPanelOutcome`.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_panel_event(
    panel_ptr: i32,
    panel_len: i32,
    event_ptr: i32,
    event_len: i32,
) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let panel_bytes = unsafe { read_guest_slice(panel_ptr, panel_len) };
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let event_bytes = unsafe { read_guest_slice(event_ptr, event_len) };
    let Ok(panel_id) = core::str::from_utf8(panel_bytes) else {
        return 0;
    };
    let Ok(event_json) = core::str::from_utf8(event_bytes) else {
        return 0;
    };
    let outcome = CHAT_STATE.with(|cell| cell.borrow_mut().handle_event(panel_id, event_json));
    if outcome.len() > MAX_OUTPUT_BYTES {
        return 0;
    }
    publish_output(outcome.into_bytes())
}

/// Handles declarative `ask_selection` action (`ElementToolbar`/`ContextMenu`/`CommandPalette`).
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(req_ptr: i32, req_len: i32) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let req_bytes = unsafe { read_guest_slice(req_ptr, req_len) };
    let Ok(req_json) = core::str::from_utf8(req_bytes) else {
        return 0;
    };
    let outcome = CHAT_STATE.with(|cell| cell.borrow_mut().handle_action(req_json));
    if outcome.len() > MAX_OUTPUT_BYTES {
        return 0;
    }
    publish_output(outcome.into_bytes())
}

/// Tracks live canvas selection count when subscribed to `selection` events.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_selection_changed(req_ptr: i32, req_len: i32) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let req_bytes = unsafe { read_guest_slice(req_ptr, req_len) };
    let Ok(ev_json) = core::str::from_utf8(req_bytes) else {
        return 0;
    };
    let outcome = CHAT_STATE.with(|cell| cell.borrow_mut().handle_selection_changed(ev_json));
    publish_output(outcome.into_bytes())
}

/// Clears stale selection context when the user switches boards.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_host_event(req_ptr: i32, req_len: i32) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let req_bytes = unsafe { read_guest_slice(req_ptr, req_len) };
    let Ok(ev_json) = core::str::from_utf8(req_bytes) else {
        return 0;
    };
    let outcome = CHAT_STATE.with(|cell| cell.borrow_mut().handle_host_event(ev_json));
    publish_output(outcome.into_bytes())
}

#[cfg(target_arch = "wasm32")]
unsafe fn read_guest_slice<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) }
}

#[cfg(target_arch = "wasm32")]
fn publish_output(bytes: Vec<u8>) -> i64 {
    OUTPUT_SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        *scratch = bytes;
        let ptr = scratch.as_ptr() as u32;
        let len = scratch.len() as u32;
        ((ptr as u64) | ((len as u64) << 32)) as i64
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_stream_and_synthesize_mindmap_flow() {
        let mut st = state::ChatState::new();
        let mount = st.handle_event(
            "chat",
            r#"{"type":"mount","has_secret_slots":{"openai_key":true}}"#,
        );
        assert!(mount.contains("\"ui_tree\""), "got {mount}");
        assert!(mount.contains("AI Chat"), "got {mount}");
        assert!(mount.contains("\"kv_get\""), "got {mount}");

        let kv_restore = st.handle_event(
            "chat",
            r#"{"type":"kv_value","req_id":1,"key":"chat_history_v1","value":"Restored!"}"#,
        );
        assert!(kv_restore.contains("Restored!"), "got {kv_restore}");

        let chunk = st.handle_event(
            "chat",
            r##"{"type":"http_stream_chunk","stream_id":0,"data":"data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"world\"}}]}\n\n"}"##,
        );
        // stream_id 0 is ignored when no stream is active.
        assert!(!chunk.contains("append_text"));

        // Draft prompt + Send triggers HTTP stream with blind openai_key slot.
        let _ = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":40,"kind":{"event":"text_changed","value":"Plan launch"}}"#,
        );
        let send_res = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":41,"kind":{"event":"clicked"}}"#,
        );
        assert!(send_res.contains("\"http_stream_start\""), "got {send_res}");
        assert!(
            send_res.contains("\"secret_slot\":\"openai_key\""),
            "got {send_res}"
        );

        let streamed = st.handle_event(
            "chat",
            r##"{"type":"http_stream_chunk","stream_id":1,"data":"data: {\"choices\":[{\"delta\":{\"content\":\"# Launch\\n- Design\\n- Ship\"}}]}\n\n"}"##,
        );
        assert!(streamed.contains("\"append_text\""), "got {streamed}");
        assert!(streamed.contains("# Launch"), "got {streamed}");

        let done = st.handle_event(
            "chat",
            r#"{"type":"http_stream_done","stream_id":1,"status":200,"error":null}"#,
        );
        assert!(done.contains("\"ui_tree\""), "got {done}");
        assert!(done.contains("\"kv_set\""), "got {done}");

        let synth = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":22,"kind":{"event":"clicked"}}"#,
        );
        assert!(synth.contains("\"commit_board_ops\""), "got {synth}");
        assert!(synth.contains("\"create_mindmap_tree\""), "got {synth}");
        assert!(synth.contains("Design"), "got {synth}");
    }

    #[test]
    fn gemini_404_error_secrets_updated_and_model_discovery() {
        let mut st = state::ChatState::new();
        let _ = st.handle_event(
            "chat",
            r#"{"type":"mount","has_secret_slots":{"gemini_key":false}}"#,
        );
        let _ = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":11,"kind":{"event":"selected","index":2}}"#,
        );
        let updated = st.handle_event(
            "chat",
            r#"{"type":"secrets_updated","has_secret_slots":{"gemini_key":true}}"#,
        );
        assert!(updated.contains("Key Ready"), "got {updated}");

        let _ = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":40,"kind":{"event":"text_changed","value":"Hi"}}"#,
        );
        let send = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":41,"kind":{"event":"clicked"}}"#,
        );
        assert!(send.contains("gemini-2.5-flash"), "got {send}");
        assert!(
            send.contains("\"secret_slot\":\"gemini_key\""),
            "got {send}"
        );

        let _ = st.handle_event(
            "chat",
            r#"{"type":"http_stream_chunk","stream_id":1,"data":"{\"error\":{\"message\":\"models/old not found\"}}"}"#,
        );
        let done = st.handle_event(
            "chat",
            r#"{"type":"http_stream_done","stream_id":1,"status":404,"error":null}"#,
        );
        assert!(done.contains("models/old not found"), "got {done}");
        assert!(done.contains("Refresh Models"), "got {done}");

        let refresh = st.handle_event(
            "chat",
            r#"{"type":"ui","panel_id":"chat","node_id":14,"kind":{"event":"clicked"}}"#,
        );
        assert!(refresh.contains("\"method\":\"GET\""), "got {refresh}");
        assert!(refresh.contains("v1beta/models"), "got {refresh}");
        let _ = st.handle_event(
            "chat",
            r#"{"type":"http_stream_chunk","stream_id":1000000,"data":"{\"models\":[{\"name\":\"models/gemini-3-flash\",\"supportedGenerationMethods\":[\"generateContent\"]}]}"}"#,
        );
        let refreshed = st.handle_event(
            "chat",
            r#"{"type":"http_stream_done","stream_id":1000000,"status":200,"error":null}"#,
        );
        assert!(refreshed.contains("gemini-3-flash"), "got {refreshed}");
    }

    #[test]
    fn ask_selection_action_and_lifecycle_hooks_update_context() {
        let mut st = state::ChatState::new();
        let act = st.handle_action(
            r#"{"action_id":"ask_selection","selected_elements":[{"element_id":9,"text":"Launch notes"}]}"#,
        );
        assert!(act.contains("\"open_panel_id\":\"chat\""), "got {act}");
        assert!(act.contains("\"notice\":"), "got {act}");
        assert_eq!(st.selection_items, vec!["Launch notes".to_owned()]);

        let sel = st.handle_selection_changed(
            r#"{"board_id":"b1","selected":[{"element_id":1},{"element_id":2},{"element_id":3}]}"#,
        );
        assert!(sel.contains("\"handled\":true"));
        assert_eq!(st.status_text, "3 selected");

        let sw = st.handle_host_event(
            r#"{"type":"board_switched","board_id":"b2","board_title":"Board 2"}"#,
        );
        assert!(sw.contains("\"handled\":true"));
        assert!(st.selection_items.is_empty());
    }
}
