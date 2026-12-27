//! Paint-salted `SHDL` v1 vector, per-corner rounded rect, icon, text, and hit-region helpers.

use singularity_plugin_sdk::CursorKind;
use singularity_plugin_sdk::kernel::{
    FillRule, GradientStop, HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape,
    KernelPaint, PathCommand, SHDL_TEXT_FLAG_MONOSPACE, ShapedTextSpec, ShdlWriter, StrokeCap,
    StrokeJoin, StrokeStyle, UiTextAlign,
};

use crate::theme::StudioTheme;

/// Paints a rounded rectangle whose `VectorPath` hash salts geometry with paint RGBA.
pub(crate) fn paint_rounded_rect(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    radius: f32,
    fill: [u8; 4],
    stroke: Option<[u8; 4]>,
) {
    paint_rounded_rect_corners(shdl, rect, [radius; 4], Some(fill), stroke);
}

/// Paints a per-corner rounded rectangle `[tl, tr, br, bl]` with optional fill and hairline stroke.
pub(crate) fn paint_rounded_rect_corners(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    radii: [f32; 4],
    fill: Option<[u8; 4]>,
    stroke: Option<[u8; 4]>,
) {
    let mut h = hash_floats(&[
        rect[0], rect[1], rect[2], rect[3], radii[0], radii[1], radii[2], radii[3],
    ]);
    if let Some(f) = fill {
        h = hash_bytes(h ^ 2, &f);
    }
    if let Some(s) = stroke {
        h = hash_bytes(h ^ 1, &s);
    }
    let fill_p = fill.map(KernelPaint::Solid);
    let stroke_p = stroke.map(KernelPaint::Solid);
    let st = stroke_p.as_ref().map(|p| StrokeStyle {
        width: 1.0,
        paint: p,
        cap: StrokeCap::Butt,
        join: StrokeJoin::Miter,
        dash: &[],
    });
    let cmds = rounded_corners_cmds(rect, radii);
    shdl.vector_path(h, FillRule::NonZero, fill_p.as_ref(), st, &cmds);
}

/// Paints a horizontal multi-stop linear-gradient rounded rectangle.
pub(crate) fn paint_h_gradient_rect(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    radius: f32,
    stops: &[GradientStop],
    stroke: Option<[u8; 4]>,
) {
    let mut h = hash_floats(&[rect[0], rect[1], rect[2], rect[3], radius]);
    for s in stops {
        h = hash_bytes(h, &s.rgba);
        h = hash_bytes(h, &s.offset.to_le_bytes());
    }
    if let Some(s) = stroke {
        h = hash_bytes(h ^ 3, &s);
    }
    let paint = KernelPaint::LinearGradient {
        p0: [rect[0], rect[1]],
        p1: [rect[0] + rect[2], rect[1]],
        stops,
    };
    let stroke_p = stroke.map(KernelPaint::Solid);
    let st = stroke_p.as_ref().map(|p| StrokeStyle {
        width: 1.0,
        paint: p,
        cap: StrokeCap::Butt,
        join: StrokeJoin::Miter,
        dash: &[],
    });
    let cmds = rounded_corners_cmds(rect, [radius; 4]);
    shdl.vector_path(h, FillRule::NonZero, Some(&paint), st, &cmds);
}

/// Paints a filled circle with optional stroke ring.
pub(crate) fn paint_circle(
    shdl: &mut ShdlWriter,
    center: [f32; 2],
    radius: f32,
    fill: [u8; 4],
    stroke: Option<([u8; 4], f32)>,
) {
    let mut h = hash_floats(&[center[0], center[1], radius]);
    h = hash_bytes(h, &fill);
    if let Some((sc, sw)) = stroke {
        h = hash_bytes(h, &sc);
        h = hash_bytes(h, &sw.to_le_bytes());
    }
    let cmds = [
        PathCommand::ArcTo {
            center,
            radius: radius.max(0.5),
            start_angle: 0.0,
            end_angle: std::f32::consts::TAU,
        },
        PathCommand::Close,
    ];
    let fill_p = KernelPaint::Solid(fill);
    let stroke_p = stroke.map(|(c, _)| KernelPaint::Solid(c));
    let st = match (stroke_p.as_ref(), stroke) {
        (Some(p), Some((_, w))) => Some(StrokeStyle {
            width: w,
            paint: p,
            cap: StrokeCap::Butt,
            join: StrokeJoin::Miter,
            dash: &[],
        }),
        _ => None,
    };
    shdl.vector_path(h, FillRule::NonZero, Some(&fill_p), st, &cmds);
}

