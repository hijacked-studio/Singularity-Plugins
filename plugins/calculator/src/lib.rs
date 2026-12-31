//! Official Singularity Calculator plugin (`singularity:plugin@2.0.0`).

#[forbid(unsafe_code)]
mod calc_types;
#[forbid(unsafe_code)]
mod canvas;
#[forbid(unsafe_code)]
mod expr;
#[forbid(unsafe_code)]
mod expr_math;
#[forbid(unsafe_code)]
mod hud;
#[forbid(unsafe_code)]
mod hud_keys;
#[forbid(unsafe_code)]
mod hud_paint;
#[forbid(unsafe_code)]
mod hud_scene;
#[forbid(unsafe_code)]
mod mcp;
#[forbid(unsafe_code)]
mod state;
#[forbid(unsafe_code)]
mod theme;

#[cfg(test)]
mod tests;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_mcp;

use singularity_plugin_sdk::{SingularityStatefulPlugin, export_plugin_stateful};

/// Stateful `com.singularity.calculator` plugin entrypoint.
#[derive(Default)]
struct CalculatorPlugin {
    hud: hud::HudState,
}

impl SingularityStatefulPlugin for CalculatorPlugin {
    fn render_element(
        &mut self,
        _elem_id: u64,
        state_json: &[u8],
        width: f32,
        height: f32,
    ) -> Vec<u8> {
        canvas::render_canvas_element(state_json, width, height)
    }

    fn on_element_event(&mut self, _elem_id: u64, state_json: &[u8], event_json: &[u8]) -> Vec<u8> {
        canvas::handle_canvas_event(state_json, event_json)
    }

    fn on_panel_event(&mut self, panel_id: &str, event_json: &[u8]) -> Vec<u8> {
        self.hud.handle_panel_event(panel_id, event_json)
    }

    fn on_hud_drawlist_render(
        &mut self,
        _panel_id: &str,
        surface_id: u32,
        width_pt: f32,
        height_pt: f32,
        _scale_factor: f32,
    ) -> Vec<u8> {
        self.hud
            .render_drawlist_pull(surface_id, width_pt, height_pt)
    }

    fn on_mcp_tool_call(&mut self, req_json: &[u8]) -> Vec<u8> {
        mcp::handle_mcp_tool_call(&mut self.hud, req_json)
    }
}

export_plugin_stateful!(CalculatorPlugin);
