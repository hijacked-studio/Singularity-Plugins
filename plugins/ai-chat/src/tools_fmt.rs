//! Compact JSON response formatters for Singularity board/selection/workspace host replies.

use singularity_plugin_sdk::JsonWriter;

use crate::json_dom::{JsonValue, parse_json};
use crate::model::{BoardContext, SelectionItemSummary};

/// Formats a `board_snapshot` reply into a compact LLM JSON result and updates [`BoardContext`].
pub(crate) fn format_board_snapshot(raw: &str, ctx: &mut BoardContext) -> (String, String) {
    let Some(root) = parse_json(raw) else {
        return (
            r#"{"ok":false,"error":"invalid board snapshot"}"#.to_owned(),
            "Board read failed".to_owned(),
        );
    };
    ctx.board_id = root
        .get("board_id")
        .and_then(JsonValue::as_str)
        .unwrap_or("")
        .to_owned();
    ctx.board_title = root
        .get("board_title")
        .and_then(JsonValue::as_str)
        .unwrap_or("Board")
        .to_owned();
    ctx.viewport = root.get("viewport").map(|vp| {
        [
            vp.get("x").and_then(JsonValue::as_f32).unwrap_or(0.0),
            vp.get("y").and_then(JsonValue::as_f32).unwrap_or(0.0),
            vp.get("zoom").and_then(JsonValue::as_f32).unwrap_or(1.0),
            vp.get("width").and_then(JsonValue::as_f32).unwrap_or(800.0),
            vp.get("height")
                .and_then(JsonValue::as_f32)
                .unwrap_or(600.0),
        ]
    });
    let items = root.get("items").and_then(JsonValue::as_arr).unwrap_or(&[]);
    ctx.item_count = items.len();
    ctx.compact_lines.clear();
    let mut w = JsonWriter::with_capacity(512);
    w.begin_object()
        .field_str("board_title", &ctx.board_title)
        .field_u64("item_count", items.len() as u64);
    if let Some([x, y, z, vw, vh]) = ctx.viewport {
        w.begin_field_object("viewport")
            .field_f32("center_x", x + vw * 0.5)
            .field_f32("center_y", y + vh * 0.5)
            .field_f32("zoom", z)
            .end_object();
    }
    write_board_items(&mut w, items, &mut ctx.compact_lines);
    write_board_connectors_and_layers(&mut w, &root);
    w.end_object();
    (
        w.finish_string(),
        format!("Read board ({} items)", items.len()),
    )
}

fn write_board_items(w: &mut JsonWriter, items: &[JsonValue], compact_lines: &mut Vec<String>) {
    w.begin_field_array("items");
    for item in items.iter().take(120) {
        let id = item
            .get("element_id")
            .and_then(JsonValue::as_u64_id)
            .unwrap_or(0);
        let kind = item
            .get("kind")
            .and_then(JsonValue::as_str)
            .unwrap_or("element");
        let text = truncate(
            item.get("title")
                .or_else(|| item.get("text"))
                .and_then(JsonValue::as_str)
                .unwrap_or(""),
            60,
        );
        let (x, y, iw, ih) = rect_of(item);
        if compact_lines.len() < 30 {
            compact_lines.push(format!(
                "- id={id} {kind} \"{text}\" ({x:.0},{y:.0} {iw:.0}x{ih:.0})"
            ));
        }
        w.begin_object()
            .field_u64("id", id)
            .field_str("kind", kind)
            .field_str("text", &text)
            .field_f32("x", x)
            .field_f32("y", y)
            .field_f32("w", iw)
            .field_f32("h", ih);
        if let Some(lid) = item.get("layer_id").and_then(JsonValue::as_u64_id) {
            w.field_u64("layer_id", lid);
        }
        w.end_object();
    }
    w.end_array();
}

fn write_board_connectors_and_layers(w: &mut JsonWriter, root: &JsonValue) {
    if let Some(conns) = root.get("connectors").and_then(JsonValue::as_arr) {
        w.begin_field_array("connectors");
        for c in conns.iter().take(80) {
            w.begin_object()
                .field_u64(
                    "id",
                    c.get("connector_id")
                        .and_then(JsonValue::as_u64_id)
                        .unwrap_or(0),
                )
                .field_u64(
                    "from",
                    c.get("from_element_id")
                        .and_then(JsonValue::as_u64_id)
                        .unwrap_or(0),
                )
                .field_u64(
                    "to",
                    c.get("to_element_id")
                        .and_then(JsonValue::as_u64_id)
                        .unwrap_or(0),
                )
                .field_str(
                    "label",
                    c.get("label").and_then(JsonValue::as_str).unwrap_or(""),
                )
                .end_object();
        }
        w.end_array();
    }
    if let Some(layers) = root.get("layers").and_then(JsonValue::as_arr) {
        w.begin_field_array("layers");
        for l in layers.iter().take(40) {
            w.begin_object()
                .field_u64(
                    "id",
                    l.get("layer_id")
                        .and_then(JsonValue::as_u64_id)
                        .unwrap_or(0),
                )
                .field_str(
                    "name",
                    l.get("name").and_then(JsonValue::as_str).unwrap_or(""),
                )
                .field_bool(
                    "visible",
                    l.get("visible")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(true),
                )
                .field_bool(
                    "locked",
                    l.get("locked")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(false),
                )
                .end_object();
        }
        w.end_array();
    }
}

