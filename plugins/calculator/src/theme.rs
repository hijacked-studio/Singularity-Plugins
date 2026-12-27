//! Pre-blended opaque color palettes derived from host `theme_colors` and `SHDL` draw helpers.

use singularity_plugin_sdk::kernel::{
    FillRule, GradientStop, KernelPaint, PathCommand, ShdlWriter, StrokeCap, StrokeJoin,
    StrokeStyle,
};
use singularity_plugin_sdk::{json_array_elements, json_extract_raw};

/// Optional unmultiplied sRGBA tokens delivered by the host in `mount` / `theme_changed`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct HostThemeColors {
    pub(crate) panel_bg: Option<[u8; 4]>,
    pub(crate) panel_surface: Option<[u8; 4]>,
    pub(crate) panel_border: Option<[u8; 4]>,
    pub(crate) text_primary: Option<[u8; 4]>,
    pub(crate) text_muted: Option<[u8; 4]>,
    pub(crate) accent: Option<[u8; 4]>,
    pub(crate) accent_fg: Option<[u8; 4]>,
    pub(crate) danger: Option<[u8; 4]>,
    pub(crate) input_bg: Option<[u8; 4]>,
    pub(crate) hover_bg: Option<[u8; 4]>,
    pub(crate) divider: Option<[u8; 4]>,
}

impl HostThemeColors {
    /// Parses a nested `"theme_colors"` object from a `mount` or `theme_changed` event JSON.
    #[must_use]
    pub(crate) fn parse_from_event(raw: &str) -> Option<Self> {
        let obj = json_extract_raw(raw, "theme_colors")?;
        let parsed = Self {
            panel_bg: extract_rgba(obj, "panel_bg"),
            panel_surface: extract_rgba(obj, "panel_surface"),
            panel_border: extract_rgba(obj, "panel_border"),
            text_primary: extract_rgba(obj, "text_primary"),
            text_muted: extract_rgba(obj, "text_muted"),
            accent: extract_rgba(obj, "accent"),
            accent_fg: extract_rgba(obj, "accent_fg"),
            danger: extract_rgba(obj, "danger"),
            input_bg: extract_rgba(obj, "input_bg"),
            hover_bg: extract_rgba(obj, "hover_bg"),
            divider: extract_rgba(obj, "divider"),
        };
        let has_any = parsed.panel_bg.is_some()
            || parsed.panel_surface.is_some()
            || parsed.panel_border.is_some()
            || parsed.text_primary.is_some()
            || parsed.text_muted.is_some()
            || parsed.accent.is_some()
            || parsed.accent_fg.is_some()
            || parsed.danger.is_some()
            || parsed.input_bg.is_some()
            || parsed.hover_bg.is_some()
            || parsed.divider.is_some();
        has_any.then_some(parsed)
    }
}

/// Theme palette for the Calculator HUD panel.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CalcPalette {
    #[cfg(test)]
    pub(crate) panel_bg: [u8; 4],
    pub(crate) display_bg: [u8; 4],
    pub(crate) display_border: [u8; 4],
    pub(crate) chip_bg: [u8; 4],
    pub(crate) chip_active_bg: [u8; 4],
    pub(crate) key_num: [u8; 4],
    pub(crate) key_num_border: [u8; 4],
    pub(crate) key_fn: [u8; 4],
    pub(crate) key_op: [u8; 4],
    pub(crate) key_clear: [u8; 4],
    pub(crate) key_eq_top: [u8; 4],
    pub(crate) key_eq_bot: [u8; 4],
    pub(crate) text_primary: [u8; 4],
    pub(crate) text_muted: [u8; 4],
    pub(crate) text_accent: [u8; 4],
    pub(crate) text_danger: [u8; 4],
    pub(crate) text_on_accent: [u8; 4],
    pub(crate) hover_tint: [u8; 4],
    pub(crate) active_tint: [u8; 4],
    pub(crate) divider: [u8; 4],
    pub(crate) tape_row_alt: [u8; 4],
}

impl CalcPalette {
    #[cfg(test)]
    #[must_use]
    pub(crate) fn dark() -> Self {
        Self::from_host(true, None)
    }

    #[cfg(test)]
    #[must_use]
    pub(crate) fn light() -> Self {
        Self::from_host(false, None)
    }

