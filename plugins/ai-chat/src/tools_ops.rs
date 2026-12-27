//! Converts validated LLM JSON create/update/delete args into `PluginBoardOp` strings.

use singularity_plugin_sdk::{
    BoardOp, ConnectorStyleOpts, CreateElementKind, CreateStyleOpts, JsonWriter,
    MarkdownNoteCardSpec, MindmapBranchSpec, UrlCardCreateSpec,
};

use crate::json_dom::JsonValue;
use crate::tools_ops_ext::{
    MAX_BATCH_OPS, build_surface_patch_json, build_text_style_json, dim, normalize_shape_kind,
    write_common_extra_fields,
};

pub(crate) use crate::tools_ops_ext::{
    build_manage_connectors_ops, build_manage_layers_ops, extract_id_list,
};

pub(crate) struct CreateElementsBatch {
    pub(crate) label: String,
    pub(crate) ops: Vec<String>,
    pub(crate) select_after: bool,
}

pub(crate) fn build_create_elements_ops(
    args: &JsonValue,
    viewport_center: [f32; 2],
) -> Result<CreateElementsBatch, String> {
    let elements = args
        .get("elements")
        .and_then(JsonValue::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "elements must be a non-empty array".to_owned())?;
    let label = args
        .get("undo_label")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.trim().is_empty())
        .map_or_else(
            || format!("AI: Create {} element(s)", elements.len()),
            str::to_owned,
        );
    let select_after = args
        .get("select_created")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    let cols = ((elements.len() as f32).sqrt().ceil() as usize).max(1);
    let mut ops = Vec::with_capacity(elements.len());
    for (idx, elem) in elements.iter().take(MAX_BATCH_OPS).enumerate() {
        let col = (idx % cols) as f32;
        let row = (idx / cols) as f32;
        let default_xy = [
            viewport_center[0] - 220.0 + col * 240.0,
            viewport_center[1] - 120.0 + row * 170.0,
        ];
        ops.push(build_single_create(elem, default_xy)?);
    }
    append_created_connections(args, ops.len(), &mut ops)?;
    Ok(CreateElementsBatch {
        label,
        ops,
        select_after,
    })
}

fn append_created_connections(
    args: &JsonValue,
    elem_count: usize,
    ops: &mut Vec<String>,
) -> Result<(), String> {
    let Some(conns) = args.get("connections").and_then(JsonValue::as_arr) else {
        return Ok(());
    };
    for c in conns {
        if ops.len() >= MAX_BATCH_OPS {
            break;
        }
        let from = c
            .get("from_index")
            .and_then(JsonValue::as_u64_id)
            .ok_or_else(|| "connection missing from_index".to_owned())? as usize;
        let to = c
            .get("to_index")
            .and_then(JsonValue::as_u64_id)
            .ok_or_else(|| "connection missing to_index".to_owned())? as usize;
        if from >= elem_count || to >= elem_count {
            return Err(format!(
                "connection index out of range ({from} -> {to}, elements={elem_count})"
            ));
        }
        let style = ConnectorStyleOpts {
            color: c.get("color").and_then(JsonValue::as_str),
            line_style: c.get("line_style").and_then(JsonValue::as_str),
            arrow_end: c.get("arrow_end").and_then(JsonValue::as_str),
        };
        ops.push(BoardOp::connect_created_styled(
            from,
            to,
            c.get("label").and_then(JsonValue::as_str),
            &style,
        ));
    }
    Ok(())
}

