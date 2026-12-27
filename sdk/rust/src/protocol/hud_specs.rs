//! Typed wire specs for HUD Kernel `2.0.0` anchors, audio, text measurement, and WGSL shaders.

use crate::json::JsonWriter;
use crate::kernel::{KernelTextureRef, TextureFilterMode, write_f32_arr};

/// Relative docking side used by [`UiPanelAnchor::BesidePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelDockSide {
    Left,
    Right,
    Top,
    Bottom,
}

impl PanelDockSide {
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Externally-tagged `UiPanelAnchor` for `default_anchor` and `HostRequest::position_panel`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiPanelAnchor<'a> {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    Center,
    Offset {
        x: f32,
        y: f32,
    },
    BesidePanel {
        target_panel_id: &'a str,
        side: PanelDockSide,
        gap: f32,
    },
}

impl UiPanelAnchor<'_> {
    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        match *self {
            Self::TopLeft => {
                w.val_str("top_left");
            }
            Self::TopCenter => {
                w.val_str("top_center");
            }
            Self::TopRight => {
                w.val_str("top_right");
            }
            Self::BottomLeft => {
                w.val_str("bottom_left");
            }
            Self::BottomCenter => {
                w.val_str("bottom_center");
            }
            Self::BottomRight => {
                w.val_str("bottom_right");
            }
            Self::Center => {
                w.val_str("center");
            }
            Self::Offset { x, y } => {
                w.begin_object()
                    .begin_field_object("offset")
                    .field_f32("x", x)
                    .field_f32("y", y)
                    .end_object()
                    .end_object();
            }
            Self::BesidePanel {
                target_panel_id,
                side,
                gap,
            } => {
                w.begin_object()
                    .begin_field_object("beside_panel")
                    .field_str("target_panel_id", target_panel_id)
                    .field_str("side", side.as_wire_str())
                    .field_f32("gap", gap)
                    .end_object()
                    .end_object();
            }
        }
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        self.write_json(&mut w);
        w.finish_string()
    }
}

/// Tagged `HudAudioSource` (`#[serde(tag = "kind")]`) for `HostRequest::play_audio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudAudioSource<'a> {
    Asset {
        path: &'a str,
    },
    Blob {
        blob_ref: &'a str,
    },
    PcmF32 {
        sample_rate: u32,
        channels: u16,
        samples_base64: &'a str,
    },
    PcmI16 {
        sample_rate: u32,
        channels: u16,
        samples_base64: &'a str,
    },
}

impl HudAudioSource<'_> {
    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object();
        match *self {
            Self::Asset { path } => {
                w.field_str("kind", "asset").field_str("path", path);
            }
            Self::Blob { blob_ref } => {
                w.field_str("kind", "blob").field_str("blob_ref", blob_ref);
            }
            Self::PcmF32 {
                sample_rate,
                channels,
                samples_base64,
            } => {
                w.field_str("kind", "pcm_f32")
                    .field_u32("sample_rate", sample_rate)
                    .field_u32("channels", u32::from(channels))
                    .field_str("samples_base64", samples_base64);
            }
            Self::PcmI16 {
                sample_rate,
                channels,
                samples_base64,
            } => {
                w.field_str("kind", "pcm_i16")
                    .field_u32("sample_rate", sample_rate)
                    .field_u32("channels", u32::from(channels))
                    .field_str("samples_base64", samples_base64);
            }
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

/// Single text run passed to `HostRequest::measure_text_batch`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasureTextItem<'a> {
    pub text: &'a str,
    pub font_size: f32,
    pub monospace: bool,
    pub font_asset: Option<&'a str>,
    pub max_width: Option<f32>,
    pub query_x: Option<f32>,
}

impl<'a> MeasureTextItem<'a> {
    #[must_use]
    pub const fn new(text: &'a str, font_size: f32) -> Self {
        Self {
            text,
            font_size,
            monospace: false,
            font_asset: None,
            max_width: None,
            query_x: None,
        }
    }

    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object()
            .field_str("text", self.text)
            .field_f32("font_size", self.font_size)
            .field_bool("monospace", self.monospace);
        if let Some(asset) = self.font_asset {
            w.field_str("font_asset", asset);
        }
        if let Some(mw) = self.max_width {
            w.field_f32("max_width", mw);
        }
        if let Some(qx) = self.query_x {
            w.field_f32("query_x", qx);
        }
        w.end_object();
    }
}

