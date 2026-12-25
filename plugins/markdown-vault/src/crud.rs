//! Vault note/folder CRUD, daily note, board-pin, and sidebar tree click handlers.

use crate::json::push_json_str;
use crate::markdown_parse::parse_markdown_decorations;
use crate::state::VaultState;
use crate::tree::SidebarRow;
use crate::ui_json::{push_cloud_write, push_rich_text_load};

impl VaultState {
    pub(crate) fn create_new_note(&mut self) -> String {
        let prev_flush = self.active_dirty.then(|| {
            self.active_dirty = false;
            (
                self.alloc_req(),
                self.active_path.clone(),
                self.active_text.clone(),
                self.active_etag.clone(),
            )
        });
        let name = format!("Note-{}.md", self.next_note_counter);
        self.next_note_counter = self.next_note_counter.saturating_add(1);
        let body = format!("# Note {}\n\n", self.next_note_counter - 1);
        self.active_path = name.clone();
        self.active_text = body.clone();
        self.active_etag = None;
        self.active_dirty = false;
        self.files.push(name.clone());
        let rid = self.alloc_req();
        let decs = parse_markdown_decorations(&body);
        self.render_with_writer(body.len() + decs.len() * 72 + 512, |out| {
            if let Some((fid, fp, fc, fe)) = prev_flush {
                push_cloud_write(out, fid, &fp, &fc, fe.as_deref());
                out.push(',');
            }
            push_cloud_write(out, rid, &name, &body, None);
            out.push(',');
            push_rich_text_load(out, &body, &decs);
        })
    }

    pub(crate) fn open_daily_note(&mut self) -> String {
        let date = self.today_iso.as_deref().unwrap_or("Today");
        let daily = format!("Daily/{date}.md");
        self.pending_create_note = Some(daily.clone());
        let rid = self.alloc_req();
        self.with_optional_flush(|out| {
            out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
            out.push_str(&rid.to_string());
            out.push_str(",\"path\":");
            push_json_str(out, &daily);
            out.push('}');
        })
    }

    pub(crate) fn pin_active_note(&mut self) -> String {
        self.pin_note_at(&self.active_path.clone(), &self.active_text.clone(), None)
    }

    pub(crate) fn pin_note_at(
        &mut self,
        path: &str,
        text: &str,
        world_pos: Option<(f32, f32)>,
    ) -> String {
        let rid = self.alloc_req();
        let title = path.strip_suffix(".md").unwrap_or(path);
        let snippet: String = text.chars().take(1200).collect();
        let mut out = String::with_capacity(snippet.len() + 280);
        out.push_str("{\"host_requests\":[{\"op\":\"commit_board_ops\",\"req_id\":");
        out.push_str(&rid.to_string());
        out.push_str(
            ",\"undo_label\":\"Pin Markdown Note\",\"ops\":[{\"kind\":\"create_markdown_note_card\",\"title\":",
        );
        push_json_str(&mut out, title);
        out.push_str(",\"markdown\":");
        push_json_str(&mut out, &snippet);
        out.push_str(",\"vault_path\":");
        push_json_str(&mut out, path);
        if let Some((wx, wy)) = world_pos
            && wx.is_finite()
            && wy.is_finite()
        {
            out.push_str(&format!(",\"x\":{wx},\"y\":{wy}"));
        }
        out.push_str("}]}]}");
        out
    }

    pub(crate) fn on_note_dropped_on_canvas(&mut self, path: &str, wx: f32, wy: f32) -> String {
        let clean = crate::actions::normalize_note_path(path);
        if clean == self.active_path && !self.active_text.is_empty() {
            return self.pin_note_at(&clean, &self.active_text.clone(), Some((wx, wy)));
        }
        self.pending_drop_pin = Some((clean.clone(), wx, wy));
        let rid = self.alloc_req();
        self.with_optional_flush(|out| {
            out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
            out.push_str(&rid.to_string());
            out.push_str(",\"path\":");
            push_json_str(out, &clean);
            out.push('}');
        })
    }

