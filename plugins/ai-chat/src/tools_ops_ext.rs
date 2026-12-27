//! Connector/layer `PluginBoardOp` builders and shared style/field serialization helpers.

use singularity_plugin_sdk::{
    BoardOp, ConnectElementsSpec, JsonWriter, SHAPE_KINDS, SurfacePatch, TextStylePatch,
};

use crate::json_dom::JsonValue;

pub(crate) const MAX_BATCH_OPS: usize = 128;

pub(crate) fn build_manage_connectors_ops(
    args: &JsonValue,
) -> Result<(String, Vec<String>), String> {
    let arr = args
        .get("ops")
        .and_then(JsonValue::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "ops must be a non-empty array".to_owned())?;
    let mut ops = Vec::with_capacity(arr.len());
    for entry in arr.iter().take(MAX_BATCH_OPS) {
        let action = entry
            .get("action")
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        match action {
            "create" => {
                let from_id = entry
                    .get("from_element_id")
                    .and_then(JsonValue::as_u64_id)
                    .ok_or_else(|| "connector create requires from_element_id".to_owned())?;
                let to_id = entry
                    .get("to_element_id")
                    .and_then(JsonValue::as_u64_id)
                    .ok_or_else(|| "connector create requires to_element_id".to_owned())?;
                ops.push(BoardOp::connect_elements(&ConnectElementsSpec {
                    from_element_id: from_id,
                    to_element_id: to_id,
                    from_side: entry.get("from_side").and_then(JsonValue::as_str),
                    to_side: entry.get("to_side").and_then(JsonValue::as_str),
                    from_port: None,
                    to_port: None,
                    label: entry.get("label").and_then(JsonValue::as_str),
                }));
            }
            "update" => {
                let cid = entry
                    .get("connector_id")
                    .and_then(JsonValue::as_u64_id)
                    .ok_or_else(|| "connector update requires connector_id".to_owned())?;
                let lbl = entry.get("label").map(JsonValue::as_str);
                ops.push(BoardOp::update_connector(
                    cid,
                    entry.get("from_element_id").and_then(JsonValue::as_u64_id),
                    entry.get("to_element_id").and_then(JsonValue::as_u64_id),
                    lbl,
                ));
            }
            "delete" => {
                let cid = entry
                    .get("connector_id")
                    .and_then(JsonValue::as_u64_id)
                    .ok_or_else(|| "connector delete requires connector_id".to_owned())?;
                ops.push(BoardOp::delete_connector(cid));
            }
            _ => return Err(format!("unknown connector action '{action}'")),
        }
    }
    let label = args
        .get("undo_label")
        .and_then(JsonValue::as_str)
        .unwrap_or("AI: Update connectors")
        .to_owned();
    Ok((label, ops))
}

pub(crate) fn build_manage_layers_ops(args: &JsonValue) -> Result<(String, Vec<String>), String> {
    let arr = args
        .get("ops")
        .and_then(JsonValue::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "ops must be a non-empty array".to_owned())?;
    let mut ops = Vec::with_capacity(arr.len());
    for entry in arr.iter().take(MAX_BATCH_OPS) {
        let action = entry
            .get("action")
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        ops.push(build_single_layer_op(action, entry)?);
    }
    let label = args
        .get("undo_label")
        .and_then(JsonValue::as_str)
        .unwrap_or("AI: Manage layers")
        .to_owned();
    Ok((label, ops))
}

fn build_single_layer_op(action: &str, entry: &JsonValue) -> Result<String, String> {
    match action {
        "create" => {
            let name = entry
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or("Layer");
            Ok(BoardOp::manage_layer_create(name))
        }
        "rename" => {
            let lid = entry
                .get("layer_id")
                .and_then(JsonValue::as_u64_id)
                .ok_or_else(|| "layer rename requires layer_id".to_owned())?;
            let name = entry
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or("Layer");
            Ok(BoardOp::manage_layer_rename(lid, name))
        }
        "set_visible" => {
            let lid = entry
                .get("layer_id")
                .and_then(JsonValue::as_u64_id)
                .ok_or_else(|| "set_visible requires layer_id".to_owned())?;
            let vis = entry
                .get("visible")
                .and_then(JsonValue::as_bool)
                .unwrap_or(true);
            Ok(BoardOp::manage_layer_set_visible(lid, vis))
        }
        "set_locked" => {
            let lid = entry
                .get("layer_id")
                .and_then(JsonValue::as_u64_id)
                .ok_or_else(|| "set_locked requires layer_id".to_owned())?;
            let locked = entry
                .get("locked")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            Ok(BoardOp::manage_layer_set_locked(lid, locked))
        }
        "reorder" => {
            let lid = entry
                .get("layer_id")
                .and_then(JsonValue::as_u64_id)
                .ok_or_else(|| "reorder requires layer_id".to_owned())?;
            let idx = entry
                .get("index")
                .and_then(JsonValue::as_u64_id)
                .unwrap_or(0) as usize;
            Ok(BoardOp::manage_layer_reorder(lid, idx))
        }
        _ => Err(format!("unknown layer action '{action}'")),
    }
}

