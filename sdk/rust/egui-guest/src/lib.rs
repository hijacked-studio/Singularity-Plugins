//! Pure-userland `egui` 0.38 guest adapter for Singularity HUD Kernel `2.0.0` (`0 B` added to
//! Singularity's host binary). Translates Kernel events into `egui::RawInput`, coalesces
//! `TexturesDelta` into dirty-rect `SPSF` v1 frames, encodes `ClippedPrimitive` meshes 1:1 into
//! binary `SHDL` v1, and forwards cursor/IME/clipboard/repaint requests over 1-hop `SHFE` v1.

#![forbid(unsafe_code)]

mod input;
mod output;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::time::Duration;

use egui::{OutputCommand, Pos2, RawInput, Rect, Theme, Vec2, ViewportId};
use singularity_plugin_sdk::kernel::{
    HitRegionBuilder, HitShape, HudSceneInputSpec, KernelLayerBuilder, LayerStyle, SceneBuilder,
};
use singularity_plugin_sdk::{CursorKind, HostRequest, PanelOutcomeBuilder};

use output::{ShadowTexture, encode_primitives_shdl, map_cursor, map_ime_purpose};

/// Stateful `egui::Context` host adapter running completely inside a guest WASM plugin.
pub struct EguiGuest {
    pub ctx: egui::Context,
    panel_size: [f32; 2],
    scale_factor: f32,
    start_ms: Option<f64>,
    time_sec: f64,
    focused: bool,
    is_dark: bool,
    surface_rev: u64,
    last_cursor: CursorKind,
    last_ime_active: bool,
    textures: BTreeMap<u32, ShadowTexture>,
    reupload_textures: bool,
    last_shdl: Vec<u8>,
    clipboard_req_seq: u64,
}

impl Default for EguiGuest {
    fn default() -> Self {
        Self::new()
    }
}

