//! Typed optional sub-objects and enums for `PluginBoardOp` payloads.

use crate::json::JsonWriter;

/// Canonical snake_case identifiers for all 46 built-in `ShapeKind` values accepted by `create_shape_card`.
pub const SHAPE_KINDS: [&str; 46] = [
    "rectangle",
    "rounded_rectangle",
    "circle",
    "ellipse",
    "triangle",
    "right_triangle",
    "diamond",
    "parallelogram",
    "pentagon",
    "hexagon",
    "octagon",
    "cylinder",
    "star",
    "arrow",
    "double_arrow",
    "trapezoid",
    "speech_bubble",
    "cloud",
    "cross",
    "left_brace",
    "right_brace",
    "chevron_right",
    "tag_right",
    "heart",
    "lightning",
    "ring",
    "shield",
    "sparkle",
    "teardrop",
    "flow_decision",
    "flow_data",
    "flow_database",
    "flow_terminal",
    "flow_predefined",
    "flow_preparation",
    "flow_manual_input",
    "flow_manual_op",
    "flow_delay",
    "flow_display",
    "flow_merge",
    "flow_or",
    "uml_actor",
    "uml_package",
    "uml_component",
    "uml_node",
    "uml_note",
];

/// Native element kinds creatable via `BoardOp::create_element`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateElementKind {
    Frame,
    Checklist,
    Kanban,
    Table,
    Doc,
    Image,
    Video,
    Audio,
    FileCard,
    Model3d,
    Draw,
    ColorSwatch,
}

impl CreateElementKind {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Frame => "frame",
            Self::Checklist => "checklist",
            Self::Kanban => "kanban",
            Self::Table => "table",
            Self::Doc => "doc",
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::FileCard => "file_card",
            Self::Model3d => "model3d",
            Self::Draw => "draw",
            Self::ColorSwatch => "color_swatch",
        }
    }
}

/// Element anchor side for `BoardOp::connect_elements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorSide {
    Top,
    Right,
    Bottom,
    Left,
}

impl ConnectorSide {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

/// Connector dash style for `connect_created` / `connect_elements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorLineStyle {
    Solid,
    Dashed,
    Dotted,
}

impl ConnectorLineStyle {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Dashed => "dashed",
            Self::Dotted => "dotted",
        }
    }
}

/// Connector arrowhead style for `connect_created` / `connect_elements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorArrowEnd {
    None,
    Arrow,
    PointArrow,
    Diamond,
    Circle,
}

impl ConnectorArrowEnd {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Arrow => "arrow",
            Self::PointArrow => "point_arrow",
            Self::Diamond => "diamond",
            Self::Circle => "circle",
        }
    }
}

/// Optional visual surface override using `"#rrggbb"`, `"#rrggbbaa"`, or `"none"`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SurfacePatch<'a> {
    pub background: Option<&'a str>,
    pub background_end: Option<&'a str>,
    pub border_color: Option<&'a str>,
    pub border_width: Option<f32>,
    pub border_style: Option<&'a str>,
    pub corner_radius: Option<f32>,
    pub opacity: Option<f32>,
    pub shadow: Option<bool>,
}

impl SurfacePatch<'_> {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object();
        opt_str(&mut w, "background", self.background);
        opt_str(&mut w, "background_end", self.background_end);
        opt_str(&mut w, "border_color", self.border_color);
        opt_f32(&mut w, "border_width", self.border_width);
        opt_str(&mut w, "border_style", self.border_style);
        opt_f32(&mut w, "corner_radius", self.corner_radius);
        opt_f32(&mut w, "opacity", self.opacity);
        opt_bool(&mut w, "shadow", self.shadow);
        w.end_object();
        w.finish_string()
    }
}

/// Optional typography override for native elements created or updated by plugins.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextStylePatch<'a> {
    pub font_family: Option<&'a str>,
    pub font_size: Option<f32>,
    pub color: Option<&'a str>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub align: Option<&'a str>,
    pub line_height: Option<f32>,
}

