//! Declarative board actions and CSS tokens exporter.

use singularity_plugin_sdk::{
    JsonWriter, json_array_elements, json_extract_f32, json_extract_raw, json_extract_str,
    json_extract_str_unescaped,
};

use crate::board_ops::{
    build_apply_palette_ops, build_palette_strip_ops, extract_colors_from_items,
};
use crate::color::{Rgb, color_name};
use crate::hud::HudState;

/// Handles `on_action_triggered` for toolbar, context menu, and Command Palette actions.
pub(crate) fn handle_action_triggered(hud: &mut HudState, req_json: &[u8]) -> Vec<u8> {
    let raw = std::str::from_utf8(req_json).unwrap_or("{}");
    let action_id = json_extract_str(raw, "action_id").unwrap_or("");
    let items_raw = json_extract_raw(raw, "selected_elements").unwrap_or("[]");
    let world_pos = event_world_pos(raw);

    match action_id {
        "apply-palette" => {
            let ops = build_apply_palette_ops(&hud.palette, items_raw);
            if ops.is_empty() {
                return write_action_outcome("", &[], None, "Select unlocked elements first");
            }
            write_action_outcome(
                "Apply Active Palette",
                &ops,
                None,
                &format!("Applied palette to {} element(s)", ops.len()),
            )
        }
        "extract-palette" => {
            let found = extract_colors_from_items(items_raw);
            if found.is_empty() {
                return write_action_outcome(
                    "",
                    &[],
                    None,
                    "No hex or swatch colors found in selection",
                );
            }
            let seed = hud.next_seed();
            hud.palette.seed_from_colors(&found, seed);
            hud.sync_hex_input();
            write_action_outcome(
                "",
                &[],
                Some("main"),
                &format!("Sampled {} color(s) from selection", found.len()),
            )
        }
        "insert-palette-strip" => {
            let ops = build_palette_strip_ops(&hud.palette, world_pos);
            write_action_outcome(
                "Insert Palette Swatch Strip",
                &ops,
                None,
                "Inserted palette strip",
            )
        }
        _ => br#"{"handled":false}"#.to_vec(),
    }
}

/// Handles `on_export_board` for `exporter_id = "css-tokens"`.
#[must_use]
pub(crate) fn handle_export_board(hud: &HudState, req_json: &[u8]) -> Vec<u8> {
    let raw = std::str::from_utf8(req_json).unwrap_or("{}");
    let mut colors = Vec::new();
    if let Some(elems) = json_extract_raw(raw, "elements") {
        for el in json_array_elements(elems) {
            for key in ["title", "text"] {
                if let Some(txt) = json_extract_str_unescaped(el, key) {
                    for c in Rgb::extract_hex_tokens(&txt) {
                        if !colors.contains(&c) {
                            colors.push(c);
                        }
                    }
                }
            }
        }
    }
    if colors.is_empty() {
        colors.extend(hud.palette.swatches.iter().map(|s| s.color));
    }
    let title =
        json_extract_str_unescaped(raw, "board_title").unwrap_or_else(|| "board".to_owned());
    let mut css = format!("/* Palette CSS tokens exported from {title} */\n:root {{\n");
    for (i, &c) in colors.iter().enumerate() {
        css.push_str(&format!(
            "  --color-{}: {}; /* {} · {} */\n",
            i + 1,
            c.to_hex(),
            color_name(c),
            c.to_oklch().format_css()
        ));
    }
    css.push_str("}\n");

    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("ok", true)
        .field_str("filename", "palette-tokens.css")
        .field_str("mime_type", "text/css")
        .field_str("content_utf8", &css)
        .end_object();
    w.finish_bytes()
}

fn event_world_pos(raw: &str) -> [f32; 2] {
    let x = json_extract_f32(raw, "world_x").unwrap_or(0.0);
    let y = json_extract_f32(raw, "world_y").unwrap_or(0.0);
    [
        if x.is_finite() { x } else { 0.0 },
        if y.is_finite() { y } else { 0.0 },
    ]
}

fn write_action_outcome(
    undo_label: &str,
    ops: &[String],
    open_panel: Option<&str>,
    notice: &str,
) -> Vec<u8> {
    let mut w = JsonWriter::new();
    w.begin_object().field_bool("handled", true);
    if !ops.is_empty() {
        w.field_str("undo_label", undo_label)
            .begin_field_array("ops");
        for op in ops {
            w.val_raw(op);
        }
        w.end_array();
    }
    if let Some(pid) = open_panel {
        w.field_str("open_panel_id", pid);
    }
    w.field_str("notice", notice).end_object();
    w.finish_bytes()
}
