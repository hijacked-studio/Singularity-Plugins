//! Export macros generating all Core WASM Guest ABI v1 `extern "C"` symbols plus the
//! `singularity:plugin@2.0.0` optional HUD pull hooks (`on_hud_drawlist_render`,
//! `on_hud_surface_render`).

mod stateful;
mod stateless;