/// Paints a minimal macOS chevron pointing down (`7×4 pt`).
pub(crate) fn paint_chevron_down(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 3.5, c[1] - 1.5]),
        PathCommand::LineTo([c[0], c[1] + 2.0]),
        PathCommand::LineTo([c[0] + 3.5, c[1] - 1.5]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.4, 0x01);
}

/// Paints a minimal rounded padlock icon (closed when `locked`, lifted shackle when unlocked).
pub(crate) fn paint_lock_icon(shdl: &mut ShdlWriter, c: [f32; 2], locked: bool, color: [u8; 4]) {
    let body = [c[0] - 4.0, c[1] - 0.5, 8.0, 5.8];
    paint_rounded_rect(shdl, body, 1.5, color, None);
    let shackle_lift = if locked { 0.0 } else { -1.6 };
    let cmds = if locked {
        vec![
            PathCommand::MoveTo([c[0] - 2.3, c[1] - 0.3]),
            PathCommand::LineTo([c[0] - 2.3, c[1] - 2.5]),
            PathCommand::ArcTo {
                center: [c[0], c[1] - 2.5],
                radius: 2.3,
                start_angle: std::f32::consts::PI,
                end_angle: std::f32::consts::TAU,
            },
            PathCommand::LineTo([c[0] + 2.3, c[1] - 0.3]),
        ]
    } else {
        vec![
            PathCommand::MoveTo([c[0] - 2.3, c[1] - 0.3]),
            PathCommand::LineTo([c[0] - 2.3, c[1] - 2.7 + shackle_lift * 0.4]),
            PathCommand::ArcTo {
                center: [c[0], c[1] - 2.7 + shackle_lift * 0.4],
                radius: 2.3,
                start_angle: std::f32::consts::PI,
                end_angle: std::f32::consts::TAU - 0.35,
            },
        ]
    };
    stroke_icon_path(shdl, &cmds, color, 1.35, if locked { 0x02 } else { 0x03 });
}

/// Paints a crisp 45° diagonal eyedropper pipette icon.
pub(crate) fn paint_eyedropper_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let tube = [
        PathCommand::MoveTo([c[0] - 5.2, c[1] + 5.2]),
        PathCommand::LineTo([c[0] - 4.0, c[1] + 2.2]),
        PathCommand::LineTo([c[0] + 1.8, c[1] - 3.6]),
        PathCommand::LineTo([c[0] + 3.6, c[1] - 1.8]),
        PathCommand::LineTo([c[0] - 2.2, c[1] + 4.0]),
        PathCommand::Close,
    ];
    stroke_icon_path(shdl, &tube, color, 1.3, 0x04);
    let collar = [
        PathCommand::MoveTo([c[0] - 0.4, c[1] - 5.2]),
        PathCommand::LineTo([c[0] + 5.2, c[1] + 0.4]),
        PathCommand::MoveTo([c[0] + 2.6, c[1] - 2.6]),
        PathCommand::LineTo([c[0] + 4.8, c[1] - 4.8]),
    ];
    stroke_icon_path(shdl, &collar, color, 1.5, 0x05);
}

/// Paints three clean horizontal ellipsis dots (`···`).
pub(crate) fn paint_more_dots_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    for dx in [-4.5_f32, 0.0, 4.5] {
        paint_circle(shdl, [c[0] + dx, c[1]], 1.45, color, None);
    }
}

/// Paints two minimal overlapping copy squares.
pub(crate) fn paint_copy_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    paint_rounded_rect_corners(
        shdl,
        [c[0] - 2.0, c[1] - 5.2, 6.8, 7.6],
        [1.5; 4],
        None,
        Some(color),
    );
    paint_rounded_rect_corners(
        shdl,
        [c[0] - 4.8, c[1] - 2.4, 6.8, 7.6],
        [1.5; 4],
        None,
        Some(color),
    );
}

/// Paints a crisp macOS menu checkmark (`✓`).
pub(crate) fn paint_checkmark_icon(shdl: &mut ShdlWriter, c: [f32; 2], color: [u8; 4]) {
    let cmds = [
        PathCommand::MoveTo([c[0] - 4.0, c[1] + 0.2]),
        PathCommand::LineTo([c[0] - 1.2, c[1] + 3.0]),
        PathCommand::LineTo([c[0] + 4.2, c[1] - 3.0]),
    ];
    stroke_icon_path(shdl, &cmds, color, 1.6, 0x06);
}

