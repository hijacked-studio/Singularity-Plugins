//! Official Singularity AI Chat plugin (`com.singularity.ai-chat`, `singularity:plugin@2.0.0`).

#[forbid(unsafe_code)]
mod hud;
#[forbid(unsafe_code)]
mod hud_actions;
#[forbid(unsafe_code)]
mod hud_agent;
#[forbid(unsafe_code)]
mod hud_agent_tools;
#[forbid(unsafe_code)]
mod hud_events;
#[forbid(unsafe_code)]
mod hud_media;
#[forbid(unsafe_code)]
mod hud_media_actions;
#[forbid(unsafe_code)]
mod hud_paint_chat;
#[forbid(unsafe_code)]
mod hud_paint_chat_blocks;
#[forbid(unsafe_code)]
mod hud_paint_chrome;
#[forbid(unsafe_code)]
mod hud_paint_media;
#[forbid(unsafe_code)]
mod hud_paint_menus;
#[forbid(unsafe_code)]
mod hud_paint_popovers;
#[forbid(unsafe_code)]
mod hud_scene;
#[forbid(unsafe_code)]
mod hud_scene_aux;
#[forbid(unsafe_code)]
mod hud_scene_parts;
#[forbid(unsafe_code)]
mod json_dom;
#[forbid(unsafe_code)]
mod layout;
#[forbid(unsafe_code)]
mod llm_req;
#[forbid(unsafe_code)]
mod llm_sse;
#[forbid(unsafe_code)]
mod mcp;
#[forbid(unsafe_code)]
mod media_api;
#[forbid(unsafe_code)]
mod media_codec;
#[forbid(unsafe_code)]
mod media_parse;
#[forbid(unsafe_code)]
mod media_sniff;
#[forbid(unsafe_code)]
mod model;
#[forbid(unsafe_code)]
mod model_io;
#[forbid(unsafe_code)]
mod models_stream;
#[forbid(unsafe_code)]
mod paint_helpers;
#[forbid(unsafe_code)]
mod paint_icons;
#[forbid(unsafe_code)]
mod providers;
#[forbid(unsafe_code)]
mod providers_data;
#[forbid(unsafe_code)]
mod text_wrap;
#[forbid(unsafe_code)]
mod theme;
#[forbid(unsafe_code)]
mod tools_exec;
#[forbid(unsafe_code)]
mod tools_fmt;
#[forbid(unsafe_code)]
mod tools_ops;
#[forbid(unsafe_code)]
mod tools_ops_ext;
#[forbid(unsafe_code)]
mod tools_schema;

#[cfg(test)]
#[forbid(unsafe_code)]
mod tests;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_mcp;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_media;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_media_e2e;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_ui;
#[cfg(test)]
#[forbid(unsafe_code)]
mod tests_ui_state;

use singularity_plugin_sdk::{
    ActionOutcomeBuilder, HostRequest, JsonWriter, SingularityStatefulPlugin,
    export_plugin_stateful,
};

use crate::hud::HudState;
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::PANEL_ID;

#[derive(Default)]
pub(crate) struct AiChatPlugin {
    pub(crate) hud: HudState,
}

fn world_outcome(open_panel_id: Option<&str>, request_repaint: bool) -> Vec<u8> {
    let mut w = JsonWriter::new();
    w.begin_object().field_bool("handled", true);
    if let Some(pid) = open_panel_id {
        w.field_str("open_panel_id", pid);
    }
    if request_repaint {
        w.begin_field_array("host_requests")
            .val_raw(&HostRequest::request_repaint_after(Some(PANEL_ID), 0))
            .end_array();
    }
    w.end_object();
    w.finish_string().into_bytes()
}

impl SingularityStatefulPlugin for AiChatPlugin {
    fn on_panel_event(&mut self, panel_id: &str, event: &[u8]) -> Vec<u8> {
        self.hud.handle_panel_event(panel_id, event)
    }

    fn on_action_triggered(&mut self, req: &[u8]) -> Vec<u8> {
        let raw = std::str::from_utf8(req).unwrap_or("{}");
        if let Some(root) = parse_json(raw) {
            let aid = root
                .get("action_id")
                .and_then(JsonValue::as_str)
                .unwrap_or("");
            if aid == "ask-about-selection"
                && let Some(items) = root.get("selected_elements").and_then(JsonValue::as_arr)
            {
                self.hud.update_selection_from_json(items);
                self.hud.attach_selection = !self.hud.selection.is_empty();
                self.hud.selection_dirty = true;
            }
        }
        let mut out = ActionOutcomeBuilder::handled(true);
        out.open_panel(PANEL_ID);
        if self.hud.panel_mounted && self.hud.selection_dirty {
            out.host_request_raw(&HostRequest::request_repaint_after(Some(PANEL_ID), 0));
        }
        out.finish()
    }

    fn on_mcp_tool_call(&mut self, req: &[u8]) -> Vec<u8> {
        mcp::handle_mcp_tool_call(&mut self.hud, req)
    }

    fn on_selection_changed(&mut self, req: &[u8]) -> Vec<u8> {
        let raw = std::str::from_utf8(req).unwrap_or("{}");
        let mut changed = false;
        if let Some(root) = parse_json(raw)
            && let Some(items) = root.get("selected").and_then(JsonValue::as_arr)
        {
            let prev_dirty = self.hud.selection_dirty;
            self.hud.selection_dirty = false;
            self.hud.update_selection_from_json(items);
            changed = self.hud.selection_dirty;
            self.hud.selection_dirty = prev_dirty || changed;
        }
        world_outcome(None, self.hud.panel_mounted && changed)
    }
}

export_plugin_stateful!(AiChatPlugin);
