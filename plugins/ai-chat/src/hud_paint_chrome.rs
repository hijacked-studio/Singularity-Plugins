//! Retained `SHDL` painters for the top bar, composer dock, and history sidebar.

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShdlWriter, UiTextAlign};

use crate::hud::HudState;
use crate::hud_scene_parts::composer_card_top;
use crate::layout::{
    REG_BOARD_AGENT_TOGGLE, REG_CLEAR_SELECTION_CHIP, REG_MORE_MENU, REG_PROVIDER_PILL,
    REG_SEND_STOP, REG_SIDEBAR_DEL_BASE, REG_SIDEBAR_NEW, REG_SIDEBAR_THREAD_BASE,
    SIDEBAR_HEADER_H, SIDEBAR_ROW_H,
};
use crate::paint_helpers::{
    btn_hit, paint_board_agent_icon, paint_centered_text, paint_chevron_down, paint_circle,
    paint_close_icon, paint_more_dots, paint_plus_icon, paint_rounded_rect, paint_send_arrow,
    paint_stop_square, paint_ui_text,
};
use crate::providers::{find_provider, short_model_label};
use crate::theme::{ChatTheme, with_alpha};

#[must_use]
pub(crate) fn paint_top_bar(
    hud: &HudState,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(4);
    shdl.fill_rect([0.0, 0.0, w, h], theme.panel_bg);
    shdl.fill_rect([0.0, h - 1.0, w, 1.0], theme.divider);
    paint_provider_pill(hud, &mut shdl, &mut hits, [w, h], theme);
    paint_top_bar_actions(hud, &mut shdl, &mut hits, [w, h], theme);
    (shdl.finish(), hits)
}

fn paint_provider_pill(
    hud: &HudState,
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    size: [f32; 2],
    theme: &ChatTheme,
) {
    let [w, h] = size;
    let spec = find_provider(&hud.settings.provider_id);
    let label = format!(
        "{} · {}",
        spec.name,
        short_model_label(hud.settings.active_model())
    );
    let max_w = (w - 96.0).clamp(110.0, 290.0);
    let pill_w = (hud.metrics.text_width(&label, 12.0, false) + 44.0).clamp(120.0, max_w);
    let rect = [12.0, (h - 26.0) * 0.5, pill_w, 26.0];
    paint_rounded_rect(shdl, rect, 7.0, theme.surface_bg, Some(theme.hairline));
    let dot = if hud.has_active_key() {
        theme.success
    } else {
        theme.warning
    };
    paint_circle(shdl, [rect[0] + 11.0, rect[1] + 13.0], 3.5, dot, None);
    shdl.shaped_text(&singularity_plugin_sdk::kernel::ShapedTextSpec {
        pos: [rect[0] + 20.0, rect[1] + 5.5],
        text: &label,
        font_size: 12.0,
        weight: 500,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: Some((pill_w - 38.0).max(40.0)),
        align: UiTextAlign::Left,
    });
    paint_chevron_down(
        shdl,
        [rect[0] + pill_w - 11.0, rect[1] + 13.0],
        theme.text_muted,
    );
    hits.push(btn_hit(
        REG_PROVIDER_PILL,
        rect,
        7.0,
        "Switch provider or model",
        theme,
    ));
}

fn paint_top_bar_actions(
    hud: &HudState,
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    size: [f32; 2],
    theme: &ChatTheme,
) {
    let [w, h] = size;
    let more = [w - 38.0, (h - 26.0) * 0.5, 28.0, 26.0];
    paint_more_dots(shdl, [more[0] + 14.0, more[1] + 13.0], theme.text_muted);
    hits.push(btn_hit(REG_MORE_MENU, more, 6.0, "More options", theme));
    let agent = [w - 70.0, (h - 26.0) * 0.5, 28.0, 26.0];
    if hud.settings.board_tools_enabled {
        paint_rounded_rect(
            shdl,
            agent,
            6.0,
            with_alpha(theme.accent, 34),
            Some(with_alpha(theme.accent, 90)),
        );
    }
    let fg = if hud.settings.board_tools_enabled {
        theme.text_accent
    } else {
        theme.text_muted
    };
    paint_board_agent_icon(shdl, [agent[0] + 14.0, agent[1] + 13.0], fg);
    let tip = if hud.settings.board_tools_enabled {
        "Board agent enabled (click to disable)"
    } else {
        "Board agent disabled (click to enable)"
    };
    hits.push(btn_hit(REG_BOARD_AGENT_TOGGLE, agent, 6.0, tip, theme));
}

#[must_use]
pub(crate) fn paint_composer_bg(
    hud: &HudState,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.panel_bg);
    shdl.fill_rect([0.0, 0.0, w, 1.0], theme.divider);

    let has_chip = hud.composer_has_chip();
    let card_top = composer_card_top(has_chip);
    if has_chip {
        let count = hud.selection.len();
        let chip_label = if count == 1 {
            "1 element selected".to_owned()
        } else {
            format!("{count} elements selected")
        };
        let chip_w =
            (hud.metrics.text_width(&chip_label, 11.0, false) + 34.0).clamp(112.0, w - 24.0);
        let chip_rect = [12.0, 8.0, chip_w, 20.0];
        paint_rounded_rect(
            &mut shdl,
            chip_rect,
            10.0,
            with_alpha(theme.accent, 28),
            Some(with_alpha(theme.accent, 80)),
        );
        paint_ui_text(
            &mut shdl,
            [chip_rect[0] + 9.0, chip_rect[1] + 3.0],
            &chip_label,
            11.0,
            500,
            theme.text_accent,
            UiTextAlign::Left,
        );
        paint_close_icon(
            &mut shdl,
            [chip_rect[0] + chip_w - 11.0, chip_rect[1] + 10.0],
            3.0,
            theme.text_accent,
        );
        hits.push(btn_hit(
            REG_CLEAR_SELECTION_CHIP,
            chip_rect,
            10.0,
            "Detach selection context",
            theme,
        ));
    }

    let card_h = (h - card_top - 10.0).max(40.0);
    let card_rect = [12.0, card_top, (w - 24.0).max(80.0), card_h];
    paint_rounded_rect(
        &mut shdl,
        card_rect,
        12.0,
        theme.composer_bg,
        Some(theme.hairline),
    );
    (shdl.finish(), hits)
}

