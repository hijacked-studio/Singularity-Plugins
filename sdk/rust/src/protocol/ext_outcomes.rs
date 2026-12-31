//! Builders for `PluginActionOutcome` (`on_action_triggered`) and
//! `PluginMcpToolCallOutcome` (`on_mcp_tool_call`).

use crate::json::JsonWriter;

/// Builder for JSON `PluginActionOutcome` returned from `on_action_triggered`.
#[derive(Debug, Default)]
pub struct ActionOutcomeBuilder {
    handled: bool,
    undo_label: Option<String>,
    ops: Vec<String>,
    open_panel_id: Option<String>,
    focus_element_id: Option<u64>,
    notice: Option<String>,
    host_requests: Vec<String>,
}

impl ActionOutcomeBuilder {
    #[must_use]
    pub fn handled(handled: bool) -> Self {
        Self {
            handled,
            ..Self::default()
        }
    }

    pub fn undo_label(&mut self, label: &str) -> &mut Self {
        self.undo_label = Some(label.to_owned());
        self
    }

    pub fn op_raw(&mut self, op_json: &str) -> &mut Self {
        self.ops.push(op_json.to_owned());
        self
    }

    pub fn open_panel(&mut self, panel_id: &str) -> &mut Self {
        self.open_panel_id = Some(panel_id.to_owned());
        self
    }

    pub fn focus_element(&mut self, element_id: u64) -> &mut Self {
        self.focus_element_id = Some(element_id);
        self
    }

    pub fn notice(&mut self, message: &str) -> &mut Self {
        self.notice = Some(message.to_owned());
        self
    }

    pub fn host_request_raw(&mut self, req_json: &str) -> &mut Self {
        self.host_requests.push(req_json.to_owned());
        self
    }

    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut w = JsonWriter::new();
        w.begin_object().field_bool("handled", self.handled);
        if let Some(lbl) = self.undo_label.as_deref() {
            w.field_str("undo_label", lbl);
        }
        super::push_raw_array(&mut w, "ops", &self.ops);
        write_shared_effects(
            &mut w,
            self.open_panel_id.as_deref(),
            self.focus_element_id,
            self.notice.as_deref(),
            &self.host_requests,
        );
        w.end_object();
        w.finish_bytes()
    }
}

/// Builder for JSON `PluginMcpToolCallOutcome` returned from `on_mcp_tool_call`.
#[derive(Debug, Default)]
pub struct McpToolOutcomeBuilder {
    ok: bool,
    result_json_raw: Option<String>,
    error: Option<String>,
    undo_label: Option<String>,
    board_ops: Vec<String>,
    open_panel_id: Option<String>,
    focus_element_id: Option<u64>,
    notice: Option<String>,
    host_requests: Vec<String>,
}

impl McpToolOutcomeBuilder {
    #[must_use]
    pub fn ok() -> Self {
        Self {
            ok: true,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn err(message: &str) -> Self {
        Self {
            ok: false,
            error: Some(message.to_owned()),
            ..Self::default()
        }
    }

    pub fn result_json_raw(&mut self, raw_json: &str) -> &mut Self {
        self.result_json_raw = Some(raw_json.to_owned());
        self
    }

    pub fn undo_label(&mut self, label: &str) -> &mut Self {
        self.undo_label = Some(label.to_owned());
        self
    }

    pub fn board_op_raw(&mut self, op_json: &str) -> &mut Self {
        self.board_ops.push(op_json.to_owned());
        self
    }

    pub fn open_panel(&mut self, panel_id: &str) -> &mut Self {
        self.open_panel_id = Some(panel_id.to_owned());
        self
    }

    pub fn focus_element(&mut self, element_id: u64) -> &mut Self {
        self.focus_element_id = Some(element_id);
        self
    }

    pub fn notice(&mut self, message: &str) -> &mut Self {
        self.notice = Some(message.to_owned());
        self
    }

    pub fn host_request_raw(&mut self, req_json: &str) -> &mut Self {
        self.host_requests.push(req_json.to_owned());
        self
    }

    #[must_use]
    pub fn finish(&self) -> Vec<u8> {
        let mut w = JsonWriter::new();
        w.begin_object().field_bool("ok", self.ok);
        if let Some(res) = self.result_json_raw.as_deref() {
            w.field_raw("result_json", res);
        }
        if let Some(err) = self.error.as_deref() {
            w.field_str("error", err);
        }
        if let Some(lbl) = self.undo_label.as_deref() {
            w.field_str("undo_label", lbl);
        }
        super::push_raw_array(&mut w, "board_ops", &self.board_ops);
        write_shared_effects(
            &mut w,
            self.open_panel_id.as_deref(),
            self.focus_element_id,
            self.notice.as_deref(),
            &self.host_requests,
        );
        w.end_object();
        w.finish_bytes()
    }
}

fn write_shared_effects(
    w: &mut JsonWriter,
    open_panel_id: Option<&str>,
    focus_element_id: Option<u64>,
    notice: Option<&str>,
    host_requests: &[String],
) {
    if let Some(pid) = open_panel_id {
        w.field_str("open_panel_id", pid);
    }
    if let Some(eid) = focus_element_id {
        w.field_u64("focus_element_id", eid);
    }
    if let Some(msg) = notice {
        w.field_str("notice", msg);
    }
    super::push_raw_array(w, "host_requests", host_requests);
}
