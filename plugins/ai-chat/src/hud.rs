//! Core `HudState` and panel event dispatcher (event sub-handlers live in `hud_events`).

use singularity_plugin_sdk::{HostRequest, PanelOutcomeBuilder};

use crate::hud_actions::handle_header_click;
use crate::hud_agent::{
    ActiveStream, PendingHostOp, PendingToolRound, StreamPurpose, handle_host_reply_internal,
    submit_user_message,
};
use crate::hud_media::{MediaRuntimeState, maybe_start_media_drag, on_dropped_on_canvas};
use crate::hud_paint_chat::ChatPaintResult;
use crate::hud_scene::{FloatingDelta, PatchOpts, build_shfe_full, build_shfe_patch};
use crate::json_dom::{JsonValue, parse_json};
use crate::layout::{
    LAYER_COMPOSER_INPUT, LAYER_POPOVER_VP_BASE, LAYER_POPOVER_VP_SPAN, PopoverKind, SIDEBAR_W,
};
use crate::model::{
    BoardContext, ChatSettings, ChatThread, KV_SETTINGS_KEY, KV_THREADS_KEY, SelectionItemSummary,
};
use crate::model_io::serialize_threads;
use crate::providers::find_provider;
use crate::text_wrap::FontMetrics;
use crate::theme::{ChatTheme, HostThemeColors};

/// Retained state machine driving AI Chat's HUD panel and async agent loop.
pub(crate) struct HudState {
    pub(crate) is_dark: bool,
    pub(crate) host_theme: Option<HostThemeColors>,
    pub(crate) metrics: FontMetrics,
    pub(crate) panel_size: [f32; 2],
    pub(crate) revision: u64,
    pub(crate) settings: ChatSettings,
    pub(crate) threads: Vec<ChatThread>,
    pub(crate) has_secret_slots: Vec<(String, bool)>,
    pub(crate) board_ctx: BoardContext,
    pub(crate) selection: Vec<SelectionItemSummary>,
    pub(crate) attach_selection: bool,
    pub(crate) panel_mounted: bool,
    pub(crate) selection_dirty: bool,
    pub(crate) rendered_composer_chip: bool,
    pub(crate) composer_text: String,
    pub(crate) popover: PopoverKind,
    pub(crate) popover_input: String,
    pub(crate) active_floating_id: Option<u32>,
    pub(crate) next_floating_seq: u32,
    pub(crate) popover_list_vp_id: u32,
    pub(crate) next_popover_vp_seq: u32,
    pub(crate) pressed_region: Option<u32>,
    pub(crate) last_dismissed_kind: PopoverKind,
    pub(crate) last_dismissed_ms: f64,
    pub(crate) live_models: Vec<(String, Vec<String>)>,
    pub(crate) chat_scroll_y: f32,
    pub(crate) chat_content_h: f32,
    pub(crate) chat_vp_h: f32,
    pub(crate) auto_scroll: bool,
    pub(crate) cached_code_blocks: Vec<String>,
    pub(crate) cached_assistant_texts: Vec<String>,
    pub(crate) cached_tool_focus_ids: Vec<Option<u64>>,
    pub(crate) active_stream: Option<ActiveStream>,
    pub(crate) model_fetch_stream: Option<ActiveStream>,
    pub(crate) pending_ops: Vec<PendingHostOp>,
    pub(crate) pending_round: Option<PendingToolRound>,
    pub(crate) media: MediaRuntimeState,
    pub(crate) next_id: u64,
    pub(crate) kv_loaded: bool,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            is_dark: true,
            host_theme: None,
            metrics: FontMetrics::default(),
            panel_size: [420.0, 620.0],
            revision: 1,
            settings: ChatSettings::default(),
            threads: vec![ChatThread::new(1)],
            has_secret_slots: Vec::new(),
            board_ctx: BoardContext::default(),
            selection: Vec::new(),
            attach_selection: false,
            panel_mounted: false,
            selection_dirty: false,
            rendered_composer_chip: false,
            composer_text: String::new(),
            popover: PopoverKind::None,
            popover_input: String::new(),
            active_floating_id: None,
            next_floating_seq: 0,
            popover_list_vp_id: LAYER_POPOVER_VP_BASE,
            next_popover_vp_seq: 0,
            pressed_region: None,
            last_dismissed_kind: PopoverKind::None,
            last_dismissed_ms: 0.0,
            live_models: Vec::new(),
            chat_scroll_y: 0.0,
            chat_content_h: 480.0,
            chat_vp_h: 480.0,
            auto_scroll: true,
            cached_code_blocks: Vec::new(),
            cached_assistant_texts: Vec::new(),
            cached_tool_focus_ids: Vec::new(),
            active_stream: None,
            model_fetch_stream: None,
            pending_ops: Vec::new(),
            pending_round: None,
            media: MediaRuntimeState::default(),
            next_id: 100,
            kv_loaded: false,
        }
    }
}

