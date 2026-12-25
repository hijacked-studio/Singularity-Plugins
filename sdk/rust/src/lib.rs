//! Zero-dependency Rust authoring SDK for Singularity plugins (`singularity:plugin@0.3.0`,
//! Core WASM Guest ABI v1 17 hooks, binary `SPDL` v1 DisplayLists with v0.3 flags, Tier-2
//! `SPSF` v1 pixel surfaces, Tier-3 WGSL shader specs, Tier-4 `PluginUiTree`/`UiPatch` builders,
//! host request / board-op constructors, and structural JSON helpers).

mod abi;
mod export;
mod json;
mod logging;
mod protocol;
mod spdl;
mod spdl_types;
mod surface;
mod ui;

#[cfg(test)]
mod tests;

pub use abi::{
    SingularityPlugin, SingularityStatefulPlugin, pack_ptr_len, read_slice, store_output,
};
pub use json::{
    JsonWriter, json_escape_into, json_extract_bool, json_extract_f32, json_extract_i64,
    json_extract_str, json_extract_str_unescaped, json_extract_u32, json_extract_u64,
};
pub use logging::{LogLevel, log_debug, log_error, log_info, log_warn, now_ms, random_u64};
pub use protocol::{
    BoardOp, ConflictResolutionChoice, ConnectElementsSpec, ElementEventResultBuilder,
    FsPickReadSpec, HostRequest, HttpStreamStartSpec, MarkdownNoteCardSpec, MindmapBranchSpec,
    PanelOutcomeBuilder, PluginElementCreateSpec, UrlCardCreateSpec,
};
pub use spdl::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DISPLAY_LIST_MAGIC, DISPLAY_LIST_VERSION,
    DisplayListBuilder, HIT_REGION_FLAG_DRAG, HIT_REGION_FLAG_WHEEL, HitRegionPrim, ImposterPrim,
    MaskKind, MediaPrim, SURFACE_FLAG_EXPLICIT_RADIUS, ShapePrim, StrokePrim, SurfaceKind,
    TEXT_FLAG_ITALIC, TEXT_FLAG_VALIGN_BOTTOM, TEXT_FLAG_VALIGN_TOP, TextAlign, TextPrim,
    TextVAlign, ThemeToken,
};
pub use surface::{
    MAX_PIXEL_SURFACE_DIM, PIXEL_SURFACE_MAGIC, PIXEL_SURFACE_VERSION, PixelSurfaceFrame,
    ShaderSpec,
};
pub use ui::{UiNodeBuilder, UiPatchBuilder};
