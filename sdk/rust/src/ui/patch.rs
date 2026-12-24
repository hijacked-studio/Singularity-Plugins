use super::UiNodeBuilder;
use crate::json::JsonWriter;

/// Builder for incremental Tier-4 `UiPatch` payloads (all 9 `UiPatchOp` variants).
#[derive(Debug, Default)]
pub struct UiPatchBuilder {
    ops: Vec<String>,
}

impl UiPatchBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn replace_node(&mut self, node: &UiNodeBuilder) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "replace_node")
            .field_raw("node", &node.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn insert_child(&mut self, parent: u32, index: usize, node: &UiNodeBuilder) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "insert_child")
            .field_u32("parent", parent)
            .field_u64("index", index as u64)
            .field_raw("node", &node.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn remove_node(&mut self, id: u32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "remove_node")
            .field_u32("id", id)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_text(&mut self, id: u32, text: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_text")
            .field_u32("id", id)
            .field_str("text", text)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn append_text(&mut self, id: u32, delta: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "append_text")
            .field_u32("id", id)
            .field_str("delta", delta)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_checked(&mut self, id: u32, checked: bool) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_checked")
            .field_u32("id", id)
            .field_bool("checked", checked)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_slider(&mut self, id: u32, value: f32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_slider")
            .field_u32("id", id)
            .field_f32("value", value)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_selected(&mut self, id: u32, index: usize) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_selected")
            .field_u32("id", id)
            .field_u64("index", index as u64)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_disabled(&mut self, id: u32, disabled: bool) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_disabled")
            .field_u32("id", id)
            .field_bool("disabled", disabled)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    #[must_use]
    pub fn finish(&self, panel_id: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("panel_id", panel_id)
            .begin_field_array("ops");
        for op in &self.ops {
            w.val_raw(op);
        }
        w.end_array().end_object();
        w.finish_string()
    }
}
