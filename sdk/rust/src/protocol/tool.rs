//! Builders for custom canvas tool preview primitives and `PluginToolOutcome`.

use crate::json::JsonWriter;
use crate::kernel::write_f32_arr;
use crate::spdl_types::{CursorKind, ThemeToken};

/// Externally-tagged PascalCase `ColorSpec` matching `PluginToolPreviewShape` on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolPreviewColor {
    Rgba([u8; 4]),
    ThemeToken(ThemeToken),
}

impl ToolPreviewColor {
    pub(crate) fn write_json(self, w: &mut JsonWriter) {
        w.begin_object();
        match self {
            Self::Rgba([r, g, b, a]) => {
                w.begin_field_array("Rgba")
                    .val_u64(u64::from(r))
                    .val_u64(u64::from(g))
                    .val_u64(u64::from(b))
                    .val_u64(u64::from(a))
                    .end_array();
            }
            Self::ThemeToken(tok) => {
                w.field_str("ThemeToken", tok.as_wire_str());
            }
        }
        w.end_object();
    }
}

fn write_color_field(w: &mut JsonWriter, key: &str, color: ToolPreviewColor) {
    let mut cw = JsonWriter::new();
    color.write_json(&mut cw);
    w.field_raw(key, &cw.finish_string());
}

/// World-space transient preview primitive matching `PluginToolPreviewShape`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolPreviewShape<'a> {
    Rect {
        rect: [f32; 4],
        stroke_width: f32,
        dashed: bool,
        stroke: ToolPreviewColor,
        fill: Option<ToolPreviewColor>,
    },
    Line {
        from: [f32; 2],
        to: [f32; 2],
        stroke_width: f32,
        dashed: bool,
        color: ToolPreviewColor,
    },
    Polyline {
        points: &'a [[f32; 2]],
        stroke_width: f32,
        dashed: bool,
        color: ToolPreviewColor,
    },
    Circle {
        center: [f32; 2],
        radius: f32,
        stroke_width: f32,
        stroke: ToolPreviewColor,
        fill: Option<ToolPreviewColor>,
    },
    Label {
        pos: [f32; 2],
        text: &'a str,
        color: ToolPreviewColor,
    },
}

impl ToolPreviewShape<'_> {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object();
        match *self {
            Self::Rect {
                rect,
                stroke_width,
                dashed,
                stroke,
                fill,
            } => {
                w.field_str("kind", "rect");
                write_f32_arr(&mut w, "rect", &rect);
                w.field_f32("stroke_width", stroke_width)
                    .field_bool("dashed", dashed);
                write_color_field(&mut w, "stroke", stroke);
                if let Some(f) = fill {
                    write_color_field(&mut w, "fill", f);
                }
            }
            Self::Line {
                from,
                to,
                stroke_width,
                dashed,
                color,
            } => {
                w.field_str("kind", "line");
                write_f32_arr(&mut w, "from", &from);
                write_f32_arr(&mut w, "to", &to);
                w.field_f32("stroke_width", stroke_width)
                    .field_bool("dashed", dashed);
                write_color_field(&mut w, "color", color);
            }
            Self::Polyline {
                points,
                stroke_width,
                dashed,
                color,
            } => {
                w.field_str("kind", "polyline").begin_field_array("points");
                for p in points {
                    w.begin_array().val_f32(p[0]).val_f32(p[1]).end_array();
                }
                w.end_array()
                    .field_f32("stroke_width", stroke_width)
                    .field_bool("dashed", dashed);
                write_color_field(&mut w, "color", color);
            }
            Self::Circle {
                center,
                radius,
                stroke_width,
                stroke,
                fill,
            } => {
                w.field_str("kind", "circle");
                write_f32_arr(&mut w, "center", &center);
                w.field_f32("radius", radius)
                    .field_f32("stroke_width", stroke_width);
                write_color_field(&mut w, "stroke", stroke);
                if let Some(f) = fill {
                    write_color_field(&mut w, "fill", f);
                }
            }
            Self::Label { pos, text, color } => {
                w.field_str("kind", "label");
                write_f32_arr(&mut w, "pos", &pos);
                w.field_str("text", text);
                write_color_field(&mut w, "color", color);
            }
        }
        w.end_object();
        w.finish_string()
    }
}

/// Builder for JSON `PluginToolOutcome` returned from `on_tool_event`.
#[derive(Debug, Default)]
pub struct ToolOutcomeBuilder {
    handled: bool,
    clear_preview: bool,
    preview: Vec<String>,
    cursor: Option<CursorKind>,
    deactivate_tool: bool,
    commit_raw: Option<String>,
    notice: Option<String>,
    host_requests: Vec<String>,
}

impl ToolOutcomeBuilder {
    #[must_use]
    pub fn handled(handled: bool) -> Self {
        Self {
            handled,
            ..Self::default()
        }
    }

    pub fn clear_preview(&mut self, clear: bool) -> &mut Self {
        self.clear_preview = clear;
        self
    }

    pub fn preview(&mut self, shape: &ToolPreviewShape<'_>) -> &mut Self {
        self.preview.push(shape.to_json());
        self
    }

    pub fn cursor(&mut self, cursor: CursorKind) -> &mut Self {
        self.cursor = Some(cursor);
        self
    }

    pub fn deactivate_tool(&mut self, deactivate: bool) -> &mut Self {
        self.deactivate_tool = deactivate;
        self
    }

    pub fn commit(&mut self, undo_label: &str, ops_json: &[String]) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("undo_label", undo_label)
            .begin_field_array("ops");
        for op in ops_json {
            w.val_raw(op);
        }
        w.end_array().end_object();
        self.commit_raw = Some(w.finish_string());
        self
    }

    pub fn notice(&mut self, message: &str) -> &mut Self {
        self.notice = Some(message.to_owned());
        self
    }

    pub fn host_request_raw(&mut self, req_json: &str) -> &mut Self {
        self.host_requests.push(req_json.to_owned());
        self
    }

    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_bool("handled", self.handled)
            .field_bool("clear_preview", self.clear_preview)
            .field_bool("deactivate_tool", self.deactivate_tool);
        super::push_raw_array(&mut w, "preview", &self.preview);
        if let Some(c) = self.cursor {
            w.field_str("cursor", c.as_wire_str());
        }
        if let Some(ref cm) = self.commit_raw {
            w.field_raw("commit", cm);
        }
        if let Some(ref n) = self.notice {
            w.field_str("notice", n);
        }
        super::push_raw_array(&mut w, "host_requests", &self.host_requests);
        w.end_object();
        w.finish_bytes()
    }
}
