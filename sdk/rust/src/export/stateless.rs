//! Stateless [`crate::SingularityPlugin`] ABI export macro.

/// Generates all Core WASM Guest ABI v1 `extern "C"` exports (3 core + 17 hooks + 2 HUD v2 pull
/// hooks) for a type implementing [`crate::SingularityPlugin`].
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
        pub extern "C" fn on_hud_drawlist_render(
            panel_ptr: i32,
            panel_len: i32,
            surface_id: i32,
            width_pt: f32,
            height_pt: f32,
            scale_factor: f32,
        ) -> i64 {
            // SAFETY: Host guarantees input slice is a valid guest buffer for this call.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(panel_ptr, panel_len) })
                .unwrap_or("");
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_hud_drawlist_render(
                &plugin,
                panel,
                surface_id.max(0) as u32,
                width_pt,
                height_pt,
                scale_factor,
            );
            $crate::store_output(&out)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn on_hud_surface_render(
            panel_ptr: i32,
            panel_len: i32,
            surface_id: i32,
            max_width: i32,
            max_height: i32,
        ) -> i64 {
            // SAFETY: Host guarantees input slice is a valid guest buffer for this call.
            let panel = ::core::str::from_utf8(unsafe { $crate::read_slice(panel_ptr, panel_len) })
                .unwrap_or("");
            let plugin = <$plugin_ty as ::core::default::Default>::default();
            let out = <$plugin_ty as $crate::SingularityPlugin>::on_hud_surface_render(
                &plugin,
                panel,
                surface_id.max(0) as u32,
                max_width.max(0) as u32,
                max_height.max(0) as u32,
            );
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
