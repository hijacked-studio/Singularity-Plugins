//! Singularity Calculator Floating HUD Overlay Plugin (Core WASM Guest ABI v1).
//!
//! Zero-dependency Rust WASM guest providing Standard & Scientific modes, recursive-descent
//! expression evaluation, memory registers, persistent history tape (`storage_kv`), 1-click Copy,
//! and Pin to Canvas (`board_write`).

mod expr;
mod expr_funcs;
mod json;
mod state;
mod state_kv;
mod state_ops;
#[cfg(test)]
mod tests;
mod ui;
mod ui_keys;

use std::cell::RefCell;

use state::CalcApp;

const ABI_VERSION: i32 = 1;

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static APP: RefCell<CalcApp> = RefCell::new(CalcApp::new());
}

fn return_bytes(bytes: &[u8]) -> i64 {
    OUT_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        buf.extend_from_slice(bytes);
        let ptr = buf.as_ptr() as usize as u64;
        let len = buf.len() as u64;
        (ptr | (len << 32)) as i64
    })
}

fn read_utf8<'a>(ptr: i32, len: i32) -> &'a str {
    if ptr == 0 || len <= 0 {
        return "";
    }
    // SAFETY: Core ABI v1 host guarantees `ptr..ptr+len` is a valid allocation returned by
    // `singularity_alloc` and remains alive for the synchronous duration of this call.
    let bytes = unsafe { std::slice::from_raw_parts(ptr as u32 as *const u8, len as usize) };
    std::str::from_utf8(bytes).unwrap_or("")
}

/// Returns the Core WASM Guest ABI version supported by this plugin (`1`).
#[unsafe(no_mangle)]
pub extern "C" fn singularity_abi_version() -> i32 {
    ABI_VERSION
}

/// Allocates a guest buffer of `len` bytes for host-to-guest input payloads.
#[unsafe(no_mangle)]
pub extern "C" fn singularity_alloc(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr as usize as i32
}

/// Releases a guest buffer previously returned by `singularity_alloc`.
#[unsafe(no_mangle)]
pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
    if ptr == 0 || len <= 0 {
        return;
    }
    // SAFETY: Reclaims the exact `Vec<u8>` capacity previously leaked by `singularity_alloc`.
    unsafe {
        let _ = Vec::from_raw_parts(ptr as u32 as *mut u8, 0, len as usize);
    }
}

/// Handles floating HUD panel lifecycle, UI interactions, KV replies, and board-op results.
#[unsafe(no_mangle)]
pub extern "C" fn on_panel_event(_pp: i32, _pl: i32, ep: i32, el: i32) -> i64 {
    let ev = read_utf8(ep, el);
    let out = APP.with(|cell| cell.borrow_mut().handle_panel_event(ev));
    return_bytes(out.as_bytes())
}

/// Handles the Command Palette `open_calculator` action by expanding the HUD overlay.
#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(_rp: i32, _rl: i32) -> i64 {
    return_bytes(br#"{"handled":true,"open_panel_id":"calculator"}"#)
}
