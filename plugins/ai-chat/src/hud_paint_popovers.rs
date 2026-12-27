//! Retained `SHDL` painters for the Provider & Model picker popover.

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShapedTextSpec, ShdlWriter, UiTextAlign};

use crate::hud::HudState;
use crate::layout::{
    MAX_VISIBLE_MODELS, PickerTab, REG_POP_APPLY_MODEL, REG_POP_MODEL_BASE, REG_POP_OPEN_SECRETS,
    REG_POP_PORT_BASE, REG_POP_PROVIDER_BASE, REG_POP_REFRESH_MODELS, REG_POP_TAB_MODEL,
    REG_POP_TAB_PROVIDER,
};
use crate::paint_helpers::{
    btn_hit, paint_centered_text, paint_check_icon, paint_circle, paint_refresh_icon,
    paint_rounded_rect, paint_ui_text,
};
use crate::providers::{LOCAL_PORTS, PROVIDERS, find_provider};
use crate::theme::{ChatTheme, with_alpha};

pub(crate) use crate::hud_paint_menus::{
    paint_more_menu, paint_popover_frame, paint_sys_prompt_footer, paint_sys_prompt_header,
    paint_sys_prompt_input_bg,
};

#[must_use]
pub(crate) fn paint_picker_header(
    tab: PickerTab,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    shdl.fill_rect([0.0, h - 1.0, w, 1.0], theme.divider);

    let track = [10.0, 8.0, w - 20.0, 26.0];
    paint_rounded_rect(&mut shdl, track, 7.0, theme.segmented_track, None);
    let half = (track[2] - 4.0) * 0.5;
    let thumb_x = if tab == PickerTab::Provider {
        track[0] + 2.0
    } else {
        track[0] + 2.0 + half
    };
    let p_rect = [track[0] + 2.0, track[1] + 2.0, half, track[3] - 4.0];
    let m_rect = [track[0] + 2.0 + half, track[1] + 2.0, half, track[3] - 4.0];
    paint_rounded_rect(
        &mut shdl,
        [thumb_x, track[1] + 2.0, half, track[3] - 4.0],
        5.5,
        theme.segmented_thumb,
        None,
    );
    paint_centered_text(
        &mut shdl,
        p_rect,
        "Provider",
        12.0,
        if tab == PickerTab::Provider { 600 } else { 400 },
        if tab == PickerTab::Provider {
            theme.text_primary
        } else {
            theme.text_muted
        },
    );
    paint_centered_text(
        &mut shdl,
        m_rect,
        "Model",
        12.0,
        if tab == PickerTab::Model { 600 } else { 400 },
        if tab == PickerTab::Model {
            theme.text_primary
        } else {
            theme.text_muted
        },
    );
    let hits = vec![
        btn_hit(REG_POP_TAB_PROVIDER, p_rect, 5.5, "Choose provider", theme),
        btn_hit(REG_POP_TAB_MODEL, m_rect, 5.5, "Choose model", theme),
    ];
    (shdl.finish(), hits)
}

#[must_use]
pub(crate) fn paint_picker_provider_list(
    hud: &HudState,
    w: f32,
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let row_h = 30.0;
    let total_h = (PROVIDERS.len() as f32) * row_h + 12.0;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(PROVIDERS.len());
    shdl.fill_rect([0.0, 0.0, w, total_h], theme.popover_bg);
    for (i, p) in PROVIDERS.iter().enumerate() {
        let y = 6.0 + (i as f32) * row_h;
        let row = [6.0, y, (w - 22.0).max(80.0), row_h - 2.0];
        let active = p.id == hud.settings.provider_id;
        if active {
            paint_rounded_rect(&mut shdl, row, 6.0, with_alpha(theme.accent, 28), None);
        }
        let configured = p.is_local
            || p.secret_slot
                .is_some_and(|s| hud.has_secret_slots.iter().any(|(k, v)| k == s && *v));
        let dot = if configured {
            theme.success
        } else {
            with_alpha(theme.text_muted, 90)
        };
        paint_circle(&mut shdl, [row[0] + 12.0, y + 14.0], 3.0, dot, None);
        paint_ui_text(
            &mut shdl,
            [row[0] + 22.0, y + 7.0],
            p.name,
            12.0,
            if active { 600 } else { 400 },
            if active {
                theme.text_accent
            } else {
                theme.text_primary
            },
            UiTextAlign::Left,
        );
        if active {
            paint_check_icon(
                &mut shdl,
                [row[0] + row[2] - 13.0, y + 14.0],
                theme.text_accent,
            );
        }
        hits.push(btn_hit(
            REG_POP_PROVIDER_BASE + i as u32,
            row,
            6.0,
            p.name,
            theme,
        ));
    }
    (shdl.finish(), hits, total_h)
}

