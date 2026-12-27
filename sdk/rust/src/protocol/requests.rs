use crate::json::JsonWriter;

/// Namespace of JSON constructors matching `PluginHostRequest` wire tags.
pub struct HostRequest;

impl HostRequest {
    #[must_use]
    pub fn read_selection(req_id: u64) -> String {
        req_only_id("read_selection", req_id)
    }
    #[must_use]
    pub fn read_board(req_id: u64) -> String {
        req_only_id("read_board", req_id)
    }
    #[must_use]
    pub fn read_workspace(req_id: u64, query: Option<&str>, board_id: Option<&str>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "read_workspace")
            .field_u64("req_id", req_id);
        if let Some(q) = query {
            w.field_str("query", q);
        }
        if let Some(b) = board_id {
            w.field_str("board_id", b);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn commit_board_ops(req_id: u64, undo_label: &str, ops_json: &[String]) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "commit_board_ops")
            .field_u64("req_id", req_id)
            .field_str("undo_label", undo_label)
            .begin_field_array("ops");
        for op in ops_json {
            w.val_raw(op);
        }
        w.end_array().end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn kv_get(req_id: u64, key: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "kv_get")
            .field_u64("req_id", req_id)
            .field_str("key", key)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn kv_set(req_id: Option<u64>, key: &str, value: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "kv_set");
        if let Some(id) = req_id {
            w.field_u64("req_id", id);
        }
        w.field_str("key", key)
            .field_str("value", value)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn kv_set_base64(req_id: Option<u64>, key: &str, value_base64: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "kv_set");
        if let Some(id) = req_id {
            w.field_u64("req_id", id);
        }
        w.field_str("key", key)
            .field_str("value", "")
            .field_str("value_base64", value_base64)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn kv_delete(req_id: Option<u64>, key: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "kv_delete");
        if let Some(id) = req_id {
            w.field_u64("req_id", id);
        }
        w.field_str("key", key).end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn kv_list(req_id: u64, prefix: Option<&str>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "kv_list")
            .field_u64("req_id", req_id);
        if let Some(p) = prefix {
            w.field_str("prefix", p);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn http_stream_cancel(stream_id: u64) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "http_stream_cancel")
            .field_u64("stream_id", stream_id)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn blob_store(req_id: u64, bytes_base64: &str, mime_type: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "blob_store")
            .field_u64("req_id", req_id)
            .field_str("bytes_base64", bytes_base64)
            .field_str("mime_type", mime_type)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn blob_read(req_id: u64, blob_ref: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "blob_read")
            .field_u64("req_id", req_id)
            .field_str("blob_ref", blob_ref)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn schedule_timer(timer_id: u64, delay_ms: u64, repeat: bool) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "schedule_timer")
            .field_u64("timer_id", timer_id)
            .field_u64("delay_ms", delay_ms)
            .field_bool("repeat", repeat)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn cancel_timer(timer_id: u64) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "cancel_timer")
            .field_u64("timer_id", timer_id)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn send_plugin_message(
        target_plugin_id: &str,
        channel: &str,
        payload_json: &str,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "send_plugin_message")
            .field_str("target_plugin_id", target_plugin_id)
            .field_str("channel", channel)
            .field_raw("payload", payload_json)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn open_plugin_settings(section: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "open_plugin_settings")
            .field_str("section", section)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn focus_element(element_id: u64) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "focus_element")
            .field_u64("element_id", element_id)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn clipboard_read(req_id: u64) -> String {
        req_only_id("clipboard_read", req_id)
    }
    #[must_use]
    pub fn clipboard_write(req_id: u64, text: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "clipboard_write")
            .field_u64("req_id", req_id)
            .field_str("text", text)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn cloud_files_sync_now(req_id: u64) -> String {
        req_only_id("cloud_files_sync_now", req_id)
    }
    #[must_use]
    pub fn cloud_files_list(req_id: u64, path: &str) -> String {
        req_path("cloud_files_list", req_id, path)
    }
    #[must_use]
    pub fn cloud_files_read(req_id: u64, path: &str) -> String {
        req_path("cloud_files_read", req_id, path)
    }
    #[must_use]
    pub fn cloud_files_mkdir(req_id: u64, path: &str) -> String {
        req_path("cloud_files_mkdir", req_id, path)
    }
    #[must_use]
    pub fn cloud_files_trash(req_id: u64, path: &str) -> String {
        req_path("cloud_files_trash", req_id, path)
    }
    #[must_use]
    pub fn cloud_files_write(
        req_id: u64,
        path: &str,
        content: &str,
        expected_etag: Option<&str>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "cloud_files_write")
            .field_u64("req_id", req_id)
            .field_str("path", path)
            .field_str("content", content);
        if let Some(etag) = expected_etag {
            w.field_str("expected_etag", etag);
        }
        w.end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn show_notice(message: &str, tone: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "show_notice")
            .field_str("message", message)
            .field_str("tone", tone)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn open_panel(panel_id: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "open_panel")
            .field_str("panel_id", panel_id)
            .end_object();
        w.finish_string()
    }
    #[must_use]
    pub fn close_panel(panel_id: Option<&str>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "close_panel");
        if let Some(pid) = panel_id {
            w.field_str("panel_id", pid);
        }
        w.end_object();
        w.finish_string()
    }
}

fn req_only_id(op: &str, req_id: u64) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_str("op", op)
        .field_u64("req_id", req_id)
        .end_object();
    w.finish_string()
}

fn req_path(op: &str, req_id: u64, path: &str) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_str("op", op)
        .field_u64("req_id", req_id)
        .field_str("path", path)
        .end_object();
    w.finish_string()
}
