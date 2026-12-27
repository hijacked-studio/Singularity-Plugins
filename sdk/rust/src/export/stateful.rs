//! Stateful [`crate::SingularityStatefulPlugin`] ABI export macro.

/// Generates all Core WASM Guest ABI v1 `extern "C"` exports (plus HUD v2 pull hooks) backed
/// by a single thread-local instance of a [`crate::SingularityStatefulPlugin`] type.
#[macro_export]
macro_rules! export_plugin_stateful {
    ($plugin_ty:ty) => {
        ::std::thread_local! {
            static __SINGULARITY_PLUGIN_INSTANCE: ::core::cell::RefCell<::core::option::Option<$plugin_ty>> =
                const { ::core::cell::RefCell::new(::core::option::Option::None) };
        }
        fn __with_plugin<R>(f: impl ::core::ops::FnOnce(&mut $plugin_ty) -> R) -> R {
            __SINGULARITY_PLUGIN_INSTANCE.with(|cell| {
                let mut slot = cell.borrow_mut();
                let inst = slot.get_or_insert_with(<$plugin_ty as ::core::default::Default>::default);
                f(inst)
            })
        }
        #[unsafe(no_mangle)] pub extern "C" fn singularity_abi_version() -> i32 { 1 }
        #[unsafe(no_mangle)] pub extern "C" fn singularity_alloc(len: i32) -> i32 {
            if len <= 0 { return 0; }
            let mut buf = ::std::vec::Vec::<u8>::with_capacity(len as usize);
            let ptr = buf.as_mut_ptr();
            ::std::mem::forget(buf);
            ptr as usize as i32
        }
        #[unsafe(no_mangle)] pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
            if ptr != 0 && len > 0 {
                // SAFETY: Reclaims an allocation created by `singularity_alloc` with identical `len`.
                unsafe { let _ = ::std::vec::Vec::from_raw_parts(ptr as u32 as *mut u8, 0, len as usize); }
            }
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_element_render(eid: i64, sp: i32, sl: i32, w: f32, h: f32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::render_element(p, eid as u64, unsafe { $crate::read_slice(sp, sl) }, w, h));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_element_event(eid: i64, sp: i32, sl: i32, ep: i32, el: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_element_event(p, eid as u64, unsafe { $crate::read_slice(sp, sl) }, unsafe { $crate::read_slice(ep, el) }));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_panel_event(pp: i32, pl: i32, ep: i32, el: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(pp, pl) }).unwrap_or("");
            // SAFETY: Host guarantees valid guest slice bounds.
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_panel_event(p, panel, unsafe { $crate::read_slice(ep, el) }));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_hud_drawlist_render(pp: i32, pl: i32, sid: i32, w: f32, h: f32, scale: f32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(pp, pl) }).unwrap_or("");
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_hud_drawlist_render(p, panel, sid.max(0) as u32, w, h, scale));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_hud_surface_render(pp: i32, pl: i32, sid: i32, mw: i32, mh: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(pp, pl) }).unwrap_or("");
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_hud_surface_render(p, panel, sid.max(0) as u32, mw.max(0) as u32, mh.max(0) as u32));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_port_input(eid: i64, sp: i32, sl: i32, pp: i32, pl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_port_input(p, eid as u64, unsafe { $crate::read_slice(sp, sl) }, unsafe { $crate::read_slice(pp, pl) }));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_tool_event(tp: i32, tl: i32, ep: i32, el: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            let tool = ::core::str::from_utf8(unsafe { $crate::read_slice(tp, tl) }).unwrap_or("");
            // SAFETY: Host guarantees valid guest slice bounds.
            let out = __with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_tool_event(p, tool, unsafe { $crate::read_slice(ep, el) }));
            $crate::store_output(&out)
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_import_file(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_import_file(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_export_board(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_export_board(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_unfurl_url(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_unfurl_url(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_mcp_tool_call(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_mcp_tool_call(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_pixel_surface_render(eid: i64, h: i64, sp: i32, sl: i32, mw: i32, mh: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::render_pixel_surface(p, eid as u64, h as u64, unsafe { $crate::read_slice(sp, sl) }, mw.max(0) as u32, mh.max(0) as u32)))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_shader_spec(eid: i64, h: i64, sp: i32, sl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::shader_spec(p, eid as u64, h as u64, unsafe { $crate::read_slice(sp, sl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_action_triggered(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_action_triggered(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_element_changed(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_element_changed(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_selection_changed(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_selection_changed(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_connector_changed(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_connector_changed(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_host_event(rp: i32, rl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_host_event(p, unsafe { $crate::read_slice(rp, rl) })))
        }
        #[unsafe(no_mangle)] pub extern "C" fn on_state_migrate(eid: i64, fv: i32, tv: i32, sp: i32, sl: i32) -> i64 {
            // SAFETY: Host guarantees valid guest slice bounds.
            $crate::store_output(&__with_plugin(|p| <$plugin_ty as $crate::SingularityStatefulPlugin>::on_state_migrate(p, eid as u64, fv.max(0) as u32, tv.max(0) as u32, unsafe { $crate::read_slice(sp, sl) })))
        }
    };
}
