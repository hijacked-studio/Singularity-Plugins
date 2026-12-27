//! Mount, scroll, keyboard, raw-text, secret, and KV-load event helpers for `HudState`.

use singularity_plugin_sdk::{HostRequest, now_ms};

use crate::hud::{EventEffect, HudState};
use crate::hud_actions::{apply_custom_model_input, handle_region_click};
use crate::hud_agent::{PendingHostOp, stop_active_run, submit_user_message};
use crate::hud_media::{json_vec2, note_media_pointer_down};
use crate::hud_scene::FloatingDelta;
use crate::json_dom::JsonValue;
use crate::layout::{
    LAYER_CHAT_VP, LAYER_COMPOSER_INPUT, LAYER_FLOATING_BASE, LAYER_FLOATING_SPAN,
    LAYER_POPOVER_INPUT, PickerTab, PopoverKind, REG_MORE_MENU, REG_PROVIDER_PILL,
};
use crate::model::{ChatSettings, KV_SETTINGS_KEY, KV_THREADS_KEY};
use crate::model_io::deserialize_threads;
use crate::text_wrap::FontMetrics;
use crate::theme::HostThemeColors;
use crate::tools_exec::parse_selection_items;

impl HudState {
    pub(crate) fn on_mount(&mut self, v: &JsonValue, raw: &str, eff: &mut EventEffect) {
        self.is_dark = v
            .get("is_dark")
            .and_then(JsonValue::as_bool)
            .unwrap_or(self.is_dark);
        if let Some(ht) = HostThemeColors::parse_from_event(raw) {
            self.host_theme = Some(ht);
        }
        if let Some(fm) = FontMetrics::parse_from_event(raw) {
            self.metrics = fm;
        }
        if let Some(ps) = v.get("panel_size").and_then(JsonValue::as_arr)
            && let (Some(w), Some(h)) = (
                ps.first().and_then(JsonValue::as_f32),
                ps.get(1).and_then(JsonValue::as_f32),
            )
        {
            self.panel_size = [w.max(240.0), h.max(240.0)];
        }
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
        self.panel_mounted = true;
        self.popover = PopoverKind::None;
        self.active_floating_id = None;
        self.pressed_region = None;
        self.update_secrets(v);
        if let Some(sel) = v.get("initial_selection").and_then(JsonValue::as_arr) {
            self.update_selection_from_json(sel);
        }
        if !self.kv_loaded {
            let r1 = self.alloc_id();
            let r2 = self.alloc_id();
            eff.reqs.push(HostRequest::kv_get(r1, KV_SETTINGS_KEY));
            eff.reqs.push(HostRequest::kv_get(r2, KV_THREADS_KEY));
            self.kv_loaded = true;
        }
        let rb = self.alloc_id();
        self.pending_ops.push(PendingHostOp::refresh_board(rb));
        eff.reqs.push(HostRequest::read_board(rb));
        eff.full = true;
    }

    pub(crate) fn update_secrets(&mut self, v: &JsonValue) {
        self.has_secret_slots.clear();
        if let Some(entries) = v.get("has_secret_slots").and_then(JsonValue::as_obj) {
            for (k, val) in entries {
                if let Some(b) = val.as_bool() {
                    self.has_secret_slots.push((k.clone(), b));
                }
            }
        }
    }

    pub(crate) fn on_scrolled(&mut self, v: &JsonValue) {
        if v.get("layer_id").and_then(JsonValue::as_u64_id) != Some(u64::from(LAYER_CHAT_VP)) {
            return;
        }
        if let Some(off) = v.get("offset").and_then(JsonValue::as_arr)
            && let Some(y) = off.get(1).and_then(JsonValue::as_f32)
        {
            self.chat_scroll_y = y.max(0.0);
            let max_scroll = (self.chat_content_h - self.chat_vp_h).max(0.0);
            self.auto_scroll = self.chat_scroll_y + 24.0 >= max_scroll;
        }
    }

