//! Calm macOS Sequoia-inspired opaque HUD theme derived from host `theme_colors`.

use singularity_plugin_sdk::{json_array_elements, json_extract_raw};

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
            warning: extract_rgba(obj, "warning"),
            success: extract_rgba(obj, "success"),
            input_bg: extract_rgba(obj, "input_bg"),
            divider: extract_rgba(obj, "divider"),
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

/// Resolved opaque palette for Palette Studio's retained `SHDL` surfaces.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StudioTheme {
    pub(crate) group_bg: [u8; 4],
    pub(crate) control_bg: [u8; 4],
    pub(crate) input_bg: [u8; 4],
    pub(crate) hairline: [u8; 4],
    pub(crate) segmented_track: [u8; 4],
    pub(crate) segmented_thumb: [u8; 4],
    pub(crate) popover_bg: [u8; 4],
    pub(crate) popover_border: [u8; 4],
    pub(crate) accent: [u8; 4],
    pub(crate) accent_hover_top: [u8; 4],
    pub(crate) accent_bot: [u8; 4],
    pub(crate) text_primary: [u8; 4],
    pub(crate) text_muted: [u8; 4],
    pub(crate) text_accent: [u8; 4],
    pub(crate) text_on_accent: [u8; 4],
    pub(crate) success: [u8; 4],
    pub(crate) warning: [u8; 4],
    pub(crate) danger: [u8; 4],
    pub(crate) divider: [u8; 4],
    pub(crate) hover_tint: [u8; 4],
    pub(crate) active_tint: [u8; 4],
    pub(crate) row_alt: [u8; 4],
}

impl StudioTheme {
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

        let (control_bg, hairline, segmented_track, segmented_thumb, popover_bg, popover_border) =
            if is_dark {
                (
                    lerp_rgb(panel_bg, text_primary, 0.08),
                    lerp_rgb(panel_bg, text_primary, 0.11),
                    lerp_rgb(panel_bg, [0, 0, 0, 255], 0.28),
                    lerp_rgb(panel_surface, text_primary, 0.11),
                    lerp_rgb(panel_surface, panel_bg, 0.18),
                    lerp_rgb(panel_surface, text_primary, 0.18),
                )
            } else {
                (
                    lerp_rgb(panel_bg, text_primary, 0.055),
                    lerp_rgb(panel_bg, text_primary, 0.10),
                    lerp_rgb(panel_bg, text_primary, 0.075),
                    [255, 255, 255, 255],
                    [255, 255, 255, 255],
                    lerp_rgb(panel_bg, text_primary, 0.14),
                )
            };

        Self {
            group_bg: if is_dark {
                lerp_rgb(panel_bg, panel_surface, 0.85)
            } else {
                lerp_rgb(panel_bg, [255, 255, 255, 255], 0.65)
            },
            control_bg,
            input_bg,
            hairline,
            segmented_track,
            segmented_thumb,
            popover_bg,
            popover_border,
            accent,
            accent_hover_top: lerp_rgb(
                accent,
                [255, 255, 255, 255],
                if is_dark { 0.12 } else { 0.07 },
            ),
            accent_bot: lerp_rgb(accent, [0, 0, 0, 255], if is_dark { 0.14 } else { 0.10 }),
            text_primary,
            text_muted: blend_over(
                panel_bg,
                with_alpha(text_muted_raw, text_muted_raw[3].max(162)),
            ),
            text_accent: lerp_rgb(accent, text_primary, if is_dark { 0.28 } else { 0.08 }),
            text_on_accent: accent_fg,
            success: opaque(pick(h.success, base.success)),
            warning: opaque(pick(h.warning, base.warning)),
            danger: opaque(pick(h.danger, base.danger)),
            divider: blend_over(panel_bg, pick(h.divider, base.divider)),
            hover_tint: with_alpha(text_primary, if is_dark { 18 } else { 12 }),
            active_tint: with_alpha(accent, if is_dark { 56 } else { 38 }),
            row_alt: lerp_rgb(panel_bg, input_bg, 0.42),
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
