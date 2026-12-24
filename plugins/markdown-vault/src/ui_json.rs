//! Hand-written zero-dependency JSON serializers for the Reference Markdown Vault plugin.

use crate::json::push_json_str;
use crate::tree::SidebarRow;
use crate::ui_helpers::{push_btn, push_icon_btn, push_u32};
pub(crate) use crate::ui_helpers::{
    push_cloud_write, push_rich_text_delta_req, push_rich_text_load, push_rich_text_set_decorations,
};

pub(crate) const NODE_BTN_NEW_NOTE: u32 = 10;
pub(crate) const NODE_BTN_DAILY: u32 = 11;
pub(crate) const NODE_BTN_PIN: u32 = 12;
pub(crate) const NODE_BTN_SYNC: u32 = 13;
pub(crate) const NODE_BTN_SIDEBAR: u32 = 14;
pub(crate) const NODE_BTN_NEW_FOLDER: u32 = 15;
pub(crate) const NODE_SEARCH: u32 = 16;
pub(crate) const NODE_BTN_RENAME: u32 = 17;
pub(crate) const NODE_BTN_DELETE: u32 = 18;
pub(crate) const NODE_SYNC_BADGE: u32 = 19;
pub(crate) const NODE_CONFLICT_LOCAL: u32 = 21;
pub(crate) const NODE_CONFLICT_REMOTE: u32 = 22;
pub(crate) const NODE_DELETE_CONFIRM: u32 = 23;
pub(crate) const NODE_DELETE_CANCEL: u32 = 24;
pub(crate) const NODE_FOLDER_INPUT: u32 = 31;
pub(crate) const NODE_FOLDER_CREATE: u32 = 32;
pub(crate) const NODE_FOLDER_CANCEL: u32 = 33;
pub(crate) const NODE_RENAME_INPUT: u32 = 34;
pub(crate) const NODE_RENAME_SAVE: u32 = 35;
pub(crate) const NODE_RENAME_CANCEL: u32 = 36;
pub(crate) const NODE_TREE_SCROLL: u32 = 40;
pub(crate) const NODE_LINKS_COLLAPSIBLE: u32 = 60;
pub(crate) const NODE_TREE_ROW_BASE: u32 = 200;
pub(crate) const NODE_LINK_BTN_BASE: u32 = 600;

pub(crate) struct AutocompleteItem {
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) insert_text: String,
}

pub(crate) struct VaultTreeView<'a> {
    pub(crate) active_path: &'a str,
    pub(crate) sync_badge: &'a str,
    pub(crate) sync_tone: &'a str,
    pub(crate) links: &'a [String],
    pub(crate) backlinks_open: bool,
    pub(crate) conflict_visible: bool,
    pub(crate) confirm_delete: bool,
    pub(crate) sidebar_open: bool,
    pub(crate) search_query: &'a str,
    pub(crate) creating_folder: bool,
    pub(crate) folder_draft: &'a str,
    pub(crate) renaming: bool,
    pub(crate) rename_draft: &'a str,
    pub(crate) rows: &'a [SidebarRow],
}

pub(crate) fn build_mount_outcome(view: &VaultTreeView<'_>) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str("{\"ui_tree\":{\"panel_id\":\"vault\",\"title\":\"Notes\",\"root\":");
    push_root_node(&mut out, view);
    out.push_str("},\"host_requests\":[");
    out.push_str("{\"op\":\"kv_get\",\"req_id\":1,\"key\":\"last_note_v1\"},");
    out.push_str("{\"op\":\"cloud_files_list\",\"req_id\":2,\"path\":\"\"}");
    out.push_str("]}");
    out
}

pub(crate) fn build_tree_with_writer(
    view: &VaultTreeView<'_>,
    cap_hint: usize,
    write_reqs: impl FnOnce(&mut String),
) -> String {
    let mut out = String::with_capacity(2048usize.saturating_add(cap_hint));
    out.push_str("{\"ui_tree\":{\"panel_id\":\"vault\",\"title\":\"Notes\",\"root\":");
    push_root_node(&mut out, view);
    out.push_str("},\"host_requests\":[");
    write_reqs(&mut out);
    out.push_str("]}");
    out
}

pub(crate) fn build_tree_and_requests(view: &VaultTreeView<'_>, requests_json: &str) -> String {
    build_tree_with_writer(view, requests_json.len(), |out| {
        out.push_str(requests_json);
    })
}

pub(crate) fn patch_tree_scroll_only(rows: &[SidebarRow], active_path: &str) -> String {
    let mut out = String::with_capacity(rows.len() * 96 + 128);
    out.push_str(
        "{\"ui_patch\":{\"panel_id\":\"vault\",\"ops\":[{\"op\":\"replace_node\",\"node\":",
    );
    push_tree_scroll_node(&mut out, rows, active_path);
    out.push_str("}]}}");
    out
}

