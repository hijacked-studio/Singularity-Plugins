//! Markdown block, code block, error card, and onboarding/empty-state chat painters.

use singularity_plugin_sdk::kernel::{ShdlWriter, UiTextAlign};

use crate::hud::HudState;
use crate::hud_paint_chat::{ChatPaintResult, PaintCtx};
use crate::layout::{
    CHAT_PAD_X, REG_CODE_COPY_BASE, REG_ERROR_RETRY, REG_ERROR_SECRETS, REG_ONBOARD_ADD_KEY,
    REG_ONBOARD_SWITCH_PROVIDER, REG_STARTER_BASE, STARTER_PROMPTS,
};
use crate::model::{ChatMessage, ErrorKind};
use crate::paint_helpers::{
    btn_hit, paint_centered_text, paint_circle, paint_key_icon, paint_mono_text,
    paint_rounded_rect, paint_rounded_rect_corners, paint_sparkle_icon, paint_ui_text,
};
use crate::providers::find_provider;
use crate::text_wrap::{MdBlock, wrap_text};
use crate::theme::{ChatTheme, with_alpha};

pub(crate) fn paint_md_block(
    ctx: &mut PaintCtx<'_>,
    block: &MdBlock,
    y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    match block {
        MdBlock::Heading { level, text } => {
            let fs = if *level <= 2 { 14.5 } else { 13.5 };
            let lh = hud.metrics.line_height(fs);
            let lines = wrap_text(text, max_w, fs, false, &hud.metrics);
            let h = (lines.len() as f32) * lh;
            if ctx.visible(y, y + h) {
                for (i, line) in lines.iter().enumerate() {
                    paint_ui_text(
                        &mut ctx.shdl,
                        [CHAT_PAD_X, y + (i as f32) * lh],
                        line,
                        fs,
                        600,
                        ctx.theme.text_primary,
                        UiTextAlign::Left,
                    );
                }
            }
            y + h + 6.0
        }
        MdBlock::Paragraph(text) => {
            let lh = hud.metrics.line_height(13.0);
            let lines = wrap_text(text, max_w, 13.0, false, &hud.metrics);
            let h = (lines.len() as f32) * lh;
            if ctx.visible(y, y + h) {
                for (i, line) in lines.iter().enumerate() {
                    paint_ui_text(
                        &mut ctx.shdl,
                        [CHAT_PAD_X, y + (i as f32) * lh],
                        line,
                        13.0,
                        400,
                        ctx.theme.text_primary,
                        UiTextAlign::Left,
                    );
                }
            }
            y + h + 7.0
        }
        MdBlock::Bullet { marker, text } => {
            let lh = hud.metrics.line_height(13.0);
            let indent = 16.0;
            let lines = wrap_text(text, (max_w - indent).max(60.0), 13.0, false, &hud.metrics);
            let h = (lines.len() as f32) * lh;
            if ctx.visible(y, y + h) {
                paint_ui_text(
                    &mut ctx.shdl,
                    [CHAT_PAD_X + 2.0, y],
                    marker,
                    13.0,
                    500,
                    ctx.theme.text_muted,
                    UiTextAlign::Left,
                );
                for (i, line) in lines.iter().enumerate() {
                    paint_ui_text(
                        &mut ctx.shdl,
                        [CHAT_PAD_X + indent, y + (i as f32) * lh],
                        line,
                        13.0,
                        400,
                        ctx.theme.text_primary,
                        UiTextAlign::Left,
                    );
                }
            }
            y + h + 4.0
        }
        MdBlock::CodeBlock { lang, code } => paint_code_block(ctx, lang, code, y, max_w, hud),
    }
}

