//! `storage_kv` serialization and restoration for `CalcApp`.

use crate::json::{self, JsonWriter};
use crate::state::{AngleUnit, CalcApp, CalcMode, KV_KEY, LastEval, MAX_HISTORY};

impl CalcApp {
    pub(super) fn kv_set_req(&self) -> String {
        let mut payload = JsonWriter::with_capacity(512);
        payload
            .begin_object()
            .field_str(
                "mode",
                match self.mode {
                    CalcMode::Standard => "standard",
                    CalcMode::Scientific => "scientific",
                },
            )
            .field_str(
                "angle",
                match self.angle {
                    AngleUnit::Deg => "deg",
                    AngleUnit::Rad => "rad",
                },
            )
            .field_str("display", &self.display)
            .field_str("expr_line", &self.expr_line)
            .field_f64("last_ans", self.last_ans)
            .field_f64("memory", self.memory)
            .field_bool("has_memory", self.has_memory)
            .begin_field_array("history");
        for entry in self.history.iter().take(MAX_HISTORY) {
            payload
                .begin_object()
                .field_str("expr", &entry.expr)
                .field_str("result", &entry.result)
                .end_object();
        }
        payload.end_array().end_object();
        let val = payload.finish();
        let mut req = JsonWriter::with_capacity(val.len() + 64);
        req.begin_object()
            .field_str("op", "kv_set")
            .field_str("key", KV_KEY)
            .field_str("value", &val)
            .end_object();
        req.finish()
    }

    pub(crate) fn restore_from_kv(&mut self, raw: &str) {
        if let Some(m) = json::extract_str(raw, "mode") {
            self.mode = if m == "scientific" {
                CalcMode::Scientific
            } else {
                CalcMode::Standard
            };
        }
        if let Some(a) = json::extract_str(raw, "angle") {
            self.angle = if a == "deg" {
                AngleUnit::Deg
            } else {
                AngleUnit::Rad
            };
        }
        if let Some(d) = json::extract_str(raw, "display")
            && !d.is_empty()
        {
            self.display = d;
        }
        if let Some(e) = json::extract_str(raw, "expr_line") {
            self.expr_line = e;
        }
        if let Some(ans) = json::extract_f64(raw, "last_ans") {
            self.last_ans = ans;
            self.acc = ans;
        }
        if let Some(mem) = json::extract_f64(raw, "memory") {
            self.memory = mem;
        }
        if let Some(has_mem) = json::extract_bool(raw, "has_memory") {
            self.has_memory = has_mem;
        }
        self.last_eval = self
            .expr_line
            .strip_suffix(" =")
            .filter(|s| !s.is_empty())
            .map(|s| LastEval {
                expr: s.to_owned(),
                ans: 0.0,
                mem: self.memory,
            });
        self.history = json::extract_history(raw, MAX_HISTORY);
        self.fresh = true;
    }
}
