//! HUD pointer, right-click lock, slider drag, segmented tab, popover, and library dispatch.

use singularity_plugin_sdk::kernel::HudDragSpec;
use singularity_plugin_sdk::{HostRequest, json_extract_f32_2, json_extract_str, json_extract_u32};

use crate::board_ops::build_palette_strip_ops;
use crate::color::{CvdMode, Oklch};
use crate::harmony::{HarmonyMode, MAX_SAVED_PALETTES, RAMP_LEVELS, SWATCH_COUNT};
use crate::hud::{DragState, HudState, InspectorTab, OpenMenu, SelectionAction, UpdateMode};
use crate::hud_scene::FloatingDelta;
use crate::layout::{
    BottomLayout, REGION_ACTIONS_MENU, REGION_BOARD_STRIP, REGION_COPY_HEX, REGION_EYEDROP,
    REGION_HARMONY_MENU, REGION_LIB_DEL_BASE, REGION_LIB_LOAD_BASE, REGION_LIB_SAVE,
    REGION_LOCK_BASE, REGION_POP_BOARD_APPLY, REGION_POP_BOARD_EXTRACT, REGION_POP_BOARD_STRIP,
    REGION_POP_CVD_BASE, REGION_POP_EXPORT_CSS, REGION_POP_EXPORT_HEX, REGION_POP_EXPORT_OKLCH,
    REGION_POP_EXPORT_TW, REGION_POP_HARMONIZE, REGION_POP_HARMONY_BASE, REGION_POP_SAVE,
    REGION_RAMP_BASE, REGION_SHUFFLE, REGION_SLIDER_C, REGION_SLIDER_H, REGION_SLIDER_L,
    REGION_SWATCH_BASE, REGION_TAB_ADJUST, REGION_TAB_SHADES, REGION_WCAG_PILL, SURFACE_BOTTOM,
    SURFACE_HEX_COPY, SURFACE_IDENTITY, SURFACE_LIBRARY, SURFACE_POPOVER, SURFACE_TOP,
    compute_section_heights,
};
use crate::presets::starter_presets;

impl HudState {
    pub(crate) fn on_pointer_down(
        &mut self,
        raw: &str,
        mode: &mut UpdateMode,
        fl_delta: &mut FloatingDelta,
        reqs: &mut Vec<String>,
    ) {
        let (Some(sid), Some(rid)) = (
            json_extract_u32(raw, "surface_id"),
            json_extract_u32(raw, "region_id"),
        ) else {
            return;
        };
        let button = json_extract_str(raw, "button").unwrap_or("primary");
        if button == "secondary" {
            if sid == SURFACE_TOP
                && (REGION_SWATCH_BASE..REGION_SWATCH_BASE + SWATCH_COUNT as u32).contains(&rid)
            {
                let idx = (rid - REGION_SWATCH_BASE) as usize;
                self.palette.swatches[idx].locked = !self.palette.swatches[idx].locked;
                Self::bump(mode, UpdateMode::PatchKeepHex);
            }
            return;
        }
        if button != "primary" {
            return;
        }
        let local = json_extract_f32_2(raw, "local_pos").unwrap_or([0.0, 0.0]);
        let clicks = json_extract_u32(raw, "click_count").unwrap_or(1);
        match sid {
            SURFACE_TOP => self.handle_top_click(rid, local, clicks, mode, fl_delta, reqs),
            SURFACE_IDENTITY if rid == REGION_WCAG_PILL => {
                self.tab = match self.tab {
                    InspectorTab::Adjust => InspectorTab::Shades,
                    InspectorTab::Shades => InspectorTab::Adjust,
                };
                Self::bump(mode, UpdateMode::PatchKeepHex);
            }
            SURFACE_HEX_COPY if rid == REGION_COPY_HEX => {
                let hex = self.palette.active_color().to_hex();
                self.copy_text(&hex, &format!("Copied {hex}"), reqs);
            }
            SURFACE_BOTTOM => self.handle_bottom_down(rid, local[0], clicks, mode, reqs),
            SURFACE_LIBRARY => self.handle_library_click(rid, mode, reqs),
            SURFACE_POPOVER => self.handle_popover_click(rid, mode, fl_delta, reqs),
            _ => {}
        }
    }