/// Internal event application result deciding whether to emit full scene, patch, or nothing.
#[derive(Default)]
pub(crate) struct EventEffect {
    pub(crate) full: bool,
    pub(crate) patch: bool,
    pub(crate) opts: PatchOpts,
    pub(crate) reqs: Vec<String>,
}

impl HudState {
    #[must_use]
    pub(crate) fn theme(&self) -> ChatTheme {
        ChatTheme::from_host(self.is_dark, self.host_theme.as_ref())
    }

    #[must_use]
    pub(crate) fn main_width(&self, total_w: f32) -> f32 {
        if self.settings.show_sidebar {
            let side = SIDEBAR_W.min((total_w * 0.42).max(170.0));
            (total_w - side).max(260.0)
        } else {
            total_w.max(260.0)
        }
    }

    #[must_use]
    pub(crate) fn has_active_key(&self) -> bool {
        let spec = find_provider(&self.settings.provider_id);
        if spec.is_local {
            return true;
        }
        spec.secret_slot
            .is_some_and(|slot| self.has_secret_slots.iter().any(|(k, v)| k == slot && *v))
    }

    #[must_use]
    pub(crate) fn is_busy(&self) -> bool {
        self.active_stream.is_some() || self.pending_round.is_some() || self.media.is_busy()
    }

    #[must_use]
    pub(crate) fn is_fetching_models(&self) -> bool {
        self.model_fetch_stream
            .as_ref()
            .is_some_and(|s| s.purpose == StreamPurpose::FetchModels)
    }

