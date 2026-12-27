//! Curated starter palettes, export formatters, and KV JSON serialization.

use singularity_plugin_sdk::{
    JsonWriter, json_array_elements, json_extract_raw, json_extract_str_unescaped,
};

use crate::color::Rgb;
use crate::harmony::{HarmonyMode, MAX_SAVED_PALETTES, PaletteState, SWATCH_COUNT, SavedPalette};

impl PaletteState {
    #[must_use]
    pub(crate) fn format_hex_list(&self) -> String {
        self.swatches
            .iter()
            .map(|s| s.color.to_hex())
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[must_use]
    pub(crate) fn format_css_vars(&self) -> String {
        let mut out = String::from(":root {\n");
        for (i, s) in self.swatches.iter().enumerate() {
            out.push_str(&format!("  --palette-{}: {};\n", i + 1, s.color.to_hex()));
        }
        out.push('}');
        out
    }

    #[must_use]
    pub(crate) fn format_oklch_css(&self) -> String {
        let mut out = String::from(":root {\n");
        for (i, s) in self.swatches.iter().enumerate() {
            out.push_str(&format!(
                "  --palette-{}: {}; /* {} */\n",
                i + 1,
                s.color.to_oklch().format_css(),
                s.color.to_hex()
            ));
        }
        out.push('}');
        out
    }

    #[must_use]
    pub(crate) fn format_tailwind_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().begin_field_object("palette");
        for (i, s) in self.swatches.iter().enumerate() {
            w.field_str(&format!("{}", (i + 1) * 100), &s.color.to_hex());
        }
        w.end_object().end_object();
        w.finish_string()
    }
}

/// Curated starter palettes shown in the Library drawer.
#[must_use]
pub(crate) fn starter_presets() -> Vec<SavedPalette> {
    let mk = |name: &str, mode: HarmonyMode, hexes: [&str; 5]| SavedPalette {
        name: name.to_owned(),
        mode,
        colors: hexes.map(|h| Rgb::parse_hex(h).unwrap_or(Rgb::new(128, 128, 128))),
    };
    vec![
        mk(
            "Midnight Neon",
            HarmonyMode::Smart,
            ["#7C3AED", "#06B6D4", "#F43F5E", "#10B981", "#0F172A"],
        ),
        mk(
            "Nordic Paper",
            HarmonyMode::Analogous,
            ["#2E3440", "#4C566A", "#88C0D0", "#D8DEE9", "#ECEFF4"],
        ),
        mk(
            "Terracotta Sun",
            HarmonyMode::Split,
            ["#C2410C", "#EA580C", "#FBBF24", "#0F766E", "#FEF3C7"],
        ),
        mk(
            "Synthwave Dusk",
            HarmonyMode::Triadic,
            ["#A855F7", "#EC4899", "#F97316", "#38BDF8", "#1E1B4B"],
        ),
        mk(
            "Matcha Forest",
            HarmonyMode::Mono,
            ["#14532D", "#15803D", "#4ADE80", "#BBF7D0", "#F0FDF4"],
        ),
        mk(
            "Bauhaus Pop",
            HarmonyMode::Tetradic,
            ["#DC2626", "#2563EB", "#FACC15", "#171717", "#F5F5F4"],
        ),
    ]
}

#[must_use]
pub(crate) fn serialize_saved_palettes(list: &[SavedPalette]) -> String {
    let mut w = JsonWriter::new();
    w.begin_array();
    for p in list.iter().take(MAX_SAVED_PALETTES) {
        w.begin_object()
            .field_str("name", &p.name)
            .field_str("mode", p.mode.slug())
            .begin_field_array("colors");
        for c in &p.colors {
            w.val_str(&c.to_hex());
        }
        w.end_array().end_object();
    }
    w.end_array();
    w.finish_string()
}

#[must_use]
pub(crate) fn parse_saved_palettes(raw: &str) -> Vec<SavedPalette> {
    let mut out = Vec::new();
    for elem in json_array_elements(raw)
        .into_iter()
        .take(MAX_SAVED_PALETTES)
    {
        let name = json_extract_str_unescaped(elem, "name").unwrap_or_else(|| "Saved".to_owned());
        let mode = json_extract_str_unescaped(elem, "mode")
            .map_or(HarmonyMode::Smart, |m| HarmonyMode::from_slug(&m));
        let mut colors = [Rgb::new(99, 102, 241); SWATCH_COUNT];
        if let Some(arr) = json_extract_raw(elem, "colors") {
            for (i, tok) in json_array_elements(arr)
                .into_iter()
                .take(SWATCH_COUNT)
                .enumerate()
            {
                if let Some(rgb) = Rgb::parse_hex(tok.trim().trim_matches('"')) {
                    colors[i] = rgb;
                }
            }
        }
        out.push(SavedPalette { name, mode, colors });
    }
    out
}
