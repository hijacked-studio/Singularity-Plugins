//! Tool execution dispatcher (host reply formatters live in `tools_fmt`).

use singularity_plugin_sdk::{BoardOp, HostRequest, JsonWriter};

use crate::json_dom::{JsonValue, parse_json};
use crate::model::ToolCall;
use crate::tools_fmt::truncate;
use crate::tools_ops::{
    build_create_elements_ops, build_delete_elements_ops, build_manage_connectors_ops,
    build_manage_layers_ops, build_mindmap_op, build_update_elements_ops, extract_id_list,
};

pub(crate) use crate::tools_fmt::{
    format_board_ops_result, format_board_snapshot, format_selection_snapshot,
    format_workspace_snapshot, parse_selection_items,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingToolKind {
    ReadBoard,
    ReadSelection,
    ReadWorkspace,
    CommitOps,
}

pub(crate) enum ToolDispatch {
    HostReq {
        req_id: u64,
        request_json: String,
        kind: PendingToolKind,
        summary_label: String,
        select_after: bool,
    },
    Immediate {
        result_json: String,
        summary: String,
        ok: bool,
        extra_requests: Vec<String>,
        focus_id: Option<u64>,
    },
}

/// Dispatches one parsed LLM [`ToolCall`] into either an async host request or immediate reply.
pub(crate) fn dispatch_tool_call(
    call: &ToolCall,
    next_req_id: &mut u64,
    viewport_center: [f32; 2],
) -> ToolDispatch {
    let args = parse_json(&call.args_json).unwrap_or(JsonValue::Obj(Vec::new()));
    match call.name.as_str() {
        "get_board" => alloc_read(
            next_req_id,
            PendingToolKind::ReadBoard,
            "Read board",
            HostRequest::read_board,
        ),
        "get_selection" => alloc_read(
            next_req_id,
            PendingToolKind::ReadSelection,
            "Read selection",
            HostRequest::read_selection,
        ),
        "search_workspace" => {
            let query = args.get("query").and_then(JsonValue::as_str);
            let board_id = args.get("board_id").and_then(JsonValue::as_str);
            alloc_read(
                next_req_id,
                PendingToolKind::ReadWorkspace,
                "Search workspace",
                |id| HostRequest::read_workspace(id, query, board_id),
            )
        }
        "create_elements" => match build_create_elements_ops(&args, viewport_center) {
            Ok(batch) => {
                let count = batch.ops.len();
                alloc_commit(
                    next_req_id,
                    &batch.label,
                    &batch.ops,
                    format!("Created {count} op(s)"),
                    batch.select_after,
                )
            }
            Err(err) => err_dispatch(&err),
        },
        "create_mindmap" => commit_or_err(next_req_id, build_mindmap_op(&args), "Created mind map"),
        "update_elements" => match build_update_elements_ops(&args) {
            Ok((label, ops)) => {
                let n = ops.len();
                alloc_commit(
                    next_req_id,
                    &label,
                    &ops,
                    format!("Updated {n} element(s)"),
                    false,
                )
            }
            Err(err) => err_dispatch(&err),
        },
        "delete_elements" => commit_or_err(
            next_req_id,
            build_delete_elements_ops(&args),
            "Deleted elements",
        ),
        "manage_connectors" => commit_or_err(
            next_req_id,
            build_manage_connectors_ops(&args),
            "Updated connectors",
        ),
        "manage_layers" => commit_or_err(
            next_req_id,
            build_manage_layers_ops(&args),
            "Updated layers",
        ),
        "select_and_focus" => dispatch_select_and_focus(&args, next_req_id),
        other => err_dispatch(&format!("unknown tool '{other}'")),
    }
}

fn commit_or_err(
    next_req_id: &mut u64,
    res: Result<(String, Vec<String>), String>,
    summary: &str,
) -> ToolDispatch {
    match res {
        Ok((label, ops)) => alloc_commit(next_req_id, &label, &ops, summary.to_owned(), false),
        Err(err) => err_dispatch(&err),
    }
}

fn dispatch_select_and_focus(args: &JsonValue, next_req_id: &mut u64) -> ToolDispatch {
    let ids = extract_id_list(args, "element_ids").unwrap_or_default();
    let focus_id = args.get("focus_element_id").and_then(JsonValue::as_u64_id);
    let mut extra = Vec::new();
    if !ids.is_empty() {
        let req_id = take_id(next_req_id);
        extra.push(HostRequest::commit_board_ops(
            req_id,
            "AI: Update selection",
            &[BoardOp::set_selection(&ids)],
        ));
    }
    if let Some(fid) = focus_id {
        extra.push(HostRequest::focus_element(fid));
    }
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("ok", true)
        .field_u64("selected_count", ids.len() as u64);
    if let Some(fid) = focus_id {
        w.field_u64("focused_id", fid);
    }
    w.end_object();
    ToolDispatch::Immediate {
        result_json: w.finish_string(),
        summary: match focus_id {
            Some(fid) => format!("Focused #{fid}"),
            None => format!("Selected {} item(s)", ids.len()),
        },
        ok: true,
        extra_requests: extra,
        focus_id,
    }
}

fn alloc_read(
    next_req_id: &mut u64,
    kind: PendingToolKind,
    summary_label: &str,
    build: impl FnOnce(u64) -> String,
) -> ToolDispatch {
    let req_id = take_id(next_req_id);
    ToolDispatch::HostReq {
        req_id,
        request_json: build(req_id),
        kind,
        summary_label: summary_label.to_owned(),
        select_after: false,
    }
}

fn alloc_commit(
    next_req_id: &mut u64,
    undo_label: &str,
    ops: &[String],
    summary_label: String,
    select_after: bool,
) -> ToolDispatch {
    let req_id = take_id(next_req_id);
    ToolDispatch::HostReq {
        req_id,
        request_json: HostRequest::commit_board_ops(req_id, undo_label, ops),
        kind: PendingToolKind::CommitOps,
        summary_label,
        select_after,
    }
}

fn err_dispatch(err: &str) -> ToolDispatch {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_bool("ok", false)
        .field_str("error", err)
        .end_object();
    ToolDispatch::Immediate {
        result_json: w.finish_string(),
        summary: truncate(err, 40),
        ok: false,
        extra_requests: Vec::new(),
        focus_id: None,
    }
}

fn take_id(next_req_id: &mut u64) -> u64 {
    let id = *next_req_id;
    *next_req_id = next_req_id.saturating_add(1);
    id
}
