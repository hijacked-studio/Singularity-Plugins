//! Incremental line-buffered SSE decoder for OpenAI, Anthropic, and Gemini streams.

use crate::json_dom::{JsonValue, parse_json};
use crate::media_codec::{RawMediaPayload, default_media_title, extract_markdown_data_uris};
use crate::media_parse::{
    classify_status, extract_gemini_inline_part, extract_openai_media_obj,
    extract_openai_text_delta,
};
use crate::model::{ErrorKind, MediaKind, ToolCall};
use crate::providers::ProtocolDialect;

pub(crate) use crate::media_parse::extract_error_message;

const MAX_RAW_FALLBACK_BYTES: usize = 6 * 1024 * 1024;

#[derive(Debug, Default)]
pub(crate) struct StreamDelta {
    pub(crate) text: String,
    pub(crate) thinking: bool,
}

#[derive(Debug)]
pub(crate) struct StreamOutcome {
    pub(crate) text: String,
    pub(crate) tool_calls: Vec<ToolCall>,
    pub(crate) media: Vec<RawMediaPayload>,
    pub(crate) error: Option<(ErrorKind, String)>,
}

#[derive(Debug, Default)]
struct PartialToolCall {
    index: usize,
    id: String,
    name: String,
    args: String,
    thought_signature: Option<String>,
}

/// Stateful SSE stream parser surviving arbitrary chunk splits across UTF-8 lines.
#[derive(Debug)]
pub(crate) struct StreamParser {
    dialect: ProtocolDialect,
    line_buf: String,
    raw_body: String,
    saw_sse_data: bool,
    pub(crate) text: String,
    pub(crate) is_thinking: bool,
    tool_calls: Vec<PartialToolCall>,
    media: Vec<RawMediaPayload>,
    stream_audio_b64: String,
    stream_audio_mime: String,
    stream_error: Option<String>,
}

impl StreamParser {
    #[must_use]
    pub(crate) fn new(dialect: ProtocolDialect) -> Self {
        Self {
            dialect,
            line_buf: String::new(),
            raw_body: String::new(),
            saw_sse_data: false,
            text: String::new(),
            is_thinking: false,
            tool_calls: Vec::new(),
            media: Vec::new(),
            stream_audio_b64: String::new(),
            stream_audio_mime: String::new(),
            stream_error: None,
        }
    }

    pub(crate) fn feed_chunk(&mut self, chunk: &str) -> StreamDelta {
        if !self.saw_sse_data && self.raw_body.len() < MAX_RAW_FALLBACK_BYTES {
            let room = MAX_RAW_FALLBACK_BYTES - self.raw_body.len();
            let slice: String = chunk.chars().take(room).collect();
            self.raw_body.push_str(&slice);
        }
        self.line_buf.push_str(chunk);
        let mut delta = StreamDelta::default();
        // BOUNDED: each iteration removes one complete line up to `\n`.
        while let Some(pos) = self.line_buf.find('\n') {
            let mut line = self.line_buf.drain(..=pos).collect::<String>();
            if line.ends_with('\n') {
                line.pop();
            }
            if line.ends_with('\r') {
                line.pop();
            }
            self.process_sse_line(&line, &mut delta);
        }
        delta
    }

