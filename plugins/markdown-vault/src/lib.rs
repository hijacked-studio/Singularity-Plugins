//! Singularity Reference Obsidian-Style Markdown Vault Plugin (Core WASM Guest ABI v1).
//!
//! Zero external dependencies. Connects to Singularity's host-owned 120 FPS virtualized Tier-4
//! `RichTextEditor`, chrooted Google Drive `cloud.files` vault (`Singularity/Plugins/markdown-vault/`),
//! clickable `[[wikilink]]` & `[[@element-id]]` navigation, interactive checkboxes, and 1-Undo
//! canvas note pinning.

#[cfg(any(target_arch = "wasm32", test))]
mod actions;
#[cfg(any(target_arch = "wasm32", test))]
mod cloud_events;
#[cfg(any(target_arch = "wasm32", test))]
mod crud;
#[cfg(any(target_arch = "wasm32", test))]
mod json;
#[cfg(any(target_arch = "wasm32", test))]
mod markdown_parse;
#[cfg(any(target_arch = "wasm32", test))]
mod state;
#[cfg(any(target_arch = "wasm32", test))]
mod tree;
#[cfg(any(target_arch = "wasm32", test))]
mod ui_helpers;
#[cfg(any(target_arch = "wasm32", test))]
mod ui_json;

#[cfg(any(target_arch = "wasm32", test))]
use std::cell::RefCell;

const ABI_VERSION: i32 = 1;
#[cfg(target_arch = "wasm32")]
const MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

