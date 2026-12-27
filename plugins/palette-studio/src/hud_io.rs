//! HUD keyboard, raw hex input, clipboard, eyedropper, canvas drop, selection, and KV storage.

use singularity_plugin_sdk::{
    HostRequest, json_array_elements, json_extract_bool, json_extract_f32, json_extract_raw,
    json_extract_str, json_extract_str_unescaped, json_extract_u64,
};

use crate::board_ops::{build_apply_palette_ops, extract_colors_from_items, single_swatch_op};
use crate::color::Rgb;
use crate::harmony::{MAX_SAVED_PALETTES, SWATCH_COUNT};
use crate::hud::{HudState, KV_SAVED_KEY, SelectionAction, UpdateMode};
use crate::presets::{parse_saved_palettes, serialize_saved_palettes};

impl HudState {
    pub(crate) fn on_hex_changed(&mut self, raw: &str, mode: &mut UpdateMode) {
        if let Some(val) = json_extract_str_unescaped(raw, "value") {
            self.hex_input.clone_from(&val);
            if let Some(rgb) = Rgb::parse_hex(&val) {
                self.palette.set_active_color(rgb);
                Self::bump(mode, UpdateMode::PatchKeepHex);
            }
        }
    }

    pub(crate) fn on_hex_submit(
        &mut self,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        let val = json_extract_str_unescaped(raw, "value").unwrap_or_default();
        if let Some(rgb) = Rgb::parse_hex(&val) {
            self.palette.set_active_color(rgb);
        } else {
            reqs.push(HostRequest::show_notice("Invalid hex color", "warning"));
        }
        self.sync_hex_input();
        Self::bump(mode, UpdateMode::PatchSyncHex);
    }

