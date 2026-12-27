//! Declarative hit-testing shapes, 0-WASM roles, accessibility semantics, and texture filters
//! matching `singularity:plugin@2.0.0`.

use crate::json::JsonWriter;
use crate::spdl_types::CursorKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    N,
    S,
    E,
    W,
    Nw,
    Ne,
    Sw,
    Se,
}

impl ResizeEdge {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::N => "n",
            Self::S => "s",
            Self::E => "e",
            Self::W => "w",
            Self::Nw => "nw",
            Self::Ne => "ne",
            Self::Sw => "sw",
            Self::Se => "se",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextureFilterMode {
    #[default]
    Linear,
    Nearest,
}

impl TextureFilterMode {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Nearest => "nearest",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum HitShape {
    Rect([f32; 4]),
    RoundedRect {
        rect: [f32; 4],
        radius: f32,
    },
    Circle {
        center: [f32; 2],
        radius: f32,
    },
    Polygon(Vec<[f32; 2]>),
    Polyline {
        points: Vec<[f32; 2]>,
        half_width: f32,
    },
    CubicBezier {
        p0: [f32; 2],
        p1: [f32; 2],
        p2: [f32; 2],
        p3: [f32; 2],
        half_width: f32,
    },
}

impl HitShape {
    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object();
        match self {
            Self::Rect(r) => {
                w.field_str("kind", "rect");
                write_f32_arr(w, "rect", r);
            }
            Self::RoundedRect { rect, radius } => {
                w.field_str("kind", "rounded_rect");
                write_f32_arr(w, "rect", rect);
                w.field_f32("radius", *radius);
            }
            Self::Circle { center, radius } => {
                w.field_str("kind", "circle");
                write_f32_arr(w, "center", center);
                w.field_f32("radius", *radius);
            }
            Self::Polygon(pts) => {
                w.field_str("kind", "polygon");
                write_pts(w, "points", pts);
            }
            Self::Polyline { points, half_width } => {
                w.field_str("kind", "polyline");
                write_pts(w, "points", points);
                w.field_f32("half_width", *half_width);
            }
            Self::CubicBezier {
                p0,
                p1,
                p2,
                p3,
                half_width,
            } => {
                w.field_str("kind", "cubic_bezier");
                write_f32_arr(w, "p0", p0);
                write_f32_arr(w, "p1", p1);
                write_f32_arr(w, "p2", p2);
                write_f32_arr(w, "p3", p3);
                w.field_f32("half_width", *half_width);
            }
        }
        w.end_object();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HitRole {
    #[default]
    Interactive,
    PassThrough,
    WindowDrag,
    WindowResize(ResizeEdge),
}

impl HitRole {
    pub(crate) fn write_json(self, w: &mut JsonWriter) {
        w.begin_object();
        match self {
            Self::Interactive => {
                w.field_str("kind", "interactive");
            }
            Self::PassThrough => {
                w.field_str("kind", "pass_through");
            }
            Self::WindowDrag => {
                w.field_str("kind", "window_drag");
            }
            Self::WindowResize(edge) => {
                w.field_str("kind", "window_resize")
                    .field_str("edge", edge.as_wire_str());
            }
        }
        w.end_object();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitSemanticsRole {
    Button,
    Checkbox,
    Slider,
    TextInput,
    Cell,
    Tab,
    MenuItem,
}

impl HitSemanticsRole {
    const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Checkbox => "checkbox",
            Self::Slider => "slider",
            Self::TextInput => "text_input",
            Self::Cell => "cell",
            Self::Tab => "tab",
            Self::MenuItem => "menu_item",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitSemantics {
    pub role: HitSemanticsRole,
    pub label: String,
    pub value: Option<String>,
    pub checked: Option<bool>,
}

impl HitSemantics {
    #[must_use]
    pub fn labeled(role: HitSemanticsRole, label: impl Into<String>) -> Self {
        Self {
            role,
            label: label.into(),
            value: None,
            checked: None,
        }
    }

    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object()
            .field_str("role", self.role.as_wire_str())
            .field_str("label", &self.label);
        if let Some(v) = self.value.as_deref() {
            w.field_str("value", v);
        }
        if let Some(c) = self.checked {
            w.field_bool("checked", c);
        }
        w.end_object();
    }
}

/// Builder for a `KernelHitRegion` attached to a `DrawSurface` layer.
#[derive(Debug, Clone, PartialEq)]
pub struct HitRegionBuilder {
    pub region_id: u32,
    pub shape: HitShape,
    pub role: HitRole,
    pub cursor: CursorKind,
    pub hover_tint: Option<[u8; 4]>,
    pub active_tint: Option<[u8; 4]>,
    pub tooltip: Option<String>,
    pub semantics: Option<HitSemantics>,
}

impl HitRegionBuilder {
    #[must_use]
    pub fn new(region_id: u32, shape: HitShape) -> Self {
        Self {
            region_id,
            shape,
            role: HitRole::Interactive,
            cursor: CursorKind::Default,
            hover_tint: None,
            active_tint: None,
            tooltip: None,
            semantics: None,
        }
    }
    #[must_use]
    pub fn role(mut self, role: HitRole) -> Self {
        self.role = role;
        self
    }
    #[must_use]
    pub fn cursor(mut self, cursor: CursorKind) -> Self {
        self.cursor = cursor;
        self
    }
    #[must_use]
    pub fn hover_tint(mut self, rgba: [u8; 4]) -> Self {
        self.hover_tint = Some(rgba);
        self
    }
    #[must_use]
    pub fn active_tint(mut self, rgba: [u8; 4]) -> Self {
        self.active_tint = Some(rgba);
        self
    }
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    #[must_use]
    pub fn semantics(mut self, sem: HitSemantics) -> Self {
        self.semantics = Some(sem);
        self
    }
    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object().field_u32("region_id", self.region_id);
        let mut shape_w = JsonWriter::new();
        self.shape.write_json(&mut shape_w);
        w.field_raw("shape", &shape_w.finish_string());
        let mut role_w = JsonWriter::new();
        self.role.write_json(&mut role_w);
        w.field_raw("role", &role_w.finish_string());
        w.field_str("cursor", self.cursor.as_wire_str());
        if let Some(t) = self.hover_tint.as_ref() {
            write_u8_arr(w, "hover_tint", t);
        }
        if let Some(t) = self.active_tint.as_ref() {
            write_u8_arr(w, "active_tint", t);
        }
        if let Some(tip) = self.tooltip.as_deref() {
            w.field_str("tooltip", tip);
        }
        if let Some(sem) = self.semantics.as_ref() {
            let mut sw = JsonWriter::new();
            sem.write_json(&mut sw);
            w.field_raw("semantics", &sw.finish_string());
        }
        w.end_object();
    }
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        self.write_json(&mut w);
        w.finish_string()
    }
}

pub(crate) fn write_f32_arr(w: &mut JsonWriter, key: &str, vals: &[f32]) {
    w.begin_field_array(key);
    for &v in vals {
        w.val_f32(v);
    }
    w.end_array();
}

pub(crate) fn write_u8_arr(w: &mut JsonWriter, key: &str, vals: &[u8]) {
    w.begin_field_array(key);
    for &v in vals {
        w.val_u64(u64::from(v));
    }
    w.end_array();
}

fn write_pts(w: &mut JsonWriter, key: &str, pts: &[[f32; 2]]) {
    w.begin_field_array(key);
    for p in pts {
        w.begin_array().val_f32(p[0]).val_f32(p[1]).end_array();
    }
    w.end_array();
}
