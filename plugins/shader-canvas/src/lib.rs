//! Built-in Phase 5 Reference Plugin (`com.singularity.shader-canvas`) dogfooding `sdk/rust`.

mod pixel_canvas;
mod shader_elem;
mod state;

use singularity_plugin_sdk::{SingularityPlugin, export_plugin};
use state::{PixelCanvasState, ShaderCanvasState};

#[derive(Default)]
pub struct ShaderCanvasPlugin;

impl SingularityPlugin for ShaderCanvasPlugin {
    fn render_element(&self, _elem_id: u64, state_json: &[u8], width: f32, height: f32) -> Vec<u8> {
        let s = core::str::from_utf8(state_json).unwrap_or("");
        if s.contains("brush_gen") {
            pixel_canvas::render_display_list(
                &PixelCanvasState::from_json(state_json),
                width,
                height,
            )
        } else {
            shader_elem::render_display_list(
                &ShaderCanvasState::from_json(state_json),
                width,
                height,
            )
        }
    }

    fn on_element_event(&self, _elem_id: u64, state_json: &[u8], event_json: &[u8]) -> Vec<u8> {
        let s = core::str::from_utf8(state_json).unwrap_or("");
        let ev = core::str::from_utf8(event_json).unwrap_or("");
        if s.contains("brush_gen") {
            pixel_canvas::handle_event(state_json, ev)
        } else {
            shader_elem::handle_event(state_json, ev)
        }
    }

    fn render_pixel_surface(
        &self,
        _elem_id: u64,
        handle: u64,
        state_json: &[u8],
        max_width: u32,
        max_height: u32,
    ) -> Vec<u8> {
        if handle != pixel_canvas::SURFACE_HANDLE {
            return Vec::new();
        }
        pixel_canvas::render_surface_frame(
            &PixelCanvasState::from_json(state_json),
            max_width,
            max_height,
        )
    }

    fn shader_spec(&self, _elem_id: u64, handle: u64, state_json: &[u8]) -> Vec<u8> {
        if handle != shader_elem::SHADER_HANDLE {
            return Vec::new();
        }
        shader_elem::build_shader_spec(&ShaderCanvasState::from_json(state_json))
    }

    fn on_action_triggered(&self, req_json: &[u8]) -> Vec<u8> {
        let req = core::str::from_utf8(req_json).unwrap_or("");
        if !req.contains(r#""action_id":"next_palette""#) {
            return br#"{"handled":false}"#.to_vec();
        }
        let target_slice = extract_first_selection_obj(req).unwrap_or(req);
        let Some(elem_id) = singularity_plugin_sdk::json_extract_u64(target_slice, "element_id")
            .or_else(|| singularity_plugin_sdk::json_extract_u64(req, "target_element_id"))
        else {
            return br#"{"handled":false}"#.to_vec();
        };
        let state_slice = extract_nested_obj(target_slice, "plugin_state").unwrap_or(target_slice);
        let is_pixel = state_slice.contains(r#""brush_gen""#);
        let (next_state, pal_num, title, sub) = if is_pixel {
            let mut st = PixelCanvasState::from_json(state_slice.as_bytes());
            st.palette = (st.palette + 1) % 3;
            st.brush_gen = 0;
            (st.to_json(), st.palette + 1, "Pixel Canvas", st.subtitle())
        } else {
            let mut st = ShaderCanvasState::from_json(state_slice.as_bytes());
            st.palette = (st.palette + 1) % 3;
            (st.to_json(), st.palette + 1, "Shader Canvas", st.subtitle())
        };
        format!(
            r#"{{"handled":true,"undo_label":"Cycle Palette","ops":[{{"kind":"update_element","element_id":{elem_id},"plugin_state":{next_state},"plugin_fallback":{{"title":"{title}","subtitle":"{sub}","searchable_text":"{title} {sub}"}}}}],"notice":"Switched palette to P{pal_num}"}}"#
        )
        .into_bytes()
    }
}

fn extract_first_selection_obj(json: &str) -> Option<&str> {
    let key = if json.contains(r#""selected_elements":"#) {
        r#""selected_elements":"#
    } else {
        r#""selection":"#
    };
    let idx = json.find(key)?;
    let after = json.get(idx + key.len()..)?;
    let arr_start = after.find('[')?;
    let item_start = after.get(arr_start + 1..)?.find('{')?;
    let base = idx + key.len() + arr_start + 1 + item_start;
    slice_balanced_obj(json.get(base..)?)
}

fn extract_nested_obj<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!(r#""{key}":"#);
    let idx = json.find(&pat)?;
    let after = json.get(idx + pat.len()..)?;
    let start = after.find('{')?;
    slice_balanced_obj(after.get(start..)?)
}

fn slice_balanced_obj(s: &str) -> Option<&str> {
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    for (i, ch) in s.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return s.get(..=i);
                }
            }
            _ => {}
        }
    }
    None
}

export_plugin!(ShaderCanvasPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_and_shader_elements_produce_valid_outputs() {
        let plugin = ShaderCanvasPlugin;
        let pix_state = br#"{"brush_gen":0,"brush_x":128,"brush_y":128,"mode":0,"palette":0}"#;
        let pix_dl = plugin.render_element(1, pix_state, 300.0, 320.0);
        assert_eq!(&pix_dl[0..4], &0x5350_444Cu32.to_le_bytes());

        let spsf = plugin.render_pixel_surface(1, 1, pix_state, 256, 256);
        assert_eq!(spsf.len(), 32 + 256 * 256 * 4);
        assert_eq!(&spsf[0..4], &0x5350_5346u32.to_le_bytes());

        let painted = plugin.on_element_event(
            1,
            pix_state,
            br#"{"type":"click","region_id":1,"local_x":120.0,"local_y":120.0}"#,
        );
        let painted_str = String::from_utf8(painted).expect("utf8");
        assert!(painted_str.contains(r#""dirty_surfaces":[1]"#));

        let sh_state = br#"{"palette":1,"playing":true,"speed":1.0}"#;
        let sh_spec = plugin.shader_spec(2, 2, sh_state);
        let sh_str = String::from_utf8(sh_spec).expect("utf8");
        assert!(sh_str.contains("plugin_fragment"));
        assert!(sh_str.contains(r#""target_fps":30"#));

        let dragged = plugin.on_element_event(
            1,
            pix_state,
            br#"{"type":"pointer_move","region_id":1,"local_x":150.0,"local_y":150.0}"#,
        );
        let drag_str = String::from_utf8(dragged).expect("utf8");
        assert!(drag_str.contains(r#""dirty_surfaces":[1]"#));

        let wheel = plugin.on_element_event(
            2,
            sh_state,
            br#"{"type":"wheel","region_id":9,"local_x":100.0,"local_y":100.0,"delta_x":0.0,"delta_y":-10.0}"#,
        );
        let wheel_str = String::from_utf8(wheel).expect("utf8");
        assert!(wheel_str.contains(r#""speed":1.25"#), "got: {wheel_str}");

        let act = plugin.on_action_triggered(
            br#"{"action_id":"next_palette","selected_elements":[{"element_id":42,"plugin_state":{"palette":0,"playing":true,"speed":1.0}}]}"#,
        );
        let act_str = String::from_utf8(act).expect("utf8");
        assert!(
            act_str.contains(r#""kind":"update_element""#),
            "got: {act_str}"
        );
        assert!(act_str.contains(r#""palette":1"#), "got: {act_str}");
        assert!(act_str.contains(r#""notice":"Switched palette to P2""#));
    }
}
