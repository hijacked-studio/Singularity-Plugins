use crate::json::JsonWriter;

use super::HostRequest;

/// Parameters for [`HostRequest::http_stream_start`].
#[derive(Debug, Clone, Copy)]
pub struct HttpStreamStartSpec<'a> {
    pub stream_id: u64,
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    pub secret_slot: Option<&'a str>,
    pub body: &'a str,
    pub body_base64: Option<&'a str>,
    pub binary_response: bool,
}

/// Parameters for [`HostRequest::fs_pick_read_file`].
#[derive(Debug, Clone, Copy)]
pub struct FsPickReadSpec<'a> {
    pub req_id: u64,
    pub title: &'a str,
    pub extensions: &'a [&'a str],
    pub binary: bool,
    pub multiple: bool,
}

/// Wire choice matching `CloudFileConflictResolution`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictResolutionChoice {
    KeepLocal,
    KeepRemote,
}

impl ConflictResolutionChoice {
    const fn as_wire(self) -> &'static str {
        match self {
            Self::KeepLocal => "keep_local",
            Self::KeepRemote => "keep_remote",
        }
    }
}

impl HostRequest {
    #[must_use]
    pub fn http_stream_start(spec: &HttpStreamStartSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "http_stream_start")
            .field_u64("stream_id", spec.stream_id)
            .field_str("method", spec.method)
            .field_str("url", spec.url)
            .begin_field_array("headers");
        for (k, v) in spec.headers {
            w.begin_array().val_str(k).val_str(v).end_array();
        }
        w.end_array();
        match spec.secret_slot {
            Some(slot) => {
                w.field_str("secret_slot", slot);
            }
            None => {
                w.field_null("secret_slot");
            }
        }
        w.field_str("body", spec.body);
        if let Some(b64) = spec.body_base64 {
            w.field_str("body_base64", b64);
        }
        w.field_bool("binary_response", spec.binary_response)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn fs_pick_read_file(spec: &FsPickReadSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "fs_pick_read_file")
            .field_u64("req_id", spec.req_id)
            .field_str("title", spec.title)
            .begin_field_array("extensions");
        for ext in spec.extensions {
            w.val_str(ext);
        }
        w.end_array()
            .field_bool("binary", spec.binary)
            .field_bool("multiple", spec.multiple)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn fs_pick_save_file(req_id: u64, suggested_name: &str, content: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "fs_pick_save_file")
            .field_u64("req_id", req_id)
            .field_str("suggested_name", suggested_name)
            .field_str("content", content)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn fs_pick_save_file_base64(
        req_id: u64,
        suggested_name: &str,
        content_base64: &str,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "fs_pick_save_file")
            .field_u64("req_id", req_id)
            .field_str("suggested_name", suggested_name)
            .field_str("content", "")
            .field_str("content_base64", content_base64)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn rich_text_load(doc_id: &str, text: &str, decorations_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "rich_text_load")
            .field_str("doc_id", doc_id)
            .field_str("text", text)
            .field_raw("decorations", decorations_json)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn rich_text_set_decorations(
        doc_id: &str,
        revision: u64,
        decorations_json: &str,
        autocomplete_json: &str,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "rich_text_set_decorations")
            .field_str("doc_id", doc_id)
            .field_u64("revision", revision)
            .field_raw("decorations", decorations_json)
            .field_raw("autocomplete", autocomplete_json)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn rich_text_apply_delta(doc_id: &str, delta_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "rich_text_apply_delta")
            .field_str("doc_id", doc_id)
            .field_raw("delta", delta_json)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn cloud_files_rename(req_id: u64, from_path: &str, to_path: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "cloud_files_rename")
            .field_u64("req_id", req_id)
            .field_str("from_path", from_path)
            .field_str("to_path", to_path)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn cloud_files_resolve_conflict(
        req_id: u64,
        path: &str,
        choice: ConflictResolutionChoice,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "cloud_files_resolve_conflict")
            .field_u64("req_id", req_id)
            .field_str("path", path)
            .field_str("choice", choice.as_wire())
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn cloud_files_write_base64(
        req_id: u64,
        path: &str,
        content_base64: &str,
        expected_etag: Option<&str>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "cloud_files_write")
            .field_u64("req_id", req_id)
            .field_str("path", path)
            .field_str("content", "")
            .field_str("content_base64", content_base64);
        if let Some(etag) = expected_etag {
            w.field_str("expected_etag", etag);
        }
        w.end_object();
        w.finish_string()
    }
}