    /// Derives an opaque HUD palette from host `theme_colors`, falling back to neutral polarity defaults.
    #[must_use]
    pub(crate) fn from_host(is_dark: bool, host: Option<&HostThemeColors>) -> Self {
        let base = default_host_theme(is_dark);
        let pick = |a: Option<[u8; 4]>, b: Option<[u8; 4]>| a.or(b).unwrap_or([0, 0, 0, 255]);
        let h = host.copied().unwrap_or_default();
        let panel_bg = opaque(pick(h.panel_bg, base.panel_bg));
        let panel_surface = opaque(pick(h.panel_surface, base.panel_surface));
        let input_bg = opaque(pick(h.input_bg, base.input_bg));
        let panel_border = pick(h.panel_border, base.panel_border);
        let divider_tok = pick(h.divider, base.divider);
        let text_primary = opaque(pick(h.text_primary, base.text_primary));
        let text_muted_tok = pick(h.text_muted, base.text_muted);
        let accent = opaque(pick(h.accent, base.accent));
        let accent_fg = opaque(pick(h.accent_fg, base.accent_fg));
        let danger = opaque(pick(h.danger, base.danger));
        let display_border = blend_over(panel_bg, panel_border);
        let key_num = if is_dark {
            lerp_rgb(panel_surface, text_primary, 0.04)
        } else {
            lerp_rgb(panel_surface, [255, 255, 255, 255], 0.5)
        };
        let key_num_border = if is_dark {
            lerp_rgb(display_border, text_primary, 0.07)
        } else {
            display_border
        };
        let key_fn = if is_dark {
            lerp_rgb(panel_bg, panel_surface, 0.65)
        } else {
            lerp_rgb(panel_bg, input_bg, 0.72)
        };
        let chip_bg = if is_dark {
            lerp_rgb(panel_bg, panel_surface, 0.85)
        } else {
            lerp_rgb(input_bg, text_primary, 0.06)
        };
        Self {
            #[cfg(test)]
            panel_bg,
            display_bg: input_bg,
            display_border,
            chip_bg,
            chip_active_bg: lerp_rgb(panel_bg, accent, if is_dark { 0.24 } else { 0.16 }),
            key_num,
            key_num_border,
            key_fn,
            key_op: lerp_rgb(panel_bg, accent, if is_dark { 0.20 } else { 0.13 }),
            key_clear: lerp_rgb(panel_bg, danger, if is_dark { 0.20 } else { 0.12 }),
            key_eq_top: lerp_rgb(
                accent,
                [255, 255, 255, 255],
                if is_dark { 0.10 } else { 0.06 },
            ),
            key_eq_bot: lerp_rgb(accent, [0, 0, 0, 255], if is_dark { 0.12 } else { 0.10 }),
            text_primary,
            text_muted: blend_over(
                panel_bg,
                with_alpha(text_muted_tok, text_muted_tok[3].max(168)),
            ),
            text_accent: lerp_rgb(accent, text_primary, if is_dark { 0.32 } else { 0.12 }),
            text_danger: lerp_rgb(danger, text_primary, if is_dark { 0.22 } else { 0.10 }),
            text_on_accent: accent_fg,
            hover_tint: with_alpha(text_primary, if is_dark { 22 } else { 14 }),
            active_tint: with_alpha(accent, if is_dark { 64 } else { 44 }),
            divider: blend_over(panel_bg, divider_tok),
            tape_row_alt: lerp_rgb(panel_bg, input_bg, 0.45),
        }
    }
}

const fn default_host_theme(is_dark: bool) -> HostThemeColors {
    if is_dark {
        HostThemeColors {
            panel_bg: Some([28, 28, 30, 255]),
            panel_surface: Some([39, 39, 41, 255]),
            panel_border: Some([56, 56, 58, 188]),
            text_primary: Some([245, 245, 247, 255]),
            text_muted: Some([245, 245, 247, 150]),
            accent: Some([111, 94, 232, 255]),
            accent_fg: Some([255, 255, 255, 255]),
            danger: Some([255, 69, 58, 255]),
            input_bg: Some([21, 21, 23, 255]),
            hover_bg: None,
            divider: Some([56, 56, 58, 145]),
        }
    } else {
        HostThemeColors {
            panel_bg: Some([255, 255, 255, 255]),
            panel_surface: Some([255, 255, 255, 255]),
            panel_border: Some([220, 220, 224, 196]),
            text_primary: Some([29, 29, 31, 255]),
            text_muted: Some([29, 29, 31, 145]),
            accent: Some([0, 113, 227, 255]),
            accent_fg: Some([255, 255, 255, 255]),
            danger: Some([215, 0, 21, 255]),
            input_bg: Some([242, 242, 247, 255]),
            hover_bg: None,
            divider: Some([220, 220, 224, 155]),
        }
    }
}