fn paint_code_block(
    ctx: &mut PaintCtx<'_>,
    lang: &str,
    code: &str,
    y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    let idx = ctx.code_blocks.len() as u32;
    ctx.code_blocks.push(code.to_owned());
    let lh = hud.metrics.line_height(11.5);
    let lines = wrap_text(code, (max_w - 22.0).max(60.0), 11.5, true, &hud.metrics);
    let hdr_h = 24.0;
    let total_h = hdr_h + (lines.len().max(1) as f32) * lh + 16.0;
    if ctx.visible(y, y + total_h) {
        paint_rounded_rect(
            &mut ctx.shdl,
            [CHAT_PAD_X, y, max_w, total_h],
            8.0,
            ctx.theme.code_bg,
            Some(ctx.theme.hairline),
        );
        paint_rounded_rect_corners(
            &mut ctx.shdl,
            [CHAT_PAD_X + 1.0, y + 1.0, max_w - 2.0, hdr_h - 1.0],
            [7.0, 7.0, 0.0, 0.0],
            Some(ctx.theme.code_header_bg),
            None,
        );
        let lang_lbl = if lang.is_empty() { "code" } else { lang };
        paint_ui_text(
            &mut ctx.shdl,
            [CHAT_PAD_X + 10.0, y + 5.5],
            lang_lbl,
            10.5,
            500,
            ctx.theme.text_muted,
            UiTextAlign::Left,
        );
        let copy_rect = [CHAT_PAD_X + max_w - 48.0, y + 3.0, 42.0, 18.0];
        paint_centered_text(
            &mut ctx.shdl,
            copy_rect,
            "Copy",
            10.5,
            500,
            ctx.theme.text_muted,
        );
        ctx.hits.push(btn_hit(
            REG_CODE_COPY_BASE + idx,
            copy_rect,
            4.0,
            "Copy code block",
            ctx.theme,
        ));
        for (i, line) in lines.iter().enumerate() {
            paint_mono_text(
                &mut ctx.shdl,
                [CHAT_PAD_X + 10.0, y + hdr_h + 8.0 + (i as f32) * lh],
                line,
                11.5,
                ctx.theme.text_primary,
                UiTextAlign::Left,
            );
        }
    }
    y + total_h + 8.0
}

pub(crate) fn paint_error_card(
    ctx: &mut PaintCtx<'_>,
    msg: &ChatMessage,
    y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    let lh = hud.metrics.line_height(12.5);
    let lines = wrap_text(
        &msg.text,
        (max_w - 24.0).max(80.0),
        12.5,
        false,
        &hud.metrics,
    );
    let h = (lines.len() as f32) * lh + 50.0;
    if ctx.visible(y, y + h) {
        paint_rounded_rect(
            &mut ctx.shdl,
            [CHAT_PAD_X, y, max_w, h],
            10.0,
            with_alpha(ctx.theme.danger, 22),
            Some(with_alpha(ctx.theme.danger, 90)),
        );
        for (i, line) in lines.iter().enumerate() {
            paint_ui_text(
                &mut ctx.shdl,
                [CHAT_PAD_X + 12.0, y + 10.0 + (i as f32) * lh],
                line,
                12.5,
                400,
                ctx.theme.text_primary,
                UiTextAlign::Left,
            );
        }
        let btn_y = y + h - 32.0;
        let retry_rect = [CHAT_PAD_X + 12.0, btn_y, 68.0, 24.0];
        paint_rounded_rect(
            &mut ctx.shdl,
            retry_rect,
            6.0,
            ctx.theme.card_bg,
            Some(ctx.theme.hairline),
        );
        paint_centered_text(
            &mut ctx.shdl,
            retry_rect,
            "Retry",
            11.5,
            500,
            ctx.theme.text_primary,
        );
        ctx.hits.push(btn_hit(
            REG_ERROR_RETRY,
            retry_rect,
            6.0,
            "Retry request",
            ctx.theme,
        ));
        if msg.error_kind == ErrorKind::Auth {
            let sec_rect = [CHAT_PAD_X + 88.0, btn_y, 108.0, 24.0];
            paint_rounded_rect(&mut ctx.shdl, sec_rect, 6.0, ctx.theme.accent, None);
            paint_centered_text(
                &mut ctx.shdl,
                sec_rect,
                "Open Secrets…",
                11.5,
                500,
                ctx.theme.accent_fg,
            );
            ctx.hits.push(btn_hit(
                REG_ERROR_SECRETS,
                sec_rect,
                6.0,
                "Configure API keys",
                ctx.theme,
            ));
        }
    }
    y + h + 14.0
}

