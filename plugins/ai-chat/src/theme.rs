//! Calm macOS Sequoia-inspired opaque HUD theme derived from host `theme_colors`.

use crate::json_dom::{JsonValue, parse_json};

/// Optional unmultiplied sRGBA tokens delivered by Singularity on `mount` / `theme_changed`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct HostThemeColors {
    panel_bg: Option<[u8; 4]>,
    panel_surface: Option<[u8; 4]>,
    panel_border: Option<[u8; 4]>,
    text_primary: Option<[u8; 4]>,
    text_muted: Option<[u8; 4]>,
    accent: Option<[u8; 4]>,
    accent_fg: Option<[u8; 4]>,
    danger: Option<[u8; 4]>,
    warning: Option<[u8; 4]>,
    success: Option<[u8; 4]>,
    input_bg: Option<[u8; 4]>,
    divider: Option<[u8; 4]>,
}

impl HostThemeColors {
    #[must_use]
    pub(crate) fn parse_from_event(raw: &str) -> Option<Self> {
        let root = parse_json(raw)?;
        let obj = root.get("theme_colors")?;
        let parsed = Self {
            panel_bg: rgba_of(obj, "panel_bg"),
            panel_surface: rgba_of(obj, "panel_surface"),
            panel_border: rgba_of(obj, "panel_border"),
            text_primary: rgba_of(obj, "text_primary"),
            text_muted: rgba_of(obj, "text_muted"),
            accent: rgba_of(obj, "accent"),
            accent_fg: rgba_of(obj, "accent_fg"),
            danger: rgba_of(obj, "danger"),
            warning: rgba_of(obj, "warning"),
            success: rgba_of(obj, "success"),
            input_bg: rgba_of(obj, "input_bg"),
            divider: rgba_of(obj, "divider"),
        };
        let any = parsed.panel_bg.is_some()
            || parsed.panel_surface.is_some()
            || parsed.panel_border.is_some()
            || parsed.text_primary.is_some()
            || parsed.text_muted.is_some()
            || parsed.accent.is_some()
            || parsed.accent_fg.is_some()
            || parsed.danger.is_some()
            || parsed.warning.is_some()
            || parsed.success.is_some()
            || parsed.input_bg.is_some()
            || parsed.divider.is_some();
        any.then_some(parsed)
    }
}

/// Resolved opaque palette for AI Chat's retained `SHDL` surfaces.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChatTheme {
    pub(crate) panel_bg: [u8; 4],
    pub(crate) surface_bg: [u8; 4],
    pub(crate) card_bg: [u8; 4],
    pub(crate) input_bg: [u8; 4],
    pub(crate) composer_bg: [u8; 4],
    pub(crate) user_bubble_bg: [u8; 4],
    pub(crate) user_bubble_fg: [u8; 4],
    pub(crate) code_bg: [u8; 4],
    pub(crate) code_header_bg: [u8; 4],
    pub(crate) tool_pill_bg: [u8; 4],
    pub(crate) hairline: [u8; 4],
    pub(crate) popover_bg: [u8; 4],
    pub(crate) popover_border: [u8; 4],
    pub(crate) segmented_track: [u8; 4],
    pub(crate) segmented_thumb: [u8; 4],
    pub(crate) accent: [u8; 4],
    pub(crate) accent_fg: [u8; 4],
    pub(crate) text_primary: [u8; 4],
    pub(crate) text_muted: [u8; 4],
    pub(crate) text_accent: [u8; 4],
    pub(crate) success: [u8; 4],
    pub(crate) warning: [u8; 4],
    pub(crate) danger: [u8; 4],
    pub(crate) divider: [u8; 4],
    pub(crate) hover_tint: [u8; 4],
    pub(crate) active_tint: [u8; 4],
    pub(crate) sidebar_bg: [u8; 4],
    pub(crate) sidebar_active: [u8; 4],
    pub(crate) scrim: [u8; 4],
}

