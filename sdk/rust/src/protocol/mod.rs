//! Builders for `PluginElementEventResult`, `PluginPanelOutcome`, `PluginHostRequest`, and `PluginBoardOp`.

mod board_ops;
mod board_ops_ext;
mod board_styles;
mod ext_outcomes;
mod hud_specs;
mod requests;
mod requests_ext;
mod requests_hud;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_specs;
mod tool;

use crate::json::JsonWriter;

pub use board_ops::BoardOp;
pub use board_ops_ext::{
    ConnectElementsSpec, ConnectorStyleOpts, CreateStyleOpts, MarkdownNoteCardSpec,
    MindmapBranchSpec, PluginElementCreateSpec, UrlCardCreateSpec,
};
pub use board_styles::{
    ConnectorArrowEnd, ConnectorLineStyle, ConnectorSide, CreateElementKind, ElementCaps,
    FallbackSummary, PortDirection, PortSpec, PortValueKind, SHAPE_KINDS, SurfacePatch,
    TextStylePatch,
};
pub use ext_outcomes::{ActionOutcomeBuilder, McpToolOutcomeBuilder};
pub use hud_specs::{
    HudAudioSource, HudShaderRegisterSpec, HudShaderUniformUpdate, MeasureTextItem, PanelDockSide,
    UiPanelAnchor,
};
pub use requests::HostRequest;
pub use requests_ext::{ConflictResolutionChoice, FsPickReadSpec, HttpStreamStartSpec};
pub use requests_hud::AudioPlayOpts;
pub use tool::{ToolOutcomeBuilder, ToolPreviewColor, ToolPreviewShape};

/// Builder for JSON `PluginElementEventResult` returned from `on_element_event` / `on_port_input`.
#[derive(Debug, Default)]
pub struct ElementEventResultBuilder {
    handled: bool,
    undo_label: Option<String>,
    new_state_raw: Option<String>,
    new_fallback_raw: Option<String>,
    port_outputs: Vec<String>,
    dirty_surfaces: Vec<u64>,
    new_blob_refs: Vec<String>,
    open_panel_id: Option<String>,
    host_requests: Vec<String>,
}

impl ElementEventResultBuilder {
    #[must_use]
    pub fn handled(handled: bool) -> Self {
        Self {
            handled,
            ..Self::default()
        }
    }
    pub fn undo_label(&mut self, label: &str) -> &mut Self {
        self.undo_label = Some(label.to_owned());
        self
    }
    pub fn new_state_raw(&mut self, raw_json: &str) -> &mut Self {
        self.new_state_raw = Some(raw_json.to_owned());
        self
    }
    pub fn fallback(
        &mut self,
        title: &str,
        subtitle: &str,
        searchable: &str,
        preview_blob_ref: Option<&str>,
    ) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("title", title)
            .field_str("subtitle", subtitle)
            .field_str("searchable_text", searchable);
        if let Some(bref) = preview_blob_ref {
            w.field_str("preview_blob_ref", bref);
        }
        w.end_object();
        self.new_fallback_raw = Some(w.finish_string());
        self
    }
    pub fn port_output_raw(&mut self, port: &str, value_json: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("port", port)
            .field_raw("value", value_json)
            .end_object();
        self.port_outputs.push(w.finish_string());
        self
    }
    pub fn dirty_surface(&mut self, handle: u64) -> &mut Self {
        self.dirty_surfaces.push(handle);
        self
    }
    pub fn blob_ref(&mut self, blob_ref: &str) -> &mut Self {
        self.new_blob_refs.push(blob_ref.to_owned());
        self
    }
    pub fn open_panel(&mut self, panel_id: &str) -> &mut Self {
        self.open_panel_id = Some(panel_id.to_owned());
        self
    }
    pub fn host_request_raw(&mut self, req_json: &str) -> &mut Self {
        self.host_requests.push(req_json.to_owned());
        self
    }
    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut w = JsonWriter::new();
        w.begin_object().field_bool("handled", self.handled);
        if let Some(lbl) = self.undo_label.as_deref() {
            w.field_str("undo_label", lbl);
        }
        if let Some(st) = self.new_state_raw.as_deref() {
            w.field_raw("new_state", st);
        }
        if let Some(fb) = self.new_fallback_raw.as_deref() {
            w.field_raw("new_fallback", fb);
        }
        push_raw_array(&mut w, "port_outputs", &self.port_outputs);
        if !self.dirty_surfaces.is_empty() {
            w.begin_field_array("dirty_surfaces");
            for h in &self.dirty_surfaces {
                w.val_u64(*h);
            }
            w.end_array();
        }
        if !self.new_blob_refs.is_empty() {
            w.begin_field_array("new_blob_refs");
            for b in &self.new_blob_refs {
                w.val_str(b);
            }
            w.end_array();
        }
        if let Some(pid) = self.open_panel_id.as_deref() {
            w.field_str("open_panel_id", pid);
        }
        push_raw_array(&mut w, "host_requests", &self.host_requests);
        w.end_object();
        w.finish_bytes()
    }
}

/// Builder for JSON or 1-hop `SHFE` v1 `PluginPanelOutcome` returned from `on_panel_event`.
#[derive(Debug, Default)]
pub struct PanelOutcomeBuilder {
    hud_scene_raw: Option<String>,
    scene_patch_raw: Option<String>,
    host_requests: Vec<String>,
}

impl PanelOutcomeBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn hud_scene_raw(&mut self, scene_json: &str) -> &mut Self {
        self.hud_scene_raw = Some(scene_json.to_owned());
        self
    }
    pub fn scene_patch_raw(&mut self, patch_json: &str) -> &mut Self {
        self.scene_patch_raw = Some(patch_json.to_owned());
        self
    }
    pub fn host_request_raw(&mut self, req_json: &str) -> &mut Self {
        self.host_requests.push(req_json.to_owned());
        self
    }
    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut w = JsonWriter::new();
        w.begin_object();
        if let Some(s) = self.hud_scene_raw.as_deref() {
            w.field_raw("hud_scene", s);
        }
        if let Some(p) = self.scene_patch_raw.as_deref() {
            w.field_raw("scene_patch", p);
        }
        push_raw_array(&mut w, "host_requests", &self.host_requests);
        w.end_object();
        w.finish_bytes()
    }
    /// Packs JSON outcome, inline `SHDL` drawlists, and inline `SPSF` surfaces into a single
    /// 1-hop binary `SHFE` v1 envelope.
    #[must_use]
    pub fn finish_shfe(
        &self,
        shdl_surfaces: &[(u32, &[u8])],
        spsf_surfaces: &[(u32, &[u8])],
    ) -> Vec<u8> {
        let json = self.finish();
        crate::kernel::encode_shfe(&json, shdl_surfaces, spsf_surfaces)
    }
}

fn push_raw_array(w: &mut JsonWriter, key: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    w.begin_field_array(key);
    for item in items {
        w.val_raw(item);
    }
    w.end_array();
}
