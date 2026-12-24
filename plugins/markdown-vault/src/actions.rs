//! Interactive link, checkbox, autocomplete, and UI event dispatch for `VaultState`.

use crate::json::{Json, push_json_str};
use crate::markdown_parse::parse_markdown_decorations;
use crate::state::VaultState;
use crate::ui_json::{
    NODE_BTN_DAILY, NODE_BTN_DELETE, NODE_BTN_NEW_FOLDER, NODE_BTN_NEW_NOTE, NODE_BTN_PIN,
    NODE_BTN_RENAME, NODE_BTN_SIDEBAR, NODE_BTN_SYNC, NODE_CONFLICT_LOCAL, NODE_CONFLICT_REMOTE,
    NODE_DELETE_CANCEL, NODE_DELETE_CONFIRM, NODE_FOLDER_CANCEL, NODE_FOLDER_CREATE,
    NODE_FOLDER_INPUT, NODE_LINK_BTN_BASE, NODE_LINKS_COLLAPSIBLE, NODE_RENAME_CANCEL,
    NODE_RENAME_INPUT, NODE_RENAME_SAVE, NODE_SEARCH, NODE_TREE_ROW_BASE, patch_tree_scroll_only,
    push_cloud_write, push_rich_text_delta_req, push_rich_text_set_decorations,
};

impl VaultState {
    pub(crate) fn on_link_clicked(&mut self, ev: &Json) -> String {
        let Some(target) = ev.get("target").and_then(Json::as_str) else {
            return "{}".to_owned();
        };
        if let Some(byte_str) = target.strip_prefix("checkbox:")
            && let Ok(bracket_byte) = byte_str.parse::<usize>()
        {
            return self.toggle_checkbox(bracket_byte);
        }
        if let Some(id_str) = target.strip_prefix('@')
            && let Ok(element_id) = id_str.parse::<u64>()
        {
            return format!(
                "{{\"host_requests\":[{{\"op\":\"focus_element\",\"element_id\":{element_id}}}]}}"
            );
        }
        let rel = normalize_note_path(target);
        self.pending_create_note = Some(rel.clone());
        let rid = self.alloc_req();
        self.with_optional_flush(|out| {
            out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
            out.push_str(&rid.to_string());
            out.push_str(",\"path\":");
            push_json_str(out, &rel);
            out.push('}');
        })
    }

    fn toggle_checkbox(&mut self, bracket_byte: usize) -> String {
        let Some(slice) = self.active_text.get(bracket_byte..bracket_byte + 3) else {
            return "{}".to_owned();
        };
        let replacement = match slice {
            "[ ]" => "[x]",
            "[x]" | "[X]" => "[ ]",
            _ => return "{}".to_owned(),
        };
        self.active_text
            .replace_range(bracket_byte..bracket_byte + 3, replacement);
        self.emit_delta_refresh_and_write(bracket_byte as u32, 3, replacement)
    }

    pub(crate) fn on_autocomplete_picked(&mut self, ev: &Json) -> String {
        let ins = ev.get("insert_text").and_then(Json::as_str).unwrap_or("");
        let cursor = ev.get("cursor_byte").and_then(Json::as_u64).unwrap_or(0) as usize;
        if ins.is_empty()
            || cursor > self.active_text.len()
            || !self.active_text.is_char_boundary(cursor)
        {
            return "{}".to_owned();
        }
        self.active_text.insert_str(cursor, ins);
        self.emit_delta_refresh_and_write(cursor as u32, 0, ins)
    }

    pub(crate) fn on_board_ops_result(&mut self, ev: &Json) -> String {
        if !ev.get("ok").and_then(Json::as_bool).unwrap_or(false) {
            return "{}".to_owned();
        }
        let Some(first_id) = ev
            .get("created_ids")
            .and_then(Json::as_arr)
            .and_then(|a| a.first())
            .and_then(Json::as_u64)
        else {
            return "{}".to_owned();
        };
        let suffix = format!("\n\nCanvas Card: [[@{first_id}]]\n");
        let off = self.active_text.len();
        self.active_text.push_str(&suffix);
        self.emit_delta_refresh_and_write(off as u32, 0, &suffix)
    }

