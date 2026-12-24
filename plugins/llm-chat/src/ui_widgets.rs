//! Low-level message card, composer, button, and patch JSON builders for LLM Chat.

use crate::history::{ChatMessage, MsgRole};
use crate::json::push_json_str;
use crate::ui_json::{
    ChatUiView, NODE_BTN_SEND, NODE_BTN_STOP, NODE_INPUT, NODE_MSG_BASE, NODE_STATUS,
    msg_markdown_id, msg_mindmap_id, msg_pin_id,
};

pub(crate) fn push_message_card(out: &mut String, idx: usize, msg: &ChatMessage) {
    let base = NODE_MSG_BASE + (idx as u32) * 10;
    let variant = match msg.role {
        MsgRole::User => "accent",
        MsgRole::Assistant => "elevated",
    };
    let md_id = msg_markdown_id(idx);
    out.push_str(&format!(
        "{{\"id\":{base},\"kind\":{{\"type\":\"card\",\"variant\":\"{variant}\",\"padding\":8.0,\"spacing\":4.0}},\"children\":["
    ));
    if msg.role == MsgRole::Assistant {
        let header = if msg.model.is_empty() {
            msg.provider_label.clone()
        } else {
            format!("{} · {}", msg.provider_label, msg.model)
        };
        out.push_str(&format!(
            "{{\"id\":{},\"kind\":{{\"type\":\"toolbar\",\"spacing\":4.0}},\"children\":[{{\"id\":{},\"kind\":{{\"type\":\"label\",\"text\":",
            base + 5,
            base + 6
        ));
        push_json_str(out, &header);
        out.push_str(",\"role\":\"caption\"}},{\"id\":");
        out.push_str(&(base + 7).to_string());
        out.push_str(",\"kind\":{\"type\":\"flex_spacer\"}},");
        push_icon_btn(
            out,
            base + 2,
            "copy",
            "Copy message",
            false,
            Some(&msg.text),
        );
        out.push(',');
        push_icon_btn(
            out,
            msg_mindmap_id(idx),
            "mind_map",
            "Synthesize to Mindmap",
            false,
            None,
        );
        out.push(',');
        push_icon_btn(
            out,
            msg_pin_id(idx),
            "pin",
            "Pin as sticky note",
            false,
            None,
        );
        out.push_str("]},");
    } else {
        out.push_str(&format!(
            "{{\"id\":{},\"kind\":{{\"type\":\"label\",\"text\":\"You\",\"role\":\"caption\"}}}},",
            base + 6
        ));
    }
    out.push_str(&format!(
        "{{\"id\":{md_id},\"kind\":{{\"type\":\"markdown_preview\",\"markdown\":"
    ));
    push_json_str(out, &msg.text);
    out.push_str("}}]}");
}

pub(crate) fn push_composer(out: &mut String, view: &ChatUiView<'_>) {
    out.push_str("{\"id\":39,\"kind\":{\"type\":\"card\",\"variant\":\"well\",\"padding\":6.0,\"spacing\":6.0},\"children\":[");
    out.push_str(&format!(
        "{{\"id\":{NODE_INPUT},\"kind\":{{\"type\":\"text_input\",\"value\":"
    ));
    push_json_str(out, view.prompt_draft);
    out.push_str(",\"placeholder\":\"Ask anything...\",\"multiline\":true,\"submit_on_enter\":true,\"max_lines\":3}},");
    out.push_str("{\"id\":43,\"kind\":{\"type\":\"toolbar\",\"spacing\":4.0},\"children\":[");
    out.push_str("{\"id\":44,\"kind\":{\"type\":\"label\",\"text\":\"Enter send · Shift+Enter newline\",\"role\":\"muted\"}},");
    out.push_str("{\"id\":45,\"kind\":{\"type\":\"flex_spacer\"}},");
    push_btn(
        out,
        NODE_BTN_SEND,
        "Send",
        "primary",
        Some("send"),
        view.streaming,
    );
    out.push(',');
    push_btn(
        out,
        NODE_BTN_STOP,
        "Stop",
        "danger",
        Some("stop"),
        !view.streaming,
    );
    out.push_str("]}]}");
}

pub(crate) fn push_btn(
    out: &mut String,
    id: u32,
    label: &str,
    variant: &str,
    icon: Option<&str>,
    disabled: bool,
) {
    out.push_str(&format!(
        "{{\"id\":{id},\"kind\":{{\"type\":\"button\",\"label\":"
    ));
    push_json_str(out, label);
    out.push_str(",\"primary\":");
    out.push_str(if variant == "primary" {
        "true"
    } else {
        "false"
    });
    out.push_str(",\"variant\":\"");
    out.push_str(variant);
    out.push('"');
    if let Some(ic) = icon {
        out.push_str(",\"icon\":\"");
        out.push_str(ic);
        out.push('"');
    }
    out.push_str(",\"disabled\":");
    out.push_str(if disabled { "true" } else { "false" });
    out.push_str("}}");
}

pub(crate) fn push_icon_btn(
    out: &mut String,
    id: u32,
    icon: &str,
    tooltip: &str,
    active: bool,
    copy_text: Option<&str>,
) {
    out.push_str(&format!(
        "{{\"id\":{id},\"kind\":{{\"type\":\"icon_button\",\"icon\":\"{icon}\",\"tooltip\":"
    ));
    push_json_str(out, tooltip);
    out.push_str(",\"active\":");
    out.push_str(if active { "true" } else { "false" });
    out.push_str(",\"variant\":\"ghost\"");
    if let Some(text) = copy_text {
        out.push_str(",\"copy_text\":");
        push_json_str(out, text);
    }
    out.push_str("}}");
}

pub(crate) fn patch_append_msg(panel_id: &str, md_node_id: u32, delta: &str) -> String {
    let mut out = String::from("{\"ui_patch\":{\"panel_id\":");
    push_json_str(&mut out, panel_id);
    out.push_str(",\"ops\":[{\"op\":\"append_text\",\"id\":");
    out.push_str(&md_node_id.to_string());
    out.push_str(",\"delta\":");
    push_json_str(&mut out, delta);
    out.push_str("}]}}");
    out
}

pub(crate) fn patch_status_only(panel_id: &str, text: &str) -> String {
    let mut out = String::from("{\"ui_patch\":{\"panel_id\":");
    push_json_str(&mut out, panel_id);
    out.push_str(",\"ops\":[{\"op\":\"set_text\",\"id\":");
    out.push_str(&NODE_STATUS.to_string());
    out.push_str(",\"text\":");
    push_json_str(&mut out, text);
    out.push_str("}]}}");
    out
}