#[must_use]
pub(crate) fn paint_composer_btn(
    is_busy: bool,
    can_send: bool,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    let r = (w.min(h) * 0.5).max(12.0);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let fill = if is_busy {
        theme.text_primary
    } else if can_send {
        theme.accent
    } else {
        theme.segmented_track
    };
    let fg = if is_busy {
        theme.panel_bg
    } else if can_send {
        theme.accent_fg
    } else {
        theme.text_muted
    };
    paint_circle(&mut shdl, [cx, cy], r - 1.0, fill, None);
    if is_busy {
        paint_stop_square(&mut shdl, [cx, cy], fg);
    } else {
        paint_send_arrow(&mut shdl, [cx, cy], fg);
    }
    let tip = if is_busy {
        "Stop generating (Esc)"
    } else {
        "Send message (Enter)"
    };
    let hits = vec![btn_hit(REG_SEND_STOP, [0.0, 0.0, w, h], r, tip, theme)];
    (shdl.finish(), hits)
}

#[must_use]
pub(crate) fn paint_sidebar(
    hud: &HudState,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let [w, vp_h] = size;
    let content_h =
        (SIDEBAR_HEADER_H + (hud.threads.len() as f32) * SIDEBAR_ROW_H + 16.0).max(vp_h);
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(hud.threads.len() * 2 + 1);
    shdl.fill_rect([0.0, 0.0, w, content_h], theme.sidebar_bg);
    shdl.fill_rect([w - 1.0, 0.0, 1.0, content_h], theme.divider);
    paint_ui_text(
        &mut shdl,
        [14.0, 11.0],
        "History",
        12.0,
        600,
        theme.text_muted,
        UiTextAlign::Left,
    );
    let new_rect = [w - 34.0, 7.0, 24.0, 24.0];
    paint_plus_icon(
        &mut shdl,
        [new_rect[0] + 12.0, new_rect[1] + 12.0],
        theme.text_muted,
    );
    hits.push(btn_hit(
        REG_SIDEBAR_NEW,
        new_rect,
        6.0,
        "New conversation",
        theme,
    ));
    shdl.fill_rect(
        [12.0, SIDEBAR_HEADER_H - 1.0, (w - 24.0).max(16.0), 1.0],
        theme.divider,
    );

    let active_id = hud.settings.active_thread_id;
    let can_delete = hud.threads.len() > 1;
    for (i, thread) in hud.threads.iter().enumerate() {
        paint_sidebar_row(
            &mut shdl,
            &mut hits,
            [i, usize::from(can_delete)],
            &thread.title,
            thread.id == active_id,
            w,
            theme,
        );
    }
    if hud.threads.is_empty() {
        paint_centered_text(
            &mut shdl,
            [0.0, 60.0, w, 24.0],
            "No chats yet",
            12.0,
            400,
            theme.text_muted,
        );
    }
    (shdl.finish(), hits, content_h)
}

#[expect(
    clippy::too_many_arguments,
    reason = "Row painter needs writer, hits, index/delete flag, title, active flag, width, and theme"
)]
fn paint_sidebar_row(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    idx_del: [usize; 2],
    title: &str,
    is_active: bool,
    w: f32,
    theme: &ChatTheme,
) {
    let [i, del_flag] = idx_del;
    let can_delete = del_flag != 0;
    let y = SIDEBAR_HEADER_H + 6.0 + (i as f32) * SIDEBAR_ROW_H;
    let row = [8.0, y, (w - 16.0).max(60.0), SIDEBAR_ROW_H - 6.0];
    if is_active {
        paint_rounded_rect(shdl, row, 7.0, theme.sidebar_active, None);
    }
    let text_w = if can_delete {
        row[2] - 34.0
    } else {
        row[2] - 18.0
    };
    shdl.shaped_text(&singularity_plugin_sdk::kernel::ShapedTextSpec {
        pos: [row[0] + 10.0, row[1] + 8.5],
        text: title,
        font_size: 12.0,
        weight: if is_active { 600 } else { 400 },
        flags: 0,
        font_asset: None,
        color: if is_active {
            theme.text_accent
        } else {
            theme.text_primary
        },
        max_width: Some(text_w.max(24.0)),
        align: UiTextAlign::Left,
    });
    let hit_w = if can_delete { row[2] - 26.0 } else { row[2] };
    hits.push(btn_hit(
        REG_SIDEBAR_THREAD_BASE + i as u32,
        [row[0], row[1], hit_w, row[3]],
        7.0,
        title,
        theme,
    ));
    if can_delete {
        let del = [row[0] + row[2] - 24.0, row[1] + 4.0, 22.0, 22.0];
        paint_close_icon(shdl, [del[0] + 11.0, del[1] + 11.0], 3.0, theme.text_muted);
        hits.push(btn_hit(
            REG_SIDEBAR_DEL_BASE + i as u32,
            del,
            5.0,
            "Delete conversation",
            theme,
        ));
    }
}