pub(crate) fn patch_sync_badge(label: &str) -> String {
    let mut out =
        String::from("{\"ui_patch\":{\"panel_id\":\"vault\",\"ops\":[{\"op\":\"set_text\",\"id\":");
    push_u32(&mut out, NODE_SYNC_BADGE);
    out.push_str(",\"text\":");
    push_json_str(&mut out, label);
    out.push_str("}]}}");
    out
}

fn push_root_node(out: &mut String, view: &VaultTreeView<'_>) {
    out.push_str("{\"id\":1,\"kind\":{\"type\":\"split_pane\",\"left_width\":204.0,\"min_left_width\":150.0,\"max_left_width\":300.0,\"left_collapsed\":");
    out.push_str(if view.sidebar_open { "false" } else { "true" });
    out.push_str("},\"children\":[");
    push_left_sidebar(out, view);
    out.push(',');
    push_right_workspace(out, view);
    out.push_str("]}");
}

fn push_left_sidebar(out: &mut String, view: &VaultTreeView<'_>) {
    out.push_str("{\"id\":2,\"kind\":{\"type\":\"column\",\"spacing\":6.0},\"children\":[");
    out.push_str("{\"id\":3,\"kind\":{\"type\":\"toolbar\",\"spacing\":4.0},\"children\":[");
    out.push_str(
        "{\"id\":4,\"kind\":{\"type\":\"label\",\"text\":\"Vault\",\"role\":\"section\"}},",
    );
    out.push_str("{\"id\":5,\"kind\":{\"type\":\"flex_spacer\"}},");
    push_icon_btn(out, NODE_BTN_NEW_NOTE, "plus", "New Note", false);
    out.push(',');
    push_icon_btn(
        out,
        NODE_BTN_NEW_FOLDER,
        "folder",
        "New Folder",
        view.creating_folder,
    );
    out.push_str("]},");
    out.push_str(&format!(
        "{{\"id\":{NODE_SEARCH},\"kind\":{{\"type\":\"search_input\",\"value\":"
    ));
    push_json_str(out, view.search_query);
    out.push_str(",\"placeholder\":\"Filter notes...\"}},");
    if view.creating_folder {
        out.push_str(
            "{\"id\":30,\"kind\":{\"type\":\"row\",\"spacing\":4.0,\"wrap\":false},\"children\":[",
        );
        out.push_str(&format!(
            "{{\"id\":{NODE_FOLDER_INPUT},\"kind\":{{\"type\":\"text_input\",\"value\":"
        ));
        push_json_str(out, view.folder_draft);
        out.push_str(
            ",\"placeholder\":\"Folder name\",\"multiline\":false,\"submit_on_enter\":true}},",
        );
        push_btn(out, NODE_FOLDER_CREATE, "Add", "primary", false);
        out.push(',');
        push_icon_btn(out, NODE_FOLDER_CANCEL, "close", "Cancel", false);
        out.push_str("]},");
    }
    push_tree_scroll_node(out, view.rows, view.active_path);
    out.push_str("]}");
}

fn push_tree_scroll_node(out: &mut String, rows: &[SidebarRow], active_path: &str) {
    out.push_str(&format!(
        "{{\"id\":{NODE_TREE_SCROLL},\"kind\":{{\"type\":\"scroll_area\",\"stick_to_bottom\":false}},\"children\":["
    ));
    for (idx, row) in rows.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let id = NODE_TREE_ROW_BASE + idx as u32;
        out.push_str("{\"id\":");
        push_u32(out, id);
        match row {
            SidebarRow::Folder {
                name,
                depth,
                expanded,
                ..
            } => {
                out.push_str(",\"kind\":{\"type\":\"tree_item\",\"label\":");
                push_json_str(out, name);
                out.push_str(",\"expanded\":");
                out.push_str(if *expanded { "true" } else { "false" });
                out.push_str(",\"selected\":false,\"is_folder\":true,\"depth\":");
                push_u32(out, u32::from(*depth));
                out.push_str("}}");
            }
            SidebarRow::File { path, name, depth } => {
                let selected = path == active_path;
                out.push_str(",\"kind\":{\"type\":\"tree_item\",\"label\":");
                push_json_str(out, name);
                out.push_str(",\"expanded\":false,\"selected\":");
                out.push_str(if selected { "true" } else { "false" });
                out.push_str(",\"is_folder\":false,\"depth\":");
                push_u32(out, u32::from(*depth));
                out.push_str(",\"drag_payload\":");
                push_json_str(out, path);
                out.push_str("}}");
            }
        }
    }
    out.push_str("]}");
}

