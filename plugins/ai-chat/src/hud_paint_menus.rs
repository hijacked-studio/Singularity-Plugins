//! Retained `SHDL` painters for the More menu popover and System Prompt modal.

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShdlWriter, UiTextAlign};

use crate::layout::{
    REG_MORE_CLEAR_THREAD, REG_MORE_COPY_CHAT, REG_MORE_REFRESH_BOARD, REG_MORE_SECRETS,
    REG_MORE_SYSTEM_PROMPT, REG_SYS_CANCEL, REG_SYS_RESET, REG_SYS_SAVE,
};
use crate::paint_helpers::{btn_hit, paint_centered_text, paint_rounded_rect, paint_ui_text};
use crate::theme::ChatTheme;

#[must_use]
pub(crate) fn paint_popover_frame(size: [f32; 2], radius: f32, theme: &ChatTheme) -> Vec<u8> {
    let mut shdl = ShdlWriter::new();
    paint_rounded_rect(
        &mut shdl,
        [0.0, 0.0, size[0], size[1]],
        radius,
        theme.popover_bg,
        Some(theme.popover_border),
    );
    shdl.finish()
}

#[must_use]
pub(crate) fn paint_more_menu(
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    paint_rounded_rect(
        &mut shdl,
        [0.0, 0.0, w, h],
        10.0,
        theme.popover_bg,
        Some(theme.popover_border),
    );
    let items: [(u32, &str, bool); 5] = [
        (REG_MORE_SECRETS, "Manage API Keys…", false),
        (REG_MORE_REFRESH_BOARD, "Refresh Board Context", false),
        (REG_MORE_COPY_CHAT, "Copy Conversation", false),
        (REG_MORE_SYSTEM_PROMPT, "System Prompt…", false),
        (REG_MORE_CLEAR_THREAD, "Clear Thread", true),
    ];
    let mut hits = Vec::with_capacity(items.len());
    for (i, (reg, label, danger)) in items.iter().enumerate() {
        let y = 6.0 + (i as f32) * 30.0;
        if i == 4 {
            shdl.fill_rect([10.0, y - 1.0, w - 20.0, 1.0], theme.divider);
        }
        let rect = [6.0, y, w - 12.0, 28.0];
        paint_ui_text(
            &mut shdl,
            [14.0, y + 7.0],
            label,
            12.0,
            400,
            if *danger {
                theme.danger
            } else {
                theme.text_primary
            },
            UiTextAlign::Left,
        );
        hits.push(btn_hit(*reg, rect, 6.0, label, theme));
    }
    (shdl.finish(), hits)
}

#[must_use]
pub(crate) fn paint_sys_prompt_header(
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    shdl.fill_rect([0.0, h - 1.0, w, 1.0], theme.divider);
    paint_ui_text(
        &mut shdl,
        [14.0, 10.0],
        "Custom System Prompt",
        13.0,
        600,
        theme.text_primary,
        UiTextAlign::Left,
    );
    (shdl.finish(), Vec::new())
}

#[must_use]
pub(crate) fn paint_sys_prompt_input_bg(
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    paint_rounded_rect(
        &mut shdl,
        [12.0, 10.0, w - 24.0, h - 20.0],
        8.0,
        theme.input_bg,
        Some(theme.hairline),
    );
    (shdl.finish(), Vec::new())
}

#[must_use]
pub(crate) fn paint_sys_prompt_footer(
    size: [f32; 2],
    theme: &ChatTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.popover_bg);
    shdl.fill_rect([0.0, 0.0, w, 1.0], theme.divider);
    let reset = [12.0, 8.0, 58.0, 26.0];
    let cancel = [w - 134.0, 8.0, 60.0, 26.0];
    let save = [w - 68.0, 8.0, 56.0, 26.0];
    paint_rounded_rect(
        &mut shdl,
        reset,
        6.0,
        theme.surface_bg,
        Some(theme.hairline),
    );
    paint_centered_text(&mut shdl, reset, "Reset", 11.5, 500, theme.text_muted);
    paint_rounded_rect(
        &mut shdl,
        cancel,
        6.0,
        theme.surface_bg,
        Some(theme.hairline),
    );
    paint_centered_text(&mut shdl, cancel, "Cancel", 11.5, 500, theme.text_primary);
    paint_rounded_rect(&mut shdl, save, 6.0, theme.accent, None);
    paint_centered_text(&mut shdl, save, "Save", 11.5, 600, theme.accent_fg);
    (
        shdl.finish(),
        vec![
            btn_hit(REG_SYS_RESET, reset, 6.0, "Clear custom prompt", theme),
            btn_hit(REG_SYS_CANCEL, cancel, 6.0, "Cancel", theme),
            btn_hit(REG_SYS_SAVE, save, 6.0, "Save custom prompt", theme),
        ],
    )
}
