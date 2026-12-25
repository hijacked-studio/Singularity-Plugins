//! Stateful controller for the Reference Obsidian-Style Markdown Vault HUD plugin.

use crate::json::{Json, parse_json};
use crate::markdown_parse::{
    extract_wikilink_query, extract_wikilinks, parse_markdown_decorations,
};
use crate::tree::{SidebarRow, build_sidebar_rows};
use crate::ui_json::{
    AutocompleteItem, VaultTreeView, build_mount_outcome, build_tree_and_requests,
    build_tree_with_writer, patch_sync_badge, push_cloud_write, push_rich_text_set_decorations,
};

pub(crate) const WELCOME_PATH: &str = "Welcome.md";
pub(crate) const WELCOME_TEXT: &str = concat!(
    "# Welcome to Singularity Notes\n\n",
    "Your **Markdown vault** runs at native 120 FPS and syncs via Google Drive.\n\n",
    "- [ ] Try **bold**, *italic*, ~~strike~~, and `inline code`\n",
    "- [ ] Create a link with [[Daily/Today]]\n",
    "- [ ] Click **Pin** to link this note onto the canvas!\n\n",
    "> Tip: `[[@element-id]]` smoothly focuses the camera on that canvas element.\n"
);

pub(crate) struct VaultState {
    pub(crate) files: Vec<String>,
    pub(crate) folders: Vec<String>,
    pub(crate) expanded_folders: Vec<String>,
    pub(crate) cached_rows: Vec<SidebarRow>,
    pub(crate) active_path: String,
    pub(crate) active_text: String,
    pub(crate) active_etag: Option<String>,
    pub(crate) active_dirty: bool,
    pub(crate) today_iso: Option<String>,
    pub(crate) sync_badge: String,
    pub(crate) conflict_visible: bool,
    pub(crate) confirm_delete: bool,
    pub(crate) cloud_connected: bool,
    pub(crate) sidebar_open: bool,
    pub(crate) backlinks_open: bool,
    pub(crate) search_query: String,
    pub(crate) creating_folder: bool,
    pub(crate) folder_draft: String,
    pub(crate) renaming: bool,
    pub(crate) rename_draft: String,
    pub(crate) preferred_last_note: Option<String>,
    pub(crate) next_req_id: u64,
    pub(crate) pending_create_note: Option<String>,
    pub(crate) pending_open_daily: bool,
    pub(crate) pending_drop_pin: Option<(String, f32, f32)>,
    pub(crate) next_note_counter: u32,
}

impl VaultState {
    pub(crate) fn new() -> Self {
        Self {
            files: Vec::new(),
            folders: Vec::new(),
            expanded_folders: Vec::new(),
            cached_rows: Vec::new(),
            active_path: WELCOME_PATH.to_owned(),
            active_text: String::new(),
            active_etag: None,
            active_dirty: false,
            today_iso: None,
            sync_badge: "Local".to_owned(),
            conflict_visible: false,
            confirm_delete: false,
            cloud_connected: false,
            sidebar_open: true,
            backlinks_open: false,
            search_query: String::new(),
            creating_folder: false,
            folder_draft: String::new(),
            renaming: false,
            rename_draft: String::new(),
            preferred_last_note: None,
            next_req_id: 10,
            pending_create_note: None,
            pending_open_daily: false,
            pending_drop_pin: None,
            next_note_counter: 1,
        }
    }

    pub(crate) fn rebuild_rows(&mut self) {
        self.cached_rows = build_sidebar_rows(
            &self.files,
            &self.folders,
            &self.expanded_folders,
            &self.search_query,
        );
    }

    pub(crate) fn alloc_req(&mut self) -> u64 {
        let id = self.next_req_id;
        self.next_req_id = self.next_req_id.saturating_add(1);
        id
    }

