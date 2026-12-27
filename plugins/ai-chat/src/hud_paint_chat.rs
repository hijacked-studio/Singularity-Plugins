//! Virtualized `SHDL` chat canvas painter (blocks, errors, onboarding live in `hud_paint_chat_blocks`).

use singularity_plugin_sdk::kernel::{HitRegionBuilder, ShdlWriter, UiTextAlign};

use crate::hud::HudState;
use crate::hud_paint_chat_blocks::{paint_empty_state, paint_error_card, paint_md_block};
use crate::hud_paint_media::paint_message_media;
use crate::layout::{CHAT_PAD_X, REG_MSG_COPY_BASE, REG_TOOL_PILL_BASE};
use crate::model::{ChatMessage, ChatRole, ToolActivity};
use crate::paint_helpers::{
    btn_hit, paint_circle, paint_copy_icon, paint_rounded_rect, paint_rounded_rect_corners,
    paint_ui_text,
};
use crate::text_wrap::{parse_markdown_blocks, wrap_text};
use crate::theme::ChatTheme;

/// Output of laying out and painting the visible slice of the chat canvas.
pub(crate) struct ChatPaintResult {
    pub(crate) shdl: Vec<u8>,
    pub(crate) hits: Vec<HitRegionBuilder>,
    pub(crate) total_height: f32,
    pub(crate) code_blocks: Vec<String>,
    pub(crate) assistant_texts: Vec<String>,
    pub(crate) tool_focus_ids: Vec<Option<u64>>,
    pub(crate) media_ids: Vec<u64>,
}

pub(crate) struct PaintCtx<'a> {
    pub(crate) shdl: ShdlWriter,
    pub(crate) hits: Vec<HitRegionBuilder>,
    pub(crate) code_blocks: Vec<String>,
    pub(crate) assistant_texts: Vec<String>,
    pub(crate) tool_focus_ids: Vec<Option<u64>>,
    pub(crate) media_ids: Vec<u64>,
    pub(crate) width: f32,
    pub(crate) theme: &'a ChatTheme,
}

impl PaintCtx<'_> {
    pub(crate) fn visible(&self, _y0: f32, _y1: f32) -> bool {
        true
    }
}

#[must_use]
pub(crate) fn paint_chat_surface(
    hud: &HudState,
    vp_size: [f32; 2],
    theme: &ChatTheme,
) -> ChatPaintResult {
    let [w, vp_h] = vp_size;
    let thread = hud.active_thread();
    if thread.messages.is_empty() {
        return paint_empty_state(hud, [w, vp_h], theme);
    }
    let mut ctx = PaintCtx {
        shdl: ShdlWriter::new(),
        hits: Vec::new(),
        code_blocks: Vec::new(),
        assistant_texts: Vec::new(),
        tool_focus_ids: Vec::new(),
        media_ids: Vec::new(),
        width: w,
        theme,
    };
    let mut y = 14.0;
    let total_msgs = thread.messages.len();
    for (idx, msg) in thread.messages.iter().enumerate() {
        if msg.role == ChatRole::Tool {
            continue;
        }
        let streaming = hud.is_busy() && idx + 1 == total_msgs && msg.role == ChatRole::Assistant;
        y = match msg.role {
            ChatRole::User => paint_user_msg(&mut ctx, msg, y, hud),
            ChatRole::Assistant => paint_assistant_msg(&mut ctx, msg, y, streaming, hud),
            ChatRole::Tool => y,
        };
    }
    ctx.hits.truncate(500);
    ChatPaintResult {
        shdl: ctx.shdl.finish(),
        hits: ctx.hits,
        total_height: (y + 18.0).max(vp_h),
        code_blocks: ctx.code_blocks,
        assistant_texts: ctx.assistant_texts,
        tool_focus_ids: ctx.tool_focus_ids,
        media_ids: ctx.media_ids,
    }
}

fn paint_user_msg(ctx: &mut PaintCtx<'_>, msg: &ChatMessage, y: f32, hud: &HudState) -> f32 {
    let max_bw = (ctx.width * 0.78).clamp(140.0, ctx.width - CHAT_PAD_X * 2.0);
    let lines = wrap_text(&msg.text, max_bw - 24.0, 13.0, false, &hud.metrics);
    let lh = hud.metrics.line_height(13.0);
    let content_w = lines
        .iter()
        .map(|l| hud.metrics.text_width(l, 13.0, false))
        .fold(0.0_f32, f32::max);
    let bw = (content_w + 26.0).clamp(48.0, max_bw);
    let bh = (lines.len() as f32) * lh + 16.0;
    let bx = (ctx.width - CHAT_PAD_X - bw).max(CHAT_PAD_X);
    if ctx.visible(y, y + bh) {
        paint_rounded_rect_corners(
            &mut ctx.shdl,
            [bx, y, bw, bh],
            [14.0, 14.0, 4.0, 14.0],
            Some(ctx.theme.user_bubble_bg),
            None,
        );
        for (i, line) in lines.iter().enumerate() {
            paint_ui_text(
                &mut ctx.shdl,
                [bx + 13.0, y + 8.0 + (i as f32) * lh],
                line,
                13.0,
                400,
                ctx.theme.user_bubble_fg,
                UiTextAlign::Left,
            );
        }
    }
    y + bh + 12.0
}