fn build_single_create(elem: &JsonValue, default_xy: [f32; 2]) -> Result<String, String> {
    let kind = elem
        .get("kind")
        .and_then(JsonValue::as_str)
        .unwrap_or("sticky_note")
        .trim()
        .to_ascii_lowercase();
    let x = elem
        .get("x")
        .and_then(JsonValue::as_f32)
        .unwrap_or(default_xy[0]);
    let y = elem
        .get("y")
        .and_then(JsonValue::as_f32)
        .unwrap_or(default_xy[1]);
    let surface = build_surface_patch_json(elem);
    let text_style = build_text_style_json(elem);
    let opts = CreateStyleOpts {
        world_coords: true,
        surface_json: surface.as_deref(),
        text_style_json: text_style.as_deref(),
    };
    let text = elem
        .get("text")
        .or_else(|| elem.get("content"))
        .or_else(|| elem.get("title"))
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    match kind.as_str() {
        "sticky_note" | "sticky" | "note" => {
            Ok(BoardOp::create_sticky_note_styled(text, [x, y], &opts))
        }
        "text_card" | "text" => {
            let rect = [
                x,
                y,
                dim(elem, "w", 240.0, 48.0),
                dim(elem, "h", 120.0, 48.0),
            ];
            let fs = elem
                .get("font_size")
                .and_then(JsonValue::as_f32)
                .map(|v| v.clamp(8.0, 144.0));
            Ok(BoardOp::create_text_card_styled(text, rect, fs, &opts))
        }
        "shape_card" | "shape" => {
            let sk = normalize_shape_kind(elem.get("shape_kind").and_then(JsonValue::as_str));
            let rect = [
                x,
                y,
                dim(elem, "w", 180.0, 48.0),
                dim(elem, "h", 100.0, 48.0),
            ];
            Ok(BoardOp::create_shape_card_styled(sk, text, rect, &opts))
        }
        "markdown_note" | "markdown" => Ok(build_markdown_create(elem, [x, y])),
        "url_card" | "url" => build_url_create(elem, [x, y]),
        other => build_native_create(other, elem, [x, y], &opts),
    }
}

fn build_markdown_create(elem: &JsonValue, xy: [f32; 2]) -> String {
    let title = elem
        .get("title")
        .and_then(JsonValue::as_str)
        .unwrap_or("Note");
    let markdown = elem
        .get("content")
        .or_else(|| elem.get("text"))
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    BoardOp::create_markdown_note_card(&MarkdownNoteCardSpec {
        title,
        markdown,
        vault_path: None,
        offset: xy,
        pos: Some(xy),
    })
}

fn build_url_create(elem: &JsonValue, xy: [f32; 2]) -> Result<String, String> {
    let url = elem
        .get("url")
        .and_then(JsonValue::as_str)
        .filter(|u| !u.trim().is_empty())
        .ok_or_else(|| "url_card requires non-empty url".to_owned())?;
    let title = elem.get("title").and_then(JsonValue::as_str).unwrap_or(url);
    let description = elem
        .get("subtitle")
        .or_else(|| elem.get("content"))
        .and_then(JsonValue::as_str);
    Ok(BoardOp::create_url_card(&UrlCardCreateSpec {
        url,
        title,
        description,
        pos: xy,
        size: Some([dim(elem, "w", 260.0, 48.0), dim(elem, "h", 140.0, 48.0)]),
    }))
}

fn build_native_create(
    kind: &str,
    elem: &JsonValue,
    xy: [f32; 2],
    opts: &CreateStyleOpts<'_>,
) -> Result<String, String> {
    let ck = match kind {
        "frame" => CreateElementKind::Frame,
        "checklist" => CreateElementKind::Checklist,
        "kanban" => CreateElementKind::Kanban,
        "table" => CreateElementKind::Table,
        "doc" => CreateElementKind::Doc,
        "color_swatch" => CreateElementKind::ColorSwatch,
        "image" => CreateElementKind::Image,
        "audio" => CreateElementKind::Audio,
        _ => return Err(format!("unsupported element kind '{kind}'")),
    };
    let (dw, dh) = match ck {
        CreateElementKind::Frame => (480.0, 320.0),
        CreateElementKind::Kanban => (520.0, 320.0),
        CreateElementKind::Table => (420.0, 220.0),
        CreateElementKind::ColorSwatch => (120.0, 120.0),
        CreateElementKind::Image => (360.0, 360.0),
        CreateElementKind::Audio => (320.0, 110.0),
        _ => (260.0, 200.0),
    };
    let rect = [
        xy[0],
        xy[1],
        dim(elem, "w", dw, 16.0),
        dim(elem, "h", dh, 16.0),
    ];
    let mut w = JsonWriter::new();
    w.begin_object().field_bool("world_coords", true);
    write_common_extra_fields(&mut w, elem, opts.surface_json, opts.text_style_json);
    w.end_object();
    Ok(BoardOp::create_element(
        ck.as_wire_str(),
        rect,
        &w.finish_string(),
    ))
}

