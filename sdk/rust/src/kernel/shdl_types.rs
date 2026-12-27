//! Wire value types for binary `SHDL` v1 drawlists (`ShdlVertex`, paints, paths, text runs).

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShdlVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShdlBatchQuad {
    pub rect: [f32; 4],
    pub uv_rect: [f32; 4],
    pub rgba: [u8; 4],
    pub radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShdlBatchLine {
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub rgba: [u8; 4],
    pub width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KernelTextureRef<'a> {
    #[default]
    White,
    DynamicSurface(u32),
    ShaderOutput(u32),
    PackageAsset(&'a str),
    Blob(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    pub offset: f32,
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub enum KernelPaint<'a> {
    Solid([u8; 4]),
    LinearGradient {
        p0: [f32; 2],
        p1: [f32; 2],
        stops: &'a [GradientStop],
    },
    RadialGradient {
        center: [f32; 2],
        radius: f32,
        stops: &'a [GradientStop],
    },
    ConicGradient {
        center: [f32; 2],
        start_angle: f32,
        stops: &'a [GradientStop],
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCommand {
    MoveTo([f32; 2]),
    LineTo([f32; 2]),
    QuadTo {
        ctrl: [f32; 2],
        to: [f32; 2],
    },
    CubicTo {
        ctrl1: [f32; 2],
        ctrl2: [f32; 2],
        to: [f32; 2],
    },
    ArcTo {
        center: [f32; 2],
        radius: f32,
        start_angle: f32,
        end_angle: f32,
    },
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FillRule {
    #[default]
    NonZero,
    EvenOdd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrokeCap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrokeJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeStyle<'a> {
    pub width: f32,
    pub paint: &'a KernelPaint<'a>,
    pub cap: StrokeCap,
    pub join: StrokeJoin,
    pub dash: &'a [f32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiTextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapedTextSpec<'a> {
    pub pos: [f32; 2],
    pub text: &'a str,
    pub font_size: f32,
    pub weight: u16,
    pub flags: u8,
    pub font_asset: Option<&'a str>,
    pub color: [u8; 4],
    pub max_width: Option<f32>,
    pub align: UiTextAlign,
}