    pub(crate) fn on_raw_text_changed(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let lid = v
            .get("layer_id")
            .and_then(JsonValue::as_u64_id)
            .unwrap_or(0) as u32;
        let val = v.get("value").and_then(JsonValue::as_str).unwrap_or("");
        if lid == LAYER_COMPOSER_INPUT {
            let had_text = !self.composer_text.trim().is_empty();
            self.composer_text = val.to_owned();
            if had_text != !self.composer_text.trim().is_empty() {
                eff.patch = true;
            }
        } else if lid == LAYER_POPOVER_INPUT {
            self.popover_input = val.to_owned();
        }
    }

    pub(crate) fn on_key_intercepted(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let lid = v
            .get("layer_id")
            .and_then(JsonValue::as_u64_id)
            .unwrap_or(0) as u32;
        let key_obj = v.get("key");
        let key_name = key_obj
            .and_then(|k| k.get("key").or(Some(k)))
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        let shift = key_obj
            .and_then(|k| k.get("modifiers"))
            .and_then(|m| m.get("shift"))
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);
        if key_name == "Escape" {
            self.handle_escape(eff);
            return;
        }
        if lid == LAYER_COMPOSER_INPUT && key_name == "Enter" {
            if shift {
                self.composer_text.push('\n');
                eff.patch = true;
                eff.opts.sync_composer = true;
            } else {
                submit_user_message(self, eff);
            }
        } else if lid == LAYER_POPOVER_INPUT
            && key_name == "Enter"
            && self.popover
                == (PopoverKind::ProviderPicker {
                    tab: PickerTab::Model,
                })
        {
            apply_custom_model_input(self, eff);
        }
    }

    pub(crate) fn update_selection_from_json(&mut self, items: &[JsonValue]) {
        let next = parse_selection_items(items);
        let changed = self.selection.len() != next.len()
            || self
                .selection
                .iter()
                .zip(&next)
                .any(|(a, b)| a.id != b.id || a.kind != b.kind || a.label != b.label);
        if changed {
            self.selection = next;
            self.attach_selection = !self.selection.is_empty();
            self.selection_dirty = true;
        }
    }

    pub(crate) fn on_visibility_changed(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let expanded = v
            .get("expanded")
            .and_then(JsonValue::as_bool)
            .unwrap_or(self.panel_mounted);
        let minimized = v
            .get("minimized")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);
        self.panel_mounted = expanded;
        if !expanded {
            self.popover = PopoverKind::None;
            self.active_floating_id = None;
            self.pressed_region = None;
            self.media.playing_audio = None;
            self.media.drag_candidate = None;
        } else if !minimized && self.selection_dirty {
            self.selection_dirty = false;
            eff.patch = true;
        }
    }

    pub(crate) fn on_action_invoked(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let aid = v.get("action_id").and_then(JsonValue::as_str).unwrap_or("");
        if aid == "ask-about-selection"
            && let Some(items) = v.get("selected_elements").and_then(JsonValue::as_arr)
        {
            self.update_selection_from_json(items);
            self.attach_selection = !self.selection.is_empty();
            self.selection_dirty = false;
            eff.patch = true;
        }
    }

    pub(crate) fn open_popover(&mut self, kind: PopoverKind, eff: &mut EventEffect) {
        if matches!(kind, PopoverKind::ProviderPicker { .. }) && self.popover != kind {
            self.reset_popover_scroll();
        }
        let same_family = matches!(
            (self.popover, kind),
            (
                PopoverKind::ProviderPicker { .. },
                PopoverKind::ProviderPicker { .. }
            ) | (PopoverKind::MoreMenu, PopoverKind::MoreMenu)
                | (
                    PopoverKind::SystemPromptModal,
                    PopoverKind::SystemPromptModal
                )
        );
        eff.patch = true;
        if same_family && self.active_floating_id.is_some() {
            self.popover = kind;
            eff.opts.floating = FloatingDelta::Upsert;
            return;
        }
        let old_id = self.active_floating_id.take();
        let next_id = LAYER_FLOATING_BASE + (self.next_floating_seq % LAYER_FLOATING_SPAN);
        self.next_floating_seq = self.next_floating_seq.wrapping_add(1);
        self.popover = kind;
        self.active_floating_id = Some(next_id);
        eff.opts.floating = match old_id {
            Some(prev) => FloatingDelta::Replace(prev),
            None => FloatingDelta::Upsert,
        };
    }

    pub(crate) fn close_popover(&mut self, eff: &mut EventEffect) {
        self.popover = PopoverKind::None;
        if let Some(old_id) = self.active_floating_id.take() {
            eff.patch = true;
            eff.opts.floating = FloatingDelta::Remove(old_id);
        }
    }

    pub(crate) fn on_floating_dismissed(&mut self, v: &JsonValue) {
        let dismissed_id = v
            .get("layer_id")
            .and_then(JsonValue::as_u64_id)
            .map(|n| n as u32);
        if self.active_floating_id.is_some()
            && (dismissed_id.is_none() || dismissed_id == self.active_floating_id)
        {
            self.last_dismissed_kind = self.popover;
            self.last_dismissed_ms = now_ms();
            self.popover = PopoverKind::None;
            self.active_floating_id = None;
            self.pressed_region = None;
        }
    }

    pub(crate) fn on_pointer_down(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let button = v
            .get("button")
            .and_then(JsonValue::as_str)
            .unwrap_or("primary");
        if button != "primary" {
            return;
        }
        let Some(rid) = v.get("region_id").and_then(JsonValue::as_u64_id) else {
            return;
        };
        let rid = rid as u32;
        if let Some(is_match) = match rid {
            REG_MORE_MENU => Some(self.popover == PopoverKind::MoreMenu),
            REG_PROVIDER_PILL => Some(matches!(self.popover, PopoverKind::ProviderPicker { .. })),
            _ => None,
        } {
            if is_match {
                self.close_popover(eff);
                self.pressed_region = None;
                return;
            }
            let recent_same = match rid {
                REG_MORE_MENU => self.last_dismissed_kind == PopoverKind::MoreMenu,
                REG_PROVIDER_PILL => {
                    matches!(self.last_dismissed_kind, PopoverKind::ProviderPicker { .. })
                }
                _ => false,
            };
            let elapsed = now_ms() - self.last_dismissed_ms;
            if recent_same && (0.0..50.0).contains(&elapsed) {
                self.last_dismissed_kind = PopoverKind::None;
                self.pressed_region = None;
                return;
            }
        }
        self.pressed_region = Some(rid);
        note_media_pointer_down(self, rid, json_vec2(v.get("panel_pos")));
    }

    pub(crate) fn on_pointer_up(&mut self, v: &JsonValue, eff: &mut EventEffect) {
        let prev = self.pressed_region.take();
        self.media.drag_candidate = None;
        let button = v
            .get("button")
            .and_then(JsonValue::as_str)
            .unwrap_or("primary");
        if button != "primary" {
            return;
        }
        if let Some(rid) = v.get("region_id").and_then(JsonValue::as_u64_id)
            && prev == Some(rid as u32)
        {
            handle_region_click(self, rid as u32, eff);
        }
    }

    pub(crate) fn handle_escape(&mut self, eff: &mut EventEffect) {
        if self.popover != PopoverKind::None {
            self.close_popover(eff);
        } else if self.is_busy() {
            stop_active_run(self, eff);
        }
    }

    pub(crate) fn apply_kv_loaded(&mut self, key: &str, value: &str, eff: &mut EventEffect) {
        if key == KV_SETTINGS_KEY {
            if let Some(s) = ChatSettings::from_json(value) {
                self.settings = s;
                eff.full = true;
            }
        } else if key == KV_THREADS_KEY {
            let loaded = deserialize_threads(value);
            if !loaded.is_empty() {
                let max_id = loaded.iter().map(|t| t.id).max().unwrap_or(1);
                let max_mid = loaded
                    .iter()
                    .flat_map(|t| t.messages.iter())
                    .flat_map(|m| std::iter::once(m.id).chain(m.media.iter().map(|a| a.id)))
                    .max()
                    .unwrap_or(1);
                self.next_id = self.next_id.max(max_id.max(max_mid) + 10);
                self.threads = loaded;
                if !self
                    .threads
                    .iter()
                    .any(|t| t.id == self.settings.active_thread_id)
                {
                    self.settings.active_thread_id = self.threads[0].id;
                }
                eff.full = true;
            }
        }
    }
}