    #[must_use]
    pub(crate) fn finish(mut self, status: u16, host_error: Option<&str>) -> StreamOutcome {
        if !self.line_buf.trim().is_empty() {
            let rem = std::mem::take(&mut self.line_buf);
            let mut ignored = StreamDelta::default();
            self.process_sse_line(rem.trim_end_matches('\r'), &mut ignored);
        }
        if let Some(err) = host_error.filter(|e| !e.trim().is_empty()) {
            return StreamOutcome {
                text: self.text,
                tool_calls: Vec::new(),
                media: Vec::new(),
                error: Some((classify_status(status, err), err.to_owned())),
            };
        }
        if status == 0 || status >= 400 {
            let msg = extract_error_message(&self.raw_body)
                .unwrap_or_else(|| format!("HTTP {status} from provider"));
            return StreamOutcome {
                text: self.text,
                tool_calls: Vec::new(),
                media: Vec::new(),
                error: Some((classify_status(status, &msg), msg)),
            };
        }
        if let Some(err) = self.stream_error {
            return StreamOutcome {
                text: self.text,
                tool_calls: Vec::new(),
                media: Vec::new(),
                error: Some((ErrorKind::Other, err)),
            };
        }
        if !self.saw_sse_data && self.text.is_empty() && self.tool_calls.is_empty() {
            let raw = std::mem::take(&mut self.raw_body);
            let mut ignored = StreamDelta::default();
            self.process_json_payload(raw.trim(), &mut ignored);
        }
        if !self.stream_audio_b64.is_empty() {
            let mime = if self.stream_audio_mime.is_empty() {
                "audio/L16;codec=pcm;rate=24000".to_owned()
            } else {
                self.stream_audio_mime
            };
            self.media.push(RawMediaPayload {
                kind: MediaKind::Audio,
                mime_type: mime,
                b64: self.stream_audio_b64,
                title: default_media_title(MediaKind::Audio),
            });
        }
        let (cleaned_text, md_media) = extract_markdown_data_uris(&self.text);
        self.media.extend(md_media);
        let tool_calls = self
            .tool_calls
            .into_iter()
            .filter(|tc| !tc.name.is_empty())
            .enumerate()
            .map(|(i, tc)| ToolCall {
                id: if tc.id.is_empty() {
                    format!("call_{}", i + 1)
                } else {
                    tc.id
                },
                name: tc.name,
                args_json: if tc.args.trim().is_empty() {
                    "{}".to_owned()
                } else {
                    tc.args
                },
                thought_signature: tc.thought_signature,
            })
            .collect();
        StreamOutcome {
            text: cleaned_text,
            tool_calls,
            media: self.media,
            error: None,
        }
    }

    fn process_sse_line(&mut self, line: &str, delta: &mut StreamDelta) {
        let Some(data) = line.strip_prefix("data:") else {
            return;
        };
        let payload = data.trim();
        if payload.is_empty() || payload == "[DONE]" {
            return;
        }
        self.saw_sse_data = true;
        self.process_json_payload(payload, delta);
    }

    fn process_json_payload(&mut self, payload: &str, delta: &mut StreamDelta) {
        let Some(root) = parse_json(payload) else {
            return;
        };
        match self.dialect {
            ProtocolDialect::OpenAi => self.parse_openai_event(&root, delta),
            ProtocolDialect::Anthropic => self.parse_anthropic_event(&root, delta),
            ProtocolDialect::Gemini => self.parse_gemini_event(&root, delta),
        }
    }

    fn parse_openai_event(&mut self, root: &JsonValue, delta: &mut StreamDelta) {
        if let Some(msg) = root
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(JsonValue::as_str)
        {
            self.stream_error = Some(msg.to_owned());
            return;
        }
        let Some(choice) = root
            .get("choices")
            .and_then(JsonValue::as_arr)
            .and_then(|a| a.first())
        else {
            return;
        };
        let Some(obj) = choice.get("delta").or_else(|| choice.get("message")) else {
            return;
        };
        if let Some(rc) = obj.get("reasoning_content").and_then(JsonValue::as_str)
            && !rc.is_empty()
        {
            self.is_thinking = true;
            delta.thinking = true;
        }
        let content = extract_openai_text_delta(obj);
        if !content.is_empty() {
            self.is_thinking = false;
            self.text.push_str(&content);
            delta.text.push_str(&content);
        }
        extract_openai_media_obj(
            obj,
            &mut self.media,
            &mut self.stream_audio_b64,
            &mut self.stream_audio_mime,
        );
        if let Some(tcs) = obj.get("tool_calls").and_then(JsonValue::as_arr) {
            for (pos, tc) in tcs.iter().enumerate() {
                let idx = tc
                    .get("index")
                    .and_then(JsonValue::as_u64_id)
                    .unwrap_or(pos as u64) as usize;
                let slot = self.ensure_tool_slot(idx);
                if let Some(id) = tc.get("id").and_then(JsonValue::as_str) {
                    slot.id = id.to_owned();
                }
                if let Some(func) = tc.get("function") {
                    if let Some(name) = func.get("name").and_then(JsonValue::as_str) {
                        slot.name = name.to_owned();
                    }
                    if let Some(arg) = func.get("arguments").and_then(JsonValue::as_str) {
                        slot.args.push_str(arg);
                    }
                }
            }
        }
    }