    #[must_use]
    pub(crate) fn status_label(&self) -> &'static str {
        if self.media.is_busy() {
            "Generating media…"
        } else if self.pending_round.is_some() {
            "Working on board…"
        } else if self
            .active_stream
            .as_ref()
            .is_some_and(|s| s.parser.is_thinking)
        {
            "Thinking…"
        } else {
            "Writing…"
        }
    }

    #[must_use]
    pub(crate) fn pill_badge(&self) -> (&'static str, &'static str) {
        if self.media.is_busy() {
            ("Media", "accent")
        } else if self.pending_round.is_some() {
            ("Tools", "accent")
        } else if self.active_stream.is_some() {
            ("Thinking", "accent")
        } else {
            ("AI", "neutral")
        }
    }

    #[must_use]
    pub(crate) fn models_for_active(&self) -> Vec<String> {
        let spec = find_provider(&self.settings.provider_id);
        let mut out: Vec<String> = self
            .live_models
            .iter()
            .find(|(p, list)| p == spec.id && !list.is_empty())
            .map(|(_, list)| list.clone())
            .unwrap_or_else(|| spec.curated_models.iter().map(|&m| m.to_owned()).collect());
        let cur = self.settings.active_model();
        if !cur.is_empty() && !out.iter().any(|existing| existing == cur) {
            out.insert(0, cur.to_owned());
        }
        out
    }

    pub(crate) fn active_thread(&self) -> &ChatThread {
        self.threads
            .iter()
            .find(|t| t.id == self.settings.active_thread_id)
            .unwrap_or(&self.threads[0])
    }

    pub(crate) fn active_thread_mut(&mut self) -> &mut ChatThread {
        if !self
            .threads
            .iter()
            .any(|t| t.id == self.settings.active_thread_id)
        {
            self.settings.active_thread_id = self.threads[0].id;
        }
        let id = self.settings.active_thread_id;
        let idx = self.threads.iter().position(|t| t.id == id).unwrap_or(0);
        &mut self.threads[idx]
    }

    pub(crate) fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub(crate) fn persist_settings_req(&self) -> String {
        HostRequest::kv_set(None, KV_SETTINGS_KEY, &self.settings.to_json())
    }

    pub(crate) fn persist_threads_req(&self) -> String {
        HostRequest::kv_set(None, KV_THREADS_KEY, &serialize_threads(&self.threads))
    }

    pub(crate) fn apply_chat_paint_cache(&mut self, res: &mut ChatPaintResult, vp_h: f32) {
        self.chat_content_h = res.total_height;
        self.chat_vp_h = vp_h;
        self.cached_code_blocks = std::mem::take(&mut res.code_blocks);
        self.cached_assistant_texts = std::mem::take(&mut res.assistant_texts);
        self.cached_tool_focus_ids = std::mem::take(&mut res.tool_focus_ids);
        self.media.cached_ids = std::mem::take(&mut res.media_ids);
        let max_scroll = (res.total_height - vp_h).max(0.0);
        self.chat_scroll_y = if self.auto_scroll {
            max_scroll
        } else {
            self.chat_scroll_y.clamp(0.0, max_scroll)
        };
    }

    pub(crate) fn composer_has_chip(&self) -> bool {
        self.attach_selection && !self.selection.is_empty()
    }

    pub(crate) fn reset_popover_scroll(&mut self) {
        self.next_popover_vp_seq = self.next_popover_vp_seq.wrapping_add(1);
        self.popover_list_vp_id = LAYER_POPOVER_VP_BASE
            + (self.next_popover_vp_seq.wrapping_mul(2) % LAYER_POPOVER_VP_SPAN);
    }

    pub(crate) fn handle_panel_event(&mut self, panel_id: &str, event: &[u8]) -> Vec<u8> {
        let raw = std::str::from_utf8(event).unwrap_or("{}");
        let Some(root) = parse_json(raw) else {
            return br#"{}"#.to_vec();
        };
        let mut eff = EventEffect::default();
        self.apply_event(&root, raw, &mut eff);
        if !eff.full && !eff.patch {
            if eff.reqs.is_empty() {
                return br#"{}"#.to_vec();
            }
            let mut out = PanelOutcomeBuilder::new();
            for r in &eff.reqs {
                out.host_request_raw(r);
            }
            return out.finish();
        }
        self.revision = self.revision.saturating_add(1);
        if eff.full {
            build_shfe_full(self, panel_id, &eff.reqs)
        } else {
            build_shfe_patch(self, panel_id, eff.opts, &eff.reqs)
        }
    }

    fn apply_event(&mut self, v: &JsonValue, raw: &str, eff: &mut EventEffect) {
        let ev_type = v.get("type").and_then(JsonValue::as_str).unwrap_or("");
        match ev_type {
            "batch" => self.on_batch(v, eff),
            "mount" => self.on_mount(v, raw, eff),
            "resized" => self.on_resized(v, eff),
            "visibility_changed" => self.on_visibility_changed(v, eff),
            "action_invoked" => self.on_action_invoked(v, eff),
            "frame_tick" | "panel_focus_changed" | "pointer_enter" => {
                if self.selection_dirty {
                    self.selection_dirty = false;
                    eff.patch = true;
                }
            }
            "theme_changed" => self.on_theme_changed(v, raw, eff),
            "secrets_updated" => self.on_secrets_updated(v, eff),
            "board_switched" => self.on_board_switched(v, eff),
            "header_action_clicked" => {
                if let Some(aid) = v.get("action_id").and_then(JsonValue::as_u64_id) {
                    handle_header_click(self, aid as u32, eff);
                }
            }
            "floating_dismissed" => self.on_floating_dismissed(v),
            "viewport_scrolled" => self.on_scrolled(v),
            "raw_text_changed" => self.on_raw_text_changed(v, eff),
            "raw_text_submit"
                if v.get("layer_id").and_then(JsonValue::as_u64_id)
                    == Some(u64::from(LAYER_COMPOSER_INPUT)) =>
            {
                submit_user_message(self, eff);
            }
            "raw_text_key_intercepted" => self.on_key_intercepted(v, eff),
            "pointer_down" => self.on_pointer_down(v, eff),
            "pointer_move" => maybe_start_media_drag(self, v, eff),
            "pointer_up" => self.on_pointer_up(v, eff),
            "pointer_cancel" | "pointer_leave" => {
                self.pressed_region = None;
                self.media.drag_candidate = None;
            }
            "dropped_on_canvas" => on_dropped_on_canvas(self, v, eff),
            "key_down" if v.get("key").and_then(JsonValue::as_str) == Some("Escape") => {
                self.handle_escape(eff);
            }
            _ => handle_host_reply_internal(self, ev_type, v, raw, eff),
        }
    }

    fn on_batch(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        if let Some(arr) = v.get("events").and_then(JsonValue::as_arr) {
            for sub in arr.iter().take(64) {
                self.apply_event(sub, &sub.to_json_string(), eff);
            }
        }
    }

    fn on_resized(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        if let (Some(w), Some(h)) = (
            v.get("width").and_then(JsonValue::as_f32),
            v.get("height").and_then(JsonValue::as_f32),
        ) {
            self.panel_size = [w.max(240.0), h.max(240.0)];
            self.popover = PopoverKind::None;
            self.active_floating_id = None;
            self.pressed_region = None;
            eff.full = true;
        }
    }

    fn on_theme_changed(&mut self, v: &JsonValue, raw: &str, eff: &mut EventEffect) {
        self.is_dark = v
            .get("is_dark")
            .and_then(JsonValue::as_bool)
            .unwrap_or(self.is_dark);
        if let Some(ht) = HostThemeColors::parse_from_event(raw) {
            self.host_theme = Some(ht);
        }
        eff.full = true;
    }

    fn on_secrets_updated(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        self.update_secrets(v);
        eff.patch = true;
        eff.opts.floating = if self.popover == PopoverKind::None {
            FloatingDelta::Unchanged
        } else {
            FloatingDelta::Upsert
        };
    }

    fn on_board_switched(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        self.board_ctx.board_id = v
            .get("board_id")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_owned();
        self.board_ctx.board_title = v
            .get("board_title")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_owned();
        let rid = self.alloc_id();
        self.pending_ops.push(PendingHostOp::refresh_board(rid));
        eff.reqs.push(HostRequest::read_board(rid));
    }
}
