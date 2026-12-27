use crate::json::JsonWriter;

use super::BoardOp;

/// Single branch definition for [`BoardOp::create_mindmap_tree`].
#[derive(Debug, Clone, Copy)]
pub struct MindmapBranchSpec<'a> {
    pub title: &'a str,
    pub children: &'a [&'a str],
}

/// Parameters for [`BoardOp::create_markdown_note_card`].
#[derive(Debug, Clone, Copy)]
pub struct MarkdownNoteCardSpec<'a> {
    pub title: &'a str,
    pub markdown: &'a str,
    pub vault_path: Option<&'a str>,
    pub offset: [f32; 2],
    pub pos: Option<[f32; 2]>,
}

/// Parameters for [`BoardOp::create_plugin_element`].
#[derive(Debug, Clone, Copy)]
pub struct PluginElementCreateSpec<'a> {
    pub plugin_id: &'a str,
    pub element_type: &'a str,
    pub rect: [f32; 4],
    pub state_json: &'a str,
    pub fallback_json: &'a str,
    pub caps_json: Option<&'a str>,
}

/// Parameters for [`BoardOp::create_url_card`].
#[derive(Debug, Clone, Copy)]
pub struct UrlCardCreateSpec<'a> {
    pub url: &'a str,
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub pos: [f32; 2],
    pub size: Option<[f32; 2]>,
}

/// Parameters for [`BoardOp::connect_elements`].
#[derive(Debug, Clone, Copy)]
pub struct ConnectElementsSpec<'a> {
    pub from_element_id: u64,
    pub to_element_id: u64,
    pub from_side: Option<&'a str>,
    pub to_side: Option<&'a str>,
    pub from_port: Option<&'a str>,
    pub to_port: Option<&'a str>,
    pub label: Option<&'a str>,
}

/// Optional positioning and styling fields for element create ops.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreateStyleOpts<'a> {
    pub world_coords: bool,
    pub surface_json: Option<&'a str>,
    pub text_style_json: Option<&'a str>,
}

/// Optional visual styling fields for connector create ops.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConnectorStyleOpts<'a> {
    pub color: Option<&'a str>,
    pub line_style: Option<&'a str>,
    pub arrow_end: Option<&'a str>,
}