fn extract_rgba(obj: &str, key: &str) -> Option<[u8; 4]> {
    let raw = json_extract_raw(obj, key)?;
    let elems = json_array_elements(raw);
    if elems.len() != 4 {
        return None;
    }
    Some([
        elems.first()?.parse::<u8>().ok()?,
        elems.get(1)?.parse::<u8>().ok()?,
        elems.get(2)?.parse::<u8>().ok()?,
        elems.get(3)?.parse::<u8>().ok()?,
    ])
}

const fn opaque(c: [u8; 4]) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

const fn with_alpha(c: [u8; 4], a: u8) -> [u8; 4] {
    [c[0], c[1], c[2], a]
}

fn lerp_rgb(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let k = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * k)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2]), 255]
}

fn blend_over(bg: [u8; 4], fg: [u8; 4]) -> [u8; 4] {
    lerp_rgb(bg, fg, f32::from(fg[3]) / 255.0)
}

/// Draws a rounded rectangle whose `VectorPath` cache hash salts geometry with paint RGBA.
pub(crate) fn paint_rounded_rect(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    radius: f32,
    fill: [u8; 4],
    stroke: Option<[u8; 4]>,
) {
    let mut h = hash_rect_and_color(rect, radius, fill, stroke.unwrap_or([0; 4]));
    h ^= u64::from(stroke.is_some());
    let cmds = rounded_rect_cmds(rect, radius);
    let fill_paint = KernelPaint::Solid(fill);
    let stroke_paint = stroke.map(KernelPaint::Solid);
    let stroke_style = stroke_paint.as_ref().map(|p| StrokeStyle {
        width: 1.0,
        paint: p,
        cap: StrokeCap::Butt,
        join: StrokeJoin::Miter,
        dash: &[],
    });
    shdl.vector_path(h, FillRule::NonZero, Some(&fill_paint), stroke_style, &cmds);
}

/// Draws a vertical linear-gradient rounded rectangle (used for the `=` key).
pub(crate) fn paint_gradient_rounded_rect(
    shdl: &mut ShdlWriter,
    rect: [f32; 4],
    radius: f32,
    top: [u8; 4],
    bot: [u8; 4],
) {
    let h = hash_rect_and_color(rect, radius, top, bot);
    let cmds = rounded_rect_cmds(rect, radius);
    let stops = [
        GradientStop {
            offset: 0.0,
            rgba: top,
        },
        GradientStop {
            offset: 1.0,
            rgba: bot,
        },
    ];
    let paint = KernelPaint::LinearGradient {
        p0: [rect[0], rect[1]],
        p1: [rect[0], rect[1] + rect[3]],
        stops: &stops,
    };
    shdl.vector_path(h, FillRule::NonZero, Some(&paint), None, &cmds);
}

/// Keeps the rightmost `max_chars` characters of `s`, prefixing `…` when truncated.
#[must_use]
pub(crate) fn truncate_left(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars || max_chars < 4 {
        return s.to_owned();
    }
    let skip = count - (max_chars - 1);
    let mut out = String::with_capacity(s.len());
    out.push('…');
    for ch in s.chars().skip(skip) {
        out.push(ch);
    }
    out
}

fn hash_rect_and_color(rect: [f32; 4], radius: f32, a: [u8; 4], b: [u8; 4]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325_u64;
    for v in [rect[0], rect[1], rect[2], rect[3], radius] {
        for byte in v.to_le_bytes() {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
    }
    for byte in a.into_iter().chain(b) {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

fn rounded_rect_cmds(rect: [f32; 4], radius: f32) -> Vec<PathCommand> {
    let [x, y, w, h] = rect;
    let rad = radius.clamp(0.0, (w.min(h) * 0.5).max(0.0));
    if rad <= 0.1 {
        return vec![
            PathCommand::MoveTo([x, y]),
            PathCommand::LineTo([x + w, y]),
            PathCommand::LineTo([x + w, y + h]),
            PathCommand::LineTo([x, y + h]),
            PathCommand::Close,
        ];
    }
    let q = std::f32::consts::FRAC_PI_2;
    vec![
        PathCommand::MoveTo([x + rad, y]),
        PathCommand::ArcTo {
            center: [x + w - rad, y + rad],
            radius: rad,
            start_angle: -q,
            end_angle: 0.0,
        },
        PathCommand::ArcTo {
            center: [x + w - rad, y + h - rad],
            radius: rad,
            start_angle: 0.0,
            end_angle: q,
        },
        PathCommand::ArcTo {
            center: [x + rad, y + h - rad],
            radius: rad,
            start_angle: q,
            end_angle: std::f32::consts::PI,
        },
        PathCommand::ArcTo {
            center: [x + rad, y + rad],
            radius: rad,
            start_angle: std::f32::consts::PI,
            end_angle: std::f32::consts::PI + q,
        },
        PathCommand::Close,
    ]
}
