//! JSON builders for the Reference LLM Chat plugin's native Tier-4 `PluginUiTree` & `UiPatch`es.

use crate::history::ChatMessage;
use crate::json::push_json_str;
pub(crate) use crate::ui_widgets::{patch_append_msg, patch_status_only};
use crate::ui_widgets::{push_btn, push_composer, push_icon_btn, push_message_card};

pub(crate) const NODE_ROOT: u32 = 1;
pub(crate) const NODE_TOP_BAR: u32 = 10;
pub(crate) const NODE_PROVIDER: u32 = 11;
pub(crate) const NODE_STATUS: u32 = 12;
pub(crate) const NODE_MODEL: u32 = 13;
pub(crate) const NODE_BTN_REFRESH_MODELS: u32 = 14;
pub(crate) const NODE_BTN_API_KEYS: u32 = 15;
pub(crate) const NODE_BTN_CUSTOM_MODEL: u32 = 16;
pub(crate) const NODE_CUSTOM_MODEL_INPUT: u32 = 17;
pub(crate) const NODE_CUSTOM_MODEL_APPLY: u32 = 18;
pub(crate) const NODE_CTX_BAR: u32 = 20;
pub(crate) const NODE_BTN_SELECTION: u32 = 21;
pub(crate) const NODE_BTN_MINDMAP: u32 = 22;
pub(crate) const NODE_BTN_CLEAR: u32 = 23;
pub(crate) const NODE_BTN_ERROR_RETRY: u32 = 26;
pub(crate) const NODE_BTN_ERROR_KEYS: u32 = 27;
pub(crate) const NODE_BTN_ERROR_MODELS: u32 = 28;
pub(crate) const NODE_SCROLL: u32 = 30;
pub(crate) const NODE_INPUT: u32 = 40;
pub(crate) const NODE_BTN_SEND: u32 = 41;
pub(crate) const NODE_BTN_STOP: u32 = 42;
pub(crate) const NODE_CHIP_BASE: u32 = 50;
pub(crate) const NODE_MSG_BASE: u32 = 1000;

pub(crate) const STARTER_PROMPTS: [&str; 3] = [
    "Summarize selected notes",
    "Brainstorm 5 ideas",
    "Turn notes into a mindmap",
];

pub(crate) struct ChatUiView<'a> {
    pub(crate) panel_id: &'a str,
    pub(crate) provider_idx: usize,
    pub(crate) models: &'a [String],
    pub(crate) model_idx: usize,
    pub(crate) custom_model_open: bool,
    pub(crate) custom_model_draft: &'a str,
    pub(crate) status_text: &'a str,
    pub(crate) status_tone: &'a str,
    pub(crate) has_active_key: bool,
    pub(crate) streaming: bool,
    pub(crate) selection_count: usize,
    pub(crate) error_banner: Option<&'a str>,
    pub(crate) error_is_404: bool,
    pub(crate) messages: &'a [ChatMessage],
    pub(crate) prompt_draft: &'a str,
}

#[inline]
pub(crate) const fn msg_markdown_id(idx: usize) -> u32 {
    NODE_MSG_BASE + (idx as u32) * 10 + 1
}

#[inline]
pub(crate) const fn msg_mindmap_id(idx: usize) -> u32 {
    NODE_MSG_BASE + (idx as u32) * 10 + 3
}

#[inline]
pub(crate) const fn msg_pin_id(idx: usize) -> u32 {
    NODE_MSG_BASE + (idx as u32) * 10 + 4
}

pub(crate) fn build_tree_json(view: &ChatUiView<'_>) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str("{\"panel_id\":");
    push_json_str(&mut out, view.panel_id);
    out.push_str(",\"title\":\"AI Chat\",\"root\":{\"id\":");
    out.push_str(&NODE_ROOT.to_string());
    out.push_str(",\"kind\":{\"type\":\"column\",\"spacing\":8.0},\"children\":[");
    push_top_toolbar(&mut out, view);
    if view.custom_model_open {
        out.push(',');
        push_custom_model_row(&mut out, view.custom_model_draft);
    }
    out.push(',');
    push_context_toolbar(&mut out, view);
    if let Some(err) = view.error_banner {
        out.push(',');
        push_error_banner(&mut out, err, view.error_is_404);
    }
    out.push(',');
    push_messages_area(&mut out, view);
    out.push(',');
    push_composer(&mut out, view);
    out.push_str("]}}");
    out
}

