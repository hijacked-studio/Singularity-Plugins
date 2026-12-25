//! Tier-4 `PluginUiTree` and `UiPatch` JSON builders matching `crates/plugin-api/src/ui_tree/`.

mod patch;

use crate::json::JsonWriter;

pub use patch::UiPatchBuilder;

/// Builder for a single Tier-4 `UiNode` serialized to wire JSON.
#[derive(Debug, Clone)]
pub struct UiNodeBuilder {
    id: u32,
    kind_json: String,
    children: Vec<UiNodeBuilder>,
}

impl UiNodeBuilder {
    #[must_use]
    pub fn custom(id: u32, kind_json: impl Into<String>) -> Self {
        Self {
            id,
            kind_json: kind_json.into(),
            children: Vec::new(),
        }
    }
    #[must_use]
    pub fn column(id: u32, spacing: f32) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "column")
            .field_f32("spacing", spacing)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn row(id: u32, spacing: f32, wrap: bool) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "row")
            .field_f32("spacing", spacing)
            .field_bool("wrap", wrap)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn row_nowrap(id: u32, spacing: f32) -> Self {
        Self::row(id, spacing, false)
    }
    #[must_use]
    pub fn row_grid(id: u32, spacing: f32, item_height: Option<f32>) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "row")
            .field_f32("spacing", spacing)
            .field_bool("wrap", false)
            .field_bool("equal_columns", true);
        if let Some(h) = item_height {
            w.field_f32("item_height", h);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn flex_spacer(id: u32) -> Self {
        Self::custom(id, r#"{"type":"flex_spacer"}"#)
    }
    #[must_use]
    pub fn toolbar(id: u32, spacing: f32) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "toolbar")
            .field_f32("spacing", spacing)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn split_pane(
        id: u32,
        left_width: f32,
        min_left_width: f32,
        max_left_width: f32,
        left_collapsed: bool,
    ) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "split_pane")
            .field_f32("left_width", left_width)
            .field_f32("min_left_width", min_left_width)
            .field_f32("max_left_width", max_left_width)
            .field_bool("left_collapsed", left_collapsed)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn card(id: u32, variant: &str, padding: Option<f32>, spacing: f32) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "card")
            .field_str("variant", variant)
            .field_f32("spacing", spacing);
        if let Some(p) = padding {
            w.field_f32("padding", p);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn collapsible(id: u32, title: &str, expanded: bool, badge: Option<&str>) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "collapsible")
            .field_str("title", title)
            .field_bool("expanded", expanded);
        if let Some(b) = badge {
            w.field_str("badge", b);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn scroll_area(
        id: u32,
        stick_to_bottom: bool,
        max_height: Option<f32>,
        reserve_bottom: Option<f32>,
    ) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "scroll_area")
            .field_bool("stick_to_bottom", stick_to_bottom);
        if let Some(h) = max_height {
            w.field_f32("max_height", h);
        }
        if let Some(r) = reserve_bottom {
            w.field_f32("reserve_bottom", r);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn label(id: u32, text: &str) -> Self {
        Self::label_role(id, text, "body", false)
    }
    #[must_use]
    pub fn label_role(id: u32, text: &str, role: &str, muted: bool) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "label")
            .field_str("text", text)
            .field_bool("muted", muted)
            .field_str("role", role)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn label_styled(
        id: u32,
        text: &str,
        role: &str,
        font_size: Option<f32>,
        align: &str,
    ) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "label")
            .field_str("text", text)
            .field_bool("muted", role == "muted")
            .field_str("role", role)
            .field_str("align", align);
        if let Some(sz) = font_size {
            w.field_f32("font_size", sz);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn button(id: u32, label: &str, variant: &str, icon: Option<&str>) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "button")
            .field_str("label", label)
            .field_bool("primary", variant == "primary")
            .field_str("variant", variant);
        if let Some(ic) = icon {
            w.field_str("icon", ic);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn icon_button(id: u32, icon: &str, tooltip: &str, variant: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "icon_button")
            .field_str("icon", icon)
            .field_str("tooltip", tooltip)
            .field_str("variant", variant)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn text_input(id: u32, value: &str, placeholder: &str, multiline: bool) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "text_input")
            .field_str("value", value)
            .field_str("placeholder", placeholder)
            .field_bool("multiline", multiline)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn search_input(id: u32, value: &str, placeholder: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "search_input")
            .field_str("value", value)
            .field_str("placeholder", placeholder)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn checkbox(id: u32, label: &str, checked: bool) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "checkbox")
            .field_str("label", label)
            .field_bool("checked", checked)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn dropdown(id: u32, options: &[&str], selected_index: usize) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "dropdown")
            .begin_field_array("options");
        for opt in options {
            w.val_str(opt);
        }
        w.end_array()
            .field_u64("selected_index", selected_index as u64)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn tabs(id: u32, items: &[&str], selected_index: usize) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "tabs")
            .begin_field_array("items");
        for item in items {
            w.val_str(item);
        }
        w.end_array()
            .field_u64("selected_index", selected_index as u64)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn slider(id: u32, value: f32, min: f32, max: f32) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "slider")
            .field_f32("value", value)
            .field_f32("min", min)
            .field_f32("max", max)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn divider(id: u32) -> Self {
        Self::custom(id, r#"{"type":"divider"}"#)
    }
    #[must_use]
    pub fn spacer(id: u32, size: f32) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "spacer")
            .field_f32("size", size)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn badge(id: u32, text: &str, tone: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "badge")
            .field_str("text", text)
            .field_str("tone", tone)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn banner(id: u32, title: &str, body: &str, tone: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "banner")
            .field_str("title", title)
            .field_str("body", body)
            .field_str("tone", tone)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn empty_state(id: u32, icon: Option<&str>, title: &str, body: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "empty_state")
            .field_str("title", title)
            .field_str("body", body);
        if let Some(ic) = icon {
            w.field_str("icon", ic);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn markdown_preview(id: u32, markdown: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "markdown_preview")
            .field_str("markdown", markdown)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn rich_text_editor(id: u32, doc_id: &str) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "rich_text_editor")
            .field_str("doc_id", doc_id)
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn tree_item(
        id: u32,
        label: &str,
        expanded: bool,
        selected: bool,
        drag_payload: Option<&str>,
    ) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "tree_item")
            .field_str("label", label)
            .field_bool("expanded", expanded)
            .field_bool("selected", selected);
        if let Some(p) = drag_payload {
            w.field_str("drag_payload", p);
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn child(mut self, child: UiNodeBuilder) -> Self {
        self.children.push(child);
        self
    }
    #[must_use]
    pub fn children(mut self, iter: impl IntoIterator<Item = UiNodeBuilder>) -> Self {
        self.children.extend(iter);
        self
    }
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::with_capacity(self.kind_json.len() + 64);
        w.begin_object()
            .field_u32("id", self.id)
            .field_raw("kind", &self.kind_json);
        if !self.children.is_empty() {
            w.begin_field_array("children");
            for ch in &self.children {
                w.val_raw(&ch.to_json());
            }
            w.end_array();
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn build_tree(&self, panel_id: &str, title: &str) -> String {
        let mut w = JsonWriter::with_capacity(self.kind_json.len() + 128);
        w.begin_object()
            .field_str("panel_id", panel_id)
            .field_str("title", title)
            .field_raw("root", &self.to_json())
            .end_object();
        w.finish_string()
    }
}
