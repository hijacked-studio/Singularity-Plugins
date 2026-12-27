//! Smart OKLCH harmony generator and shared palette state.

use crate::color::{CvdMode, Oklch, Rgb, color_name};

pub(crate) const SWATCH_COUNT: usize = 5;
pub(crate) const MAX_SAVED_PALETTES: usize = 32;
pub(crate) const RAMP_LEVELS: [f32; 7] = [0.93, 0.83, 0.72, 0.60, 0.48, 0.36, 0.24];

/// Perceptual color harmony strategies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum HarmonyMode {
    #[default]
    Smart,
    Analogous,
    Complementary,
    Split,
    Triadic,
    Tetradic,
    Mono,
}

impl HarmonyMode {
    pub(crate) const ALL: [Self; 7] = [
        Self::Smart,
        Self::Analogous,
        Self::Complementary,
        Self::Split,
        Self::Triadic,
        Self::Tetradic,
        Self::Mono,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Smart => "Smart",
            Self::Analogous => "Analog",
            Self::Complementary => "Comp",
            Self::Split => "Split",
            Self::Triadic => "Triad",
            Self::Tetradic => "Tetra",
            Self::Mono => "Mono",
        }
    }

    pub(crate) const fn short_badge(self) -> &'static str {
        match self {
            Self::Smart => "SMART",
            Self::Analogous => "ANALOG",
            Self::Complementary => "COMP",
            Self::Split => "SPLIT",
            Self::Triadic => "TRIAD",
            Self::Tetradic => "TETRA",
            Self::Mono => "MONO",
        }
    }

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Smart => "smart",
            Self::Analogous => "analogous",
            Self::Complementary => "complementary",
            Self::Split => "split",
            Self::Triadic => "triadic",
            Self::Tetradic => "tetradic",
            Self::Mono => "mono",
        }
    }

    pub(crate) fn from_slug(s: &str) -> Self {
        match s {
            "analogous" => Self::Analogous,
            "complementary" => Self::Complementary,
            "split" => Self::Split,
            "triadic" => Self::Triadic,
            "tetradic" => Self::Tetradic,
            "mono" => Self::Mono,
            _ => Self::Smart,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Swatch {
    pub(crate) color: Rgb,
    pub(crate) locked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavedPalette {
    pub(crate) name: String,
    pub(crate) mode: HarmonyMode,
    pub(crate) colors: [Rgb; SWATCH_COUNT],
}

/// Core 5-swatch palette model shared between the HUD panel, canvas elements, and tools.
#[derive(Debug, Clone)]
pub(crate) struct PaletteState {
    pub(crate) name: String,
    pub(crate) mode: HarmonyMode,
    pub(crate) cvd: CvdMode,
    pub(crate) swatches: [Swatch; SWATCH_COUNT],
    pub(crate) selected: usize,
}

impl Default for PaletteState {
    fn default() -> Self {
        Self::default_palette()
    }
}

impl PaletteState {
    #[must_use]
    pub(crate) fn default_palette() -> Self {
        let hexes = ["#6366F1", "#EC4899", "#F59E0B", "#10B981", "#1E293B"];
        let swatches = hexes.map(|h| Swatch {
            color: Rgb::parse_hex(h).unwrap_or(Rgb::new(99, 102, 241)),
            locked: false,
        });
        Self {
            name: "Smart Studio".to_owned(),
            mode: HarmonyMode::Smart,
            cvd: CvdMode::Normal,
            swatches,
            selected: 0,
        }
    }

    #[must_use]
    pub(crate) fn active_color(&self) -> Rgb {
        self.swatches[self.selected.min(SWATCH_COUNT - 1)].color
    }

    #[must_use]
    pub(crate) fn display_color(&self, idx: usize) -> Rgb {
        self.cvd
            .simulate(self.swatches[idx.min(SWATCH_COUNT - 1)].color)
    }

    pub(crate) fn set_active_color(&mut self, color: Rgb) {
        self.swatches[self.selected.min(SWATCH_COUNT - 1)].color = color;
    }

    #[must_use]
    pub(crate) fn tonal_ramp(&self) -> [Rgb; 7] {
        let ok = self.active_color().to_oklch();
        RAMP_LEVELS.map(|l| {
            Oklch {
                l,
                c: ok.c,
                h: ok.h,
            }
            .to_rgb_clamped()
        })
    }

    #[must_use]
    pub(crate) fn best_pair_contrast(&self) -> (usize, f32) {
        let active = self.active_color();
        let mut best_idx = usize::from(self.selected == 0);
        let mut best_ratio = 0.0_f32;
        for (i, s) in self.swatches.iter().enumerate() {
            if i == self.selected {
                continue;
            }
            let r = active.contrast_ratio(s.color);
            if r > best_ratio {
                best_ratio = r;
                best_idx = i;
            }
        }
        (best_idx, best_ratio)
    }

    pub(crate) fn regenerate(&mut self, seed: u64) {
        let mut rng = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
        let locked_anchor = self
            .swatches
            .iter()
            .find(|s| s.locked)
            .map(|s| s.color.to_oklch());
        let anchor = match locked_anchor {
            Some(base) => Oklch {
                l: (base.l + rng.range(-0.04, 0.04)).clamp(0.32, 0.78),
                c: (base.c + rng.range(-0.03, 0.03)).clamp(0.06, 0.28),
                h: (base.h + rng.range(-6.0, 6.0)).rem_euclid(360.0),
            },
            None => Oklch {
                l: rng.range(0.50, 0.70),
                c: rng.range(0.14, 0.25),
                h: rng.range(0.0, 360.0),
            },
        };
        let generated = build_harmony(self.mode, anchor, &mut rng);
        for (s, next_col) in self.swatches.iter_mut().zip(generated) {
            if !s.locked {
                s.color = next_col;
            }
        }
        if locked_anchor.is_none() {
            self.name = generate_palette_name(generated[0], &mut rng);
        }
    }

    pub(crate) fn harmonize_from_selected(&mut self, seed: u64) {
        let mut rng = Rng(seed ^ 0xBF58_476D_1CE4_E5B9);
        let anchor = self.active_color().to_oklch();
        let generated = build_harmony(self.mode, anchor, &mut rng);
        let sel = self.selected.min(SWATCH_COUNT - 1);
        for (i, (s, next_col)) in self.swatches.iter_mut().zip(generated).enumerate() {
            if i != sel && !s.locked {
                s.color = next_col;
            }
        }
    }

    pub(crate) fn seed_from_colors(&mut self, extracted: &[Rgb], seed: u64) {
        if extracted.is_empty() {
            return;
        }
        let mut rng = Rng(seed ^ 0x94D0_49BB_1331_11EB);
        let fill = build_harmony(self.mode, extracted[0].to_oklch(), &mut rng);
        for (i, s) in self.swatches.iter_mut().enumerate() {
            if s.locked {
                continue;
            }
            s.color = extracted.get(i).copied().unwrap_or(fill[i]);
        }
        self.name = generate_palette_name(self.swatches[0].color, &mut rng);
    }

    pub(crate) fn load_saved(&mut self, saved: &SavedPalette) {
        self.name.clone_from(&saved.name);
        self.mode = saved.mode;
        for (s, &c) in self.swatches.iter_mut().zip(&saved.colors) {
            s.color = c;
            s.locked = false;
        }
        self.selected = 0;
    }

    #[must_use]
    pub(crate) fn to_saved(&self) -> SavedPalette {
        SavedPalette {
            name: self.name.clone(),
            mode: self.mode,
            colors: self.swatches.map(|s| s.color),
        }
    }

    #[must_use]
    pub(crate) fn fallback_subtitle(&self) -> String {
        format!("{} · {} colors", self.mode.label(), SWATCH_COUNT)
    }
}

fn build_harmony(mode: HarmonyMode, a: Oklch, rng: &mut Rng) -> [Rgb; SWATCH_COUNT] {
    let mk = |l: f32, c: f32, h: f32| {
        Oklch {
            l: l.clamp(0.14, 0.96),
            c: c.clamp(0.015, 0.34),
            h: h.rem_euclid(360.0),
        }
        .to_rgb_clamped()
    };
    let (l, c, h) = (a.l, a.c, a.h);
    match mode {
        HarmonyMode::Smart => [
            mk(l, c, h),
            mk((l + 0.04).min(0.76), c * 0.95, h + rng.range(135.0, 165.0)),
            mk(0.80, c * 0.78, h + rng.range(38.0, 68.0)),
            mk(0.24, c * 0.28, h + 12.0),
            mk(0.92, c * 0.14, h - 10.0),
        ],
        HarmonyMode::Analogous => [
            mk(l - 0.12, c * 0.90, h - 42.0),
            mk(l - 0.04, c * 0.96, h - 21.0),
            mk(l, c, h),
            mk(l + 0.07, c * 0.88, h + 21.0),
            mk(l + 0.16, c * 0.72, h + 42.0),
        ],
        HarmonyMode::Complementary => [
            mk(l - 0.16, c * 0.85, h),
            mk(l, c, h),
            mk(l + 0.20, c * 0.45, h),
            mk(l, c, h + 180.0),
            mk(l + 0.14, c * 0.65, h + 180.0),
        ],
        HarmonyMode::Split => [
            mk(l, c, h),
            mk(l - 0.16, c * 0.72, h),
            mk(l + 0.03, c * 0.95, h + 150.0),
            mk(l + 0.05, c * 0.92, h + 210.0),
            mk(0.91, c * 0.18, h + 180.0),
        ],
        HarmonyMode::Triadic => [
            mk(l, c, h),
            mk(l + 0.04, c * 0.92, h + 120.0),
            mk(l - 0.02, c * 0.92, h + 240.0),
            mk(0.25, c * 0.25, h + 240.0),
            mk(0.92, c * 0.16, h + 120.0),
        ],
        HarmonyMode::Tetradic => [
            mk(l, c, h),
            mk(l + 0.06, c * 0.88, h + 90.0),
            mk(l - 0.04, c * 0.94, h + 180.0),
            mk(l + 0.02, c * 0.86, h + 270.0),
            mk(0.24, c * 0.20, h),
        ],
        HarmonyMode::Mono => [
            mk(0.24, c * 0.60, h),
            mk(0.42, c * 0.86, h),
            mk(l.clamp(0.50, 0.68), c, h),
            mk(0.78, c * 0.56, h),
            mk(0.93, c * 0.20, h),
        ],
    }
}

fn generate_palette_name(primary: Rgb, rng: &mut Rng) -> String {
    const MOODS: [&str; 12] = [
        "Velvet", "Solar", "Nordic", "Luminous", "Crisp", "Muted", "Electric", "Pastel", "Quiet",
        "Vivid", "Warm", "Mineral",
    ];
    let mood = MOODS[(rng.next_u64() as usize) % MOODS.len()];
    format!("{mood} {}", color_name(primary))
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}
