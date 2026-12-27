//! Core WASM Guest ABI v1 trait and output buffer management.

use std::cell::RefCell;

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Packs `(ptr, len)` into the Core ABI v1 `i64` return format.
#[inline]
#[must_use]
pub const fn pack_ptr_len(ptr: u32, len: u32) -> i64 {
    ((ptr as u64) | ((len as u64) << 32)) as i64
}

/// Copies `bytes` into the reusable thread-local guest output buffer and returns packed `(ptr, len)`.
pub fn store_output(bytes: &[u8]) -> i64 {
    if bytes.is_empty() {
        return 0;
    }
    OUT_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        buf.extend_from_slice(bytes);
        pack_ptr_len(buf.as_ptr() as usize as u32, buf.len() as u32)
    })
}

/// Safely reads a host-supplied `(ptr, len)` buffer passed into a WASM guest export.
///
/// # Safety
/// Caller must ensure `ptr..ptr + len` references a valid allocation returned by `singularity_alloc`.
pub unsafe fn read_slice<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    // SAFETY: Guaranteed by Core ABI v1 host contract for every export invocation.
    unsafe { std::slice::from_raw_parts(ptr as u32 as *const u8, len as usize) }
}

/// Trait implemented by Rust Singularity plugins; override only the hooks your manifest declares.
pub trait SingularityPlugin: Default {
    fn render_element(
        &self,
        _elem_id: u64,
        _state_json: &[u8],
        _width: f32,
        _height: f32,
    ) -> Vec<u8> {
        Vec::new()
    }

    fn on_element_event(&self, _elem_id: u64, _state_json: &[u8], _event_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_panel_event(&self, _panel_id: &str, _event_json: &[u8]) -> Vec<u8> {
        br#"{}"#.to_vec()
    }

    fn on_hud_drawlist_render(
        &self,
        _panel_id: &str,
        _surface_id: u32,
        _width_pt: f32,
        _height_pt: f32,
        _scale_factor: f32,
    ) -> Vec<u8> {
        Vec::new()
    }

    fn on_hud_surface_render(
        &self,
        _panel_id: &str,
        _surface_id: u32,
        _max_width: u32,
        _max_height: u32,
    ) -> Vec<u8> {
        Vec::new()
    }

    fn on_port_input(&self, _elem_id: u64, _state_json: &[u8], _payload_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_tool_event(&self, _tool_id: &str, _event_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_import_file(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_export_board(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"ok":false,"error":"unsupported"}"#.to_vec()
    }

    fn on_unfurl_url(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_mcp_tool_call(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"ok":false,"error":"unsupported"}"#.to_vec()
    }

    fn render_pixel_surface(
        &self,
        _elem_id: u64,
        _handle: u64,
        _state_json: &[u8],
        _max_width: u32,
        _max_height: u32,
    ) -> Vec<u8> {
        Vec::new()
    }

    fn shader_spec(&self, _elem_id: u64, _handle: u64, _state_json: &[u8]) -> Vec<u8> {
        Vec::new()
    }

    fn on_action_triggered(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_element_changed(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_selection_changed(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_connector_changed(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_host_event(&self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }

    fn on_state_migrate(
        &self,
        _elem_id: u64,
        _from_version: u32,
        _to_version: u32,
        state_json: &[u8],
    ) -> Vec<u8> {
        let mut out = br#"{"state":"#.to_vec();
        out.extend_from_slice(if state_json.is_empty() {
            b"{}"
        } else {
            state_json
        });
        out.push(b'}');
        out
    }
}

/// Stateful plugin trait receiving `&mut self` across calls inside [`crate::export_plugin_stateful!`].
/// Ideal for HUD panels and custom tools without hand-rolling `thread_local! RefCell`.
pub trait SingularityStatefulPlugin: Default {
    fn render_element(
        &mut self,
        _elem_id: u64,
        _state_json: &[u8],
        _width: f32,
        _height: f32,
    ) -> Vec<u8> {
        Vec::new()
    }
    fn on_element_event(
        &mut self,
        _elem_id: u64,
        _state_json: &[u8],
        _event_json: &[u8],
    ) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_panel_event(&mut self, _panel_id: &str, _event_json: &[u8]) -> Vec<u8> {
        br#"{}"#.to_vec()
    }
    fn on_hud_drawlist_render(
        &mut self,
        _panel_id: &str,
        _surface_id: u32,
        _width_pt: f32,
        _height_pt: f32,
        _scale_factor: f32,
    ) -> Vec<u8> {
        Vec::new()
    }
    fn on_hud_surface_render(
        &mut self,
        _panel_id: &str,
        _surface_id: u32,
        _max_width: u32,
        _max_height: u32,
    ) -> Vec<u8> {
        Vec::new()
    }
    fn on_port_input(
        &mut self,
        _elem_id: u64,
        _state_json: &[u8],
        _payload_json: &[u8],
    ) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_tool_event(&mut self, _tool_id: &str, _event_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_import_file(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_export_board(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"ok":false,"error":"unsupported"}"#.to_vec()
    }
    fn on_unfurl_url(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_mcp_tool_call(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"ok":false,"error":"unsupported"}"#.to_vec()
    }
    fn render_pixel_surface(
        &mut self,
        _elem_id: u64,
        _handle: u64,
        _state_json: &[u8],
        _max_width: u32,
        _max_height: u32,
    ) -> Vec<u8> {
        Vec::new()
    }
    fn shader_spec(&mut self, _elem_id: u64, _handle: u64, _state_json: &[u8]) -> Vec<u8> {
        Vec::new()
    }
    fn on_action_triggered(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_element_changed(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_selection_changed(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_connector_changed(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_host_event(&mut self, _req_json: &[u8]) -> Vec<u8> {
        br#"{"handled":false}"#.to_vec()
    }
    fn on_state_migrate(
        &mut self,
        _elem_id: u64,
        _from_version: u32,
        _to_version: u32,
        state_json: &[u8],
    ) -> Vec<u8> {
        let mut out = br#"{"state":"#.to_vec();
        out.extend_from_slice(if state_json.is_empty() {
            b"{}"
        } else {
            state_json
        });
        out.push(b'}');
        out
    }
}