/// Serializes a `KernelTextureRef` using the host's tagged `{ "kind": ... }` wire schema.
pub(crate) fn write_texture_ref_json(w: &mut JsonWriter, tex: &KernelTextureRef<'_>) {
    w.begin_object();
    match *tex {
        KernelTextureRef::White => {
            w.field_str("kind", "white");
        }
        KernelTextureRef::DynamicSurface(id) => {
            w.field_str("kind", "dynamic_surface")
                .field_u32("surface_id", id);
        }
        KernelTextureRef::ShaderOutput(id) => {
            w.field_str("kind", "shader_output")
                .field_u32("shader_id", id);
        }
        KernelTextureRef::PackageAsset(path) => {
            w.field_str("kind", "package_asset").field_str("path", path);
        }
        KernelTextureRef::Blob(blob_ref) => {
            w.field_str("kind", "blob").field_str("blob_ref", blob_ref);
        }
    }
    w.end_object();
}

fn write_texture_field(w: &mut JsonWriter, key: &str, tex: &KernelTextureRef<'_>) {
    let mut tw = JsonWriter::new();
    write_texture_ref_json(&mut tw, tex);
    w.field_raw(key, &tw.finish_string());
}

fn write_extra_params(w: &mut JsonWriter, extra: &[[f32; 4]]) {
    w.begin_field_array("extra_params");
    for v in extra {
        w.begin_array()
            .val_f32(v[0])
            .val_f32(v[1])
            .val_f32(v[2])
            .val_f32(v[3])
            .end_array();
    }
    w.end_array();
}

/// Registration payload for a 2-input premultiplied-sRGB HUD WGSL fragment shader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudShaderRegisterSpec<'a> {
    pub shader_id: u32,
    pub wgsl_source: &'a str,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
    pub params0: [f32; 4],
    pub params1: [f32; 4],
    pub extra_params: &'a [[f32; 4]],
    pub input_a: Option<KernelTextureRef<'a>>,
    pub input_b: Option<KernelTextureRef<'a>>,
    pub filter: TextureFilterMode,
}

impl HudShaderRegisterSpec<'_> {
    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object()
            .field_u32("shader_id", self.shader_id)
            .field_str("wgsl_source", self.wgsl_source)
            .field_u32("width", self.width)
            .field_u32("height", self.height)
            .field_u32("target_fps", self.target_fps);
        write_f32_arr(w, "params0", &self.params0);
        write_f32_arr(w, "params1", &self.params1);
        if !self.extra_params.is_empty() {
            write_extra_params(w, self.extra_params);
        }
        if let Some(ref tex) = self.input_a {
            write_texture_field(w, "input_a", tex);
        }
        if let Some(ref tex) = self.input_b {
            write_texture_field(w, "input_b", tex);
        }
        w.field_str("filter", self.filter.as_wire_str())
            .end_object();
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        self.write_json(&mut w);
        w.finish_string()
    }
}

/// Zero-recompile uniform / texture-input update for an active HUD WGSL shader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudShaderUniformUpdate<'a> {
    pub shader_id: u32,
    pub params0: Option<[f32; 4]>,
    pub params1: Option<[f32; 4]>,
    pub extra_params: Option<&'a [[f32; 4]]>,
    pub input_a: Option<KernelTextureRef<'a>>,
    pub input_b: Option<KernelTextureRef<'a>>,
}

impl HudShaderUniformUpdate<'_> {
    pub(crate) fn write_fields(&self, w: &mut JsonWriter) {
        w.field_u32("shader_id", self.shader_id);
        if let Some(ref p0) = self.params0 {
            write_f32_arr(w, "params0", p0);
        }
        if let Some(ref p1) = self.params1 {
            write_f32_arr(w, "params1", p1);
        }
        if let Some(extra) = self.extra_params {
            write_extra_params(w, extra);
        }
        if let Some(ref tex) = self.input_a {
            write_texture_field(w, "input_a", tex);
        }
        if let Some(ref tex) = self.input_b {
            write_texture_field(w, "input_b", tex);
        }
    }

    pub(crate) fn write_json(&self, w: &mut JsonWriter) {
        w.begin_object();
        self.write_fields(w);
        w.end_object();
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        self.write_json(&mut w);
        w.finish_string()
    }
}
