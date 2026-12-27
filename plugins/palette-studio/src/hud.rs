//! Retained HUD panel state, lifecycle router, and `SHDL` pull fallback.

use singularity_plugin_sdk::{
    HostRequest, PanelOutcomeBuilder, json_array_elements, json_extract_bool, json_extract_f32,
    json_extract_f32_2, json_extract_raw, json_extract_str, json_extract_u32, random_u64,
};

use crate::harmony::{PaletteState, SavedPalette};
use crate::hud_paint_bottom::paint_bottom_surface;
use crate::hud_paint_library::paint_library_surface;
use crate::hud_paint_popover::{paint_actions_popover, paint_harmony_popover};
use crate::hud_paint_top::{
    paint_hex_bg_surface, paint_hex_copy_surface, paint_identity_surface, paint_top_surface,
};
use crate::hud_scene::{FloatingDelta, build_shfe_full, build_shfe_patch};
use crate::layout::{
    HEADER_LIBRARY_ID, HEX_BOX_W, HEX_COPY_W, HEX_ROW_H, LIBRARY_WIDTH, PANEL_DEFAULT_INNER_H,
    PANEL_DEFAULT_INNER_W, PANEL_DEFAULT_OUTER_W, SURFACE_BOTTOM, SURFACE_HEX_BG, SURFACE_HEX_COPY,
    SURFACE_IDENTITY, SURFACE_LIBRARY, SURFACE_POPOVER, SURFACE_TOP, compute_section_heights,
};
use crate::presets::starter_presets;
use crate::theme::{HostThemeColors, StudioTheme};

