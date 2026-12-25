//! State machine and event dispatch for the Calculator v2.0.0 HUD overlay.

use crate::json::{self, JsonWriter};
use crate::ui;

pub(crate) const KV_KEY: &str = "calc_state_v2";
pub(crate) const MAX_HISTORY: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CalcMode {
    Standard,
    Scientific,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AngleUnit {
    Deg,
    Rad,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HistoryEntry {
    pub(crate) expr: String,
    pub(crate) result: String,
}

pub(crate) struct CalcApp {
    pub(crate) acc: f64,
    pub(crate) pending_op: Option<char>,
    pub(crate) fresh: bool,
    pub(crate) display: String,
    pub(crate) expr_line: String,
    pub(crate) last_ans: f64,
    pub(crate) memory: f64,
    pub(crate) has_memory: bool,
    pub(crate) mode: CalcMode,
    pub(crate) angle: AngleUnit,
    pub(crate) expr_draft: String,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) history_open: bool,
    pub(crate) status: Option<(String, bool)>,
    req_seq: u64,
}

impl CalcApp {
    pub(crate) fn new() -> Self {
        Self {
            acc: 0.0,
            pending_op: None,
            fresh: true,
            display: "0".to_owned(),
            expr_line: String::new(),
            last_ans: 0.0,
            memory: 0.0,
            has_memory: false,
            mode: CalcMode::Standard,
            angle: AngleUnit::Deg,
            expr_draft: String::new(),
            history: Vec::new(),
            history_open: false,
            status: None,
            req_seq: 10,
        }
    }

    pub(crate) fn clear_label(&self) -> &'static str {
        if !self.fresh && self.pending_op.is_some() {
            "CE"
        } else {
            "AC"
        }
    }

    pub(crate) fn handle_panel_event(&mut self, ev: &str) -> String {
        match json::extract_str(ev, "type").as_deref() {
            Some("mount") => {
                let mut req = JsonWriter::with_capacity(96);
                req.begin_object()
                    .field_str("op", "kv_get")
                    .field_u64("req_id", 1)
                    .field_str("key", KV_KEY)
                    .end_object();
                self.outcome_tree(Some(req.finish()))
            }
            Some("kv_value") => {
                if let Some(raw) = json::extract_str(ev, "value") {
                    self.restore_from_kv(&raw);
                }
                self.outcome_tree(None)
            }
            Some("board_ops_result") => {
                let ok = json::extract_bool(ev, "ok").unwrap_or(false);
                if ok {
                    self.status = Some(("Pinned to canvas".to_owned(), false));
                } else {
                    let msg = json::extract_str(ev, "error")
                        .unwrap_or_else(|| "Grant board.write permission to pin".to_owned());
                    self.status = Some((msg, true));
                }
                self.outcome_tree(None)
            }
            Some("ui") => self.handle_ui_event(ev),
            _ => "{}".to_owned(),
        }
    }

    fn handle_ui_event(&mut self, ev: &str) -> String {
        let Some(node_id) = json::extract_u32(ev, "node_id") else {
            return "{}".to_owned();
        };
        let event_name = json::extract_str(ev, "event");
        match event_name.as_deref() {
            Some("text_changed") if node_id == ui::NODE_EXPR_INPUT => {
                self.expr_draft = json::extract_str(ev, "value").unwrap_or_default();
                // Preserve native TextInput focus and caret position by omitting ui_tree.
                "{}".to_owned()
            }
            Some("submitted") if node_id == ui::NODE_EXPR_INPUT => {
                self.expr_draft = json::extract_str(ev, "value").unwrap_or_default();
                let changed = self.evaluate_expression_input();
                self.outcome_tree(changed.then(|| self.kv_set_req()))
            }
            Some("selected") if node_id == ui::NODE_TABS => {
                let idx = json::extract_u32(ev, "index").unwrap_or(0);
                self.mode = if idx == 1 {
                    CalcMode::Scientific
                } else {
                    CalcMode::Standard
                };
                self.outcome_tree(Some(self.kv_set_req()))
            }
            Some("toggled") if node_id == ui::NODE_HISTORY_COLLAPSIBLE => {
                self.history_open = json::extract_bool(ev, "checked").unwrap_or(false);
                self.outcome_tree(None)
            }
            Some("clicked") => self.handle_click(node_id),
            _ => "{}".to_owned(),
        }
    }

    fn handle_click(&mut self, node_id: u32) -> String {
        self.status = None;
        if node_id == ui::NODE_BTN_ANGLE {
            self.angle = match self.angle {
                AngleUnit::Deg => AngleUnit::Rad,
                AngleUnit::Rad => AngleUnit::Deg,
            };
            return self.outcome_tree(Some(self.kv_set_req()));
        }
        if node_id == ui::NODE_BTN_PIN {
            return self.build_pin_outcome();
        }
        if node_id == ui::NODE_HISTORY_CLEAR {
            self.history.clear();
            return self.outcome_tree(Some(self.kv_set_req()));
        }
        if (ui::NODE_HISTORY_ROW_BASE..ui::NODE_HISTORY_ROW_BASE + MAX_HISTORY as u32)
            .contains(&node_id)
        {
            let idx = (node_id - ui::NODE_HISTORY_ROW_BASE) as usize;
            if let Some(entry) = self.history.get(idx).cloned() {
                self.display = entry.result;
                self.expr_line = format!("{} =", entry.expr);
                self.fresh = true;
                self.pending_op = None;
                self.acc = self.current_value();
                return self.outcome_tree(Some(self.kv_set_req()));
            }
            return "{}".to_owned();
        }
        if (ui::NODE_MEM_MC..=ui::NODE_MEM_MS).contains(&node_id) {
            self.apply_memory(node_id);
            return self.outcome_tree(Some(self.kv_set_req()));
        }
        if let Some(save_kv) = self.apply_sci_or_keypad(node_id) {
            return self.outcome_tree(save_kv.then(|| self.kv_set_req()));
        }
        "{}".to_owned()
    }

    fn build_pin_outcome(&mut self) -> String {
        let text = if self.expr_line.is_empty() {
            self.display.clone()
        } else {
            format!("{} {}", self.expr_line, self.display)
        };
        let req_id = self.next_req_id();
        let mut w = JsonWriter::with_capacity(512);
        w.begin_object()
            .field_str("op", "commit_board_ops")
            .field_u64("req_id", req_id)
            .field_str("undo_label", "Pin Calculator Result")
            .begin_field_array("ops")
            .begin_object()
            .field_str("kind", "create_sticky_note")
            .field_str("text", &text)
            .field_f32("offset_x", 0.0)
            .field_f32("offset_y", 0.0)
            .end_object()
            .end_array()
            .end_object();
        self.outcome_tree(Some(w.finish()))
    }

    fn next_req_id(&mut self) -> u64 {
        self.req_seq = self.req_seq.saturating_add(1);
        self.req_seq
    }

    fn outcome_tree(&self, host_req: Option<String>) -> String {
        let mut w = JsonWriter::with_capacity(4096);
        w.begin_object().field_raw("ui_tree", &ui::build_tree(self));
        if let Some(req) = host_req {
            w.field_raw("host_requests", &format!("[{req}]"));
        }
        w.end_object();
        w.finish()
    }
}
