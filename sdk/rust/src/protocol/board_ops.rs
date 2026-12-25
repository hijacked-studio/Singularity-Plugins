use crate::json::JsonWriter;

/// Namespace of JSON constructors matching `PluginBoardOp` wire tags (`v0.1`–`v0.3`).
pub struct BoardOp;

impl BoardOp {
    #[must_use]
    pub fn create_sticky_note(text: &str, offset_x: f32, offset_y: f32) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_sticky_note")
            .field_str("text", text)
            .field_f32("offset_x", offset_x)
            .field_f32("offset_y", offset_y)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn create_text_card(content: &str, rect: [f32; 4], font_size: Option<f32>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_text_card")
            .field_str("content", content)
            .field_f32("x", rect[0])
            .field_f32("y", rect[1])
            .field_f32("w", rect[2])
            .field_f32("h", rect[3]);
        if let Some(fs) = font_size {
            w.field_f32("font_size", fs);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn create_shape_card(shape_kind: &str, content: &str, rect: [f32; 4]) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_shape_card")
            .field_str("shape_kind", shape_kind)
            .field_str("content", content)
            .field_f32("x", rect[0])
            .field_f32("y", rect[1])
            .field_f32("w", rect[2])
            .field_f32("h", rect[3])
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn update_element(element_id: u64, fields_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "update_element")
            .field_u64("element_id", element_id);
        let trimmed = fields_json.trim();
        let trimmed = trimmed
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .unwrap_or(trimmed)
            .trim();
        if !trimmed.is_empty() {
            w.field_raw_obj_tail(trimmed);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn delete_elements(element_ids: &[u64]) -> String {
        op_id_list("delete_elements", element_ids)
    }
    #[must_use]
    pub fn set_selection(element_ids: &[u64]) -> String {
        op_id_list("set_selection", element_ids)
    }
    #[must_use]
    pub fn connect_created(from_index: usize, to_index: usize, label: Option<&str>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "connect_created")
            .field_u64("from_index", from_index as u64)
            .field_u64("to_index", to_index as u64);
        if let Some(l) = label {
            w.field_str("label", l);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn delete_connector(connector_id: u64) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "delete_connector")
            .field_u64("connector_id", connector_id)
            .end_object();
        w.finish_string()
    }
}

fn op_id_list(kind: &str, element_ids: &[u64]) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_str("kind", kind)
        .begin_field_array("element_ids");
    for id in element_ids {
        w.val_u64(*id);
    }
    w.end_array().end_object();
    w.finish_string()
}