fn paint_assistant_msg(
    ctx: &mut PaintCtx<'_>,
    msg: &ChatMessage,
    mut y: f32,
    is_streaming: bool,
    hud: &HudState,
) -> f32 {
    let max_w = (ctx.width - CHAT_PAD_X * 2.0).max(120.0);
    if !msg.activities.is_empty() {
        y = paint_tool_activities(ctx, &msg.activities, y, max_w, hud);
    }
    if msg.is_error {
        return paint_error_card(ctx, msg, y, max_w, hud);
    }
    if msg.text.is_empty() && msg.media.is_empty() {
        if is_streaming {
            let label = hud.status_label();
            if ctx.visible(y, y + 24.0) {
                paint_circle(
                    &mut ctx.shdl,
                    [CHAT_PAD_X + 5.0, y + 10.0],
                    3.5,
                    ctx.theme.accent,
                    None,
                );
                paint_ui_text(
                    &mut ctx.shdl,
                    [CHAT_PAD_X + 15.0, y + 3.0],
                    label,
                    12.5,
                    400,
                    ctx.theme.text_muted,
                    UiTextAlign::Left,
                );
            }
            return y + 28.0;
        }
        return y;
    }

    if !msg.text.is_empty() {
        for block in parse_markdown_blocks(&msg.text) {
            y = paint_md_block(ctx, &block, y, max_w, hud);
        }
    }
    if !msg.media.is_empty() {
        y = paint_message_media(ctx, &msg.media, y, max_w, hud);
    }
    if !is_streaming && !msg.text.is_empty() {
        let copy_idx = ctx.assistant_texts.len() as u32;
        ctx.assistant_texts.push(msg.text.clone());
        let btn_rect = [CHAT_PAD_X - 2.0, y - 2.0, 24.0, 20.0];
        if ctx.visible(btn_rect[1], btn_rect[1] + btn_rect[3]) {
            paint_copy_icon(
                &mut ctx.shdl,
                [btn_rect[0] + 12.0, btn_rect[1] + 10.0],
                ctx.theme.text_muted,
            );
            ctx.hits.push(btn_hit(
                REG_MSG_COPY_BASE + copy_idx,
                btn_rect,
                5.0,
                "Copy response",
                ctx.theme,
            ));
        }
        y + 26.0
    } else {
        y + 10.0
    }
}

fn paint_tool_activities(
    ctx: &mut PaintCtx<'_>,
    activities: &[ToolActivity],
    mut y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    for act in activities {
        let pill_w = (hud.metrics.text_width(&act.summary, 11.5, false) + 28.0).clamp(80.0, max_w);
        let pill_rect = [CHAT_PAD_X, y, pill_w, 22.0];
        let idx = ctx.tool_focus_ids.len() as u32;
        ctx.tool_focus_ids.push(act.focus_element_id);
        if ctx.visible(y, y + 22.0) {
            paint_rounded_rect(
                &mut ctx.shdl,
                pill_rect,
                11.0,
                ctx.theme.tool_pill_bg,
                Some(ctx.theme.hairline),
            );
            let dot = if act.pending {
                ctx.theme.accent
            } else if act.ok {
                ctx.theme.success
            } else {
                ctx.theme.danger
            };
            paint_circle(
                &mut ctx.shdl,
                [pill_rect[0] + 10.0, y + 11.0],
                3.0,
                dot,
                None,
            );
            paint_ui_text(
                &mut ctx.shdl,
                [pill_rect[0] + 19.0, y + 4.0],
                &act.summary,
                11.5,
                500,
                ctx.theme.text_muted,
                UiTextAlign::Left,
            );
            if act.focus_element_id.is_some() {
                ctx.hits.push(btn_hit(
                    REG_TOOL_PILL_BASE + idx,
                    pill_rect,
                    11.0,
                    "Focus element on board",
                    ctx.theme,
                ));
            }
        }
        y += 27.0;
    }
    y + 3.0
}