pub(crate) const KV_SAVED_KEY: &str = "saved_palettes_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InspectorTab {
    #[default]
    Adjust,
    Shades,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OpenMenu {
    #[default]
    None,
    Harmony,
    Actions,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DragState {
    None,
    Slider(u32),
    SwatchCandidate { idx: usize, start: [f32; 2] },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectionAction {
    Apply,
    Extract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateMode {
    None,
    PatchKeepHex,
    PatchSyncHex,
    Full,
}

/// Persistent runtime state for Palette Studio's Apple-styled HUD panel.
#[derive(Debug, Clone)]
pub(crate) struct HudState {
    pub(crate) palette: PaletteState,
    pub(crate) saved: Vec<SavedPalette>,
    pub(crate) panel_size: [f32; 2],
    pub(crate) is_dark: bool,
    pub(crate) host_theme: Option<HostThemeColors>,
    pub(crate) show_library: bool,
    pub(crate) library_scroll_y: f32,
    pub(crate) tab: InspectorTab,
    pub(crate) open_menu: OpenMenu,
    pub(crate) hex_input: String,
    pub(crate) revision: u64,
    next_req_id: u64,
    fallback_seed: u64,
    pub(crate) kv_loaded: bool,
    pub(crate) pending_pick_req: Option<u64>,
    pub(crate) pending_sel_action: Option<SelectionAction>,
    pub(crate) drag: DragState,
}

impl Default for HudState {
    fn default() -> Self {
        let palette = PaletteState::default_palette();
        let hex_input = palette.active_color().to_hex();
        Self {
            palette,
            saved: Vec::new(),
            panel_size: [PANEL_DEFAULT_INNER_W, PANEL_DEFAULT_INNER_H],
            is_dark: true,
            host_theme: None,
            show_library: false,
            library_scroll_y: 0.0,
            tab: InspectorTab::Adjust,
            open_menu: OpenMenu::None,
            hex_input,
            revision: 1,
            next_req_id: 1,
            fallback_seed: 0x517C_C1B7_2722_0A95,
            kv_loaded: false,
            pending_pick_req: None,
            pending_sel_action: None,
            drag: DragState::None,
        }
    }
}

impl HudState {
    pub(crate) fn handle_panel_event(&mut self, panel_id: &str, event_json: &[u8]) -> Vec<u8> {
        let Ok(raw) = std::str::from_utf8(event_json) else {
            return br#"{}"#.to_vec();
        };
        let (mut mode, mut fl_delta, mut reqs) =
            (UpdateMode::None, FloatingDelta::Unchanged, Vec::new());
        self.ingest_event(panel_id, raw, &mut mode, &mut fl_delta, &mut reqs);
        match mode {
            UpdateMode::None => {
                if reqs.is_empty() {
                    return br#"{}"#.to_vec();
                }
                let mut outcome = PanelOutcomeBuilder::new();
                for req in &reqs {
                    outcome.host_request_raw(req);
                }
                outcome.finish()
            }
            UpdateMode::PatchKeepHex => {
                self.revision = self.revision.saturating_add(1);
                build_shfe_patch(self, panel_id, false, fl_delta, &reqs)
            }
            UpdateMode::PatchSyncHex => {
                self.revision = self.revision.saturating_add(1);
                build_shfe_patch(self, panel_id, true, fl_delta, &reqs)
            }
            UpdateMode::Full => {
                self.revision = self.revision.saturating_add(1);
                build_shfe_full(self, panel_id, &reqs)
            }
        }
    }

    #[must_use]
    pub(crate) fn render_drawlist_pull(&self, surface_id: u32, w: f32, h: f32) -> Vec<u8> {
        let theme = self.theme();
        let main_w = self.main_width(w);
        let (top_h, bot_h) = compute_section_heights(h);
        match surface_id {
            SURFACE_TOP => paint_top_surface(&self.palette, [main_w, top_h], &theme).0,
            SURFACE_IDENTITY => {
                let id_w = (main_w - HEX_BOX_W - HEX_COPY_W).max(120.0);
                paint_identity_surface(&self.palette, [id_w, HEX_ROW_H], &theme).0
            }
            SURFACE_HEX_BG => paint_hex_bg_surface([HEX_BOX_W, HEX_ROW_H], &theme),
            SURFACE_HEX_COPY => paint_hex_copy_surface([HEX_COPY_W, HEX_ROW_H], &theme).0,
            SURFACE_BOTTOM => {
                paint_bottom_surface(&self.palette, self.tab, [main_w, bot_h], &theme).0
            }
            SURFACE_LIBRARY => {
                paint_library_surface(&self.saved, &starter_presets(), [w, h], &theme).0
            }
            SURFACE_POPOVER => match self.open_menu {
                OpenMenu::Harmony => paint_harmony_popover(&self.palette, &theme).0,
                OpenMenu::Actions => paint_actions_popover(&theme).0,
                OpenMenu::None => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    pub(crate) fn theme(&self) -> StudioTheme {
        StudioTheme::from_host(self.is_dark, self.host_theme.as_ref())
    }

    pub(crate) fn main_width(&self, total_w: f32) -> f32 {
        let base = if self.show_library {
            total_w - LIBRARY_WIDTH
        } else {
            total_w
        };
        base.max(280.0)
    }

    pub(crate) fn sync_hex_input(&mut self) {
        self.hex_input = self.palette.active_color().to_hex();
    }

    pub(crate) fn next_seed(&mut self) -> u64 {
        let r = random_u64();
        if r != 0 {
            return r;
        }
        self.fallback_seed = self.fallback_seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.fallback_seed
    }

    pub(crate) fn alloc_req_id(&mut self) -> u64 {
        let id = self.next_req_id;
        self.next_req_id = self.next_req_id.saturating_add(1);
        id
    }

    pub(crate) fn bump(mode: &mut UpdateMode, next: UpdateMode) {
        let rank = |m| match m {
            UpdateMode::None => 0u8,
            UpdateMode::PatchKeepHex => 1,
            UpdateMode::PatchSyncHex => 2,
            UpdateMode::Full => 3,
        };
        if rank(next) > rank(*mode) {
            *mode = next;
        }
    }

    fn ingest_event(
        &mut self,
        panel_id: &str,
        raw: &str,
        mode: &mut UpdateMode,
        fl_delta: &mut FloatingDelta,
        reqs: &mut Vec<String>,
    ) {
        let Some(kind) = json_extract_str(raw, "type") else {
            return;
        };
        if kind == "batch" {
            if let Some(arr) = json_extract_raw(raw, "events") {
                for el in json_array_elements(arr) {
                    self.ingest_event(panel_id, el, mode, fl_delta, reqs);
                }
            }
            return;
        }
        match kind {
            "mount" => self.on_mount(raw, mode, reqs),
            "resized" => {
                if let (Some(w), Some(h)) = (
                    json_extract_f32(raw, "width"),
                    json_extract_f32(raw, "height"),
                ) {
                    self.panel_size = [w.max(280.0), h.max(320.0)];
                    self.open_menu = OpenMenu::None;
                    Self::bump(mode, UpdateMode::Full);
                }
            }
            "theme_changed" => {
                self.apply_theme(raw);
                Self::bump(mode, UpdateMode::Full);
            }
            "floating_dismissed" => self.open_menu = OpenMenu::None,
            "viewport_scrolled" => {
                if let Some(off) = json_extract_f32_2(raw, "offset") {
                    self.library_scroll_y = off[1].max(0.0);
                }
            }
            "header_action_clicked" => self.on_header_action(panel_id, raw, mode, reqs),
            "pointer_down" => self.on_pointer_down(raw, mode, fl_delta, reqs),
            "pointer_move" => self.on_pointer_move(panel_id, raw, mode, reqs),
            "pointer_up" | "pointer_cancel" => self.drag = DragState::None,
            "raw_text_changed" => self.on_hex_changed(raw, mode),
            "raw_text_submit" => self.on_hex_submit(raw, mode, reqs),
            "raw_text_key_intercepted" => {
                self.sync_hex_input();
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
            "key_down" => self.on_key_down(raw, mode, reqs),
            "clipboard_action" => self.on_clipboard_action(raw, mode, reqs),
            "color_picked" => self.on_color_picked(raw, mode, reqs),
            "dropped_on_canvas" => self.on_dropped_on_canvas(raw, reqs),
            "selection_snapshot" => self.on_selection_snapshot(raw, mode, reqs),
            "kv_value" => self.on_kv_value(raw, mode),
            _ => {}
        }
    }

    fn on_mount(&mut self, raw: &str, mode: &mut UpdateMode, reqs: &mut Vec<String>) {
        self.apply_theme(raw);
        if let Some(sz) = json_extract_f32_2(raw, "panel_size") {
            self.panel_size = [sz[0].max(280.0), sz[1].max(320.0)];
        }
        self.open_menu = OpenMenu::None;
        self.sync_hex_input();
        if !self.kv_loaded {
            let id = self.alloc_req_id();
            reqs.push(HostRequest::kv_get(id, KV_SAVED_KEY));
        }
        Self::bump(mode, UpdateMode::Full);
    }

    fn apply_theme(&mut self, raw: &str) {
        let colors = HostThemeColors::parse_from_event(raw);
        if let Some(dark) = json_extract_bool(raw, "is_dark") {
            if dark != self.is_dark && colors.is_none() {
                self.host_theme = None;
            }
            self.is_dark = dark;
        }
        if colors.is_some() {
            self.host_theme = colors;
        }
    }

    fn on_header_action(
        &mut self,
        panel_id: &str,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        if json_extract_u32(raw, "action_id") == Some(HEADER_LIBRARY_ID) {
            self.show_library = !self.show_library;
            self.open_menu = OpenMenu::None;
            let outer_w = PANEL_DEFAULT_OUTER_W
                + if self.show_library {
                    LIBRARY_WIDTH
                } else {
                    0.0
                };
            reqs.push(HostRequest::resize_panel(
                Some(panel_id),
                Some(outer_w),
                None,
            ));
            Self::bump(mode, UpdateMode::Full);
        }
    }
}
