//! State codecs for the built-in Phase 5 `Shader Canvas` plugin (`pixel_canvas` & `shader_canvas`).

use singularity_plugin_sdk::{json_extract_f32, json_extract_u32};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PixelCanvasState {
    /// `0` = Plasma, `1` = Julia fractal
    pub(crate) mode: u32,
    /// Palette index `0..=2`
    pub(crate) palette: u32,
    /// Optional last brush click `(x, y)` in surface pixel space `0..256`
    pub(crate) brush_x: u32,
    pub(crate) brush_y: u32,
    pub(crate) brush_gen: u32,
}

impl PixelCanvasState {
    pub(crate) fn from_json(bytes: &[u8]) -> Self {
        let s = core::str::from_utf8(bytes).unwrap_or("");
        Self {
            mode: json_extract_u32(s, "mode").unwrap_or(0) % 2,
            palette: json_extract_u32(s, "palette").unwrap_or(0) % 3,
            brush_x: json_extract_u32(s, "brush_x").unwrap_or(128).min(255),
            brush_y: json_extract_u32(s, "brush_y").unwrap_or(128).min(255),
            brush_gen: json_extract_u32(s, "brush_gen").unwrap_or(0),
        }
    }

    pub(crate) fn to_json(&self) -> String {
        format!(
            r#"{{"brush_gen":{},"brush_x":{},"brush_y":{},"mode":{},"palette":{}}}"#,
            self.brush_gen, self.brush_x, self.brush_y, self.mode, self.palette
        )
    }

    pub(crate) fn subtitle(&self) -> String {
        let mode_lbl = if self.mode == 0 { "Plasma" } else { "Julia" };
        format!("{mode_lbl} • P{}", self.palette + 1)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShaderCanvasState {
    pub(crate) playing: bool,
    pub(crate) palette: u32,
    pub(crate) speed: f32,
}

impl ShaderCanvasState {
    pub(crate) fn from_json(bytes: &[u8]) -> Self {
        let s = core::str::from_utf8(bytes).unwrap_or("");
        let playing = !s.contains(r#""playing":false"#);
        let speed = json_extract_f32(s, "speed").unwrap_or(1.0).clamp(0.25, 4.0);
        Self {
            playing,
            palette: json_extract_u32(s, "palette").unwrap_or(0) % 3,
            speed,
        }
    }

    pub(crate) fn to_json(&self) -> String {
        let pl = if self.playing { "true" } else { "false" };
        format!(
            r#"{{"palette":{},"playing":{pl},"speed":{:.2}}}"#,
            self.palette, self.speed
        )
    }

    pub(crate) fn subtitle(&self) -> String {
        let run = if self.playing { "30 FPS" } else { "Paused" };
        format!("{run} • P{} • {:.1}x", self.palette + 1, self.speed)
    }
}
