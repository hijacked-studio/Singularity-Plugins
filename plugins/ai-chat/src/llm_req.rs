//! Wire request builders for OpenAI-compatible, Anthropic Messages, and Gemini GenerateContent.

use singularity_plugin_sdk::{HostRequest, HttpStreamStartSpec, JsonWriter};

use crate::json_dom::parse_json;
use crate::media_api::{
    looks_like_audio_chat_model, looks_like_image_model, looks_like_image_only_model,
    looks_like_tts_model,
};
use crate::model::{ChatMessage, ChatRole};
use crate::providers::{ProtocolDialect, ProviderSpec, chat_url, models_url};
use crate::tools_schema::{write_anthropic_tools, write_gemini_tools, write_openai_tools};

/// Owned HTTP request descriptor ready to emit via `HostRequest::http_stream_start`.
#[derive(Debug, Clone)]
pub(crate) struct BuiltHttpRequest {
    pub(crate) url: String,
    pub(crate) method: &'static str,
    pub(crate) headers: Vec<(&'static str, &'static str)>,
    pub(crate) secret_slot: Option<&'static str>,
    pub(crate) body: String,
    pub(crate) binary_response: bool,
}

impl BuiltHttpRequest {
    #[must_use]
    pub(crate) fn to_host_request(&self, stream_id: u64) -> String {
        HostRequest::http_stream_start(&HttpStreamStartSpec {
            stream_id,
            method: self.method,
            url: &self.url,
            headers: &self.headers,
            secret_slot: self.secret_slot,
            body: &self.body,
            body_base64: None,
            binary_response: self.binary_response,
        })
    }
}

/// Parameters for building a streaming chat completion request.
pub(crate) struct ChatRequestArgs<'a> {
    pub(crate) spec: &'a ProviderSpec,
    pub(crate) model: &'a str,
    pub(crate) local_port: u16,
    pub(crate) local_path: &'a str,
    pub(crate) system_prompt: &'a str,
    pub(crate) messages: &'a [ChatMessage],
    pub(crate) include_tools: bool,
}

#[must_use]
pub(crate) fn build_chat_request(args: &ChatRequestArgs<'_>) -> BuiltHttpRequest {
    let url = chat_url(args.spec, args.model, args.local_port, args.local_path);
    let mut headers = vec![("Content-Type", "application/json")];
    if args.spec.id == "openrouter" {
        headers.push(("X-Title", "Singularity AI Chat"));
    }
    let body = match args.spec.dialect {
        ProtocolDialect::OpenAi => build_openai_body(args),
        ProtocolDialect::Anthropic => {
            headers.push(("anthropic-version", "2023-06-01"));
            build_anthropic_body(args)
        }
        ProtocolDialect::Gemini => build_gemini_body(args),
    };
    BuiltHttpRequest {
        url,
        method: "POST",
        headers,
        secret_slot: args.spec.secret_slot,
        body,
        binary_response: false,
    }
}

#[must_use]
pub(crate) fn build_models_request(
    spec: &ProviderSpec,
    local_port: u16,
) -> Option<BuiltHttpRequest> {
    let url = models_url(spec, local_port)?;
    let mut headers = if spec.id == "github" {
        vec![("Accept", "application/vnd.github+json")]
    } else {
        vec![("Accept", "application/json")]
    };
    if spec.id == "openrouter" {
        headers.push(("X-Title", "Singularity AI Chat"));
    }
    if spec.dialect == ProtocolDialect::Anthropic {
        headers.push(("anthropic-version", "2023-06-01"));
    }
    Some(BuiltHttpRequest {
        url,
        method: "GET",
        headers,
        secret_slot: spec.secret_slot,
        body: String::new(),
        binary_response: false,
    })
}

