//! Export macro generating all Core WASM Guest ABI v1 `extern "C"` symbols for a
//! [`crate::SingularityPlugin`] implementation (3 core exports + 17 hook exports).

/// Generates all Core WASM Guest ABI v1 `extern "C"` exports (3 core + all 17 hooks) for a type
/// implementing [`crate::SingularityPlugin`].
#[macro_export]
macro_rules! export_plugin {
    ($plugin_ty:ty) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn singularity_abi_version() -> i32 {
            1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn singularity_alloc(len: i32) -> i32 {
            if len <= 0 {
                return 0;
            }
            let cap = len as usize;
            let mut buf = ::std::vec::Vec::<u8>::with_capacity(cap);
            let ptr = buf.as_mut_ptr();
            ::std::mem::forget(buf);
            ptr as usize as i32
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
            if ptr == 0 || len <= 0 {
                return;
            }
            // SAFETY: Reclaims an allocation created by `singularity_alloc` with identical `len`.
            unsafe {
                let _ = ::std::vec::Vec::from_raw_parts(ptr as u32 as *mut u8, 0, len as usize);
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_element_render(
            elem_id: i64,
            state_ptr: i32,
            state_len: i32,
            width: f32,
            height: f32,
        ) -> i64 {
            // SAFETY: Host guarantees `state_ptr..state_ptr + state_len` is a valid guest buffer.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::render_element(
                &plugin,
                elem_id as u64,
                state,
                width,
                height,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_element_event(
            elem_id: i64,
            state_ptr: i32,
            state_len: i32,
            event_ptr: i32,
            event_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let event = unsafe { $crate::read_slice(event_ptr, event_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_element_event(
                &plugin,
                elem_id as u64,
                state,
                event,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_panel_event(
            panel_ptr: i32,
            panel_len: i32,
            event_ptr: i32,
            event_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(panel_ptr, panel_len) })
                .unwrap_or("");
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let event = unsafe { $crate::read_slice(event_ptr, event_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out =
                <$plugin_ty as $crate::SingularityPlugin>::on_panel_event(&plugin, panel, event);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_port_input(
            elem_id: i64,
            state_ptr: i32,
            state_len: i32,
            port_ptr: i32,
            port_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let payload = unsafe { $crate::read_slice(port_ptr, port_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_port_input(
                &plugin,
                elem_id as u64,
                state,
                payload,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_tool_event(
            tool_ptr: i32,
            tool_len: i32,
            event_ptr: i32,
            event_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let tool = ::core::str::from_utf8(unsafe { $crate::read_slice(tool_ptr, tool_len) })
                .unwrap_or("");
            // SAFETY: Host guarantees input slices are valid guest buffers for this call.
            let event = unsafe { $crate::read_slice(event_ptr, event_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out =
                <$plugin_ty as $crate::SingularityPlugin>::on_tool_event(&plugin, tool, event);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_import_file(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_import_file(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_export_board(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_export_board(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_unfurl_url(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_unfurl_url(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_mcp_tool_call(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_mcp_tool_call(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_pixel_surface_render(
            elem_id: i64,
            handle: i64,
            state_ptr: i32,
            state_len: i32,
            max_width: i32,
            max_height: i32,
        ) -> i64 {
            // SAFETY: Host guarantees `state_ptr..state_ptr + state_len` is a valid guest buffer.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::render_pixel_surface(
                &plugin,
                elem_id as u64,
                handle as u64,
                state,
                max_width.max(0) as u32,
                max_height.max(0) as u32,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_shader_spec(
            elem_id: i64,
            handle: i64,
            state_ptr: i32,
            state_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees `state_ptr..state_ptr + state_len` is a valid guest buffer.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::shader_spec(
                &plugin,
                elem_id as u64,
                handle as u64,
                state,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_action_triggered(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_action_triggered(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_element_changed(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_element_changed(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_selection_changed(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_selection_changed(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_connector_changed(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_connector_changed(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_host_event(req_ptr: i32, req_len: i32) -> i64 {
            // SAFETY: Host guarantees `req_ptr..req_ptr + req_len` is a valid guest buffer.
            let req = unsafe { $crate::read_slice(req_ptr, req_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_host_event(&plugin, req);
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_state_migrate(
            elem_id: i64,
            from_version: i32,
            to_version: i32,
            state_ptr: i32,
            state_len: i32,
        ) -> i64 {
            // SAFETY: Host guarantees `state_ptr..state_ptr + state_len` is a valid guest buffer.
            let state = unsafe { $crate::read_slice(state_ptr, state_len) };
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_state_migrate(
                &plugin,
                elem_id as u64,
                from_version.max(0) as u32,
                to_version.max(0) as u32,
                state,
            );
            $crate::store_output(&out)
        }
    };
}

/// Generates all Core WASM Guest ABI v1 `extern "C"` exports backed by a single thread-local
/// instance of a [`crate::SingularityStatefulPlugin`] type.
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
