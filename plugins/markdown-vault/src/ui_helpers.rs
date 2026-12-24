//! Shared button, number, decoration, and host-request JSON emitters for Markdown Vault.

use crate::json::push_json_str;
use crate::markdown_parse::Decoration;
use crate::ui_json::AutocompleteItem;

pub(crate) fn push_btn(out: &mut String, id: u32, label: &str, variant: &str, disabled: bool) {
    out.push_str("{\"id\":");
    push_u32(out, id);
    out.push_str(",\"kind\":{\"type\":\"button\",\"label\":");
    push_json_str(out, label);
    out.push_str(",\"primary\":");
    out.push_str(if variant == "primary" {
        "true"
    } else {
        "false"
    });
    out.push_str(",\"variant\":\"");
    out.push_str(variant);
    out.push_str("\",\"disabled\":");
    out.push_str(if disabled { "true" } else { "false" });
    out.push_str("}}");
}

pub(crate) fn push_icon_btn(out: &mut String, id: u32, icon: &str, tooltip: &str, active: bool) {
    out.push_str("{\"id\":");
    push_u32(out, id);
    out.push_str(",\"kind\":{\"type\":\"icon_button\",\"icon\":\"");
    out.push_str(icon);
    out.push_str("\",\"tooltip\":");
    push_json_str(out, tooltip);
    out.push_str(",\"active\":");
    out.push_str(if active { "true" } else { "false" });
    out.push_str(",\"variant\":\"ghost\"}}");
}

pub(crate) fn push_rich_text_load(out: &mut String, text: &str, decs: &[Decoration]) {
    out.push_str("{\"op\":\"rich_text_load\",\"doc_id\":\"active_note\",\"text\":");
    push_json_str(out, text);
    out.push_str(",\"decorations\":[");
    push_decorations(out, decs);
    out.push_str("]}");
}

pub(crate) fn push_rich_text_set_decorations(
    out: &mut String,
    revision: u64,
    decs: &[Decoration],
    ac: &[AutocompleteItem],
) {
    out.push_str("{\"op\":\"rich_text_set_decorations\",\"doc_id\":\"active_note\",\"revision\":");
    out.push_str(&revision.to_string());
    out.push_str(",\"decorations\":[");
    push_decorations(out, decs);
    out.push_str("],\"autocomplete\":[");
    for (i, item) in ac.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"label\":");
        push_json_str(out, &item.label);
        out.push_str(",\"detail\":");
        push_json_str(out, &item.detail);
        out.push_str(",\"insert_text\":");
        push_json_str(out, &item.insert_text);
        out.push('}');
    }
    out.push_str("]}");
}

pub(crate) fn push_u32(out: &mut String, mut n: u32) {
    let mut buf = [0u8; 10];
    let mut i = 10usize;
    if n == 0 {
        out.push('0');
        return;
    }
    // BOUNDED: at most 10 decimal digits for `u32`.
    while n > 0 && i > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        out.push_str(s);
    }
}

fn push_decorations(out: &mut String, decs: &[Decoration]) {
    out.reserve(decs.len().saturating_mul(68));
    for (i, d) in decs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"start\":");
        push_u32(out, d.start);
        out.push_str(",\"end\":");
        push_u32(out, d.end);
        out.push_str(",\"style\":\"");
        out.push_str(d.style);
        out.push_str("\",\"flags\":");
        push_u32(out, u32::from(d.flags));
        if let Some(target) = d.link_target.as_deref() {
            out.push_str(",\"link_target\":");
            push_json_str(out, target);
        }
        out.push('}');
    }
}

pub(crate) fn push_cloud_write(
    out: &mut String,
    req_id: u64,
    path: &str,
    content: &str,
    expected_etag: Option<&str>,
) {
    out.push_str("{\"op\":\"cloud_files_write\",\"req_id\":");
    out.push_str(&req_id.to_string());
    out.push_str(",\"path\":");
    push_json_str(out, path);
    out.push_str(",\"content\":");
    push_json_str(out, content);
    if let Some(etag) = expected_etag {
        out.push_str(",\"expected_etag\":");
        push_json_str(out, etag);
    }
    out.push('}');
}

pub(crate) fn push_rich_text_delta_req(
    out: &mut String,
    offset: u32,
    delete_len: u32,
    insert_text: &str,
) {
    out.push_str(
        "{\"op\":\"rich_text_apply_delta\",\"doc_id\":\"active_note\",\"delta\":{\"offset\":",
    );
    out.push_str(&offset.to_string());
    out.push_str(",\"delete_len\":");
    out.push_str(&delete_len.to_string());
    out.push_str(",\"insert_text\":");
    push_json_str(out, insert_text);
    out.push_str("}}");
}