pub(crate) fn paint_empty_state(
    hud: &HudState,
    size: [f32; 2],
    theme: &ChatTheme,
) -> ChatPaintResult {
    let [w, h] = size;
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::new();
    shdl.fill_rect([0.0, 0.0, w, h], theme.panel_bg);
    let cy = (h * 0.44).max(120.0);
    if !hud.has_active_key() {
        paint_missing_key_card(hud, &mut shdl, &mut hits, [w, cy], theme);
    } else {
        paint_welcome_starters(&mut shdl, &mut hits, [w, cy], theme);
    }
    ChatPaintResult {
        shdl: shdl.finish(),
        hits,
        total_height: h,
        code_blocks: Vec::new(),
        assistant_texts: Vec::new(),
        tool_focus_ids: Vec::new(),
        media_ids: Vec::new(),
    }
}

fn paint_missing_key_card(
    hud: &HudState,
    shdl: &mut ShdlWriter,
    hits: &mut Vec<singularity_plugin_sdk::kernel::HitRegionBuilder>,
    pos: [f32; 2],
    theme: &ChatTheme,
) {
    let [w, cy] = pos;
    let spec = find_provider(&hud.settings.provider_id);
    let cw = (w - 40.0).clamp(240.0, 320.0);
    let cx = (w - cw) * 0.5;
    let card = [cx, cy - 82.0, cw, 166.0];
    paint_rounded_rect(shdl, card, 14.0, theme.card_bg, Some(theme.hairline));
    paint_circle(
        shdl,
        [w * 0.5, card[1] + 28.0],
        16.0,
        with_alpha(theme.accent, 30),
        None,
    );
    paint_key_icon(shdl, [w * 0.5, card[1] + 28.0], theme.text_accent);
    let title = format!("Connect {}", spec.name);
    paint_centered_text(
        shdl,
        [cx + 12.0, card[1] + 52.0, cw - 24.0, 22.0],
        &title,
        14.5,
        600,
        theme.text_primary,
    );
    paint_centered_text(
        shdl,
        [cx + 16.0, card[1] + 76.0, cw - 32.0, 30.0],
        "Add your API key securely in Singularity Secrets, or switch to a local model.",
        11.5,
        400,
        theme.text_muted,
    );
    let add_btn = [cx + 16.0, card[1] + 118.0, (cw - 40.0) * 0.54, 30.0];
    paint_rounded_rect(shdl, add_btn, 8.0, theme.accent, None);
    paint_centered_text(shdl, add_btn, "Add API Key…", 12.0, 600, theme.accent_fg);
    hits.push(btn_hit(
        REG_ONBOARD_ADD_KEY,
        add_btn,
        8.0,
        "Open Secrets settings",
        theme,
    ));
    let sw_btn = [
        add_btn[0] + add_btn[2] + 8.0,
        card[1] + 118.0,
        (cw - 40.0) * 0.46,
        30.0,
    ];
    paint_rounded_rect(shdl, sw_btn, 8.0, theme.surface_bg, Some(theme.hairline));
    paint_centered_text(shdl, sw_btn, "Switch…", 12.0, 500, theme.text_primary);
    hits.push(btn_hit(
        REG_ONBOARD_SWITCH_PROVIDER,
        sw_btn,
        8.0,
        "Switch LLM provider",
        theme,
    ));
}

fn paint_welcome_starters(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<singularity_plugin_sdk::kernel::HitRegionBuilder>,
    pos: [f32; 2],
    theme: &ChatTheme,
) {
    let [w, cy] = pos;
    paint_circle(
        shdl,
        [w * 0.5, cy - 58.0],
        18.0,
        with_alpha(theme.accent, 26),
        None,
    );
    paint_sparkle_icon(shdl, [w * 0.5, cy - 58.0], 8.5, theme.text_accent);
    paint_centered_text(
        shdl,
        [20.0, cy - 30.0, w - 40.0, 24.0],
        "How can I help on this board?",
        15.0,
        600,
        theme.text_primary,
    );
    let pill_w = (w - 56.0).clamp(190.0, 250.0);
    let px = (w - pill_w) * 0.5;
    for (i, (label, _)) in STARTER_PROMPTS.iter().enumerate() {
        let py = cy + 6.0 + (i as f32) * 38.0;
        let rect = [px, py, pill_w, 30.0];
        paint_rounded_rect(shdl, rect, 9.0, theme.card_bg, Some(theme.hairline));
        paint_centered_text(shdl, rect, label, 12.0, 500, theme.text_primary);
        hits.push(btn_hit(
            REG_STARTER_BASE + i as u32,
            rect,
            9.0,
            label,
            theme,
        ));
    }
}