    fn emit_delta_refresh_and_write(&mut self, off: u32, del: u32, ins: &str) -> String {
        self.active_dirty = false;
        let decs = parse_markdown_decorations(&self.active_text);
        let rid = self.alloc_req();
        let cap = self
            .active_text
            .len()
            .saturating_add(decs.len().saturating_mul(72))
            .saturating_add(512);
        let mut out = String::with_capacity(cap);
        out.push_str("{\"host_requests\":[");
        push_rich_text_delta_req(&mut out, off, del, ins);
        out.push(',');
        push_rich_text_set_decorations(&mut out, 0, &decs, &[]);
        out.push(',');
        push_cloud_write(
            &mut out,
            rid,
            &self.active_path,
            &self.active_text,
            self.active_etag.as_deref(),
        );
        out.push_str("]}");
        out
    }

    pub(crate) fn with_optional_flush(&mut self, write_req: impl FnOnce(&mut String)) -> String {
        let flush = self.active_dirty.then(|| {
            self.active_dirty = false;
            self.alloc_req()
        });
        let mut out = String::with_capacity(256);
        out.push_str("{\"host_requests\":[");
        if let Some(fid) = flush {
            push_cloud_write(
                &mut out,
                fid,
                &self.active_path,
                &self.active_text,
                self.active_etag.as_deref(),
            );
            out.push(',');
        }
        write_req(&mut out);
        out.push_str("]}");
        out
    }

    pub(crate) fn on_ui_event(&mut self, ev: &Json) -> String {
        let Some(node_id) = ev.get("node_id").and_then(Json::as_u64).map(|n| n as u32) else {
            return "{}".to_owned();
        };
        let kind_obj = ev.get("kind").unwrap_or(ev);
        let ev_name = kind_obj.get("event").and_then(Json::as_str).unwrap_or("");
        if let Some(resp) = self.on_chrome_ui_event(node_id, ev_name, kind_obj) {
            return resp;
        }
        self.on_content_ui_event(node_id, ev_name, kind_obj)
    }

    fn on_chrome_ui_event(
        &mut self,
        node_id: u32,
        ev_name: &str,
        kind_obj: &Json,
    ) -> Option<String> {
        let res = match (node_id, ev_name) {
            (NODE_SEARCH, "text_changed") => {
                self.search_query = kind_obj
                    .get("value")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned();
                self.rebuild_rows();
                patch_tree_scroll_only(&self.cached_rows, &self.active_path)
            }
            (NODE_BTN_SIDEBAR, "clicked") => {
                self.sidebar_open = !self.sidebar_open;
                self.render_with_requests("")
            }
            (NODE_BTN_NEW_NOTE, "clicked") => self.create_new_note(),
            (NODE_BTN_DAILY, "clicked") => self.open_daily_note(),
            (NODE_BTN_PIN, "clicked") => self.pin_active_note(),
            (NODE_BTN_SYNC, "clicked") => {
                let rid = self.alloc_req();
                self.with_optional_flush(|out| {
                    out.push_str("{\"op\":\"cloud_files_sync_now\",\"req_id\":");
                    out.push_str(&rid.to_string());
                    out.push('}');
                })
            }
            (NODE_BTN_NEW_FOLDER, "clicked") => {
                self.creating_folder = !self.creating_folder;
                self.folder_draft.clear();
                self.render_with_requests("")
            }
            (NODE_FOLDER_INPUT, "text_changed") => {
                self.folder_draft = kind_obj
                    .get("value")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned();
                "{}".to_owned()
            }
            (NODE_FOLDER_INPUT, "submitted") | (NODE_FOLDER_CREATE, "clicked") => {
                self.commit_new_folder()
            }
            (NODE_FOLDER_CANCEL, "clicked") => {
                self.creating_folder = false;
                self.folder_draft.clear();
                self.render_with_requests("")
            }
            (NODE_BTN_RENAME, "clicked") => {
                self.renaming = true;
                self.rename_draft = self.active_path.clone();
                self.render_with_requests("")
            }
            (NODE_RENAME_INPUT, "text_changed") => {
                self.rename_draft = kind_obj
                    .get("value")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_owned();
                "{}".to_owned()
            }
            (NODE_RENAME_INPUT, "submitted") | (NODE_RENAME_SAVE, "clicked") => {
                self.commit_rename()
            }
            (NODE_RENAME_CANCEL, "clicked") => {
                self.renaming = false;
                self.render_with_requests("")
            }
            _ => return None,
        };
        Some(res)
    }