fn push_top_toolbar(out: &mut String, view: &ChatUiView<'_>) {
    out.push_str(&format!(
        "{{\"id\":{NODE_TOP_BAR},\"kind\":{{\"type\":\"toolbar\",\"spacing\":4.0}},\"children\":["
    ));
    out.push_str(&format!(
        "{{\"id\":{NODE_PROVIDER},\"kind\":{{\"type\":\"dropdown\",\"options\":[\"OpenAI\",\"Anthropic\",\"Gemini\",\"Ollama (Local)\"],\"selected_index\":{},\"min_width\":86.0}}}},",
        view.provider_idx
    ));
    out.push_str(&format!(
        "{{\"id\":{NODE_MODEL},\"kind\":{{\"type\":\"dropdown\",\"options\":[",
    ));
    for (i, m) in view.models.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_json_str(out, m);
    }
    let safe_idx = if view.models.is_empty() {
        0
    } else {
        view.model_idx.min(view.models.len() - 1)
    };
    out.push_str(&format!(
        "],\"selected_index\":{safe_idx},\"min_width\":116.0}}}},"
    ));
    push_icon_btn(
        out,
        NODE_BTN_REFRESH_MODELS,
        "refresh",
        "Refresh models from API",
        false,
        None,
    );
    out.push(',');
    push_icon_btn(
        out,
        NODE_BTN_CUSTOM_MODEL,
        "edit",
        "Enter custom model ID",
        view.custom_model_open,
        None,
    );
    out.push_str(",{\"id\":19,\"kind\":{\"type\":\"flex_spacer\"}},");
    out.push_str(&format!(
        "{{\"id\":{NODE_STATUS},\"kind\":{{\"type\":\"badge\",\"text\":"
    ));
    push_json_str(out, view.status_text);
    out.push_str(",\"tone\":\"");
    out.push_str(view.status_tone);
    out.push_str("\"}},");
    push_icon_btn(
        out,
        NODE_BTN_API_KEYS,
        "key",
        "Configure API Keys",
        false,
        None,
    );
    out.push_str("]}");
}

fn push_custom_model_row(out: &mut String, draft: &str) {
    out.push_str("{\"id\":160,\"kind\":{\"type\":\"toolbar\",\"spacing\":4.0},\"children\":[");
    out.push_str(&format!(
        "{{\"id\":{NODE_CUSTOM_MODEL_INPUT},\"kind\":{{\"type\":\"text_input\",\"value\":"
    ));
    push_json_str(out, draft);
    out.push_str(",\"placeholder\":\"Custom model ID (e.g. gemini-2.5-pro)...\",\"multiline\":false,\"submit_on_enter\":true}},");
    push_btn(
        out,
        NODE_CUSTOM_MODEL_APPLY,
        "Use",
        "primary",
        Some("check"),
        false,
    );
    out.push_str("]}");
}

fn push_context_toolbar(out: &mut String, view: &ChatUiView<'_>) {
    let sel_label = if view.selection_count > 0 {
        format!("Selection ({})", view.selection_count)
    } else {
        "Attach Selection".to_owned()
    };
    out.push_str(&format!(
        "{{\"id\":{NODE_CTX_BAR},\"kind\":{{\"type\":\"toolbar\",\"spacing\":6.0}},\"children\":["
    ));
    push_btn(
        out,
        NODE_BTN_SELECTION,
        &sel_label,
        "secondary",
        Some("pin"),
        false,
    );
    out.push(',');
    push_btn(
        out,
        NODE_BTN_MINDMAP,
        "To Mindmap",
        "secondary",
        Some("mind_map"),
        view.messages.is_empty(),
    );
    out.push_str(",{\"id\":24,\"kind\":{\"type\":\"flex_spacer\"}},");
    push_icon_btn(
        out,
        NODE_BTN_CLEAR,
        "trash",
        "Clear conversation",
        false,
        None,
    );
    out.push_str("]}");
}

fn push_error_banner(out: &mut String, err: &str, is_404: bool) {
    out.push_str("{\"id\":25,\"kind\":{\"type\":\"banner\",\"title\":\"Request Error\",\"body\":");
    push_json_str(out, err);
    out.push_str(",\"tone\":\"danger\"},\"children\":[");
    push_btn(
        out,
        NODE_BTN_ERROR_RETRY,
        "Retry",
        "secondary",
        Some("refresh"),
        false,
    );
    out.push(',');
    push_btn(
        out,
        NODE_BTN_ERROR_KEYS,
        "API Keys",
        "secondary",
        Some("key"),
        false,
    );
    if is_404 {
        out.push(',');
        push_btn(
            out,
            NODE_BTN_ERROR_MODELS,
            "Refresh Models",
            "primary",
            Some("refresh"),
            false,
        );
    }
    out.push_str("]}");
}

fn push_messages_area(out: &mut String, view: &ChatUiView<'_>) {
    out.push_str(&format!(
        "{{\"id\":{NODE_SCROLL},\"kind\":{{\"type\":\"scroll_area\",\"stick_to_bottom\":true,\"reserve_bottom\":122.0}},\"children\":["
    ));
    if view.messages.is_empty() {
        out.push_str("{\"id\":49,\"kind\":{\"type\":\"empty_state\",\"icon\":\"sparkles\",\"title\":\"Start a conversation\",\"body\":\"Ask a question, attach selected canvas items, or synthesize replies into a Mindmap.\"},\"children\":[");
        for (i, prompt) in STARTER_PROMPTS.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            push_btn(
                out,
                NODE_CHIP_BASE + i as u32,
                prompt,
                "secondary",
                None,
                false,
            );
        }
        if !view.has_active_key {
            out.push(',');
            push_btn(
                out,
                NODE_BTN_ERROR_KEYS,
                "Configure API Keys",
                "primary",
                Some("key"),
                false,
            );
        }
        out.push_str("]}");
    } else {
        for (idx, msg) in view.messages.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            push_message_card(out, idx, msg);
        }
    }
    out.push_str("]}");
}