    pub(crate) fn sync_tone(&self) -> &'static str {
        match self.sync_badge.as_str() {
            "Synced" => "success",
            "Unsaved" | "Dirty" => "warning",
            "Conflict" | "Error" | "No Perm" => "danger",
            _ => "neutral",
        }
    }

    pub(crate) fn render_with_requests(&mut self, requests_json: &str) -> String {
        self.rebuild_rows();
        let links = extract_wikilinks(&self.active_text);
        let view = self.make_view(&links);
        build_tree_and_requests(&view, requests_json)
    }

    pub(crate) fn render_with_writer(
        &mut self,
        cap_hint: usize,
        write_reqs: impl FnOnce(&mut String),
    ) -> String {
        self.rebuild_rows();
        let links = extract_wikilinks(&self.active_text);
        let view = self.make_view(&links);
        build_tree_with_writer(&view, cap_hint, write_reqs)
    }

    fn make_view<'a>(&'a self, links: &'a [String]) -> VaultTreeView<'a> {
        VaultTreeView {
            active_path: &self.active_path,
            sync_badge: &self.sync_badge,
            sync_tone: self.sync_tone(),
            links,
            backlinks_open: self.backlinks_open,
            conflict_visible: self.conflict_visible,
            confirm_delete: self.confirm_delete,
            sidebar_open: self.sidebar_open,
            search_query: &self.search_query,
            creating_folder: self.creating_folder,
            folder_draft: &self.folder_draft,
            renaming: self.renaming,
            rename_draft: &self.rename_draft,
            rows: &self.cached_rows,
        }
    }

    pub(crate) fn handle_event(&mut self, _panel_id: &str, event_json: &str) -> String {
        let Some(ev) = parse_json(event_json) else {
            return "{}".to_owned();
        };
        let Some(kind) = ev.get("type").and_then(Json::as_str) else {
            return "{}".to_owned();
        };
        if self.pending_open_daily && kind != "mount" && !self.files.is_empty() {
            self.pending_open_daily = false;
            return self.open_daily_note();
        }
        match kind {
            "mount" => {
                self.today_iso = ev
                    .get("today_iso")
                    .and_then(Json::as_str)
                    .filter(|s| s.len() == 10)
                    .map(ToOwned::to_owned);
                self.rebuild_rows();
                let view = self.make_view(&[]);
                build_mount_outcome(&view)
            }
            "kv_value" => self.on_kv_value(&ev),
            "cloud_files_listed" => self.on_cloud_listed(&ev),
            "cloud_file_read" => self.on_cloud_read(&ev),
            "cloud_file_written" => self.on_cloud_written(&ev),
            "cloud_file_mutated" => self.on_cloud_mutated(&ev),
            "rich_text_delta" => self.on_rich_text_delta(&ev),
            "rich_text_flush" => self.on_rich_text_flush(),
            "rich_text_link_clicked" => self.on_link_clicked(&ev),
            "rich_text_autocomplete_picked" => self.on_autocomplete_picked(&ev),
            "board_ops_result" => self.on_board_ops_result(&ev),
            "ui" => self.on_ui_event(&ev),
            _ => "{}".to_owned(),
        }
    }

    fn on_kv_value(&mut self, ev: &Json) -> String {
        if ev.get("key").and_then(Json::as_str) == Some("last_note_v1") {
            self.preferred_last_note = ev
                .get("value")
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
        }
        "{}".to_owned()
    }

    fn on_rich_text_delta(&mut self, ev: &Json) -> String {
        let rev = ev.get("revision").and_then(Json::as_u64).unwrap_or(0);
        let cursor = ev.get("cursor_byte").and_then(Json::as_u64).unwrap_or(0) as usize;
        if let Some(delta) = ev.get("delta") {
            let off = delta.get("offset").and_then(Json::as_u64).unwrap_or(0) as usize;
            let del = delta.get("delete_len").and_then(Json::as_u64).unwrap_or(0) as usize;
            let ins = delta
                .get("insert_text")
                .and_then(Json::as_str)
                .unwrap_or("");
            let end = off.saturating_add(del);
            if end <= self.active_text.len()
                && self.active_text.is_char_boundary(off)
                && self.active_text.is_char_boundary(end)
            {
                self.active_text.replace_range(off..end, ins);
            }
        }
        let was_dirty = self.active_dirty;
        self.active_dirty = true;
        self.sync_badge = "Unsaved".to_owned();
        let decs = parse_markdown_decorations(&self.active_text);
        let ac = self.build_autocomplete(cursor);
        let cap = self
            .active_text
            .len()
            .saturating_add(decs.len().saturating_mul(72))
            .saturating_add(256);
        let mut out = String::with_capacity(cap);
        out.push('{');
        if !was_dirty {
            let patch = patch_sync_badge("Unsaved");
            if let Some(inner) = patch.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                out.push_str(inner);
                out.push(',');
            }
        }
        out.push_str("\"host_requests\":[");
        push_rich_text_set_decorations(&mut out, rev, &decs, &ac);
        out.push_str("]}");
        out
    }

    fn on_rich_text_flush(&mut self) -> String {
        if !self.active_dirty {
            return "{}".to_owned();
        }
        self.active_dirty = false;
        let rid = self.alloc_req();
        let mut out = String::with_capacity(self.active_text.len() + 256);
        out.push_str("{\"host_requests\":[");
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

    fn build_autocomplete(&self, cursor: usize) -> Vec<AutocompleteItem> {
        let Some(query) = extract_wikilink_query(&self.active_text, cursor) else {
            return Vec::new();
        };
        let q = query.to_ascii_lowercase();
        let mut out = Vec::new();
        for path in &self.files {
            let stem = path.strip_suffix(".md").unwrap_or(path);
            if q.is_empty() || stem.to_ascii_lowercase().contains(&q) {
                let tail = stem
                    .get(query.len()..)
                    .filter(|_| stem.to_ascii_lowercase().starts_with(&q))
                    .unwrap_or(stem);
                out.push(AutocompleteItem {
                    label: stem.to_owned(),
                    detail: path.clone(),
                    insert_text: format!("{tail}]]"),
                });
            }
            if out.len() >= 8 {
                break;
            }
        }
        out
    }
}
