//! Retained HUD panel state machine, event router, and `SHFE` v1 emitter.

use singularity_plugin_sdk::{
    BoardOp, HostRequest, JsonWriter, PanelOutcomeBuilder, PluginElementCreateSpec,
    json_array_elements, json_extract_bool, json_extract_f32, json_extract_f32_2, json_extract_raw,
    json_extract_str, json_extract_str_unescaped, json_extract_u32,
};

use crate::hud_keys::{
    REGION_COPY, REGION_PIN_STICKY, REGION_SCI_TOGGLE, REGION_TAPE_CLEAR, REGION_TAPE_ROW_BASE,
    char_to_calc_key, region_to_key,
};
use crate::hud_paint::paint_calculator_surface;
use crate::hud_scene::{
    HEADER_DROP_ID, HEADER_TAPE_ID, SURFACE_MAIN, SURFACE_TAPE, TAPE_WIDTH, build_shfe_frame,
    paint_tape_surface,
};
use crate::state::{CalcKey, CalcState};
use crate::theme::{CalcPalette, HostThemeColors};

const DEFAULT_INNER_W: f32 = 320.0;
const DEFAULT_INNER_H: f32 = 436.0;
const DEFAULT_OUTER_W: f32 = 344.0;
const DEFAULT_OUTER_H: f32 = 520.0;
const SCI_OUTER_W: f32 = 414.0;
const SCI_OUTER_H: f32 = 580.0;

/// Persistent runtime state for the Calculator HUD panel.
#[derive(Debug, Clone)]
pub(crate) struct HudState {
    pub(crate) calc: CalcState,
    pub(crate) panel_size: [f32; 2],
    pub(crate) is_dark: bool,
    pub(crate) host_theme: Option<HostThemeColors>,
    pub(crate) scientific: bool,
    pub(crate) show_tape: bool,
    pub(crate) tape_scroll_y: f32,
    pub(crate) runtime_plugin_id: String,
    pressed: Option<(u32, u32)>,
    pub(crate) revision: u64,
    next_req_id: u64,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            calc: CalcState::default(),
            panel_size: [DEFAULT_INNER_W, DEFAULT_INNER_H],
            is_dark: true,
            host_theme: None,
            scientific: false,
            show_tape: false,
            tape_scroll_y: 0.0,
            runtime_plugin_id: "com.singularity.calculator".to_owned(),
            pressed: None,
            revision: 1,
            next_req_id: 1,
        }
    }
}

impl HudState {
    /// Handles `on_panel_event` JSON (including `batch` coalescing) and returns `SHFE` v1 or `{}`.
    pub(crate) fn handle_panel_event(&mut self, panel_id: &str, event_json: &[u8]) -> Vec<u8> {
        let Ok(raw) = std::str::from_utf8(event_json) else {
            return br#"{}"#.to_vec();
        };
        let (mut dirty, mut reqs) = (false, Vec::new());
        self.ingest_event(panel_id, raw, &mut dirty, &mut reqs);
        if !dirty {
            if reqs.is_empty() {
                return br#"{}"#.to_vec();
            }
            let mut outcome = PanelOutcomeBuilder::new();
            for req in &reqs {
                outcome.host_request_raw(req);
            }
            return outcome.finish();
        }
        self.revision = self.revision.saturating_add(1);
        build_shfe_frame(self, panel_id, &reqs)
    }

    /// Handles optional `on_hud_drawlist_render` pull fallback for either surface.
    #[must_use]
    pub(crate) fn render_drawlist_pull(&self, surface_id: u32, w: f32, h: f32) -> Vec<u8> {
        let palette = self.palette();
        match surface_id {
            SURFACE_MAIN => {
                let sz = [self.main_width(w), h];
                paint_calculator_surface(&self.calc, self.scientific, sz, &palette).0
            }
            SURFACE_TAPE => paint_tape_surface(&self.calc.tape, w, h, &palette).0,
            _ => Vec::new(),
        }
    }

    pub(crate) fn palette(&self) -> CalcPalette {
        CalcPalette::from_host(self.is_dark, self.host_theme.as_ref())
    }

    pub(crate) fn main_width(&self, total_w: f32) -> f32 {
        let base = if self.show_tape {
            total_w - TAPE_WIDTH
        } else {
            total_w
        };
        base.max(200.0)
    }

    fn alloc_req_id(&mut self) -> u64 {
        let id = self.next_req_id;
        self.next_req_id = self.next_req_id.saturating_add(1);
        id
    }