    fn on_content_ui_event(&mut self, node_id: u32, ev_name: &str, kind_obj: &Json) -> String {
        match (node_id, ev_name) {
            (NODE_BTN_DELETE, "clicked") => {
                self.confirm_delete = true;
                self.render_with_requests("")
            }
            (NODE_DELETE_CANCEL, "clicked") => {
                self.confirm_delete = false;
                self.render_with_requests("")
            }
            (NODE_DELETE_CONFIRM, "clicked") => self.commit_delete(),
            (NODE_CONFLICT_LOCAL | NODE_CONFLICT_REMOTE, "clicked") => {
                let choice = if node_id == NODE_CONFLICT_LOCAL {
                    "keep_local"
                } else {
                    "keep_remote"
                };
                self.conflict_visible = false;
                let rid = self.alloc_req();
                let active_path = self.active_path.clone();
                self.render_with_writer(200, |out| {
                    out.push_str("{\"op\":\"cloud_files_resolve_conflict\",\"req_id\":");
                    out.push_str(&rid.to_string());
                    out.push_str(",\"path\":");
                    push_json_str(out, &active_path);
                    out.push_str(",\"choice\":\"");
                    out.push_str(choice);
                    out.push_str("\"}");
                })
            }
            (NODE_LINKS_COLLAPSIBLE, "toggled") => {
                self.backlinks_open = !self.backlinks_open;
                self.render_with_requests("")
            }
            (id, "clicked") if (NODE_TREE_ROW_BASE..NODE_TREE_ROW_BASE + 300).contains(&id) => {
                self.on_tree_row_clicked((id - NODE_TREE_ROW_BASE) as usize)
            }
            (_, "dropped_on_canvas") => {
                let Some(payload) = kind_obj.get("payload").and_then(Json::as_str) else {
                    return "{}".to_owned();
                };
                let wx = kind_obj
                    .get("world_x")
                    .and_then(Json::as_f64)
                    .unwrap_or(0.0) as f32;
                let wy = kind_obj
                    .get("world_y")
                    .and_then(Json::as_f64)
                    .unwrap_or(0.0) as f32;
                self.on_note_dropped_on_canvas(payload, wx, wy)
            }
            (id, "clicked") if (NODE_LINK_BTN_BASE..NODE_LINK_BTN_BASE + 16).contains(&id) => {
                let idx = (id - NODE_LINK_BTN_BASE) as usize;
                let links = crate::markdown_parse::extract_wikilinks(&self.active_text);
                let Some(target) = links.get(idx).cloned() else {
                    return "{}".to_owned();
                };
                let rel = normalize_note_path(&target);
                self.pending_create_note = Some(rel.clone());
                let rid = self.alloc_req();
                self.with_optional_flush(|out| {
                    out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
                    out.push_str(&rid.to_string());
                    out.push_str(",\"path\":");
                    push_json_str(out, &rel);
                    out.push('}');
                })
            }
            _ => "{}".to_owned(),
        }
    }
}

pub(crate) fn normalize_note_path(target: &str) -> String {
    let clean = target.trim().trim_matches('/').replace('\\', "/");
    if clean.ends_with(".md") || clean.ends_with(".markdown") {
        clean
    } else {
        format!("{clean}.md")
    }
}