    pub(crate) fn on_pointer_move(
        &mut self,
        panel_id: &str,
        raw: &str,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        let local = json_extract_f32_2(raw, "local_pos").unwrap_or([0.0, 0.0]);
        match self.drag {
            DragState::Slider(rid) => {
                self.apply_slider_x(rid, local[0]);
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
            DragState::SwatchCandidate { idx, start } => {
                if (local[0] - start[0]).hypot(local[1] - start[1]) > 8.0 {
                    let hex = self.palette.swatches[idx.min(SWATCH_COUNT - 1)]
                        .color
                        .to_hex();
                    self.drag = DragState::None;
                    reqs.push(HostRequest::start_hud_drag(
                        Some(panel_id),
                        &HudDragSpec {
                            payload: &format!("swatch:{hex}"),
                            label: &hex,
                            ghost_floating_layer_id: None,
                            allow_board_drop: true,
                        },
                    ));
                }
            }
            DragState::None => {}
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Top-surface dispatcher forwards state, region, position, click count, and deltas"
    )]
    fn handle_top_click(
        &mut self,
        rid: u32,
        local: [f32; 2],
        clicks: u32,
        mode: &mut UpdateMode,
        fl_delta: &mut FloatingDelta,
        reqs: &mut Vec<String>,
    ) {
        if rid == REGION_HARMONY_MENU {
            self.toggle_menu(OpenMenu::Harmony, mode, fl_delta);
        } else if rid == REGION_ACTIONS_MENU {
            self.toggle_menu(OpenMenu::Actions, mode, fl_delta);
        } else if rid == REGION_EYEDROP {
            let id = self.alloc_req_id();
            self.pending_pick_req = Some(id);
            reqs.push(HostRequest::pick_color(id));
        } else if (REGION_SWATCH_BASE..REGION_SWATCH_BASE + SWATCH_COUNT as u32).contains(&rid) {
            let idx = (rid - REGION_SWATCH_BASE) as usize;
            self.palette.selected = idx;
            self.sync_hex_input();
            self.drag = DragState::SwatchCandidate { idx, start: local };
            if clicks >= 2 {
                self.copy_text(&self.hex_input.clone(), "Copied swatch hex", reqs);
            }
            Self::bump(mode, UpdateMode::PatchSyncHex);
        } else if (REGION_LOCK_BASE..REGION_LOCK_BASE + SWATCH_COUNT as u32).contains(&rid) {
            let idx = (rid - REGION_LOCK_BASE) as usize;
            self.palette.swatches[idx].locked = !self.palette.swatches[idx].locked;
            Self::bump(mode, UpdateMode::PatchKeepHex);
        }
    }

    fn toggle_menu(&mut self, target: OpenMenu, mode: &mut UpdateMode, fl: &mut FloatingDelta) {
        if self.open_menu == target {
            self.open_menu = OpenMenu::None;
            *fl = FloatingDelta::Remove;
        } else {
            self.open_menu = target;
            *fl = FloatingDelta::Upsert;
        }
        Self::bump(mode, UpdateMode::PatchKeepHex);
    }

    fn handle_bottom_down(
        &mut self,
        rid: u32,
        local_x: f32,
        clicks: u32,
        mode: &mut UpdateMode,
        reqs: &mut Vec<String>,
    ) {
        if rid == REGION_TAB_ADJUST {
            self.tab = InspectorTab::Adjust;
            Self::bump(mode, UpdateMode::PatchKeepHex);
        } else if rid == REGION_TAB_SHADES {
            self.tab = InspectorTab::Shades;
            Self::bump(mode, UpdateMode::PatchKeepHex);
        } else if matches!(rid, REGION_SLIDER_H | REGION_SLIDER_C | REGION_SLIDER_L) {
            self.drag = DragState::Slider(rid);
            self.apply_slider_x(rid, local_x);
            Self::bump(mode, UpdateMode::PatchSyncHex);
        } else if (REGION_RAMP_BASE..REGION_RAMP_BASE + RAMP_LEVELS.len() as u32).contains(&rid) {
            let col = self.palette.tonal_ramp()[(rid - REGION_RAMP_BASE) as usize];
            self.palette.set_active_color(col);
            self.sync_hex_input();
            if clicks >= 2 {
                let hex = col.to_hex();
                self.copy_text(&hex, &format!("Copied {hex}"), reqs);
            }
            Self::bump(mode, UpdateMode::PatchSyncHex);
        } else if rid == REGION_SHUFFLE {
            let seed = self.next_seed();
            self.palette.regenerate(seed);
            self.sync_hex_input();
            Self::bump(mode, UpdateMode::PatchSyncHex);
        } else if rid == REGION_BOARD_STRIP {
            self.insert_strip(reqs);
        }
    }

    fn handle_popover_click(
        &mut self,
        rid: u32,
        mode: &mut UpdateMode,
        fl_delta: &mut FloatingDelta,
        reqs: &mut Vec<String>,
    ) {
        self.open_menu = OpenMenu::None;
        *fl_delta = FloatingDelta::Remove;
        Self::bump(mode, UpdateMode::PatchKeepHex);

        if (REGION_POP_HARMONY_BASE..REGION_POP_HARMONY_BASE + 7).contains(&rid) {
            self.palette.mode = HarmonyMode::ALL[(rid - REGION_POP_HARMONY_BASE) as usize];
            let seed = self.next_seed();
            self.palette.regenerate(seed);
            self.sync_hex_input();
            Self::bump(mode, UpdateMode::PatchSyncHex);
        } else if (REGION_POP_CVD_BASE..REGION_POP_CVD_BASE + 4).contains(&rid) {
            let cvds = [
                CvdMode::Normal,
                CvdMode::Protan,
                CvdMode::Deutan,
                CvdMode::Tritan,
            ];
            self.palette.cvd = cvds[(rid - REGION_POP_CVD_BASE) as usize];
        } else {
            self.dispatch_popover_action(rid, mode, reqs);
        }
    }

    fn dispatch_popover_action(&mut self, rid: u32, mode: &mut UpdateMode, reqs: &mut Vec<String>) {
        match rid {
            REGION_POP_HARMONIZE => {
                let seed = self.next_seed();
                self.palette.harmonize_from_selected(seed);
            }
            REGION_POP_BOARD_STRIP => self.insert_strip(reqs),
            REGION_POP_BOARD_APPLY => {
                self.pending_sel_action = Some(SelectionAction::Apply);
                let id = self.alloc_req_id();
                reqs.push(HostRequest::read_selection(id));
            }
            REGION_POP_BOARD_EXTRACT => {
                self.pending_sel_action = Some(SelectionAction::Extract);
                let id = self.alloc_req_id();
                reqs.push(HostRequest::read_selection(id));
            }
            REGION_POP_EXPORT_HEX => {
                self.copy_text(&self.palette.format_hex_list(), "Copied HEX list", reqs);
            }
            REGION_POP_EXPORT_CSS => {
                self.copy_text(&self.palette.format_css_vars(), "Copied CSS vars", reqs);
            }
            REGION_POP_EXPORT_OKLCH => {
                self.copy_text(&self.palette.format_oklch_css(), "Copied OKLCH CSS", reqs);
            }
            REGION_POP_EXPORT_TW => self.copy_text(
                &self.palette.format_tailwind_json(),
                "Copied Tailwind JSON",
                reqs,
            ),
            REGION_POP_SAVE => self.save_current_palette(mode, reqs),
            _ => {}
        }
    }

    fn handle_library_click(&mut self, rid: u32, mode: &mut UpdateMode, reqs: &mut Vec<String>) {
        if rid == REGION_LIB_SAVE {
            self.save_current_palette(mode, reqs);
        } else if (REGION_LIB_DEL_BASE..REGION_LIB_DEL_BASE + MAX_SAVED_PALETTES as u32)
            .contains(&rid)
        {
            let idx = (rid - REGION_LIB_DEL_BASE) as usize;
            if idx < self.saved.len() {
                self.saved.remove(idx);
                self.persist_saved(reqs);
                Self::bump(mode, UpdateMode::Full);
            }
        } else if (REGION_LIB_LOAD_BASE..REGION_LIB_LOAD_BASE + 64).contains(&rid) {
            let idx = (rid - REGION_LIB_LOAD_BASE) as usize;
            let presets = starter_presets();
            let chosen = self
                .saved
                .get(idx)
                .or_else(|| presets.get(idx.saturating_sub(self.saved.len())))
                .cloned();
            if let Some(p) = chosen {
                self.palette.load_saved(&p);
                self.sync_hex_input();
                Self::bump(mode, UpdateMode::PatchSyncHex);
            }
        }
    }

    fn insert_strip(&mut self, reqs: &mut Vec<String>) {
        let id = self.alloc_req_id();
        let ops = build_palette_strip_ops(&self.palette, [0.0, 0.0]);
        reqs.push(HostRequest::commit_board_ops(
            id,
            "Insert Palette Strip",
            &ops,
        ));
        reqs.push(HostRequest::show_notice(
            "Inserted palette strip",
            "success",
        ));
    }

    fn apply_slider_x(&mut self, rid: u32, local_x: f32) {
        let [total_w, total_h] = self.panel_size;
        let main_w = self.main_width(total_w);
        let (_, bot_h) = compute_section_heights(total_h);
        let layout = BottomLayout::compute([main_w, bot_h]);
        let tr = layout.tracks[match rid {
            REGION_SLIDER_H => 0,
            REGION_SLIDER_C => 1,
            _ => 2,
        }];
        let t = ((local_x - tr[0]) / tr[2].max(1.0)).clamp(0.0, 1.0);
        let mut ok = self.palette.active_color().to_oklch();
        match rid {
            REGION_SLIDER_H => ok.h = t * 359.5,
            REGION_SLIDER_C => ok.c = t * Oklch::max_chroma_for(ok.l, ok.h).max(0.08),
            _ => ok.l = 0.05 + t * 0.91,
        }
        self.palette.set_active_color(ok.to_rgb_clamped());
        self.sync_hex_input();
    }
}
