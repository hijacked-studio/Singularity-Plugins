//! Crisp minimal vector icons rendered through `ShdlWriter` vector paths.

use singularity_plugin_sdk::kernel::{FillRule, KernelPaint, PathCommand, ShdlWriter};

use crate::paint_helpers::{
    hash_bytes, hash_floats, paint_circle, paint_rounded_rect, paint_rounded_rect_corners,
    stroke_icon_path,
};

pub(crate) fn paint_chevron_down(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 3.2, c[1] - 1.4]),
        PathCommand::LineTo([c[0], c[1] + 1.8]),
        PathCommand::LineTo([c[0] + 3.2, c[1] - 1.4]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.4, 0x11);
}

pub(crate) fn paint_send_arrow(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0], c[1] + 4.5]),
        PathCommand::LineTo([c[0], c[1] - 4.2]),
        PathCommand::MoveTo([c[0] - 3.6, c[1] - 0.8]),
        PathCommand::LineTo([c[0], c[1] - 4.4]),
        PathCommand::LineTo([c[0] + 3.6, c[1] - 0.8]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.75, 0x12);
}

pub(crate) fn paint_stop_square(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    paint_rounded_rect(shdl, [c[0] - 4.0, c[1] - 4.0, 8.0, 8.0], 2.0, color, None);
}

pub(crate) fn paint_more_dots(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    for dx in [-4.5_f32, 0.0, 4.5] {
        paint_circle(shdl, [c[0] + dx, c[1]], 1.4, color, None);
    }
}

pub(crate) fn paint_sparkle_icon(shdl: &mut ShdlWriter, c: [f32; 2], r: f32, color: [u8; 4]) {
    let inner = r * 0.28;
    let cmds = [
        PathCommand::MoveTo([c[0], c[1] - r]),
        PathCommand::QuadTo {
            ctrl: [c[0] + inner, c[1] - inner],
            to: [c[0] + r, c[1]],
        },
        PathCommand::QuadTo {
            ctrl: [c[0] + inner, c[1] + inner],
            to: [c[0], c[1] + r],
        },
        PathCommand::QuadTo {
            ctrl: [c[0] - inner, c[1] + inner],
            to: [c[0] - r, c[1]],
        },
        PathCommand::QuadTo {
            ctrl: [c[0] - inner, c[1] - inner],
            to: [c[0], c[1] - r],
        },
        PathCommand::Close,
    ];
    let h = hash_bytes(hash_floats(&[c[0], c[1], r]), &color);
    let paint = KernelPaint::Solid(color);
    shdl.vector_path(h, FillRule::NonZero, Some(&paint), None, &cmds);
}

pub(crate) fn paint_copy_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    paint_rounded_rect_corners(
        shdl,
        [c[0] - 1.5, c[1] - 4.5, 6.0, 6.6],
        [1.2; 4],
        None,
        Some(color),
    );
    paint_rounded_rect_corners(
        shdl,
        [c[0] - 4.2, c[1] - 2.0, 6.0, 6.6],
        [1.2; 4],
        None,
        Some(color),
    );
}

pub(crate) fn paint_check_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 3.6, c[1] + 0.2]),
        PathCommand::LineTo([c[0] - 1.0, c[1] + 2.8]),
        PathCommand::LineTo([c[0] + 3.8, c[1] - 2.8]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.55, 0x13);
}

pub(crate) fn paint_plus_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 4.2, c[1]]),
        PathCommand::LineTo([c[0] + 4.2, c[1]]),
        PathCommand::MoveTo([c[0], c[1] - 4.2]),
        PathCommand::LineTo([c[0], c[1] + 4.2]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.5, 0x14);
}

pub(crate) fn paint_close_icon(shdl: &mut ShdlWriter, c: [f32; 2], r: f32, color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - r, c[1] - r]),
        PathCommand::LineTo([c[0] + r, c[1] + r]),
        PathCommand::MoveTo([c[0] + r, c[1] - r]),
        PathCommand::LineTo([c[0] - r, c[1] + r]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.35, 0x15);
}

pub(crate) fn paint_refresh_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::ArcTo {
            center: c,
            radius: 4.5,
            start_angle: -2.4,
            end_angle: 2.0,
        },
        PathCommand::MoveTo([c[0] - 3.6, c[1] - 5.2]),
        PathCommand::LineTo([c[0] - 3.3, c[1] - 2.6]),
        PathCommand::LineTo([c[0] - 0.8, c[1] - 3.3]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.35, 0x16);
}

pub(crate) fn paint_board_agent_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    for [dx, dy] in [[-4.5_f32, -4.5], [0.8, -4.5], [-4.5, 0.8], [0.8, 0.8]] {
        paint_rounded_rect_corners(
            shdl,
            [c[0] + dx, c[1] + dy, 3.7, 3.7],
            [1.0; 4],
            None,
            Some(color),
        );
    }
}

pub(crate) fn paint_key_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    paint_circle(
        shdl,
        [c[0] - 3.0, c[1]],
        2.7,
        [0, 0, 0, 0],
        Some((color, 1.35)),
    );
    let cmds = [
        PathCommand::MoveTo([c[0] - 0.2, c[1]]),
        PathCommand::LineTo([c[0] + 5.6, c[1]]),
        PathCommand::MoveTo([c[0] + 3.2, c[1]]),
        PathCommand::LineTo([c[0] + 3.2, c[1] + 2.4]),
        PathCommand::MoveTo([c[0] + 5.2, c[1]]),
        PathCommand::LineTo([c[0] + 5.2, c[1] + 1.9]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.35, 0x17);
}

pub(crate) fn paint_play_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 3.2, c[1] - 4.6]),
        PathCommand::LineTo([c[0] + 4.8, c[1]]),
        PathCommand::LineTo([c[0] - 3.2, c[1] + 4.6]),
        PathCommand::Close,
    ];
    let h = hash_bytes(hash_floats(&[c[0], c[1]]), &color) ^ 0x18;
    let paint = KernelPaint::Solid(color);
    shdl.vector_path(h, FillRule::NonZero, Some(&paint), None, &cmds);
}

pub(crate) fn paint_audio_waves(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    active: bool,
    theme: &crate::theme::ChatTheme,
) {
    let heights: [f32; 7] = [0.38, 0.72, 1.0, 0.54, 0.88, 0.62, 0.34];
    let color = if active {
        theme.accent
    } else {
        theme.text_muted
    };
    let mid_y = rect[1] + rect[3] * 0.5;
    let step = rect[2] / (heights.len() as f32);
    for (i, &frac) in heights.iter().enumerate() {
        let bh = (rect[3] * frac).max(3.0);
        let bx = rect[0] + (i as f32) * step + 0.6;
        paint_rounded_rect(shdl, [bx, mid_y - bh * 0.5, 2.6, bh], 1.3, color, None);
    }
}
