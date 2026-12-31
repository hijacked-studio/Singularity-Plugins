//! Official Singularity Palette Studio plugin (`singularity:plugin@2.0.0`).

#[forbid(unsafe_code)]
mod board_ops;
#[forbid(unsafe_code)]
mod color;
#[forbid(unsafe_code)]
mod extensions;
#[forbid(unsafe_code)]
mod harmony;
#[forbid(unsafe_code)]
mod hud;
#[forbid(unsafe_code)]
mod hud_actions;
#[forbid(unsafe_code)]
mod hud_io;
#[forbid(unsafe_code)]
mod hud_paint_bottom;
#[forbid(unsafe_code)]
mod hud_paint_library;
#[forbid(unsafe_code)]
mod hud_paint_popover;
#[forbid(unsafe_code)]
mod hud_paint_top;
#[forbid(unsafe_code)]
mod hud_scene;
#[forbid(unsafe_code)]
mod hud_scene_aux;
#[forbid(unsafe_code)]
mod layout;
#[forbid(unsafe_code)]
mod mcp;
#[forbid(unsafe_code)]
mod paint_helpers;
#[forbid(unsafe_code)]
mod presets;
#[forbid(unsafe_code)]
mod theme;

#[cfg(test)]
mod tests;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_mcp;

use singularity_plugin_sdk::{SingularityStatefulPlugin, export_plugin_stateful};

/// Stateful `com.singularity.palette-studio` plugin entrypoint.
#[derive(Default)]
struct PaletteStudioPlugin {
    hud: hud::HudState,
}

impl SingularityStatefulPlugin for PaletteStudioPlugin {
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

    fn on_action_triggered(&mut self, req_json: &[u8]) -> Vec<u8> {
        extensions::handle_action_triggered(&mut self.hud, req_json)
    }

    fn on_export_board(&mut self, req_json: &[u8]) -> Vec<u8> {
        extensions::handle_export_board(&self.hud, req_json)
    }

    fn on_mcp_tool_call(&mut self, req_json: &[u8]) -> Vec<u8> {
        mcp::handle_mcp_tool_call(&mut self.hud, req_json)
    }
}

export_plugin_stateful!(PaletteStudioPlugin);