fn build_openai_body(args: &ChatRequestArgs<'_>) -> String {
    let mut w = JsonWriter::with_capacity(1024);
    w.begin_object()
        .field_str("model", args.model)
        .field_bool("stream", true);
    if args.spec.id == "openrouter" && looks_like_image_model(args.model) {
        w.begin_field_array("modalities").val_str("image");
        if !looks_like_image_only_model(args.model) {
            w.val_str("text");
        }
        w.end_array();
    } else if looks_like_audio_chat_model(args.model) {
        w.begin_field_array("modalities")
            .val_str("text")
            .val_str("audio")
            .end_array()
            .begin_field_object("audio")
            .field_str("voice", "alloy")
            .field_str("format", "pcm16")
            .end_object();
    }
    w.begin_field_array("messages")
        .begin_object()
        .field_str("role", "system")
        .field_str("content", args.system_prompt)
        .end_object();
    for m in args.messages {
        if skip_in_wire_history(m) {
            continue;
        }
        match m.role {
            ChatRole::User => {
                w.begin_object()
                    .field_str("role", "user")
                    .field_str("content", &m.text)
                    .end_object();
            }
            ChatRole::Assistant => {
                w.begin_object().field_str("role", "assistant");
                if m.text.is_empty() && !m.tool_calls.is_empty() {
                    w.field_null("content");
                } else if m.text.is_empty() && !m.media.is_empty() {
                    w.field_str("content", "[Generated media]");
                } else {
                    w.field_str("content", &m.text);
                }
                if !m.tool_calls.is_empty() {
                    w.begin_field_array("tool_calls");
                    for tc in &m.tool_calls {
                        w.begin_object()
                            .field_str("id", &tc.id)
                            .field_str("type", "function")
                            .begin_field_object("function")
                            .field_str("name", &tc.name)
                            .field_str("arguments", &tc.args_json)
                            .end_object()
                            .end_object();
                    }
                    w.end_array();
                }
                w.end_object();
            }
            ChatRole::Tool => {
                w.begin_object()
                    .field_str("role", "tool")
                    .field_str("tool_call_id", &m.tool_call_id)
                    .field_str("content", &m.text)
                    .end_object();
            }
        }
    }
    w.end_array();
    if args.include_tools {
        write_openai_tools(&mut w);
    }
    w.end_object();
    w.finish_string()
}

fn build_anthropic_body(args: &ChatRequestArgs<'_>) -> String {
    let mut w = JsonWriter::with_capacity(1024);
    w.begin_object()
        .field_str("model", args.model)
        .field_u32("max_tokens", 4096)
        .field_bool("stream", true)
        .field_str("system", args.system_prompt)
        .begin_field_array("messages");
    let mut i = 0;
    // BOUNDED: advances `i` by at least 1 every iteration up to `args.messages.len()`.
    while i < args.messages.len() {
        let m = &args.messages[i];
        if skip_in_wire_history(m) {
            i += 1;
            continue;
        }
        match m.role {
            ChatRole::User => {
                w.begin_object()
                    .field_str("role", "user")
                    .field_str("content", &m.text)
                    .end_object();
                i += 1;
            }
            ChatRole::Assistant => {
                write_anthropic_assistant(&mut w, m);
                i += 1;
            }
            ChatRole::Tool => {
                w.begin_object()
                    .field_str("role", "user")
                    .begin_field_array("content");
                while i < args.messages.len() && args.messages[i].role == ChatRole::Tool {
                    let tm = &args.messages[i];
                    w.begin_object()
                        .field_str("type", "tool_result")
                        .field_str("tool_use_id", &tm.tool_call_id)
                        .field_str("content", &tm.text)
                        .end_object();
                    i += 1;
                }
                w.end_array().end_object();
            }
        }
    }
    w.end_array();
    if args.include_tools {
        write_anthropic_tools(&mut w);
    }
    w.end_object();
    w.finish_string()
}

fn write_anthropic_assistant(w: &mut JsonWriter, m: &ChatMessage) {
    w.begin_object()
        .field_str("role", "assistant")
        .begin_field_array("content");
    if !m.text.is_empty() {
        w.begin_object()
            .field_str("type", "text")
            .field_str("text", &m.text)
            .end_object();
    } else if m.tool_calls.is_empty() && !m.media.is_empty() {
        w.begin_object()
            .field_str("type", "text")
            .field_str("text", "[Generated media]")
            .end_object();
    }
    for tc in &m.tool_calls {
        let raw_input = if parse_json(&tc.args_json).is_some() {
            tc.args_json.as_str()
        } else {
            "{}"
        };
        w.begin_object()
            .field_str("type", "tool_use")
            .field_str("id", &tc.id)
            .field_str("name", &tc.name)
            .field_raw("input", raw_input)
            .end_object();
    }
    w.end_array().end_object();
}