#[must_use]
pub(crate) fn paint_picker_model_list(
    hud: &HudState,
    w: f32,
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let spec = find_provider(&hud.settings.provider_id);
    let models = hud.models_for_active();
    let visible_count = models.len().min(MAX_VISIBLE_MODELS);
    let row_h = 28.0;
    let ports_h = if spec.id == "local" { 66.0 } else { 0.0 };
    let total_h = (visible_count as f32) * row_h + ports_h + 12.0;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::new();
    shdl.fill_rect([0.0, 0.0, w, total_h], theme.popover_bg);
    let active_model = hud.settings.active_model();
    for (i, m) in models.iter().take(MAX_VISIBLE_MODELS).enumerate() {
        let y = 6.0 + (i as f32) * row_h;
        let row = [6.0, y, (w - 22.0).max(80.0), row_h - 2.0];
        let active = m == active_model;
        if active {
            paint_rounded_rect(&mut shdl, row, 6.0, with_alpha(theme.accent, 28), None);
        }
        shdl.shaped_text(&ShapedTextSpec {
            pos: [row[0] + 10.0, y + 6.5],
            text: m,
            font_size: 11.5,
            weight: if active { 600 } else { 400 },
            flags: 0,
            font_asset: None,
            color: if active {
                theme.text_accent
            } else {
                theme.text_primary
            },
            max_width: Some((row[2] - 34.0).max(60.0)),
            align: UiTextAlign::Left,
        });
        if active {
            paint_check_icon(
                &mut shdl,
                [row[0] + row[2] - 12.0, y + 13.0],
                theme.text_accent,
            );
        }
        hits.push(btn_hit(REG_POP_MODEL_BASE + i as u32, row, 6.0, m, theme));
    }
    if spec.id == "local" {
        paint_local_port_chips(
            &mut shdl,
            &mut hits,
            hud.settings.local_port,
            10.0 + (visible_count as f32) * row_h,
            w,
            theme,
        );
    }
    (shdl.finish(), hits, total_h)
}

fn paint_local_port_chips(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    selected_port: u16,
    base_y: f32,
    w: f32,
    theme: &ChatTheme,
) {
    paint_ui_text(
        shdl,
        [12.0, base_y],
        "Loopback port",
        10.5,
        600,
        theme.text_muted,
        UiTextAlign::Left,
    );
    let cols = 5usize;
    let chip_w = (w - 24.0 - (cols - 1) as f32 * 4.0) / cols as f32;
    for (i, &port) in LOCAL_PORTS.iter().enumerate() {
        let cx = 12.0 + (i % cols) as f32 * (chip_w + 4.0);
        let cy = base_y + 18.0 + (i / cols) as f32 * 22.0;
        let rect = [cx, cy, chip_w, 19.0];
        let sel = selected_port == port;
        paint_rounded_rect(
            shdl,
            rect,
            5.0,
            if sel { theme.accent } else { theme.surface_bg },
            Some(theme.hairline),
        );
        let lbl = port.to_string();
        paint_centered_text(
            shdl,
            rect,
            &lbl,
            10.0,
            500,
            if sel {
                theme.accent_fg
            } else {
                theme.text_primary
            },
        );
        hits.push(btn_hit(
            REG_POP_PORT_BASE + i as u32,
            rect,
            5.0,
            "Select loopback port",
            theme,
        ));
    }
}

#[must_use]
pub(crate) fn paint_picker_input_bg(
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    shdl.fill_rect([0.0, 0.0, w, 1.0], theme.divider);
    paint_rounded_rect(
        &mut shdl,
        [10.0, 6.0, (w - 72.0).max(80.0), h - 12.0],
        6.0,
        theme.input_bg,
        Some(theme.hairline),
    );
    let apply = [w - 56.0, 6.0, 46.0, h - 12.0];
    paint_rounded_rect(&mut shdl, apply, 6.0, theme.accent, None);
    paint_centered_text(&mut shdl, apply, "Use", 11.5, 600, theme.accent_fg);
    (
        shdl.finish(),
        vec![btn_hit(
            REG_POP_APPLY_MODEL,
            apply,
            6.0,
            "Use custom model ID",
            theme,
        )],
    )
}

#[must_use]
pub(crate) fn paint_picker_footer(
    is_fetching: bool,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    shdl.fill_rect([0.0, 0.0, w, 1.0], theme.divider);
    let ty = ((h - 12.0) * 0.5).max(4.0);
    let keys_rect = [8.0, 5.0, 128.0, h - 10.0];
    paint_ui_text(
        &mut shdl,
        [16.0, ty],
        "Manage API Keys…",
        11.5,
        500,
        theme.text_accent,
        UiTextAlign::Left,
    );
    let ref_rect = [w - 94.0, 5.0, 86.0, h - 10.0];
    paint_refresh_icon(&mut shdl, [ref_rect[0] + 12.0, h * 0.5], theme.text_muted);
    paint_ui_text(
        &mut shdl,
        [ref_rect[0] + 24.0, ty],
        if is_fetching { "Loading…" } else { "Refresh" },
        11.5,
        500,
        theme.text_muted,
        UiTextAlign::Left,
    );
    (
        shdl.finish(),
        vec![
            btn_hit(
                REG_POP_OPEN_SECRETS,
                keys_rect,
                6.0,
                "Open Singularity Secrets",
                theme,
            ),
            btn_hit(
                REG_POP_REFRESH_MODELS,
                ref_rect,
                6.0,
                "Fetch live models list",
                theme,
            ),
        ],
    )
}