pub(crate) fn format_selection_snapshot(raw: &str) -> (Vec<SelectionItemSummary>, String, String) {
    let items = parse_json(raw)
        .and_then(|v| {
            v.get("items")
                .and_then(JsonValue::as_arr)
                .map(<[JsonValue]>::to_vec)
        })
        .unwrap_or_default();
    let summaries = parse_selection_items(&items);
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_u64("count", summaries.len() as u64)
        .begin_field_array("items");
    for s in &summaries {
        w.begin_object()
            .field_u64("id", s.id)
            .field_str("kind", &s.kind)
            .field_str("text", &s.label)
            .field_f32("x", s.rect[0])
            .field_f32("y", s.rect[1])
            .field_f32("w", s.rect[2])
            .field_f32("h", s.rect[3])
            .end_object();
    }
    w.end_array().end_object();
    let msg = format!("Read selection ({})", summaries.len());
    (summaries, w.finish_string(), msg)
}

pub(crate) fn parse_selection_items(items: &[JsonValue]) -> Vec<SelectionItemSummary> {
    items
        .iter()
        .take(32)
        .map(|it| SelectionItemSummary {
            id: it
                .get("element_id")
                .and_then(JsonValue::as_u64_id)
                .unwrap_or(0),
            kind: it
                .get("kind")
                .and_then(JsonValue::as_str)
                .unwrap_or("element")
                .to_owned(),
            label: truncate(
                it.get("title")
                    .or_else(|| it.get("text"))
                    .and_then(JsonValue::as_str)
                    .unwrap_or(""),
                48,
            ),
            rect: {
                let (x, y, w, h) = rect_of(it);
                [x, y, w, h]
            },
        })
        .collect()
}

pub(crate) fn format_workspace_snapshot(raw: &str) -> (String, String) {
    let Some(root) = parse_json(raw) else {
        return (
            r#"{"ok":false,"error":"invalid workspace snapshot"}"#.to_owned(),
            "Search failed".to_owned(),
        );
    };
    let boards = root
        .get("boards")
        .and_then(JsonValue::as_arr)
        .unwrap_or(&[]);
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_u64("board_count", boards.len() as u64)
        .begin_field_array("boards");
    for b in boards.iter().take(24) {
        w.begin_object()
            .field_str(
                "board_id",
                b.get("board_id").and_then(JsonValue::as_str).unwrap_or(""),
            )
            .field_str(
                "title",
                b.get("board_title")
                    .and_then(JsonValue::as_str)
                    .unwrap_or(""),
            )
            .field_u64(
                "elements",
                b.get("element_count")
                    .and_then(JsonValue::as_u64_id)
                    .unwrap_or(0),
            )
            .end_object();
    }
    w.end_array().end_object();
    (
        w.finish_string(),
        format!("Found {} board(s)", boards.len()),
    )
}

pub(crate) fn format_board_ops_result(
    raw: &str,
    fallback_label: &str,
) -> (bool, String, String, Vec<u64>) {
    let Some(root) = parse_json(raw) else {
        return (
            false,
            r#"{"ok":false,"error":"invalid board_ops_result"}"#.to_owned(),
            "Board update failed".to_owned(),
            Vec::new(),
        );
    };
    let ok = root.get("ok").and_then(JsonValue::as_bool).unwrap_or(false);
    let created: Vec<u64> = root
        .get("created_ids")
        .and_then(JsonValue::as_arr)
        .map(|a| a.iter().filter_map(JsonValue::as_u64_id).collect())
        .unwrap_or_default();
    let mut w = JsonWriter::new();
    w.begin_object().field_bool("ok", ok);
    if !created.is_empty() {
        w.begin_field_array("created_ids");
        for id in &created {
            w.val_u64(*id);
        }
        w.end_array();
    }
    if let Some(err) = root.get("error").and_then(JsonValue::as_str) {
        w.field_str("error", err);
    }
    w.end_object();
    let summary = if ok && !created.is_empty() {
        format!("Created {} element(s)", created.len())
    } else if ok {
        fallback_label.to_owned()
    } else {
        "Board edit failed".to_owned()
    };
    (ok, w.finish_string(), summary, created)
}

fn rect_of(item: &JsonValue) -> (f32, f32, f32, f32) {
    (
        item.get("x").and_then(JsonValue::as_f32).unwrap_or(0.0),
        item.get("y").and_then(JsonValue::as_f32).unwrap_or(0.0),
        item.get("w").and_then(JsonValue::as_f32).unwrap_or(0.0),
        item.get("h").and_then(JsonValue::as_f32).unwrap_or(0.0),
    )
}

pub(crate) fn truncate(s: &str, max_chars: usize) -> String {
    let clean: String = s
        .chars()
        .map(|c| if c == '\n' { ' ' } else { c })
        .take(max_chars)
        .collect();
    if s.chars().count() > max_chars {
        format!("{clean}…")
    } else {
        clean
    }
}