fn push_right_workspace(out: &mut String, view: &VaultTreeView<'_>) {
    out.push_str("{\"id\":6,\"kind\":{\"type\":\"column\",\"spacing\":6.0},\"children\":[");
    push_workspace_toolbar(out, view);
    push_workspace_banners(out, view);
    out.push_str(
        "{\"id\":50,\"kind\":{\"type\":\"rich_text_editor\",\"doc_id\":\"active_note\"}},",
    );
    let count_str = if view.links.is_empty() {
        "0".to_owned()
    } else {
        view.links.len().to_string()
    };
    out.push_str(&format!(
        "{{\"id\":{NODE_LINKS_COLLAPSIBLE},\"kind\":{{\"type\":\"collapsible\",\"title\":\"Links\",\"expanded\":{},\"badge\":\"{count_str}\"}},\"children\":[",
        if view.backlinks_open { "true" } else { "false" }
    ));
    for (i, link) in view.links.iter().take(16).enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_btn(out, NODE_LINK_BTN_BASE + i as u32, link, "secondary", false);
    }
    out.push_str("]}]}");
}

fn push_workspace_toolbar(out: &mut String, view: &VaultTreeView<'_>) {
    out.push_str("{\"id\":7,\"kind\":{\"type\":\"toolbar\",\"spacing\":4.0},\"children\":[");
    push_icon_btn(
        out,
        NODE_BTN_SIDEBAR,
        "sidebar",
        "Toggle vault sidebar",
        view.sidebar_open,
    );
    out.push(',');
    if view.renaming {
        out.push_str(&format!(
            "{{\"id\":{NODE_RENAME_INPUT},\"kind\":{{\"type\":\"text_input\",\"value\":"
        ));
        push_json_str(out, view.rename_draft);
        out.push_str(
            ",\"placeholder\":\"path/name.md\",\"multiline\":false,\"submit_on_enter\":true}},",
        );
        push_icon_btn(out, NODE_RENAME_SAVE, "check", "Save rename", false);
        out.push(',');
        push_icon_btn(out, NODE_RENAME_CANCEL, "close", "Cancel rename", false);
    } else {
        let title = view
            .active_path
            .rsplit('/')
            .next()
            .unwrap_or(view.active_path)
            .strip_suffix(".md")
            .unwrap_or(view.active_path);
        out.push_str("{\"id\":8,\"kind\":{\"type\":\"label\",\"text\":");
        push_json_str(out, title);
        out.push_str(",\"role\":\"section\"}},");
        push_icon_btn(out, NODE_BTN_RENAME, "edit", "Rename note", false);
        out.push(',');
        push_icon_btn(out, NODE_BTN_DELETE, "trash", "Delete note", false);
    }
    out.push_str(",{\"id\":9,\"kind\":{\"type\":\"flex_spacer\"}},");
    out.push_str(&format!(
        "{{\"id\":{NODE_SYNC_BADGE},\"kind\":{{\"type\":\"badge\",\"text\":"
    ));
    push_json_str(out, view.sync_badge);
    out.push_str(",\"tone\":\"");
    out.push_str(view.sync_tone);
    out.push_str("\"}},");
    push_icon_btn(
        out,
        NODE_BTN_DAILY,
        "calendar",
        "Open today's daily note",
        false,
    );
    out.push(',');
    push_btn(out, NODE_BTN_PIN, "Pin", "primary", false);
    out.push(',');
    push_icon_btn(out, NODE_BTN_SYNC, "sync", "Sync with Google Drive", false);
    out.push_str("]},");
}

fn push_workspace_banners(out: &mut String, view: &VaultTreeView<'_>) {
    if view.conflict_visible {
        out.push_str("{\"id\":20,\"kind\":{\"type\":\"banner\",\"title\":\"Cloud conflict detected\",\"body\":\"Both local and Google Drive versions changed. Choose which version to keep.\",\"tone\":\"warning\"},\"children\":[");
        push_btn(out, NODE_CONFLICT_LOCAL, "Keep Local", "primary", false);
        out.push(',');
        push_btn(out, NODE_CONFLICT_REMOTE, "Keep Remote", "secondary", false);
        out.push_str("]},");
    }
    if view.confirm_delete {
        out.push_str(
            "{\"id\":25,\"kind\":{\"type\":\"banner\",\"title\":\"Delete note?\",\"body\":",
        );
        push_json_str(out, &format!("Move '{}' to trash?", view.active_path));
        out.push_str(",\"tone\":\"danger\"},\"children\":[");
        push_btn(out, NODE_DELETE_CONFIRM, "Delete", "danger", false);
        out.push(',');
        push_btn(out, NODE_DELETE_CANCEL, "Cancel", "secondary", false);
        out.push_str("]},");
    }
}