    fn parse_anthropic_event(&mut self, root: &JsonValue, delta: &mut StreamDelta) {
        let ev_type = root.get("type").and_then(JsonValue::as_str).unwrap_or("");
        match ev_type {
            "error" => {
                if let Some(msg) = root
                    .get("error")
                    .and_then(|e| e.get("message"))
                    .and_then(JsonValue::as_str)
                {
                    self.stream_error = Some(msg.to_owned());
                }
            }
            "content_block_start" => {
                let idx = root
                    .get("index")
                    .and_then(JsonValue::as_u64_id)
                    .unwrap_or(0) as usize;
                if let Some(cb) = root.get("content_block")
                    && cb.get("type").and_then(JsonValue::as_str) == Some("tool_use")
                {
                    let slot = self.ensure_tool_slot(idx);
                    slot.id = cb
                        .get("id")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_owned();
                    slot.name = cb
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .to_owned();
                }
            }
            "content_block_delta" => {
                let idx = root
                    .get("index")
                    .and_then(JsonValue::as_u64_id)
                    .unwrap_or(0) as usize;
                let Some(d) = root.get("delta") else {
                    return;
                };
                match d.get("type").and_then(JsonValue::as_str).unwrap_or("") {
                    "text_delta" => {
                        if let Some(t) = d.get("text").and_then(JsonValue::as_str) {
                            self.is_thinking = false;
                            self.text.push_str(t);
                            delta.text.push_str(t);
                        }
                    }
                    "thinking_delta" => {
                        self.is_thinking = true;
                        delta.thinking = true;
                    }
                    "input_json_delta" => {
                        if let Some(pj) = d.get("partial_json").and_then(JsonValue::as_str) {
                            self.ensure_tool_slot(idx).args.push_str(pj);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn parse_gemini_event(&mut self, root: &JsonValue, delta: &mut StreamDelta) {
        if let Some(msg) = root
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(JsonValue::as_str)
        {
            self.stream_error = Some(msg.to_owned());
            return;
        }
        let Some(parts) = root
            .get("candidates")
            .and_then(JsonValue::as_arr)
            .and_then(|a| a.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(JsonValue::as_arr)
        else {
            return;
        };
        for part in parts {
            let is_thought = part
                .get("thought")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            if let Some(t) = part.get("text").and_then(JsonValue::as_str) {
                if is_thought {
                    self.is_thinking = true;
                    delta.thinking = true;
                } else {
                    self.is_thinking = false;
                    self.text.push_str(t);
                    delta.text.push_str(t);
                }
            }
            if let Some(fc) = part.get("functionCall")
                && let Some(name) = fc.get("name").and_then(JsonValue::as_str)
            {
                let idx = self.tool_calls.len();
                let args_json = fc
                    .get("args")
                    .map_or_else(|| "{}".to_owned(), JsonValue::to_json_string);
                let sig = part
                    .get("thoughtSignature")
                    .and_then(JsonValue::as_str)
                    .map(str::to_owned);
                self.tool_calls.push(PartialToolCall {
                    index: idx,
                    id: format!("gem_{}", idx + 1),
                    name: name.to_owned(),
                    args: args_json,
                    thought_signature: sig,
                });
            }
            extract_gemini_inline_part(part, &mut self.media);
        }
    }

    fn ensure_tool_slot(&mut self, index: usize) -> &mut PartialToolCall {
        if let Some(pos) = self.tool_calls.iter().position(|t| t.index == index) {
            return &mut self.tool_calls[pos];
        }
        self.tool_calls.push(PartialToolCall {
            index,
            ..PartialToolCall::default()
        });
        let last = self.tool_calls.len() - 1;
        &mut self.tool_calls[last]
    }
}
