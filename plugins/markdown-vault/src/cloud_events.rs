//! Cloud file list/read/write/mutation event handlers for `VaultState`.

use crate::json::{Json, push_json_str};
use crate::markdown_parse::parse_markdown_decorations;
use crate::state::{VaultState, WELCOME_PATH, WELCOME_TEXT};
use crate::ui_json::{push_cloud_write, push_rich_text_load};

impl VaultState {
    pub(crate) fn on_cloud_listed(&mut self, ev: &Json) -> String {
        if let Some(err) = ev.get("error").and_then(Json::as_str) {
            self.sync_badge = if err.contains("permission") {
                "No Perm".to_owned()
            } else {
                "Error".to_owned()
            };
            return self.render_with_requests("");
        }
        self.cloud_connected = ev
            .get("cloud_connected")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        self.sync_badge = if self.active_dirty {
            "Unsaved".to_owned()
        } else if self.cloud_connected {
            "Synced".to_owned()
        } else {
            "Local".to_owned()
        };
        if let Some(arr) = ev.get("entries").and_then(Json::as_arr) {
            let mut files = Vec::new();
            let mut folders = Vec::new();
            for entry in arr {
                let is_dir = entry.get("is_dir").and_then(Json::as_bool).unwrap_or(false);
                if let Some(p) = entry.get("path").and_then(Json::as_str) {
                    if is_dir {
                        folders.push(p.to_owned());
                    } else {
                        files.push(p.to_owned());
                    }
                }
            }
            self.files = files;
            self.folders = folders;
        }
        if self.pending_open_daily {
            self.pending_open_daily = false;
            let date = self.today_iso.as_deref().unwrap_or("Today");
            let daily = format!("Daily/{date}.md");
            self.pending_create_note = Some(daily.clone());
            let rid = self.alloc_req();
            return self.render_with_writer(160, |out| {
                out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
                out.push_str(&rid.to_string());
                out.push_str(",\"path\":");
                push_json_str(out, &daily);
                out.push('}');
            });
        }
        if self.files.is_empty() && self.active_text.is_empty() {
            self.files.push(WELCOME_PATH.to_owned());
            self.active_path = WELCOME_PATH.to_owned();
            self.active_text = WELCOME_TEXT.to_owned();
            self.active_dirty = false;
            let rid = self.alloc_req();
            let decs = parse_markdown_decorations(WELCOME_TEXT);
            return self.render_with_writer(decs.len() * 72 + 1024, |out| {
                push_cloud_write(out, rid, WELCOME_PATH, WELCOME_TEXT, None);
                out.push(',');
                push_rich_text_load(out, WELCOME_TEXT, &decs);
            });
        }
        if self.active_text.is_empty() {
            let pick = self
                .preferred_last_note
                .clone()
                .filter(|p| self.files.iter().any(|f| f == p))
                .or_else(|| self.files.first().cloned())
                .unwrap_or_else(|| WELCOME_PATH.to_owned());
            let rid = self.alloc_req();
            return self.render_with_writer(160, |out| {
                out.push_str("{\"op\":\"cloud_files_read\",\"req_id\":");
                out.push_str(&rid.to_string());
                out.push_str(",\"path\":");
                push_json_str(out, &pick);
                out.push('}');
            });
        }
        self.render_with_requests("")
    }

    pub(crate) fn on_cloud_read(&mut self, ev: &Json) -> String {
        let Some(path) = ev.get("path").and_then(Json::as_str) else {
            return "{}".to_owned();
        };
        self.confirm_delete = false;
        self.renaming = false;
        let Some(text) = ev.get("content").and_then(Json::as_str) else {
            if self.pending_create_note.as_deref() == Some(path) {
                self.pending_create_note = None;
                let title = path
                    .rsplit('/')
                    .next()
                    .unwrap_or(path)
                    .strip_suffix(".md")
                    .unwrap_or(path);
                let body = format!("# {title}\n\n");
                self.active_path = path.to_owned();
                self.active_text = body.clone();
                self.active_etag = None;
                self.active_dirty = false;
                if !self.files.iter().any(|f| f == path) {
                    self.files.push(path.to_owned());
                }
                let rid = self.alloc_req();
                let decs = parse_markdown_decorations(&body);
                return self.render_with_writer(body.len() + decs.len() * 72 + 512, |out| {
                    push_cloud_write(out, rid, path, &body, None);
                    out.push(',');
                    push_rich_text_load(out, &body, &decs);
                });
            }
            return "{}".to_owned();
        };
        if let Some((drop_path, wx, wy)) = self.pending_drop_pin.clone()
            && drop_path == path
        {
            self.pending_drop_pin = None;
            return self.pin_note_at(path, text, Some((wx, wy)));
        }
        self.pending_create_note = None;
        self.active_path = path.to_owned();
        self.active_text = text.to_owned();
        self.active_dirty = false;
        self.active_etag = ev.get("etag").and_then(Json::as_str).map(ToOwned::to_owned);
        let state_str = ev
            .get("sync_state")
            .and_then(Json::as_str)
            .unwrap_or("local_only");
        self.conflict_visible = state_str == "conflict";
        self.sync_badge = badge_for_state(state_str, self.cloud_connected);
        let decs = parse_markdown_decorations(&self.active_text);
        let cap = self
            .active_text
            .len()
            .saturating_add(decs.len().saturating_mul(72))
            .saturating_add(256);
        self.render_with_writer(cap, |out| {
            push_rich_text_load(out, text, &decs);
            out.push_str(",{\"op\":\"kv_set\",\"key\":\"last_note_v1\",\"value\":");
            push_json_str(out, path);
            out.push('}');
        })
    }

    pub(crate) fn on_cloud_written(&mut self, ev: &Json) -> String {
        if ev.get("path").and_then(Json::as_str) == Some(self.active_path.as_str()) {
            if let Some(etag) = ev.get("etag").and_then(Json::as_str) {
                self.active_etag = Some(etag.to_owned());
            }
            let has_conflict = ev.get("conflict").is_some_and(|c| !matches!(c, Json::Null));
            self.conflict_visible = has_conflict;
            self.sync_badge = if has_conflict {
                "Conflict".to_owned()
            } else if self.active_dirty {
                "Unsaved".to_owned()
            } else if self.cloud_connected {
                "Synced".to_owned()
            } else {
                "Local".to_owned()
            };
            return self.render_with_requests("");
        }
        "{}".to_owned()
    }

    pub(crate) fn on_cloud_mutated(&mut self, ev: &Json) -> String {
        if !ev.get("ok").and_then(Json::as_bool).unwrap_or(false) {
            return "{}".to_owned();
        }
        let rid = self.alloc_req();
        format!(
            "{{\"host_requests\":[{{\"op\":\"cloud_files_list\",\"req_id\":{rid},\"path\":\"\"}}]}}"
        )
    }
}

fn badge_for_state(state: &str, cloud_connected: bool) -> String {
    match state {
        "synced" => "Synced".to_owned(),
        "dirty" => "Dirty".to_owned(),
        "conflict" => "Conflict".to_owned(),
        _ if cloud_connected => "Synced".to_owned(),
        _ => "Local".to_owned(),
    }
}