impl BoardOp {
    #[must_use]
    pub fn create_sticky_note_styled(
        text: &str,
        pos: [f32; 2],
        opts: &CreateStyleOpts<'_>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_sticky_note")
            .field_str("text", text)
            .field_f32("offset_x", pos[0])
            .field_f32("offset_y", pos[1]);
        write_create_style_opts(&mut w, opts);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_text_card_styled(
        content: &str,
        rect: [f32; 4],
        font_size: Option<f32>,
        opts: &CreateStyleOpts<'_>,
    ) -> String {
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
        write_create_style_opts(&mut w, opts);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_shape_card_styled(
        shape_kind: &str,
        content: &str,
        rect: [f32; 4],
        opts: &CreateStyleOpts<'_>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_shape_card")
            .field_str("shape_kind", shape_kind)
            .field_str("content", content)
            .field_f32("x", rect[0])
            .field_f32("y", rect[1])
            .field_f32("w", rect[2])
            .field_f32("h", rect[3]);
        write_create_style_opts(&mut w, opts);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn connect_created_styled(
        from_index: usize,
        to_index: usize,
        label: Option<&str>,
        style: &ConnectorStyleOpts<'_>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "connect_created")
            .field_u64("from_index", from_index as u64)
            .field_u64("to_index", to_index as u64);
        if let Some(l) = label {
            w.field_str("label", l);
        }
        if let Some(c) = style.color {
            w.field_str("color", c);
        }
        if let Some(ls) = style.line_style {
            w.field_str("line_style", ls);
        }
        if let Some(ae) = style.arrow_end {
            w.field_str("arrow_end", ae);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_mindmap_tree(root_title: &str, branches: &[MindmapBranchSpec<'_>]) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_mindmap_tree")
            .field_str("root_title", root_title)
            .begin_field_array("branches");
        for b in branches {
            w.begin_object()
                .field_str("title", b.title)
                .begin_field_array("children");
            for child in b.children {
                w.val_str(child);
            }
            w.end_array().end_object();
        }
        w.end_array().end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_markdown_note_card(spec: &MarkdownNoteCardSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_markdown_note_card")
            .field_str("title", spec.title)
            .field_str("markdown", spec.markdown)
            .field_f32("offset_x", spec.offset[0])
            .field_f32("offset_y", spec.offset[1]);
        if let Some(vp) = spec.vault_path {
            w.field_str("vault_path", vp);
        }
        if let Some([x, y]) = spec.pos {
            w.field_f32("x", x).field_f32("y", y);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_plugin_element(spec: &PluginElementCreateSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_plugin_element")
            .field_str("plugin_id", spec.plugin_id)
            .field_str("element_type", spec.element_type)
            .field_f32("x", spec.rect[0])
            .field_f32("y", spec.rect[1])
            .field_f32("w", spec.rect[2])
            .field_f32("h", spec.rect[3])
            .field_raw("state", spec.state_json)
            .field_raw("fallback", spec.fallback_json);
        if let Some(caps) = spec.caps_json {
            w.field_raw("caps", caps);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_url_card(spec: &UrlCardCreateSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_url_card")
            .field_str("url", spec.url)
            .field_str("title", spec.title)
            .field_f32("x", spec.pos[0])
            .field_f32("y", spec.pos[1]);
        if let Some(desc) = spec.description {
            w.field_str("description", desc);
        }
        if let Some([w_px, h_px]) = spec.size {
            w.field_f32("w", w_px).field_f32("h", h_px);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn create_element(element_kind: &str, rect: [f32; 4], extra_fields_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "create_element")
            .field_str("element_kind", element_kind)
            .field_f32("x", rect[0])
            .field_f32("y", rect[1])
            .field_f32("w", rect[2])
            .field_f32("h", rect[3]);
        let trimmed = extra_fields_json.trim();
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
    pub fn connect_elements(spec: &ConnectElementsSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "connect_elements")
            .field_u64("from_element_id", spec.from_element_id)
            .field_u64("to_element_id", spec.to_element_id);
        if let Some(s) = spec.from_side {
            w.field_str("from_side", s);
        }
        if let Some(s) = spec.to_side {
            w.field_str("to_side", s);
        }
        if let Some(p) = spec.from_port {
            w.field_str("from_port", p);
        }
        if let Some(p) = spec.to_port {
            w.field_str("to_port", p);
        }
        if let Some(l) = spec.label {
            w.field_str("label", l);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn update_connector(
        connector_id: u64,
        from_element_id: Option<u64>,
        to_element_id: Option<u64>,
        label: Option<Option<&str>>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "update_connector")
            .field_u64("connector_id", connector_id);
        if let Some(fid) = from_element_id {
            w.field_u64("from_element_id", fid);
        }
        if let Some(tid) = to_element_id {
            w.field_u64("to_element_id", tid);
        }
        match label {
            Some(Some(s)) => {
                w.field_str("label", s);
            }
            Some(None) => {
                w.field_null("label");
            }
            None => {}
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn manage_layer_create(name: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "manage_layer")
            .begin_field_object("op")
            .field_str("action", "create")
            .field_str("name", name)
            .end_object()
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn manage_layer_rename(layer_id: u64, name: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "manage_layer")
            .begin_field_object("op")
            .field_str("action", "rename")
            .field_u64("layer_id", layer_id)
            .field_str("name", name)
            .end_object()
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn manage_layer_set_visible(layer_id: u64, visible: bool) -> String {
        layer_flag_op("set_visible", layer_id, "visible", visible)
    }

    #[must_use]
    pub fn manage_layer_set_locked(layer_id: u64, locked: bool) -> String {
        layer_flag_op("set_locked", layer_id, "locked", locked)
    }

    #[must_use]
    pub fn manage_layer_reorder(layer_id: u64, index: usize) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("kind", "manage_layer")
            .begin_field_object("op")
            .field_str("action", "reorder")
            .field_u64("layer_id", layer_id)
            .field_u64("index", index as u64)
            .end_object()
            .end_object();
        w.finish_string()
    }
}

fn write_create_style_opts(w: &mut JsonWriter, opts: &CreateStyleOpts<'_>) {
    if opts.world_coords {
        w.field_bool("world_coords", true);
    }
    if let Some(s) = opts.surface_json {
        w.field_raw("surface", s);
    }
    if let Some(ts) = opts.text_style_json {
        w.field_raw("text_style", ts);
    }
}

fn layer_flag_op(action: &str, layer_id: u64, field: &str, value: bool) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_str("kind", "manage_layer")
        .begin_field_object("op")
        .field_str("action", action)
        .field_u64("layer_id", layer_id)
        .field_bool(field, value)
        .end_object()
        .end_object();
    w.finish_string()
}