fn build_gemini_body(args: &ChatRequestArgs<'_>) -> String {
    let mut w = JsonWriter::with_capacity(1024);
    w.begin_object()
        .begin_field_object("system_instruction")
        .begin_field_array("parts")
        .begin_object()
        .field_str("text", args.system_prompt)
        .end_object()
        .end_array()
        .end_object()
        .begin_field_array("contents");
    let mut i = 0;
    // BOUNDED: advances `i` by at least 1 every iteration up to `args.messages.len()`.
    while i < args.messages.len() {
        let m = &args.messages[i];
        if skip_in_wire_history(m) {
            i += 1;
            continue;
        }
        match m.role {
            ChatRole::User => {
                w.begin_object()
                    .field_str("role", "user")
                    .begin_field_array("parts")
                    .begin_object()
                    .field_str("text", &m.text)
                    .end_object()
                    .end_array()
                    .end_object();
                i += 1;
            }
            ChatRole::Assistant => {
                write_gemini_model(&mut w, m);
                i += 1;
            }
            ChatRole::Tool => {
                w.begin_object()
                    .field_str("role", "user")
                    .begin_field_array("parts");
                while i < args.messages.len() && args.messages[i].role == ChatRole::Tool {
                    let tm = &args.messages[i];
                    let resp_raw = if parse_json(&tm.text).is_some() {
                        tm.text.as_str()
                    } else {
                        r#"{"result":""}"#
                    };
                    w.begin_object()
                        .begin_field_object("functionResponse")
                        .field_str("name", &tm.tool_name)
                        .field_raw("response", resp_raw)
                        .end_object()
                        .end_object();
                    i += 1;
                }
                w.end_array().end_object();
            }
        }
    }
    w.end_array();
    write_gemini_generation_config(&mut w, args.model);
    if args.include_tools {
        write_gemini_tools(&mut w);
    }
    w.end_object();
    w.finish_string()
}

fn write_gemini_generation_config(w: &mut JsonWriter, model: &str) {
    if looks_like_image_model(model) {
        w.begin_field_object("generationConfig")
            .begin_field_array("responseModalities")
            .val_str("TEXT")
            .val_str("IMAGE")
            .end_array()
            .end_object();
    } else if looks_like_tts_model(model) {
        w.begin_field_object("generationConfig")
            .begin_field_array("responseModalities")
            .val_str("AUDIO")
            .end_array()
            .begin_field_object("speechConfig")
            .begin_field_object("voiceConfig")
            .begin_field_object("prebuiltVoiceConfig")
            .field_str("voiceName", "Kore")
            .end_object()
            .end_object()
            .end_object()
            .end_object();
    }
}

fn write_gemini_model(w: &mut JsonWriter, m: &ChatMessage) {
    w.begin_object()
        .field_str("role", "model")
        .begin_field_array("parts");
    if !m.text.is_empty() {
        w.begin_object().field_str("text", &m.text).end_object();
    } else if m.tool_calls.is_empty() && !m.media.is_empty() {
        w.begin_object()
            .field_str("text", "[Generated media]")
            .end_object();
    }
    for tc in &m.tool_calls {
        let args_raw = if parse_json(&tc.args_json).is_some() {
            tc.args_json.as_str()
        } else {
            "{}"
        };
        w.begin_object()
            .begin_field_object("functionCall")
            .field_str("name", &tc.name)
            .field_raw("args", args_raw)
            .end_object();
        if let Some(sig) = tc.thought_signature.as_deref() {
            w.field_str("thoughtSignature", sig);
        }
        w.end_object();
    }
    w.end_array().end_object();
}

fn skip_in_wire_history(m: &ChatMessage) -> bool {
    m.is_error
        || (m.role == ChatRole::Assistant
            && m.text.is_empty()
            && m.tool_calls.is_empty()
            && m.media.is_empty())
}
