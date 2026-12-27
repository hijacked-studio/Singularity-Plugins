//! Shared board-op builders for Palette Studio (swatches, strips, selection styling/extraction).

use singularity_plugin_sdk::{
    BoardOp, CreateElementKind, JsonWriter, SurfacePatch, TextStylePatch, json_array_elements,
    json_extract_bool, json_extract_str, json_extract_str_unescaped, json_extract_u64,
};

use crate::color::{Rgb, color_name};
use crate::harmony::{PaletteState, SWATCH_COUNT};

const SWATCH_W: f32 = 110.0;
const SWATCH_H: f32 = 136.0;
const SWATCH_GAP: f32 = 14.0;

/// Builds a native `color_swatch` `BoardOp` at world coordinates `[x, y]`.
#[must_use]
pub(crate) fn single_swatch_op(color: Rgb, pos: [f32; 2]) -> String {
    let hex = color.to_hex();
    let mut extra = JsonWriter::new();
    extra
        .begin_object()
        .field_bool("world_coords", true)
        .field_str("title", color_name(color))
        .field_str("subtitle", &hex)
        .field_str("color", &hex)
        .end_object();
    BoardOp::create_element(
        CreateElementKind::ColorSwatch.as_wire_str(),
        [pos[0], pos[1], SWATCH_W, SWATCH_H],
        &extra.finish_string(),
    )
}

/// Builds 5 native `color_swatch` ops arranged horizontally at `origin`.
#[must_use]
fn build_swatch_row_ops(palette: &PaletteState, origin: [f32; 2]) -> Vec<String> {
    palette
        .swatches
        .iter()
        .enumerate()
        .map(|(i, s)| {
            single_swatch_op(
                s.color,
                [origin[0] + (i as f32) * (SWATCH_W + SWATCH_GAP), origin[1]],
            )
        })
        .collect()
}

/// Builds a native labeled `frame` enclosing 5 `color_swatch` elements.
#[must_use]
pub(crate) fn build_palette_strip_ops(palette: &PaletteState, origin: [f32; 2]) -> Vec<String> {
    let pad = 20.0;
    let header_h = 34.0;
    let total_w =
        SWATCH_COUNT as f32 * SWATCH_W + (SWATCH_COUNT - 1) as f32 * SWATCH_GAP + pad * 2.0;
    let total_h = SWATCH_H + header_h + pad * 2.0;
    let mut frame_extra = JsonWriter::new();
    frame_extra
        .begin_object()
        .field_bool("world_coords", true)
        .field_str("title", &palette.name)
        .field_str("subtitle", &palette.fallback_subtitle())
        .end_object();
    let mut ops = Vec::with_capacity(SWATCH_COUNT + 1);
    ops.push(BoardOp::create_element(
        CreateElementKind::Frame.as_wire_str(),
        [origin[0], origin[1], total_w, total_h],
        &frame_extra.finish_string(),
    ));
    ops.extend(build_swatch_row_ops(
        palette,
        [origin[0] + pad, origin[1] + pad + header_h],
    ));
    ops
}

/// Produces `update_element` ops painting unlocked selected board items with the active palette.
#[must_use]
pub(crate) fn build_apply_palette_ops(palette: &PaletteState, items_raw: &str) -> Vec<String> {
    let mut ops = Vec::new();
    for (idx, item) in json_array_elements(items_raw).into_iter().enumerate() {
        if json_extract_bool(item, "is_locked") == Some(true) {
            continue;
        }
        let Some(id) = json_extract_u64(item, "element_id") else {
            continue;
        };
        let col = palette.swatches[idx % SWATCH_COUNT].color;
        let hex = col.to_hex();
        let kind = json_extract_str(item, "kind").unwrap_or("");
        let mut fields = JsonWriter::new();
        fields.begin_object();
        if kind == "color_swatch" {
            fields.field_str("color", &hex).field_str("subtitle", &hex);
        } else {
            let surf = SurfacePatch {
                background: Some(&hex),
                border_color: Some(&col.border_color().to_hex()),
                ..SurfacePatch::default()
            };
            let ts = TextStylePatch {
                color: Some(col.best_text_hex()),
                ..TextStylePatch::default()
            };
            fields
                .field_raw("surface", &surf.to_json())
                .field_raw("text_style", &ts.to_json());
        }
        fields.end_object();
        ops.push(BoardOp::update_element(id, &fields.finish_string()));
    }
    ops
}

/// Extracts unique RGB colors from `BoardSelectionSummary[]` items (`color`, `text`, `title`).
#[must_use]
pub(crate) fn extract_colors_from_items(items_raw: &str) -> Vec<Rgb> {
    let mut colors = Vec::new();
    let mut push_unique = |c: Rgb| {
        if !colors.contains(&c) && colors.len() < SWATCH_COUNT {
            colors.push(c);
        }
    };
    for item in json_array_elements(items_raw) {
        if let Some(hex) = json_extract_str_unescaped(item, "color")
            && let Some(c) = Rgb::parse_hex(&hex)
        {
            push_unique(c);
        }
        for key in ["text", "title"] {
            if let Some(s) = json_extract_str_unescaped(item, key) {
                for c in Rgb::extract_hex_tokens(&s) {
                    push_unique(c);
                }
            }
        }
    }
    colors
}