fn stroke_icon_path(
    shdl: &mut ShdlWriter,
    cmds: &[PathCommand],
    color: [u8; 4],
    width: f32,
    salt: u64,
) {
    let mut h = hash_bytes(0xCBF2_9CE4_8422_2325_u64 ^ salt, &color);
    h = hash_bytes(h, &width.to_le_bytes());
    for cmd in cmds {
        if let PathCommand::MoveTo(p) | PathCommand::LineTo(p) = *cmd {
            h = hash_bytes(h, &p[0].to_le_bytes());
            h = hash_bytes(h, &p[1].to_le_bytes());
        }
    }
    let paint = KernelPaint::Solid(color);
    let st = StrokeStyle {
        width,
        paint: &paint,
        cap: StrokeCap::Round,
        join: StrokeJoin::Round,
        dash: &[],
    };
    shdl.vector_path(h, FillRule::NonZero, None, Some(st), cmds);
}

pub(crate) fn paint_centered_text(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    text: &str,
    font_size: f32,
    weight: u16,
    color: [u8; 4],
) {
    shdl.shaped_text(&ShapedTextSpec {
        pos: [
            rect[0] + rect[2] * 0.5,
            rect[1] + (rect[3] - font_size) * 0.5,
        ],
        text,
        font_size,
        weight,
        flags: 0,
        font_asset: None,
        color,
        max_width: Some((rect[2] - 4.0).max(16.0)),
        align: UiTextAlign::Center,
    });
}

pub(crate) fn paint_mono_text(
    shdl: &mut ShdlWriter,
    pos: [f32; 2],
    text: &str,
    font_size: f32,
    color: [u8; 4],
    align: UiTextAlign,
) {
    shdl.shaped_text(&ShapedTextSpec {
        pos,
        text,
        font_size,
        weight: 600,
        flags: SHDL_TEXT_FLAG_MONOSPACE,
        font_asset: None,
        color,
        max_width: None,
        align,
    });
}

pub(crate) fn btn_hit(
    region_id: u32,
    rect: [f32; 4],
    radius: f32,
    tooltip: &str,
    theme: &StudioTheme,
) -> HitRegionBuilder {
    let shape = if radius > 0.1 {
        HitShape::RoundedRect { rect, radius }
    } else {
        HitShape::Rect(rect)
    };
    HitRegionBuilder::new(region_id, shape)
        .role(HitRole::Interactive)
        .cursor(CursorKind::Pointer)
        .hover_tint(theme.hover_tint)
        .active_tint(theme.active_tint)
        .tooltip(tooltip)
        .semantics(HitSemantics::labeled(HitSemanticsRole::Button, tooltip))
}

fn hash_floats(vals: &[f32]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325_u64;
    for &v in vals {
        h = hash_bytes(h, &v.to_le_bytes());
    }
    h
}

/// Draws a single left/right-aligned UI label at `[x, top_y]`.
#[expect(
    clippy::too_many_arguments,
    reason = "Text helper mirrors ShapedTextSpec fields needed by call sites"
)]
pub(crate) fn paint_ui_text(
    shdl: &mut ShdlWriter,
    pos: [f32; 2],
    text: &str,
    font_size: f32,
    weight: u16,
    color: [u8; 4],
    align: UiTextAlign,
) {
    shdl.shaped_text(&ShapedTextSpec {
        pos,
        text,
        font_size,
        weight,
        flags: 0,
        font_asset: None,
        color,
        max_width: None,
        align,
    });
}

fn hash_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

fn rounded_corners_cmds(rect: [f32; 4], radii: [f32; 4]) -> Vec<PathCommand> {
    let [x, y, w, h] = rect;
    let cap = (w.min(h) * 0.5).max(0.0);
    let [tl, tr, br, bl] = radii.map(|r| r.clamp(0.0, cap));
    if tl <= 0.1 && tr <= 0.1 && br <= 0.1 && bl <= 0.1 {
        return vec![
            PathCommand::MoveTo([x, y]),
            PathCommand::LineTo([x + w, y]),
            PathCommand::LineTo([x + w, y + h]),
            PathCommand::LineTo([x, y + h]),
            PathCommand::Close,
        ];
    }
    let q = std::f32::consts::FRAC_PI_2;
    let mut cmds = Vec::with_capacity(10);
    cmds.push(PathCommand::MoveTo([x + tl, y]));
    let corners = [
        (x + w - tr, y + tr, tr, -q, [x + w, y]),
        (x + w - br, y + h - br, br, 0.0, [x + w, y + h]),
        (x + bl, y + h - bl, bl, q, [x, y + h]),
        (x + tl, y + tl, tl, std::f32::consts::PI, [x, y]),
    ];
    for (cx, cy, r, a0, sharp) in corners {
        if r > 0.1 {
            cmds.push(PathCommand::ArcTo {
                center: [cx, cy],
                radius: r,
                start_angle: a0,
                end_angle: a0 + q,
            });
        } else {
            cmds.push(PathCommand::LineTo(sharp));
        }
    }
    cmds.push(PathCommand::Close);
    cmds
}
