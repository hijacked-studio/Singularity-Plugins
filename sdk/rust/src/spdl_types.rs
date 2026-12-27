//! Value types and flag constants for binary `SPDL` v1 DisplayLists.

pub const DISPLAY_LIST_MAGIC: u32 = 0x5350_444C;
pub const DISPLAY_LIST_VERSION: u16 = 1;

pub const HIT_REGION_FLAG_DRAG: u16 = 1 << 0;
pub const HIT_REGION_FLAG_WHEEL: u16 = 1 << 1;

pub const TEXT_FLAG_VALIGN_TOP: u16 = 1;
pub const TEXT_FLAG_VALIGN_BOTTOM: u16 = 2;
pub const TEXT_FLAG_ITALIC: u16 = 1 << 2;
pub const TEXT_FLAG_MONOSPACE: u16 = 1 << 3;
pub const TEXT_FLAG_NO_WRAP: u16 = 1 << 4;

pub const SURFACE_FLAG_EXPLICIT_RADIUS: u16 = 1 << 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum ThemeToken {
    CanvasBg = 0,
    ElementBg = 1,
    ElementText = 2,
    UiAccent = 3,
    UiBorder = 4,
    UiIcon = 5,
    ElementHighlight = 6,
    Connector = 7,
}

impl ThemeToken {
    /// Returns the canonical PascalCase serde variant name used in JSON payloads (e.g. `ToolPreviewColor`).
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::CanvasBg => "CanvasBg",
            Self::ElementBg => "ElementBg",
            Self::ElementText => "ElementText",
            Self::UiAccent => "UiAccent",
            Self::UiBorder => "UiBorder",
            Self::UiIcon => "UiIcon",
            Self::ElementHighlight => "ElementHighlight",
            Self::Connector => "Connector",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpec {
    Rgba([u8; 4]),
    Theme(ThemeToken),
}

impl ColorSpec {
    pub fn write_to(self, out: &mut Vec<u8>) {
        match self {
            Self::Rgba([r, g, b, a]) => out.extend_from_slice(&[0, r, g, b, a, 0, 0, 0]),
            Self::Theme(tok) => {
                let b = (tok as u16).to_le_bytes();
                out.extend_from_slice(&[1, b[0], b[1], 0, 0, 0, 0, 0]);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BorderStyle {
    Solid = 0,
    Dashed = 1,
    Dotted = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MaskKind {
    None = 0,
    Rectangle = 1,
    Circle = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TextAlign {
    Left = 0,
    Center = 1,
    Right = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextVAlign {
    #[default]
    Center,
    Top,
    Bottom,
}

impl TextVAlign {
    #[inline]
    #[must_use]
    pub const fn to_flags(self) -> u16 {
        match self {
            Self::Center => 0,
            Self::Top => TEXT_FLAG_VALIGN_TOP,
            Self::Bottom => TEXT_FLAG_VALIGN_BOTTOM,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum CursorKind {
    #[default]
    Default = 0,
    Pointer = 1,
    Text = 2,
    Grab = 3,
    Crosshair = 4,
    NotAllowed = 5,
    Grabbing = 6,
    Move = 7,
    ResizeHorizontal = 8,
    ResizeVertical = 9,
    ResizeNwSe = 10,
    ResizeNeSw = 11,
    ZoomIn = 12,
    ZoomOut = 13,
    None = 14,
}

impl CursorKind {
    /// Returns the canonical snake_case wire string matching `singularity:plugin@2.0.0`.
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Pointer => "pointer",
            Self::Text => "text",
            Self::Grab => "grab",
            Self::Crosshair => "crosshair",
            Self::NotAllowed => "not_allowed",
            Self::Grabbing => "grabbing",
            Self::Move => "move",
            Self::ResizeHorizontal => "resize_horizontal",
            Self::ResizeVertical => "resize_vertical",
            Self::ResizeNwSe => "resize_nw_se",
            Self::ResizeNeSw => "resize_ne_sw",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SurfaceKind {
    PixelSurface = 0,
    WgslShader = 1,
}

/// Mandatory zoomed-out LOD imposter specification (48 bytes on wire).
#[derive(Debug, Clone, Copy)]
pub struct ImposterPrim {
    pub rect: [f32; 4],
    pub corner_radius: f32,
    pub border_width: f32,
    pub border_style: BorderStyle,
    pub has_shadow: bool,
    pub fill: ColorSpec,
    pub border: ColorSpec,
    pub lod_min_screen_px: f32,
}

/// Full `0x01 Card` primitive specification supporting `BorderStyle` and per-primitive LOD.
#[derive(Debug, Clone, Copy)]
pub struct CardPrim {
    pub rect: [f32; 4],
    pub corner_radius: f32,
    pub border_width: f32,
    pub border_style: BorderStyle,
    pub has_shadow: bool,
    pub fill: ColorSpec,
    pub border: ColorSpec,
    pub lod_min_px: u8,
}

/// `0x02 Shape` primitive specification matching `ShapePass` mesh IDs or optional SVG ref.
#[derive(Debug, Clone, Copy)]
pub struct ShapePrim<'a> {
    pub shape_id: u16,
    pub rect: [f32; 4],
    pub rotation: f32,
    pub stroke_width: f32,
    pub fill: ColorSpec,
    pub stroke: ColorSpec,
    pub asset_ref: Option<&'a str>,
    pub lod_min_px: u8,
}

/// `0x03 Text` primitive specification supporting vertical alignment and italic flags.
#[derive(Debug, Clone, Copy)]
pub struct TextPrim<'a> {
    pub rect: [f32; 4],
    pub font_size: f32,
    pub align: TextAlign,
    pub valign: TextVAlign,
    pub weight: u16,
    pub italic: bool,
    pub color: ColorSpec,
    pub value: &'a str,
    pub lod_min_px: u8,
}

/// `0x04 Media` primitive specification with `MaskKind` and opacity.
#[derive(Debug, Clone, Copy)]
pub struct MediaPrim<'a> {
    pub rect: [f32; 4],
    pub asset_ref: &'a str,
    pub corner_radius: f32,
    pub mask_kind: MaskKind,
    pub opacity: f32,
    pub lod_min_px: u8,
}

/// `0x05 Stroke` polyline primitive specification.
#[derive(Debug, Clone, Copy)]
pub struct StrokePrim<'a> {
    pub points: &'a [[f32; 2]],
    pub width: f32,
    pub color: ColorSpec,
    pub lod_min_px: u8,
}
