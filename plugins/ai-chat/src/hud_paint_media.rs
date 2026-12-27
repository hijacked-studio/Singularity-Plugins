//! Apple-calm inline image preview and audio playback cards inside chat messages.

use singularity_plugin_sdk::CursorKind;
use singularity_plugin_sdk::kernel::{
    HitRegionBuilder, HitRole, HitShape, KernelTextureRef, ShdlBatchQuad, UiTextAlign,
};

use crate::hud::HudState;
use crate::hud_paint_chat::PaintCtx;
use crate::layout::{
    CHAT_PAD_X, REG_MEDIA_ADD_BASE, REG_MEDIA_DRAG_BASE, REG_MEDIA_FOCUS_BASE, REG_MEDIA_PLAY_BASE,
};
use crate::model::{MediaAttachment, MediaKind};
use crate::paint_helpers::{
    btn_hit, paint_centered_text, paint_circle, paint_play_icon, paint_plus_icon,
    paint_rounded_rect, paint_stop_square, paint_ui_text,
};
use crate::paint_icons::paint_audio_waves;
use crate::theme::with_alpha;
use crate::tools_fmt::truncate;

pub(crate) fn paint_message_media(
    ctx: &mut PaintCtx<'_>,
    media: &[MediaAttachment],
    mut y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    for att in media {
        let idx = ctx.media_ids.len() as u32;
        ctx.media_ids.push(att.id);
        y = match att.kind {
            MediaKind::Image => paint_image_card(ctx, att, idx, y, max_w),
            MediaKind::Audio => paint_audio_card(ctx, att, idx, y, max_w, hud),
        };
    }
    y
}

fn paint_image_card(
    ctx: &mut PaintCtx<'_>,
    att: &MediaAttachment,
    idx: u32,
    y: f32,
    max_w: f32,
) -> f32 {
    let cw = max_w.clamp(160.0, 264.0);
    let aspect = att.height.max(1) as f32 / att.width.max(1) as f32;
    let ih = (cw * aspect).clamp(112.0, 224.0);
    let fh = 32.0;
    let ch = ih + fh;
    let card_rect = [CHAT_PAD_X, y, cw, ch];
    if ctx.visible(y, y + ch) {
        paint_rounded_rect(
            &mut ctx.shdl,
            card_rect,
            10.0,
            ctx.theme.card_bg,
            Some(ctx.theme.hairline),
        );
        let img_rect = [CHAT_PAD_X + 1.0, y + 1.0, cw - 2.0, ih - 1.0];
        ctx.shdl.push_clip_rounded(img_rect, 9.0);
        ctx.shdl.batch_quads(
            KernelTextureRef::Blob(&att.blob_ref),
            &[ShdlBatchQuad {
                rect: img_rect,
                uv_rect: [0.0, 0.0, 1.0, 1.0],
                rgba: [255, 255, 255, 255],
                radius: 0.0,
            }],
        );
        ctx.shdl.pop_clip();
        ctx.hits.push(drag_hit(
            REG_MEDIA_DRAG_BASE + idx,
            img_rect,
            "Drag to place on board",
        ));

        let actions_x = paint_board_actions(ctx, att, idx, [CHAT_PAD_X + cw - 8.0, y + ih + 5.0]);
        let title_max_chars = ((actions_x - (CHAT_PAD_X + 14.0)) / 6.2).max(6.0) as usize;
        let lbl = truncate(&att.title, title_max_chars);
        paint_ui_text(
            &mut ctx.shdl,
            [CHAT_PAD_X + 10.0, y + ih + 8.5],
            &lbl,
            11.5,
            500,
            ctx.theme.text_muted,
            UiTextAlign::Left,
        );
    }
    y + ch + 10.0
}