impl TextStylePatch<'_> {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object();
        opt_str(&mut w, "font_family", self.font_family);
        opt_f32(&mut w, "font_size", self.font_size);
        opt_str(&mut w, "color", self.color);
        opt_bool(&mut w, "bold", self.bold);
        opt_bool(&mut w, "italic", self.italic);
        opt_bool(&mut w, "underline", self.underline);
        opt_bool(&mut w, "strikethrough", self.strikethrough);
        opt_str(&mut w, "align", self.align);
        opt_f32(&mut w, "line_height", self.line_height);
        w.end_object();
        w.finish_string()
    }
}

/// Direction of a reactive dataflow port on a custom plugin element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortDirection {
    Input,
    Output,
    Bidirectional,
}

impl PortDirection {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
            Self::Bidirectional => "bidirectional",
        }
    }
}

/// Value type carried across a reactive connector attached to a plugin port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortValueKind {
    Any,
    Number,
    Text,
    Bool,
    Json,
    Color,
}

impl PortValueKind {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Number => "number",
            Self::Text => "text",
            Self::Bool => "bool",
            Self::Json => "json",
            Self::Color => "color",
        }
    }
}

/// Declarative reactive port descriptor matching `PluginPortSpec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortSpec<'a> {
    pub name: &'a str,
    pub direction: PortDirection,
    pub value_kind: PortValueKind,
    pub label: Option<&'a str>,
}

/// Declarative element capabilities matching `PluginElementCaps`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementCaps<'a> {
    pub rotatable: bool,
    pub aspect_locked_by_default: bool,
    pub min_width: f32,
    pub min_height: f32,
    pub connectable: bool,
    pub ports: &'a [PortSpec<'a>],
}

impl Default for ElementCaps<'_> {
    fn default() -> Self {
        Self {
            rotatable: false,
            aspect_locked_by_default: false,
            min_width: 48.0,
            min_height: 48.0,
            connectable: true,
            ports: &[],
        }
    }
}

impl ElementCaps<'_> {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_bool("rotatable", self.rotatable)
            .field_bool("aspect_locked_by_default", self.aspect_locked_by_default)
            .field_f32("min_width", self.min_width)
            .field_f32("min_height", self.min_height)
            .field_bool("connectable", self.connectable);
        if !self.ports.is_empty() {
            w.begin_field_array("ports");
            for p in self.ports {
                w.begin_object()
                    .field_str("name", p.name)
                    .field_str("direction", p.direction.as_wire_str())
                    .field_str("value_kind", p.value_kind.as_wire_str());
                opt_str(&mut w, "label", p.label);
                w.end_object();
            }
            w.end_array();
        }
        w.end_object();
        w.finish_string()
    }
}

/// Persisted fallback summary matching `PluginFallbackSummary` (`accent_color` is normalized RGBA).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallbackSummary<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    pub searchable_text: &'a str,
    pub accent_color: Option<[f32; 4]>,
    pub preview_blob_ref: Option<&'a str>,
}

impl<'a> FallbackSummary<'a> {
    #[must_use]
    pub const fn with_title(title: &'a str) -> Self {
        Self {
            title,
            subtitle: "",
            searchable_text: "",
            accent_color: None,
            preview_blob_ref: None,
        }
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("title", self.title)
            .field_str("subtitle", self.subtitle)
            .field_str("searchable_text", self.searchable_text);
        if let Some([r, g, b, a]) = self.accent_color {
            w.begin_field_object("accent_color")
                .field_f32("r", r)
                .field_f32("g", g)
                .field_f32("b", b)
                .field_f32("a", a)
                .end_object();
        }
        opt_str(&mut w, "preview_blob_ref", self.preview_blob_ref);
        w.end_object();
        w.finish_string()
    }
}

fn opt_str(w: &mut JsonWriter, key: &str, val: Option<&str>) {
    if let Some(s) = val {
        w.field_str(key, s);
    }
}

fn opt_f32(w: &mut JsonWriter, key: &str, val: Option<f32>) {
    if let Some(v) = val {
        w.field_f32(key, v);
    }
}

fn opt_bool(w: &mut JsonWriter, key: &str, val: Option<bool>) {
    if let Some(b) = val {
        w.field_bool(key, b);
    }
}