impl EguiGuest {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            panel_size: [480.0, 360.0],
            scale_factor: 1.0,
            start_ms: None,
            time_sec: 0.0,
            focused: true,
            is_dark: true,
            surface_rev: 0,
            last_cursor: CursorKind::Default,
            last_ime_active: false,
            textures: BTreeMap::new(),
            reupload_textures: false,
            last_shdl: Vec::new(),
            clipboard_req_seq: 0,
        }
    }

    /// Processes a single incoming JSON `on_panel_event` (including coalesced `batch` frames),
    /// runs `draw_ui`, and returns a 1-hop binary `SHFE` v1 frame containing the `HudScene`,
    /// binary `SHDL` meshes, and coalesced dirty-rect `SPSF` texture updates.
    pub fn handle_panel_event(
        &mut self,
        panel_id: &str,
        title: &str,
        event_json: &[u8],
        draw_ui: impl FnMut(&mut egui::Ui),
    ) -> Vec<u8> {
        let mut egui_events = Vec::new();
        if let Ok(raw) = std::str::from_utf8(event_json) {
            input::ingest_panel_event_json(self, raw, &mut egui_events);
        }
        self.render_frame(panel_id, title, egui_events, draw_ui)
    }

    /// Returns the most recently generated binary `SHDL` v1 drawlist (for `on_hud_drawlist_render`).
    #[must_use]
    pub fn render_drawlist(&self) -> Vec<u8> {
        self.last_shdl.clone()
    }

    /// Returns a full `SPSF` v1 snapshot of a cached guest texture (for `on_hud_surface_render`).
    #[must_use]
    pub fn render_surface(&self, surface_id: u32) -> Vec<u8> {
        self.textures
            .get(&surface_id)
            .map(ShadowTexture::encode_full)
            .unwrap_or_default()
    }

    fn render_frame(
        &mut self,
        panel_id: &str,
        title: &str,
        events: Vec<egui::Event>,
        draw_ui: impl FnMut(&mut egui::Ui),
    ) -> Vec<u8> {
        let [w, h] = [self.panel_size[0].max(64.0), self.panel_size[1].max(32.0)];
        let screen_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
        let now_ms = singularity_plugin_sdk::now_ms();
        if now_ms > 0.0 && now_ms.is_finite() {
            let start = *self.start_ms.get_or_insert(now_ms);
            self.time_sec = self.time_sec.max((now_ms - start).max(0.0) * 0.001);
        }
        let mut raw_input = RawInput {
            screen_rect: Some(screen_rect),
            max_texture_side: Some(2048),
            focused: self.focused,
            time: Some(self.time_sec),
            system_theme: Some(if self.is_dark {
                Theme::Dark
            } else {
                Theme::Light
            }),
            events,
            ..RawInput::default()
        };
        if let Some(vp) = raw_input.viewports.get_mut(&ViewportId::ROOT) {
            vp.native_pixels_per_point = Some(self.scale_factor.max(0.5));
        }

        let mut full_output = self.ctx.run_ui(raw_input, draw_ui);
        let mut spsf_owned =
            output::apply_textures_delta(&mut self.textures, &full_output.textures_delta);
        full_output.textures_delta.clear();
        if std::mem::take(&mut self.reupload_textures) {
            for (&id, tex) in &self.textures {
                if !spsf_owned.iter().any(|(existing, _)| *existing == id) {
                    spsf_owned.push((id, tex.encode_full()));
                }
            }
        }

        let shapes = std::mem::take(&mut full_output.shapes);
        let prims = self.ctx.tessellate(shapes, full_output.pixels_per_point);
        let shdl = encode_primitives_shdl(&prims, screen_rect);
        self.last_shdl.clone_from(&shdl);
        self.surface_rev = self.surface_rev.saturating_add(1);

        let cursor = map_cursor(full_output.platform_output.cursor_icon);
        self.last_cursor = cursor;
        let mut outcome = PanelOutcomeBuilder::new();
        self.emit_platform_requests(panel_id, &full_output, &mut outcome);

        let hit = HitRegionBuilder::new(1, HitShape::Rect([0.0, 0.0, w, h])).cursor(cursor);
        let root = KernelLayerBuilder::draw_surface_shdl(1, 1, self.surface_rev, &[hit])
            .style(LayerStyle::fill());
        let scene = SceneBuilder::new(panel_id, title, root)
            .input(HudSceneInputSpec {
                wants_keyboard: true,
                intercept_shortcuts: vec![
                    "undo".to_owned(),
                    "find".to_owned(),
                    "save".to_owned(),
                    "clipboard".to_owned(),
                ],
                accept_os_files: false,
                accept_extensions: Vec::new(),
            })
            .finish_json();
        outcome.hud_scene_raw(&scene);

        let spsf_refs: Vec<(u32, &[u8])> = spsf_owned
            .iter()
            .map(|(id, bytes)| (*id, bytes.as_slice()))
            .collect();
        outcome.finish_shfe(&[(1, &shdl)], &spsf_refs)
    }

    fn emit_platform_requests(
        &mut self,
        panel_id: &str,
        full_output: &egui::FullOutput,
        outcome: &mut PanelOutcomeBuilder,
    ) {
        if let Some(ime) = full_output.platform_output.ime.as_ref() {
            self.last_ime_active = true;
            let cr = ime.cursor_rect;
            let spec = singularity_plugin_sdk::kernel::ImeStateSpec {
                active: true,
                cursor_rect: [
                    cr.min.x.max(0.0),
                    cr.min.y.max(0.0),
                    cr.width().max(2.0),
                    cr.height().max(16.0),
                ],
                purpose: map_ime_purpose(ime.purpose),
                surrounding_text: None,
                selection_utf8: None,
            };
            outcome.host_request_raw(&HostRequest::set_ime_state(Some(panel_id), &spec));
        } else if self.last_ime_active {
            self.last_ime_active = false;
            let spec = singularity_plugin_sdk::kernel::ImeStateSpec {
                active: false,
                cursor_rect: [0.0, 0.0, 0.0, 0.0],
                purpose: singularity_plugin_sdk::kernel::ImePurpose::Normal,
                surrounding_text: None,
                selection_utf8: None,
            };
            outcome.host_request_raw(&HostRequest::set_ime_state(Some(panel_id), &spec));
        }

        for cmd in &full_output.platform_output.commands {
            if let OutputCommand::CopyText(txt) = cmd {
                self.clipboard_req_seq = self.clipboard_req_seq.saturating_add(1);
                outcome
                    .host_request_raw(&HostRequest::clipboard_write(self.clipboard_req_seq, txt));
            }
        }

        if let Some(vp) = full_output.viewport_output.get(&ViewportId::ROOT)
            && vp.repaint_delay < Duration::MAX
        {
            let ms = vp.repaint_delay.as_millis().min(60_000) as u32;
            outcome.host_request_raw(&HostRequest::request_repaint_after(Some(panel_id), ms));
        }
    }
}