pub(crate) fn extract_id_list(args: &JsonValue, key: &str) -> Result<Vec<u64>, String> {
    let arr = args
        .get(key)
        .and_then(JsonValue::as_arr)
        .ok_or_else(|| format!("{key} must be an array"))?;
    Ok(arr
        .iter()
        .take(256)
        .filter_map(JsonValue::as_u64_id)
        .collect())
}

pub(crate) fn write_common_extra_fields(
    w: &mut JsonWriter,
    v: &JsonValue,
    surface_json: Option<&str>,
    text_style_json: Option<&str>,
) {
    for k in ["title", "subtitle", "content", "color"] {
        if let Some(s) = v.get(k).and_then(JsonValue::as_str) {
            w.field_str(k, s);
        }
    }
    if let Some(ar) = v.get("asset_ref").and_then(JsonValue::as_str)
        && (ar.starts_with("blob://") || ar.starts_with("gdrive://"))
    {
        w.field_str("asset_ref", ar);
    }
    if let Some(items) = v.get("items").and_then(JsonValue::as_arr) {
        w.begin_field_array("items");
        for it in items.iter().take(256) {
            if let Some(c) = it.get("content").and_then(JsonValue::as_str) {
                w.begin_object().field_str("content", c).field_bool(
                    "completed",
                    it.get("completed")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(false),
                );
                w.end_object();
            }
        }
        w.end_array();
    }
    if let Some(cols) = v.get("columns").and_then(JsonValue::as_arr) {
        w.begin_field_array("columns");
        for c in cols.iter().take(64).filter_map(JsonValue::as_str) {
            w.val_str(c);
        }
        w.end_array();
    }
    if let Some(rows) = v.get("rows").and_then(JsonValue::as_arr) {
        w.begin_field_array("rows");
        for r in rows.iter().take(64) {
            if let Some(cells) = r.as_arr() {
                w.begin_array();
                for cell in cells.iter().take(64).filter_map(JsonValue::as_str) {
                    w.val_str(cell);
                }
                w.end_array();
            }
        }
        w.end_array();
    }
    if let Some(s) = surface_json {
        w.field_raw("surface", s);
    }
    if let Some(ts) = text_style_json {
        w.field_raw("text_style", ts);
    }
}

pub(crate) fn build_surface_patch_json(v: &JsonValue) -> Option<String> {
    let sp = SurfacePatch {
        background: v.get("background").and_then(JsonValue::as_str),
        border_color: v.get("border_color").and_then(JsonValue::as_str),
        corner_radius: v
            .get("corner_radius")
            .and_then(JsonValue::as_f32)
            .map(|x| x.clamp(0.0, 200.0)),
        opacity: v
            .get("opacity")
            .and_then(JsonValue::as_f32)
            .map(|x| x.clamp(0.0, 1.0)),
        ..SurfacePatch::default()
    };
    (sp.background.is_some()
        || sp.border_color.is_some()
        || sp.corner_radius.is_some()
        || sp.opacity.is_some())
    .then(|| sp.to_json())
}

pub(crate) fn build_text_style_json(v: &JsonValue) -> Option<String> {
    let fs = v
        .get("font_size")
        .and_then(JsonValue::as_f32)
        .map(|x| x.clamp(6.0, 256.0));
    fs.map(|font_size| {
        TextStylePatch {
            font_size: Some(font_size),
            ..TextStylePatch::default()
        }
        .to_json()
    })
}

pub(crate) fn normalize_shape_kind(raw: Option<&str>) -> &'static str {
    let slug = raw
        .unwrap_or("rounded_rectangle")
        .trim()
        .to_ascii_lowercase();
    SHAPE_KINDS
        .iter()
        .copied()
        .find(|&k| k == slug)
        .unwrap_or("rounded_rectangle")
}

pub(crate) fn dim(v: &JsonValue, key: &str, fallback: f32, min: f32) -> f32 {
    v.get(key)
        .and_then(JsonValue::as_f32)
        .unwrap_or(fallback)
        .clamp(min, 4096.0)
}
