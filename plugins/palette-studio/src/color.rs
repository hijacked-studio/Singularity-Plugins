//! Perceptual OKLCH color math, binary-search gamut clamping, WCAG 2.1 contrast, CVD simulation,
//! hex parsing/extraction, and procedural naming.

/// Unmultiplied sRGB 8-bit color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Rgb {
    pub(crate) r: u8,
    pub(crate) g: u8,
    pub(crate) b: u8,
}

/// Perceptual OKLCH color (`l` in `0..=1`, `c` in `0..=0.4`, `h` in `0..360`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Oklch {
    pub(crate) l: f32,
    pub(crate) c: f32,
    pub(crate) h: f32,
}

/// Color-vision deficiency simulation modes (Viénot 1999 linear-RGB matrices).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CvdMode {
    #[default]
    Normal,
    Protan,
    Deutan,
    Tritan,
}

impl CvdMode {
    pub(crate) const fn as_label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Protan => "Protan",
            Self::Deutan => "Deutan",
            Self::Tritan => "Tritan",
        }
    }

    #[must_use]
    pub(crate) fn simulate(self, rgb: Rgb) -> Rgb {
        if self == Self::Normal {
            return rgb;
        }
        let [r, g, b] = [
            srgb_to_linear(rgb.r),
            srgb_to_linear(rgb.g),
            srgb_to_linear(rgb.b),
        ];
        let (nr, ng, nb) = match self {
            Self::Normal => (r, g, b),
            Self::Protan => (
                0.152_286 * r + 1.052_583 * g - 0.204_868 * b,
                0.114_503 * r + 0.786_281 * g + 0.099_216 * b,
                -0.003_882 * r - 0.048_116 * g + 1.051_998 * b,
            ),
            Self::Deutan => (
                0.367_322 * r + 0.860_646 * g - 0.227_968 * b,
                0.280_085 * r + 0.672_501 * g + 0.047_413 * b,
                -0.011_820 * r + 0.042_940 * g + 0.968_881 * b,
            ),
            Self::Tritan => (
                1.255_528 * r - 0.076_749 * g - 0.178_779 * b,
                -0.078_411 * r + 0.930_809 * g + 0.147_602 * b,
                0.004_733 * r + 0.691_367 * g + 0.303_900 * b,
            ),
        };
        Rgb {
            r: linear_to_srgb_u8(nr),
            g: linear_to_srgb_u8(ng),
            b: linear_to_srgb_u8(nb),
        }
    }
}

impl Rgb {
    pub(crate) const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub(crate) const fn to_rgba(self, a: u8) -> [u8; 4] {
        [self.r, self.g, self.b, a]
    }

    #[must_use]
    pub(crate) fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Parses `#RGB`, `RGB`, `#RRGGBB`, or `RRGGBB` (case-insensitive, surrounding whitespace ignored).
    #[must_use]
    pub(crate) fn parse_hex(raw: &str) -> Option<Self> {
        let s = raw.trim();
        let hex = s.strip_prefix('#').unwrap_or(s);
        let b = hex.as_bytes();
        if b.len() == 3 {
            let r = hex_digit(b[0])? * 17;
            let g = hex_digit(b[1])? * 17;
            let bl = hex_digit(b[2])? * 17;
            return Some(Self { r, g, b: bl });
        }
        if b.len() == 6 || b.len() == 8 {
            let r = hex_digit(b[0])? * 16 + hex_digit(b[1])?;
            let g = hex_digit(b[2])? * 16 + hex_digit(b[3])?;
            let bl = hex_digit(b[4])? * 16 + hex_digit(b[5])?;
            return Some(Self { r, g, b: bl });
        }
        None
    }

