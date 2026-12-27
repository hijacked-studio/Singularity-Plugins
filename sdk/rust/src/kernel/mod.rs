//! Zero-dependency `singularity:plugin@2.0.0` UI Kernel builders (`HudScene`, `FloatingLayer`,
//! `HudScenePatch`, binary `SHDL` v1 & `SHFE` v1 encoders, hit regions, and IME/drag specs).

mod floating;
mod hit;
mod input;
mod patch;
mod scene;
mod shdl;
mod shdl_enc;
mod shdl_types;
mod types;

pub use floating::{
    FloatingAnchor, FloatingBackdrop, FloatingFocus, FloatingLayerBuilder, FloatingPlacement,
};
pub(crate) use hit::write_f32_arr;
pub use hit::{
    HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape, ResizeEdge,
    TextureFilterMode,
};
pub use input::{HudDragSpec, ImePurpose, ImeStateSpec, RawTextFieldSpec};
pub use patch::ScenePatchBuilder;
pub use scene::{HudHeaderAction, KernelLayerBuilder, SceneBuilder};
pub use shdl::{
    SHDL_MAGIC, SHDL_TEXT_FLAG_ITALIC, SHDL_TEXT_FLAG_MONOSPACE, SHDL_TEXT_FLAG_STRIKETHROUGH,
    SHDL_TEXT_FLAG_UNDERLINE, SHDL_VERSION, SHFE_MAGIC, SHFE_VERSION, ShdlWriter, encode_shfe,
    hash_path_bytes,
};
pub use shdl_types::{
    FillRule, GradientStop, KernelPaint, KernelTextureRef, PathCommand, ShapedTextSpec,
    ShdlBatchLine, ShdlBatchQuad, ShdlVertex, StrokeCap, StrokeJoin, StrokeStyle, UiTextAlign,
};
pub use types::{
    CameraViewportOpts, ClipShape, FlexAlign, FlexBoxOpts, FlexDirection, GridTrack, HudChromeMode,
    HudSceneInputSpec, HudWindowStyle, LayerStyle, ScrollViewportOpts, ScrollbarPolicy, StackPos,
    UiSize,
};