impl ChatTheme {
    #[must_use]
    pub(crate) fn from_host(is_dark: bool, host: Option<&HostThemeColors>) -> Self {
        let base = default_host_theme(is_dark);
        let pick = |a: Option<[u8; 4]>, b: Option<[u8; 4]>| a.or(b).unwrap_or([0, 0, 0, 255]);
        let h = host.copied().unwrap_or_default();
        let panel_bg = opaque(pick(h.panel_bg, base.panel_bg));
        let panel_surface = opaque(pick(h.panel_surface, base.panel_surface));
        let input_bg = opaque(pick(h.input_bg, base.input_bg));
        let text_primary = opaque(pick(h.text_primary, base.text_primary));
        let text_muted_raw = pick(h.text_muted, base.text_muted);
        let accent = opaque(pick(h.accent, base.accent));
        let accent_fg = opaque(pick(h.accent_fg, base.accent_fg));

        let st = surface_tokens(is_dark, panel_bg, panel_surface, input_bg, text_primary);
        let ct = chrome_tokens(is_dark, panel_bg, panel_surface, text_primary, accent);
        Self {
            panel_bg,
            surface_bg: st.surface_bg,
            card_bg: st.card_bg,
            input_bg,
            composer_bg: st.composer_bg,
            user_bubble_bg: if is_dark {
                lerp_rgb(accent, panel_surface, 0.16)
            } else {
                accent
            },
            user_bubble_fg: accent_fg,
            code_bg: st.code_bg,
            code_header_bg: st.code_hdr,
            tool_pill_bg: lerp_rgb(panel_bg, text_primary, if is_dark { 0.075 } else { 0.055 }),
            hairline: st.hairline,
            popover_bg: st.pop_bg,
            popover_border: st.pop_border,
            segmented_track: ct.segmented_track,
            segmented_thumb: ct.segmented_thumb,
            accent,
            accent_fg,
            text_primary,
            text_muted: blend_over(
                panel_bg,
                with_alpha(text_muted_raw, text_muted_raw[3].max(160)),
            ),
            text_accent: lerp_rgb(accent, text_primary, if is_dark { 0.28 } else { 0.08 }),
            success: opaque(pick(h.success, base.success)),
            warning: opaque(pick(h.warning, base.warning)),
            danger: opaque(pick(h.danger, base.danger)),
            divider: blend_over(panel_bg, pick(h.divider, base.divider)),
            hover_tint: with_alpha(text_primary, if is_dark { 18 } else { 12 }),
            active_tint: with_alpha(accent, if is_dark { 56 } else { 38 }),
            sidebar_bg: ct.sidebar_bg,
            sidebar_active: ct.sidebar_active,
            scrim: [0, 0, 0, if is_dark { 140 } else { 88 }],
        }
    }
}

struct SurfaceTokens {
    surface_bg: [u8; 4],
    card_bg: [u8; 4],
    composer_bg: [u8; 4],
    code_bg: [u8; 4],
    code_hdr: [u8; 4],
    hairline: [u8; 4],
    pop_bg: [u8; 4],
    pop_border: [u8; 4],
}

struct ChromeTokens {
    segmented_track: [u8; 4],
    segmented_thumb: [u8; 4],
    sidebar_bg: [u8; 4],
    sidebar_active: [u8; 4],
}

fn surface_tokens(
    is_dark: bool,
    panel_bg: [u8; 4],
    panel_surface: [u8; 4],
    input_bg: [u8; 4],
    text_primary: [u8; 4],
) -> SurfaceTokens {
    if is_dark {
        SurfaceTokens {
            surface_bg: lerp_rgb(panel_bg, text_primary, 0.06),
            card_bg: lerp_rgb(panel_bg, panel_surface, 0.85),
            composer_bg: lerp_rgb(panel_surface, input_bg, 0.35),
            code_bg: lerp_rgb(input_bg, [0, 0, 0, 255], 0.22),
            code_hdr: lerp_rgb(input_bg, text_primary, 0.06),
            hairline: lerp_rgb(panel_bg, text_primary, 0.11),
            pop_bg: lerp_rgb(panel_surface, panel_bg, 0.18),
            pop_border: lerp_rgb(panel_surface, text_primary, 0.18),
        }
    } else {
        SurfaceTokens {
            surface_bg: lerp_rgb(panel_bg, text_primary, 0.045),
            card_bg: [255, 255, 255, 255],
            composer_bg: [255, 255, 255, 255],
            code_bg: lerp_rgb(panel_bg, text_primary, 0.055),
            code_hdr: lerp_rgb(panel_bg, text_primary, 0.085),
            hairline: lerp_rgb(panel_bg, text_primary, 0.10),
            pop_bg: [255, 255, 255, 255],
            pop_border: lerp_rgb(panel_bg, text_primary, 0.14),
        }
    }
}