fn paint_audio_card(
    ctx: &mut PaintCtx<'_>,
    att: &MediaAttachment,
    idx: u32,
    y: f32,
    max_w: f32,
    hud: &HudState,
) -> f32 {
    let cw = max_w.clamp(200.0, 308.0);
    let ch = 54.0;
    let card_rect = [CHAT_PAD_X, y, cw, ch];
    let playing = hud.media.playing_audio.is_some_and(|(id, _)| id == att.id);
    if ctx.visible(y, y + ch) {
        paint_rounded_rect(
            &mut ctx.shdl,
            card_rect,
            12.0,
            ctx.theme.card_bg,
            Some(ctx.theme.hairline),
        );
        let play_rect = [CHAT_PAD_X + 10.0, y + 12.0, 30.0, 30.0];
        let play_center = [play_rect[0] + 15.0, play_rect[1] + 15.0];
        paint_circle(&mut ctx.shdl, play_center, 15.0, ctx.theme.accent, None);
        if playing {
            paint_stop_square(&mut ctx.shdl, play_center, ctx.theme.accent_fg);
        } else {
            paint_play_icon(&mut ctx.shdl, play_center, ctx.theme.accent_fg);
        }
        ctx.hits.push(btn_hit(
            REG_MEDIA_PLAY_BASE + idx,
            play_rect,
            15.0,
            if playing { "Stop audio" } else { "Play audio" },
            ctx.theme,
        ));

        let actions_x = paint_board_actions(ctx, att, idx, [CHAT_PAD_X + cw - 10.0, y + 16.0]);
        let mid_x = CHAT_PAD_X + 49.0;
        let mid_w = (actions_x - mid_x - 6.0).max(40.0);
        ctx.hits.push(drag_hit(
            REG_MEDIA_DRAG_BASE + idx,
            [mid_x, y + 4.0, mid_w, ch - 8.0],
            "Drag audio to board",
        ));
        let lbl = truncate(&att.title, ((mid_w / 6.6).max(6.0)) as usize);
        paint_ui_text(
            &mut ctx.shdl,
            [mid_x, y + 10.0],
            &lbl,
            12.0,
            500,
            ctx.theme.text_primary,
            UiTextAlign::Left,
        );
        paint_audio_waves(
            &mut ctx.shdl,
            [mid_x, y + 29.0, 36.0, 14.0],
            playing,
            ctx.theme,
        );
        let sub = if playing {
            "Playing…"
        } else if att.mime_type.contains("wav") {
            "WAV · Audio"
        } else if att.mime_type.contains("mpeg") {
            "MP3 · Audio"
        } else {
            "Audio"
        };
        if mid_w > 78.0 {
            paint_ui_text(
                &mut ctx.shdl,
                [mid_x + 42.0, y + 29.5],
                sub,
                10.5,
                400,
                if playing {
                    ctx.theme.text_accent
                } else {
                    ctx.theme.text_muted
                },
                UiTextAlign::Left,
            );
        }
    }
    y + ch + 10.0
}

fn paint_board_actions(
    ctx: &mut PaintCtx<'_>,
    att: &MediaAttachment,
    idx: u32,
    right_top: [f32; 2],
) -> f32 {
    let [right_x, top_y] = right_top;
    if att.board_element_id.is_some() {
        let plus_rect = [right_x - 22.0, top_y, 22.0, 22.0];
        paint_rounded_rect(
            &mut ctx.shdl,
            plus_rect,
            6.0,
            ctx.theme.surface_bg,
            Some(ctx.theme.hairline),
        );
        paint_plus_icon(
            &mut ctx.shdl,
            [plus_rect[0] + 11.0, plus_rect[1] + 11.0],
            ctx.theme.text_muted,
        );
        ctx.hits.push(btn_hit(
            REG_MEDIA_ADD_BASE + idx,
            plus_rect,
            6.0,
            "Add another copy to board",
            ctx.theme,
        ));
        let show_rect = [plus_rect[0] - 48.0, top_y, 44.0, 22.0];
        paint_rounded_rect(
            &mut ctx.shdl,
            show_rect,
            6.0,
            with_alpha(ctx.theme.accent, 28),
            None,
        );
        paint_centered_text(
            &mut ctx.shdl,
            show_rect,
            "Show",
            11.0,
            500,
            ctx.theme.text_accent,
        );
        ctx.hits.push(btn_hit(
            REG_MEDIA_FOCUS_BASE + idx,
            show_rect,
            6.0,
            "Focus element on board",
            ctx.theme,
        ));
        show_rect[0]
    } else {
        let add_rect = [right_x - 76.0, top_y, 76.0, 22.0];
        paint_rounded_rect(
            &mut ctx.shdl,
            add_rect,
            6.0,
            with_alpha(ctx.theme.accent, 28),
            None,
        );
        paint_centered_text(
            &mut ctx.shdl,
            add_rect,
            "Add to Board",
            10.5,
            500,
            ctx.theme.text_accent,
        );
        ctx.hits.push(btn_hit(
            REG_MEDIA_ADD_BASE + idx,
            add_rect,
            6.0,
            "Add media to board",
            ctx.theme,
        ));
        add_rect[0]
    }
}

fn drag_hit(region_id: u32, rect: [f32; 4], tooltip: &str) -> HitRegionBuilder {
    HitRegionBuilder::new(region_id, HitShape::Rect(rect))
        .role(HitRole::Interactive)
        .cursor(CursorKind::Grab)
        .tooltip(tooltip)
}