    pub(crate) fn commit_new_folder(&mut self) -> String {
        let clean = self
            .folder_draft
            .trim()
            .trim_matches('/')
            .replace('\\', "/");
        self.creating_folder = false;
        self.folder_draft.clear();
        if clean.is_empty() || clean.contains("..") {
            return self.render_with_requests("");
        }
        if !self.folders.iter().any(|f| f == &clean) {
            self.folders.push(clean.clone());
        }
        if !self.expanded_folders.iter().any(|f| f == &clean) {
            self.expanded_folders.push(clean.clone());
        }
        let rid = self.alloc_req();
        self.render_with_writer(160, |out| {
            out.push_str("{\"op\":\"cloud_files_mkdir\",\"req_id\":");
            out.push_str(&rid.to_string());
            out.push_str(",\"path\":");
            push_json_str(out, &clean);
            out.push('}');
        })
    }

    pub(crate) fn commit_rename(&mut self) -> String {
        let from_path = self.active_path.clone();
        let to_path = crate::actions::normalize_note_path(&self.rename_draft);
        self.renaming = false;
        if to_path.is_empty() || to_path == from_path || to_path.contains("..") {
            return self.render_with_requests("");
        }
        if let Some(slot) = self.files.iter_mut().find(|f| *f == &from_path) {
            *slot = to_path.clone();
        }
        self.active_path = to_path.clone();
        let rid = self.alloc_req();
        self.render_with_writer(200, |out| {
            out.push_str("{\"op\":\"cloud_files_rename\",\"req_id\":");
            out.push_str(&rid.to_string());
            out.push_str(",\"from_path\":");
            push_json_str(out, &from_path);
            out.push_str(",\"to_path\":");
            push_json_str(out, &to_path);
            out.push('}');
        })
    }

    pub(crate) fn commit_delete(&mut self) -> String {
        let dead = self.active_path.clone();
        self.confirm_delete = false;
        self.active_dirty = false;
        self.files.retain(|f| f != &dead);
        let rid = self.alloc_req();
        let next = self.files.first().cloned();
        if let Some(next_path) = next {
            let rid_read = self.alloc_req();
            self.render_with_writer(240, |out| {
                out.push_str("{\"op\":\"cloud_files_trash\",\"req_id\":");
                out.push_str(&rid.to_string());
                out.push_str(",\"path\":");
                push_json_str(out, &dead);
                out.push_str("},{\"op\":\"cloud_files_read\",\"req_id\":");
                out.push_str(&rid_read.to_string());
                out.push_str(",\"path\":");
                push_json_str(out, &next_path);
                out.push('}');
            })
        } else {
            self.active_text.clear();
            self.render_with_writer(160, |out| {
                out.push_str("{\"op\":\"cloud_files_trash\",\"req_id\":");
                out.push_str(&rid.to_string());
                out.push_str(",\"path\":");
                push_json_str(out, &dead);
                out.push('}');
            })
        }
    }

    pub(crate) fn on_tree_row_clicked(&mut self, idx: usize) -> String {
        let Some(row) = self.cached_rows.get(idx).cloned() else {
            return "{}".to_owned();
        };
        match row {
            SidebarRow::Folder { path, .. } => {
                if let Some(pos) = self.expanded_folders.iter().position(|e| e == &path) {
                    self.expanded_folders.remove(pos);
                } else {
                    self.expanded_folders.push(path);
                }
                self.render_with_requests("")
            }
            SidebarRow::File { path, .. } => {
                let rid = self.alloc_req();
                self.with_optional_flush(|out| {
                    out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
                    out.push_str(&rid.to_string());
                    out.push_str(",\"path\":");
                    push_json_str(out, &path);
                    out.push('}');
                })
            }
        }
    }
}