    /// Scans arbitrary text for `#RRGGBB` tokens (case-insensitive), preserving order.
    #[must_use]
    pub(crate) fn extract_hex_tokens(text: &str) -> Vec<Self> {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i + 7 <= bytes.len() {
            if bytes[i] == b'#'
                && let Some(slice) = text.get(i..i + 7)
                && let Some(rgb) = Self::parse_hex(slice)
            {
                let next_ok = bytes.get(i + 7).is_none_or(|c| !c.is_ascii_hexdigit());
                if next_ok {
                    out.push(rgb);
                    i += 7;
                    continue;
                }
            }
            i += 1;
        }
        out
    }

    /// WCAG 2.1 relative luminance in `[0.0, 1.0]`.
    #[must_use]
    pub(crate) fn relative_luminance(self) -> f32 {
        0.2126 * srgb_to_linear(self.r)
            + 0.7152 * srgb_to_linear(self.g)
            + 0.0722 * srgb_to_linear(self.b)
    }

    /// WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
    #[must_use]
    pub(crate) fn contrast_ratio(self, other: Self) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        let ratio = (hi + 0.05) / (lo + 0.05);
        if ratio.is_finite() {
            ratio.clamp(1.0, 21.0)
        } else {
            1.0
        }
    }

    #[must_use]
    pub(crate) fn contrast_grade(ratio: f32) -> &'static str {
        if ratio >= 7.0 {
            "AAA"
        } else if ratio >= 4.5 {
            "AA"
        } else if ratio >= 3.0 {
            "AA+"
        } else {
            "Fail"
        }
    }

    #[must_use]
    pub(crate) fn best_text_fg(self) -> [u8; 4] {
        let white = Self::new(255, 255, 255);
        let dark = Self::new(20, 20, 26);
        if self.contrast_ratio(white) >= self.contrast_ratio(dark) {
            white.to_rgba(255)
        } else {
            dark.to_rgba(255)
        }
    }

    #[must_use]
    pub(crate) fn best_text_hex(self) -> &'static str {
        let white = Self::new(255, 255, 255);
        let dark = Self::new(20, 20, 26);
        if self.contrast_ratio(white) >= self.contrast_ratio(dark) {
            "#FFFFFF"
        } else {
            "#14141A"
        }
    }

    /// Computes a subtle contrasting border color by nudging OKLCH lightness.
    #[must_use]
    pub(crate) fn border_color(self) -> Self {
        let mut ok = self.to_oklch();
        ok.l = if ok.l > 0.55 {
            (ok.l - 0.14).max(0.08)
        } else {
            (ok.l + 0.14).min(0.95)
        };
        ok.to_rgb_clamped()
    }

    /// Converts sRGB to OKLCH using Björn Ottosson's canonical Oklab matrices.
    #[must_use]
    pub(crate) fn to_oklch(self) -> Oklch {
        let r = srgb_to_linear(self.r);
        let g = srgb_to_linear(self.g);
        let b = srgb_to_linear(self.b);

        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();

        let ll = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
        let aa = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;

        let c = (aa * aa + bb * bb).sqrt();
        let h = if c < 1e-5 {
            0.0
        } else {
            bb.atan2(aa).to_degrees().rem_euclid(360.0)
        };
        Oklch {
            l: sanitize(ll, 0.0, 1.0),
            c: sanitize(c, 0.0, 0.4),
            h: sanitize(h, 0.0, 360.0).rem_euclid(360.0),
        }
    }
}