#[cfg(any(target_arch = "wasm32", test))]
thread_local! {
    static OUTPUT_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static VAULT_STATE: RefCell<state::VaultState> = RefCell::new(state::VaultState::new());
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
    if len <= 0 || len as usize > 4 * 1024 * 1024 {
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
    let outcome = VAULT_STATE.with(|cell| cell.borrow_mut().handle_event(panel_id, event_json));
    if outcome.len() > MAX_OUTPUT_BYTES {
        return 0;
    }
    publish_output(outcome.into_bytes())
}

/// Handles declarative Extension Point #3 actions (`new_daily_note`).
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(req_ptr: i32, req_len: i32) -> i64 {
    // SAFETY: host writes valid bytes into an allocation returned by `singularity_alloc`.
    let bytes = unsafe { read_guest_slice(req_ptr, req_len) };
    let Ok(json_str) = core::str::from_utf8(bytes) else {
        return 0;
    };
    let out = handle_action_triggered_json(json_str);
    publish_output(out.into_bytes())
}

#[cfg(any(target_arch = "wasm32", test))]
fn handle_action_triggered_json(req_json: &str) -> String {
    let Some(ev) = json::parse_json(req_json) else {
        return r#"{"handled":false}"#.to_owned();
    };
    if ev.get("action_id").and_then(json::Json::as_str) == Some("new_daily_note") {
        VAULT_STATE.with(|cell| cell.borrow_mut().pending_open_daily = true);
        return r#"{"handled":true,"undo_label":"Open Daily Note","ops":[],"open_panel_id":"vault","notice":"Opened daily note"}"#.to_owned();
    }
    r#"{"handled":false}"#.to_owned()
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
    fn vault_mount_parse_delta_checkbox_focus_pin_and_conflict() {
        let mut st = state::VaultState::new();
        let mount = st.handle_event("vault", r#"{"type":"mount","has_secret_slots":{}}"#);
        assert!(mount.contains("\"rich_text_editor\""));
        assert!(mount.contains("\"cloud_files_list\""));

        let listed = st.handle_event(
            "vault",
            r#"{"type":"cloud_files_listed","req_id":2,"path":"","entries":[],"cloud_connected":false}"#,
        );
        assert!(listed.contains("Welcome.md"));
        assert!(listed.contains("\"rich_text_load\""));
        assert!(listed.contains("\"heading1\""));

        // Delta edits trigger live decorations + mark dirty WITHOUT immediate cloud write.
        let delta = st.handle_event(
            "vault",
            r#"{"type":"rich_text_delta","doc_id":"active_note","revision":2,"delta":{"offset":0,"delete_len":0,"insert_text":"- [ ] Test [[Wel\n"},"cursor_byte":17}"#,
        );
        assert!(delta.contains("\"rich_text_set_decorations\""));
        assert!(!delta.contains("\"cloud_files_write\""));

        // Debounced flush commits the dirty note write.
        let flushed = st.handle_event(
            "vault",
            r#"{"type":"rich_text_flush","doc_id":"active_note"}"#,
        );
        assert!(flushed.contains("\"cloud_files_write\""));

        // Checkbox toggle emits RichTextApplyDelta.
        let toggle = st.handle_event(
            "vault",
            r#"{"type":"rich_text_link_clicked","doc_id":"active_note","target":"checkbox:2","span_start":0,"span_end":6}"#,
        );
        assert!(toggle.contains("\"rich_text_apply_delta\""));
        assert!(toggle.contains("[x]"));

        // [[@42]] emits FocusElement.
        let focus = st.handle_event(
            "vault",
            r#"{"type":"rich_text_link_clicked","doc_id":"active_note","target":"@42","span_start":0,"span_end":3}"#,
        );
        assert!(focus.contains("\"focus_element\""));
        assert!(focus.contains("42"));

        // Pin to Board emits 1-Undo CreateMarkdownNoteCard.
        let pin = st.handle_event(
            "vault",
            r#"{"type":"ui","panel_id":"vault","node_id":12,"kind":{"event":"clicked"}}"#,
        );
        assert!(pin.contains("\"create_markdown_note_card\""));

        // Conflict triggers Keep Local / Keep Remote banner.
        let conflict = st.handle_event(
            "vault",
            r#"{"type":"cloud_file_written","req_id":99,"path":"Welcome.md","ok":false,"conflict":{"path":"Welcome.md","local_modified_time":"t1","remote_modified_time":"t2","remote_content":"remote"}}"#,
        );
        assert!(conflict.contains("Keep Local"));
        assert!(conflict.contains("Keep Remote"));
    }

    #[test]
    fn vault_daily_date_search_mkdir_rename_and_trash() {
        let mut st = state::VaultState::new();
        let _ = st.handle_event(
            "vault",
            r#"{"type":"mount","has_secret_slots":{},"today_iso":"2026-12-23"}"#,
        );
        let daily = st.handle_event(
            "vault",
            r#"{"type":"ui","panel_id":"vault","node_id":11,"kind":{"event":"clicked"}}"#,
        );
        assert!(daily.contains("Daily/2026-12-23.md"), "got {daily}");

        let _ = st.handle_event(
            "vault",
            r#"{"type":"cloud_files_listed","req_id":2,"path":"","entries":[{"path":"Welcome.md","is_dir":false,"size_bytes":10,"modified_time":"t","sync_state":"local_only"},{"path":"Projects/Alpha.md","is_dir":false,"size_bytes":10,"modified_time":"t","sync_state":"local_only"}],"cloud_connected":false}"#,
        );
        let filtered = st.handle_event(
            "vault",
            r#"{"type":"ui","panel_id":"vault","node_id":16,"kind":{"event":"text_changed","value":"alpha"}}"#,
        );
        assert!(filtered.contains("Alpha"), "got {filtered}");
        assert!(!filtered.contains("Welcome"), "got {filtered}");
        assert!(filtered.contains("\"replace_node\""), "got {filtered}");
        assert!(filtered.contains("\"drag_payload\""), "got {filtered}");

        // Drag-to-canvas pins note directly at exact world coordinates.
        let dropped = st.handle_event(
            "vault",
            r#"{"type":"ui","panel_id":"vault","node_id":200,"kind":{"event":"dropped_on_canvas","payload":"Projects/Alpha.md","world_x":123.5,"world_y":456.0}}"#,
        );
        assert!(dropped.contains("\"cloud_files_read\""), "got {dropped}");
        let pinned = st.handle_event(
            "vault",
            r#"{"type":"cloud_file_read","req_id":10,"path":"Projects/Alpha.md","content":"Hello Alpha","sync_state":"local_only"}"#,
        );
        assert!(
            pinned.contains("\"create_markdown_note_card\""),
            "got {pinned}"
        );
        assert!(
            pinned.contains("\"x\":123.5") && pinned.contains("\"y\":456"),
            "got {pinned}"
        );

        // Command Palette action queues daily note open.
        let act = handle_action_triggered_json(
            r#"{"action_id":"new_daily_note","surface":"command_palette"}"#,
        );
        assert!(act.contains("\"open_panel_id\":\"vault\""), "got {act}");
        VAULT_STATE.with(|c| {
            assert!(c.borrow().pending_open_daily);
            c.borrow_mut().pending_open_daily = false;
        });
    }

    #[test]
    fn parser_handles_50kb_note_under_decoration_cap() {
        let mut big = String::with_capacity(52_000);
        for i in 0..900usize {
            big.push_str(&format!(
                "## Section {i}\n- [ ] Task with **bold** and [[Note-{i}]] and `code`\n"
            ));
        }
        assert!(big.len() > 50_000);
        let decs = markdown_parse::parse_markdown_decorations(&big);
        assert!(!decs.is_empty());
        assert!(decs.len() <= markdown_parse::MAX_DECORATIONS);
    }
}