fn chrome_tokens(
    is_dark: bool,
    panel_bg: [u8; 4],
    panel_surface: [u8; 4],
    text_primary: [u8; 4],
    accent: [u8; 4],
) -> ChromeTokens {
    if is_dark {
        ChromeTokens {
            segmented_track: lerp_rgb(panel_bg, [0, 0, 0, 255], 0.28),
            segmented_thumb: lerp_rgb(panel_surface, text_primary, 0.11),
            sidebar_bg: lerp_rgb(panel_bg, [0, 0, 0, 255], 0.18),
            sidebar_active: lerp_rgb(panel_bg, accent, 0.24),
        }
    } else {
        ChromeTokens {
            segmented_track: lerp_rgb(panel_bg, text_primary, 0.075),
            segmented_thumb: [255, 255, 255, 255],
            sidebar_bg: lerp_rgb(panel_bg, text_primary, 0.03),
            sidebar_active: lerp_rgb(panel_bg, accent, 0.13),
        }
    }
}

const fn default_host_theme(is_dark: bool) -> HostThemeColors {
    if is_dark {
        HostThemeColors {
            panel_bg: Some([28, 28, 30, 255]),
            panel_surface: Some([44, 44, 46, 255]),
            panel_border: Some([62, 62, 66, 180]),
            text_primary: Some([245, 245, 247, 255]),
            text_muted: Some([235, 235, 245, 152]),
            accent: Some([10, 132, 255, 255]),
            accent_fg: Some([255, 255, 255, 255]),
            danger: Some([255, 69, 58, 255]),
            warning: Some([255, 159, 10, 255]),
            success: Some([48, 209, 88, 255]),
            input_bg: Some([20, 20, 22, 255]),
            divider: Some([84, 84, 88, 120]),
        }
    } else {
        HostThemeColors {
            panel_bg: Some([245, 245, 247, 255]),
            panel_surface: Some([255, 255, 255, 255]),
            panel_border: Some([209, 209, 214, 190]),
            text_primary: Some([29, 29, 31, 255]),
            text_muted: Some([60, 60, 67, 155]),
            accent: Some([0, 122, 255, 255]),
            accent_fg: Some([255, 255, 255, 255]),
            danger: Some([255, 59, 48, 255]),
            warning: Some([217, 119, 6, 255]),
            success: Some([52, 199, 89, 255]),
            input_bg: Some([235, 235, 240, 255]),
            divider: Some([60, 60, 67, 72]),
        }
    }
}

pub(crate) fn lerp_rgb(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let k = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * k)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2]), 255]
}

const fn opaque(c: [u8; 4]) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

pub(crate) const fn with_alpha(c: [u8; 4], a: u8) -> [u8; 4] {
    [c[0], c[1], c[2], a]
}

fn blend_over(bg: [u8; 4], fg: [u8; 4]) -> [u8; 4] {
    lerp_rgb(bg, fg, f32::from(fg[3]) / 255.0)
}

fn rgba_of(obj: &JsonValue, key: &str) -> Option<[u8; 4]> {
    let arr = obj.get(key)?.as_arr()?;
    if arr.len() != 4 {
        return None;
    }
    Some([
        arr.first()?.as_i64()?.clamp(0, 255) as u8,
        arr.get(1)?.as_i64()?.clamp(0, 255) as u8,
        arr.get(2)?.as_i64()?.clamp(0, 255) as u8,
        arr.get(3)?.as_i64()?.clamp(0, 255) as u8,
    ])
}