    fn ingest_event(
        &mut self,
        panel_id: &str,
        raw: &str,
        dirty: &mut bool,
        reqs: &mut Vec<String>,
    ) {
        let Some(kind) = json_extract_str(raw, "type") else {
            return;
        };
        if kind == "batch" {
            if let Some(arr) = json_extract_raw(raw, "events") {
                for elem in json_array_elements(arr) {
                    self.ingest_event(panel_id, elem, dirty, reqs);
                }
            }
            return;
        }
        match kind {
            "mount" => self.on_mount(raw, dirty),
            "resized" => self.on_resized(raw, dirty),
            "theme_changed" => *dirty |= self.apply_theme_event(raw),
            "viewport_scrolled" => {
                if let Some(off) = json_extract_f32_2(raw, "offset") {
                    self.tape_scroll_y = off[1].max(0.0);
                }
            }
            "header_action_clicked" => self.on_header_action(panel_id, raw, dirty, reqs),
            "pointer_down" => self.on_pointer_down(raw),
            "pointer_up" => self.on_pointer_up(panel_id, raw, dirty, reqs),
            "pointer_cancel" | "pointer_leave" => self.pressed = None,
            "key_down" => self.on_key_down(raw, dirty, reqs),
            "clipboard_action" => self.on_clipboard_action(raw, dirty, reqs),
            _ => {}
        }
    }

    fn on_mount(&mut self, raw: &str, dirty: &mut bool) {
        if let Some(pid) = json_extract_str_unescaped(raw, "plugin_id")
            && !pid.is_empty()
        {
            self.runtime_plugin_id = pid;
        }
        let _ = self.apply_theme_event(raw);
        if let Some(sz) = json_extract_f32_2(raw, "panel_size") {
            self.panel_size = [sz[0].max(120.0), sz[1].max(160.0)];
        }
        *dirty = true;
    }

    fn apply_theme_event(&mut self, raw: &str) -> bool {
        let dark_opt = json_extract_bool(raw, "is_dark");
        let colors = HostThemeColors::parse_from_event(raw);
        if let Some(dark) = dark_opt {
            if dark != self.is_dark && colors.is_none() {
                self.host_theme = None;
            }
            self.is_dark = dark;
        }
        if colors.is_some() {
            self.host_theme = colors;
        }
        dark_opt.is_some() || colors.is_some()
    }

    fn on_resized(&mut self, raw: &str, dirty: &mut bool) {
        if let (Some(w), Some(h)) = (
            json_extract_f32(raw, "width"),
            json_extract_f32(raw, "height"),
        ) {
            self.panel_size = [w.max(120.0), h.max(160.0)];
            *dirty = true;
        }
    }

    fn on_header_action(
        &mut self,
        panel_id: &str,
        raw: &str,
        dirty: &mut bool,
        reqs: &mut Vec<String>,
    ) {
        match json_extract_u32(raw, "action_id") {
            Some(HEADER_TAPE_ID) => {
                self.show_tape = !self.show_tape;
                reqs.push(HostRequest::resize_panel(
                    Some(panel_id),
                    Some(self.desired_outer_width()),
                    None,
                ));
                *dirty = true;
            }
            Some(HEADER_DROP_ID) => self.push_drop_card(reqs),
            _ => {}
        }
    }

    fn desired_outer_width(&self) -> f32 {
        let base = if self.scientific {
            SCI_OUTER_W
        } else {
            DEFAULT_OUTER_W
        };
        if self.show_tape {
            base + TAPE_WIDTH
        } else {
            base
        }
    }

    fn desired_outer_height(&self) -> f32 {
        if self.scientific {
            SCI_OUTER_H
        } else {
            DEFAULT_OUTER_H
        }
    }

    fn on_pointer_down(&mut self, raw: &str) {
        if json_extract_str(raw, "button").unwrap_or("primary") == "primary"
            && let (Some(sid), Some(rid)) = (
                json_extract_u32(raw, "surface_id"),
                json_extract_u32(raw, "region_id"),
            )
        {
            self.pressed = Some((sid, rid));
        }
    }

    fn on_pointer_up(
        &mut self,
        panel_id: &str,
        raw: &str,
        dirty: &mut bool,
        reqs: &mut Vec<String>,
    ) {
        let prev = self.pressed.take();
        if json_extract_str(raw, "button").unwrap_or("primary") != "primary" {
            return;
        }
        let (Some(sid), Some(rid)) = (
            json_extract_u32(raw, "surface_id"),
            json_extract_u32(raw, "region_id"),
        ) else {
            return;
        };
        if prev != Some((sid, rid)) {
            return;
        }
        if sid == SURFACE_MAIN {
            self.activate_main_region(panel_id, rid, dirty, reqs);
        } else if sid == SURFACE_TAPE {
            if rid == REGION_TAPE_CLEAR {
                self.calc.clear_tape();
                self.tape_scroll_y = 0.0;
                *dirty = true;
            } else if let Some(idx) = rid.checked_sub(REGION_TAPE_ROW_BASE) {
                self.calc.recall_tape(idx as usize);
                *dirty = true;
            }
        }
    }