impl Oklch {
    /// Converts OKLCH to sRGB, binary-searching chroma to stay cleanly inside the sRGB gamut.
    #[must_use]
    pub(crate) fn to_rgb_clamped(self) -> Rgb {
        let l = sanitize(self.l, 0.0, 1.0);
        let c_req = sanitize(self.c, 0.0, 0.4);
        let h_rad = sanitize(self.h, 0.0, 360.0).rem_euclid(360.0).to_radians();
        let (sin_h, cos_h) = h_rad.sin_cos();

        let direct = oklab_to_linear(l, c_req * cos_h, c_req * sin_h);
        if in_gamut(direct) {
            return linear_triple_to_rgb(direct);
        }
        let mut lo = 0.0_f32;
        let mut hi = c_req;
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            if in_gamut(oklab_to_linear(l, mid * cos_h, mid * sin_h)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        linear_triple_to_rgb(oklab_to_linear(l, lo * cos_h, lo * sin_h))
    }

    /// Finds the maximum in-gamut sRGB chroma at `(l, h)`.
    #[must_use]
    pub(crate) fn max_chroma_for(l: f32, h: f32) -> f32 {
        let ll = sanitize(l, 0.0, 1.0);
        let h_rad = sanitize(h, 0.0, 360.0).rem_euclid(360.0).to_radians();
        let (sin_h, cos_h) = h_rad.sin_cos();
        let mut lo = 0.0_f32;
        let mut hi = 0.37_f32;
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            if in_gamut(oklab_to_linear(ll, mid * cos_h, mid * sin_h)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    #[must_use]
    pub(crate) fn format_css(self) -> String {
        let l = sanitize(self.l, 0.0, 1.0);
        let c = sanitize(self.c, 0.0, 0.4);
        let h = sanitize(self.h, 0.0, 360.0).rem_euclid(360.0);
        format!("oklch({l:.2} {c:.3} {h:.0})")
    }
}

/// Returns a short, friendly color name derived from perceptual OKLCH coordinates.
#[must_use]
pub(crate) fn color_name(rgb: Rgb) -> &'static str {
    let ok = rgb.to_oklch();
    if ok.c < 0.032 {
        return match ok.l {
            l if l < 0.18 => "Obsidian",
            l if l < 0.34 => "Charcoal",
            l if l < 0.50 => "Slate",
            l if l < 0.66 => "Pewter",
            l if l < 0.82 => "Silver",
            l if l < 0.93 => "Mist",
            _ => "Snow",
        };
    }
    let idx = (((ok.h + 15.0).rem_euclid(360.0)) / 30.0) as usize;
    let tier = usize::from(ok.l >= 0.44) + usize::from(ok.l >= 0.72);
    const NAMES: [[&str; 3]; 12] = [
        ["Wine", "Rose", "Blush"],
        ["Garnet", "Crimson", "Coral"],
        ["Rust", "Ember", "Peach"],
        ["Bronze", "Amber", "Apricot"],
        ["Olive", "Gold", "Butter"],
        ["Moss", "Lime", "Sprout"],
        ["Forest", "Emerald", "Mint"],
        ["Pine", "Jade", "Seafoam"],
        ["Teal", "Cyan", "Aqua"],
        ["Navy", "Cobalt", "Sky"],
        ["Indigo", "Iris", "Periwinkle"],
        ["Plum", "Orchid", "Lilac"],
    ];
    NAMES
        .get(idx.min(11))
        .and_then(|row| row.get(tier.min(2)))
        .copied()
        .unwrap_or("Color")
}

fn oklab_to_linear(ll: f32, a: f32, b: f32) -> [f32; 3] {
    let l_ = ll + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = ll - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = ll - 0.089_484_18 * a - 1.291_485_5 * b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

fn in_gamut(rgb: [f32; 3]) -> bool {
    const EPS: f32 = 0.0005;
    rgb.iter()
        .all(|&v| v.is_finite() && (-EPS..=1.0 + EPS).contains(&v))
}

fn linear_triple_to_rgb(rgb: [f32; 3]) -> Rgb {
    Rgb {
        r: linear_to_srgb_u8(rgb[0]),
        g: linear_to_srgb_u8(rgb[1]),
        b: linear_to_srgb_u8(rgb[2]),
    }
}

fn srgb_to_linear(c: u8) -> f32 {
    let v = f32::from(c) / 255.0;
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_u8(lin: f32) -> u8 {
    let v = sanitize(lin, 0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn sanitize(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { lo }
}

const fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
