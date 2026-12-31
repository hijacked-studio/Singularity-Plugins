//! Zero-dependency Rust authoring SDK for Singularity plugins (`singularity:plugin@2.0.0`,
//! Core WASM Guest ABI v1 + HUD pull hooks, UI Kernel `HudScene`/`FloatingLayer`/`SHDL`/`SHFE`
//! builders, `SPSF` v1 hero `2048x2048` writer, forkable userland `ui` widget kit, board `SPDL`
//! DisplayList builder, and structural JSON helpers).

mod abi;
mod export;
mod json;
pub mod kernel;
mod logging;
mod protocol;
mod spdl;
mod spdl_types;
mod surface;
pub mod ui;

#[cfg(test)]
mod tests;

pub use abi::{
    SingularityPlugin, SingularityStatefulPlugin, pack_ptr_len, read_slice, store_output,
};
pub use json::{
    JsonWriter, json_array_elements, json_escape_into, json_extract_bool, json_extract_f32,
    json_extract_f32_2, json_extract_f64, json_extract_i64, json_extract_raw, json_extract_str,
    json_extract_str_unescaped, json_extract_u32, json_extract_u32_2, json_extract_u64,
};
pub use logging::{LogLevel, log_debug, log_error, log_info, log_warn, now_ms, random_u64};
pub use protocol::{
    ActionOutcomeBuilder, AudioPlayOpts, BoardOp, ConflictResolutionChoice, ConnectElementsSpec,
    ConnectorArrowEnd, ConnectorLineStyle, ConnectorSide, ConnectorStyleOpts, CreateElementKind,
    CreateStyleOpts, ElementCaps, ElementEventResultBuilder, FallbackSummary, FsPickReadSpec,
    HostRequest, HttpStreamStartSpec, HudAudioSource, HudShaderRegisterSpec,
    HudShaderUniformUpdate, MarkdownNoteCardSpec, McpToolOutcomeBuilder, MeasureTextItem,
    MindmapBranchSpec, PanelDockSide, PanelOutcomeBuilder, PluginElementCreateSpec, PortDirection,
    PortSpec, PortValueKind, SHAPE_KINDS, SurfacePatch, TextStylePatch, ToolOutcomeBuilder,
    ToolPreviewColor, ToolPreviewShape, UiPanelAnchor, UrlCardCreateSpec,
};
pub use spdl::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DISPLAY_LIST_MAGIC, DISPLAY_LIST_VERSION,
    DisplayListBuilder, HIT_REGION_FLAG_DRAG, HIT_REGION_FLAG_WHEEL, HitRegionPrim, ImposterPrim,
    MaskKind, MediaPrim, SURFACE_FLAG_EXPLICIT_RADIUS, ShapePrim, StrokePrim, SurfaceKind,
    TEXT_FLAG_ITALIC, TEXT_FLAG_MONOSPACE, TEXT_FLAG_NO_WRAP, TEXT_FLAG_VALIGN_BOTTOM,
    TEXT_FLAG_VALIGN_TOP, TextAlign, TextPrim, TextVAlign, ThemeToken,
};
pub use surface::{
    MAX_HUD_HERO_PIXEL_SURFACE_DIM, MAX_PIXEL_SURFACE_DIM, PIXEL_SURFACE_MAGIC,
    PIXEL_SURFACE_VERSION, PixelSurfaceFrame, ShaderSpec, SpsfWriter,
};