    fn activate_main_region(
        &mut self,
        panel_id: &str,
        rid: u32,
        dirty: &mut bool,
        reqs: &mut Vec<String>,
    ) {
        if rid == REGION_SCI_TOGGLE {
            self.scientific = !self.scientific;
            reqs.push(HostRequest::resize_panel(
                Some(panel_id),
                Some(self.desired_outer_width()),
                Some(self.desired_outer_height()),
            ));
            *dirty = true;
        } else if rid == REGION_COPY {
            let id = self.alloc_req_id();
            reqs.push(HostRequest::clipboard_write(id, &self.calc.display));
            reqs.push(HostRequest::show_notice(
                "Result copied to clipboard",
                "success",
            ));
        } else if rid == REGION_PIN_STICKY {
            let id = self.alloc_req_id();
            let msg = format!("{} = {}", self.calc.last_expr, self.calc.display);
            let text = if self.calc.last_expr.is_empty() {
                &self.calc.display
            } else {
                &msg
            };
            reqs.push(HostRequest::commit_board_ops(
                id,
                "Pin calculation",
                &[BoardOp::create_sticky_note(text, 0.0, 0.0)],
            ));
            reqs.push(HostRequest::show_notice(
                "Pinned calculation to board",
                "success",
            ));
        } else if let Some(key) = region_to_key(rid, self.scientific) {
            self.calc.press_key(key);
            *dirty = true;
        }
    }

    fn on_key_down(&mut self, raw: &str, dirty: &mut bool, reqs: &mut Vec<String>) {
        if let Some(mods) = json_extract_raw(raw, "modifiers")
            && (json_extract_bool(mods, "ctrl") == Some(true)
                || json_extract_bool(mods, "meta") == Some(true)
                || json_extract_bool(mods, "alt") == Some(true))
        {
            return;
        }
        let key = json_extract_str_unescaped(raw, "key").unwrap_or_default();
        let text = json_extract_str_unescaped(raw, "text").unwrap_or_default();
        let mapped = match key.as_str() {
            "Enter" | "=" => Some(CalcKey::Equals),
            "Backspace" => Some(CalcKey::Backspace),
            "Escape" | "Delete" => Some(CalcKey::Clear),
            "c" | "C" if text.is_empty() => {
                let id = self.alloc_req_id();
                reqs.push(HostRequest::clipboard_write(id, &self.calc.display));
                None
            }
            _ => char_to_calc_key(&key).or_else(|| char_to_calc_key(&text)),
        };
        let Some(k) = mapped else {
            return;
        };
        self.calc.press_key(k);
        *dirty = true;
    }

    fn on_clipboard_action(&mut self, raw: &str, dirty: &mut bool, reqs: &mut Vec<String>) {
        match json_extract_str(raw, "action") {
            Some("copy") => {
                let id = self.alloc_req_id();
                reqs.push(HostRequest::clipboard_write(id, &self.calc.display));
                reqs.push(HostRequest::show_notice("Copied result", "success"));
            }
            Some("paste") => {
                if let Some(txt) = json_extract_str_unescaped(raw, "text") {
                    self.calc.apply_text_paste(&txt);
                    *dirty = true;
                }
            }
            _ => {}
        }
    }

    fn push_drop_card(&mut self, reqs: &mut Vec<String>) {
        let state_json = self.calc.export_element_state_json();
        let searchable = format!("Calculator {}", self.calc.display);
        let mut fw = JsonWriter::new();
        fw.begin_object()
            .field_str("title", "Calculator")
            .field_str("subtitle", &self.calc.display)
            .field_str("searchable_text", &searchable)
            .end_object();
        let op = BoardOp::create_plugin_element(&PluginElementCreateSpec {
            plugin_id: &self.runtime_plugin_id,
            element_type: "calculator",
            rect: [0.0, 0.0, 260.0, 320.0],
            state_json: &state_json,
            fallback_json: &fw.finish_string(),
            caps_json: None,
        });
        let id = self.alloc_req_id();
        let notice = "Calculator card added to board";
        reqs.push(HostRequest::commit_board_ops(
            id,
            "Insert Calculator card",
            &[op],
        ));
        reqs.push(HostRequest::show_notice(notice, "success"));
    }
}