pub(crate) fn build_mindmap_op(args: &JsonValue) -> Result<(String, Vec<String>), String> {
    let root_title = args
        .get("root_title")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "create_mindmap requires root_title".to_owned())?;
    let branches_arr = args
        .get("branches")
        .and_then(JsonValue::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "create_mindmap requires non-empty branches".to_owned())?;
    let mut owned_children: Vec<Vec<&str>> = Vec::with_capacity(branches_arr.len());
    let mut specs: Vec<MindmapBranchSpec<'_>> = Vec::with_capacity(branches_arr.len());
    for b in branches_arr.iter().take(24) {
        let title = b
            .get("title")
            .and_then(JsonValue::as_str)
            .unwrap_or("Branch");
        let ch: Vec<&str> = b
            .get("children")
            .and_then(JsonValue::as_arr)
            .map(|arr| arr.iter().take(16).filter_map(JsonValue::as_str).collect())
            .unwrap_or_default();
        owned_children.push(ch);
        specs.push(MindmapBranchSpec {
            title,
            children: &[],
        });
    }
    for (spec, children) in specs.iter_mut().zip(owned_children.iter()) {
        spec.children = children.as_slice();
    }
    Ok((
        format!("AI: Mind map \"{root_title}\""),
        vec![BoardOp::create_mindmap_tree(root_title, &specs)],
    ))
}

pub(crate) fn build_update_elements_ops(args: &JsonValue) -> Result<(String, Vec<String>), String> {
    let updates = args
        .get("updates")
        .and_then(JsonValue::as_arr)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "updates must be a non-empty array".to_owned())?;
    let mut ops = Vec::with_capacity(updates.len());
    for u in updates.iter().take(MAX_BATCH_OPS) {
        let eid = u
            .get("element_id")
            .and_then(JsonValue::as_u64_id)
            .ok_or_else(|| "update entry missing element_id".to_owned())?;
        let surface = build_surface_patch_json(u);
        let text_style = build_text_style_json(u);
        let mut w = JsonWriter::new();
        w.begin_object();
        for (k, min, max) in [
            ("x", -100_000.0, 100_000.0),
            ("y", -100_000.0, 100_000.0),
            ("w", 16.0, 8192.0),
            ("h", 16.0, 8192.0),
            ("rotation_deg", -3600.0, 3600.0),
        ] {
            if let Some(v) = u.get(k).and_then(JsonValue::as_f32) {
                w.field_f32(k, v.clamp(min, max));
            }
        }
        if let Some(b) = u.get("locked").and_then(JsonValue::as_bool) {
            w.field_bool("locked", b);
        }
        if let Some(lid) = u.get("layer_id").and_then(JsonValue::as_u64_id) {
            w.field_u64("layer_id", lid);
        }
        if let Some(sk) = u.get("shape_kind").and_then(JsonValue::as_str) {
            w.field_str("shape_kind", normalize_shape_kind(Some(sk)));
        }
        if let Some(url) = u.get("url").and_then(JsonValue::as_str) {
            w.field_str("url", url);
        }
        write_common_extra_fields(&mut w, u, surface.as_deref(), text_style.as_deref());
        w.end_object();
        ops.push(BoardOp::update_element(eid, &w.finish_string()));
    }
    let label = args
        .get("undo_label")
        .and_then(JsonValue::as_str)
        .map_or_else(
            || format!("AI: Update {} element(s)", ops.len()),
            str::to_owned,
        );
    Ok((label, ops))
}

pub(crate) fn build_delete_elements_ops(args: &JsonValue) -> Result<(String, Vec<String>), String> {
    let ids = extract_id_list(args, "element_ids")?;
    if ids.is_empty() {
        return Err("element_ids must not be empty".to_owned());
    }
    let label = args
        .get("undo_label")
        .and_then(JsonValue::as_str)
        .map_or_else(
            || format!("AI: Delete {} element(s)", ids.len()),
            str::to_owned,
        );
    Ok((label, vec![BoardOp::delete_elements(&ids)]))
}