    pub(crate) fn on_key_down(&mut self, raw: &str, mode: &mut UpdateMode, reqs: &mut Vec<String>) {
        if let Some(mods) = json_extract_raw(raw, "modifiers")
            && (json_extract_bool(mods, "ctrl") == Some(true)
                || json_extract_bool(mods, "meta") == Some(true)
                || json_extract_bool(mods, "alt") == Some(true))
        {
            return;
        }
        let key = json_extract_str_unescaped(raw, "key").unwrap_or_default();
        match key.as_str() {
            " " | "Space" => {
                let seed = self.next_seed();
                self.palette.regenerate(seed);
                self.sync_hex_input();
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
            "ArrowLeft" => {
                self.palette.selected = (self.palette.selected + SWATCH_COUNT - 1) % SWATCH_COUNT;
                self.sync_hex_input();
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
            "ArrowRight" => {
                self.palette.selected = (self.palette.selected + 1) % SWATCH_COUNT;
                self.sync_hex_input();
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
            "c" | "C" => {
                let hex = self.palette.active_color().to_hex();
                self.copy_text(&hex, &format!("Copied {hex}"), reqs);
            }
            "l" | "L" => {
                let sel = self.palette.selected.min(SWATCH_COUNT - 1);
                self.palette.swatches[sel].locked = !self.palette.swatches[sel].locked;
                Self::bump(mode, UpdateMode::PatchKeepHex);
            }
            "1" | "2" | "3" | "4" | "5" => {
                if let Ok(n) = key.parse::<usize>() {
                    self.palette.swatches[n - 1].locked = !self.palette.swatches[n - 1].locked;
                    Self::bump(mode, UpdateMode::PatchKeepHex);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn on_clipboard_action(
        &mut self,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        match json_extract_str(raw, "action") {
            Some("copy") => {
                let hex = self.palette.active_color().to_hex();
                self.copy_text(&hex, &format!("Copied {hex}"), reqs);
            }
            Some("paste") => {
                if let Some(txt) = json_extract_str_unescaped(raw, "text") {
                    let tokens = Rgb::extract_hex_tokens(&txt);
                    if !tokens.is_empty() {
                        let seed = self.next_seed();
                        self.palette.seed_from_colors(&tokens, seed);
                        self.sync_hex_input();
                        Self::bump(mode, UpdateMode::PatchSyncHex);
                    } else if let Some(rgb) = Rgb::parse_hex(&txt) {
                        self.palette.set_active_color(rgb);
                        self.sync_hex_input();
                        Self::bump(mode, UpdateMode::PatchSyncHex);
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn on_color_picked(
        &mut self,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        let req_id = json_extract_u64(raw, "req_id");
        if req_id.is_some() && req_id == self.pending_pick_req {
            self.pending_pick_req = None;
        }
        if json_extract_bool(raw, "cancelled") == Some(true) {
            return;
        }
        if let Some(arr_raw) = json_extract_raw(raw, "rgba") {
            let els = json_array_elements(arr_raw);
            if els.len() >= 3
                && let (Ok(r), Ok(g), Ok(b)) = (
                    els[0].parse::<u8>(),
                    els[1].parse::<u8>(),
                    els[2].parse::<u8>(),
                )
            {
                let rgb = Rgb::new(r, g, b);
                self.palette.set_active_color(rgb);
                self.sync_hex_input();
                reqs.push(HostRequest::show_notice(
                    &format!("Picked {}", rgb.to_hex()),
                    "success",
                ));
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
        }
    }

    pub(crate) fn on_dropped_on_canvas(&mut self, raw: &str, reqs: &mut Vec<String>) {
        let payload = json_extract_str_unescaped(raw, "payload").unwrap_or_default();
        let Some(hex) = payload.strip_prefix("swatch:") else {
            return;
        };
        let Some(rgb) = Rgb::parse_hex(hex) else {
            return;
        };
        let wx = json_extract_f32(raw, "world_x").unwrap_or(0.0);
        let wy = json_extract_f32(raw, "world_y").unwrap_or(0.0);
        let id = self.alloc_req_id();
        let op = single_swatch_op(rgb, [wx - 55.0, wy - 68.0]);
        reqs.push(HostRequest::commit_board_ops(
            id,
            "Drop Color Swatch",
            &[op],
        ));
        reqs.push(HostRequest::show_notice(
            &format!("Dropped {}", rgb.to_hex()),
            "success",
        ));
    }

    pub(crate) fn on_selection_snapshot(
        &mut self,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        let Some(action) = self.pending_sel_action.take() else {
            return;
        };
        let items_raw = json_extract_raw(raw, "items").unwrap_or("[]");
        match action {
            SelectionAction::Apply => {
                let ops = build_apply_palette_ops(&self.palette, items_raw);
                if ops.is_empty() {
                    reqs.push(HostRequest::show_notice(
                        "Select unlocked elements first",
                        "warning",
                    ));
                } else {
                    let id = self.alloc_req_id();
                    reqs.push(HostRequest::commit_board_ops(
                        id,
                        "Apply Active Palette",
                        &ops,
                    ));
                    reqs.push(HostRequest::show_notice("Applied palette", "success"));
                }
            }
            SelectionAction::Extract => {
                let found = extract_colors_from_items(items_raw);
                if found.is_empty() {
                    reqs.push(HostRequest::show_notice(
                        "No hex or swatch colors found",
                        "warning",
                    ));
                } else {
                    let seed = self.next_seed();
                    self.palette.seed_from_colors(&found, seed);
                    self.sync_hex_input();
                    reqs.push(HostRequest::show_notice(
                        &format!("Sampled {} color(s)", found.len()),
                        "success",
                    ));
                    Self::bump(mode, UpdateMode::PatchSyncHex);
                }
            }
        }
    }

    pub(crate) fn on_kv_value(&mut self, raw: &str, mode: &mut UpdateMode) {
        if json_extract_str(raw, "key") != Some(KV_SAVED_KEY) {
            return;
        }
        self.kv_loaded = true;
        if let Some(val) = json_extract_str_unescaped(raw, "value") {
            let parsed = parse_saved_palettes(&val);
            if !parsed.is_empty() {
                self.saved = parsed;
                if self.show_library {
                    Self::bump(mode, UpdateMode::Full);
                }
            }
        }
    }

    pub(crate) fn save_current_palette(&mut self, mode: &mut UpdateMode, reqs: &mut Vec<String>) {
        self.saved.insert(0, self.palette.to_saved());
        self.saved.truncate(MAX_SAVED_PALETTES);
        self.persist_saved(reqs);
        reqs.push(HostRequest::show_notice(
            "Saved palette to library",
            "success",
        ));
        if self.show_library {
            Self::bump(mode, UpdateMode::Full);
        }
    }

    pub(crate) fn persist_saved(&mut self, reqs: &mut Vec<String>) {
        let id = self.alloc_req_id();
        reqs.push(HostRequest::kv_set(
            Some(id),
            KV_SAVED_KEY,
            &serialize_saved_palettes(&self.saved),
        ));
    }

    pub(crate) fn copy_text(&mut self, text: &str, notice: &str, reqs: &mut Vec<String>) {
        let id = self.alloc_req_id();
        reqs.push(HostRequest::clipboard_write(id, text));
        reqs.push(HostRequest::show_notice(notice, "success"));
    }
}
