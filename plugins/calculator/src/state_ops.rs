//! Arithmetic, scientific, memory, expression, and history operations on `CalcApp`.

use crate::expr::{self, EvalEnv};
use crate::expr_funcs;
use crate::json::format_f64;
use crate::state::{CalcApp, HistoryEntry, LastEval, MAX_HISTORY};
use crate::ui;

impl CalcApp {
    pub(super) fn apply_sci_or_keypad(&mut self, node_id: u32) -> Option<bool> {
        if let Some(sci_key) = ui::sci_key_for_node(node_id) {
            return Some(self.apply_sci(sci_key));
        }
        let key = ui::keypad_key_for_node(node_id)?;
        Some(self.apply_key(key))
    }

    fn apply_sci(&mut self, key: &str) -> bool {
        if !self.expr_draft.is_empty() {
            return self.apply_sci_to_draft(key);
        }
        match key {
            "pi" => {
                self.display = format_f64(std::f64::consts::PI);
                self.fresh = true;
                false
            }
            "e" => {
                self.display = format_f64(std::f64::consts::E);
                self.fresh = true;
                false
            }
            "(" => {
                self.start_paren_draft();
                false
            }
            ")" => false,
            "pow" => {
                self.push_op('^');
                false
            }
            "sq" => self.apply_unary_custom("sqr", |x| Ok(x * x)),
            "inv" => self.apply_unary_custom("1/", |x| {
                if x == 0.0 {
                    Err("Division by zero")
                } else {
                    Ok(1.0 / x)
                }
            }),
            "fact" => self.apply_unary_custom("fact", expr_funcs::factorial),
            fn_name => {
                let unit = self.angle;
                let label = format!("{fn_name}({})", self.display);
                self.last_eval = Some(LastEval {
                    expr: label.clone(),
                    ans: self.last_ans,
                    mem: self.memory,
                });
                self.finish_unary(
                    &label,
                    expr_funcs::apply_func(fn_name, self.current_value(), unit),
                )
            }
        }
    }

    fn start_paren_draft(&mut self) {
        if let Some(op) = self.pending_op.take() {
            if self.fresh {
                self.expr_draft = format!("{} {op} (", format_f64(self.acc));
            } else {
                self.expr_draft = format!("{} {op} {}(", format_f64(self.acc), self.display);
            }
            self.fresh = true;
        } else if !self.fresh && self.display != "Error" {
            self.expr_draft = format!("{}(", self.display);
            self.fresh = true;
        } else {
            self.expr_draft.push('(');
        }
    }

    fn apply_sci_to_draft(&mut self, key: &str) -> bool {
        match key {
            "pi" => self.expr_draft.push_str("pi"),
            "e" => self.expr_draft.push('e'),
            "(" | ")" => self.expr_draft.push_str(key),
            "pow" => self.expr_draft.push('^'),
            "sq" => self.expr_draft.push_str("^2"),
            "inv" => self.expr_draft.push_str("^(-1)"),
            "fact" => self.expr_draft.push('!'),
            fn_name => {
                self.expr_draft.push_str(fn_name);
                self.expr_draft.push('(');
            }
        }
        false
    }

    fn apply_unary_custom(
        &mut self,
        label: &str,
        f: impl FnOnce(f64) -> Result<f64, &'static str>,
    ) -> bool {
        let cur = self.current_value();
        let expr_str = if label == "fact" {
            format!("{}!", self.display)
        } else if label == "1/" {
            format!("1/({})", self.display)
        } else {
            format!("({})²", self.display)
        };
        self.last_eval = Some(LastEval {
            expr: expr_str.clone(),
            ans: self.last_ans,
            mem: self.memory,
        });
        self.finish_unary(&expr_str, f(cur))
    }

    fn finish_unary(&mut self, expr_label: &str, res: Result<f64, &'static str>) -> bool {
        match res {
            Ok(v) if v.is_finite() => {
                let formatted = format_f64(v);
                self.expr_line = format!("{expr_label} =");
                self.display = formatted.clone();
                self.status = None;
                self.last_ans = v;
                self.acc = v;
                self.pending_op = None;
                self.fresh = true;
                self.push_history(expr_label, &formatted);
                true
            }
            Ok(_) => {
                self.set_error("Overflow");
                false
            }
            Err(msg) => {
                self.set_error(msg);
                false
            }
        }
    }

    pub(crate) fn apply_key(&mut self, key: char) -> bool {
        if !self.expr_draft.is_empty() {
            return self.apply_key_to_draft(key);
        }
        match key {
            '0'..='9' => {
                self.push_digit(key);
                false
            }
            '.' => {
                self.push_decimal();
                false
            }
            '+' | '-' | '*' | '/' | '^' => {
                self.push_op(key);
                false
            }
            '=' => self.evaluate_pending(),
            'C' => {
                self.clear_entry_or_all();
                false
            }
            'S' => {
                let cur = self.current_value();
                if cur != 0.0 {
                    self.display = format_f64(-cur);
                }
                false
            }
            '%' => {
                self.display = format_f64(self.current_value() / 100.0);
                self.fresh = true;
                false
            }
            'B' => {
                self.backspace();
                false
            }
            _ => false,
        }
    }

    fn apply_key_to_draft(&mut self, key: char) -> bool {
        match key {
            '0'..='9' | '.' | '+' | '-' | '*' | '/' | '^' | '%' => {
                self.expr_draft.push(key);
                false
            }
            '=' => self.evaluate_expression_input(),
            'B' => {
                self.expr_draft.pop();
                false
            }
            'C' => {
                self.expr_draft.clear();
                self.status = None;
                false
            }
            'S' => {
                if let Some(rest) = self.expr_draft.strip_prefix('-') {
                    self.expr_draft = rest.to_owned();
                } else {
                    self.expr_draft.insert(0, '-');
                }
                false
            }
            _ => false,
        }
    }

    fn clear_entry_or_all(&mut self) {
        self.status = None;
        if self.clear_label() == "CE" {
            self.display = "0".to_owned();
            self.fresh = true;
        } else {
            self.acc = 0.0;
            self.pending_op = None;
            self.fresh = true;
            self.display = "0".to_owned();
            self.expr_line.clear();
            self.expr_draft.clear();
            self.last_eval = None;
        }
    }

    pub(super) fn current_value(&self) -> f64 {
        self.display.parse::<f64>().unwrap_or(0.0)
    }

    fn set_error(&mut self, msg: &str) {
        self.display = "Error".to_owned();
        self.status = Some((msg.to_owned(), true));
        self.pending_op = None;
        self.fresh = true;
    }

    fn push_digit(&mut self, d: char) {
        if self.fresh || self.display == "0" || self.display == "Error" {
            self.display = d.to_string();
            self.fresh = false;
        } else if self.display.len() < 18 {
            self.display.push(d);
        }
    }

    fn push_decimal(&mut self) {
        if self.fresh || self.display == "Error" {
            self.display = "0.".to_owned();
            self.fresh = false;
        } else if !self.display.contains('.') && self.display.len() < 17 {
            self.display.push('.');
        }
    }

    fn backspace(&mut self) {
        if self.fresh || self.display == "Error" {
            return;
        }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_owned();
            self.fresh = true;
        }
    }

    fn push_op(&mut self, op: char) {
        if self.display == "Error" {
            self.display = "0".to_owned();
        }
        if let Some(prev) = self.pending_op
            && !self.fresh
        {
            match apply_binop(self.acc, prev, self.current_value()) {
                Ok(v) => {
                    self.acc = v;
                    self.display = format_f64(v);
                }
                Err(msg) => {
                    self.set_error(msg);
                    return;
                }
            }
        } else {
            self.acc = self.current_value();
        }
        self.pending_op = Some(op);
        self.fresh = true;
        self.expr_line = format!("{} {}", format_f64(self.acc), op_glyph(op));
    }

    fn evaluate_pending(&mut self) -> bool {
        let Some(op) = self.pending_op else {
            return false;
        };
        let lhs = self.acc;
        let rhs = self.current_value();
        let expr_label = format!("{} {} {}", format_f64(lhs), op_glyph(op), format_f64(rhs));
        self.last_eval = Some(LastEval {
            expr: expr_label.clone(),
            ans: self.last_ans,
            mem: self.memory,
        });
        match apply_binop(lhs, op, rhs) {
            Ok(v) => self.commit_result(&expr_label, v, false),
            Err(msg) => {
                self.set_error(msg);
                false
            }
        }
    }

    pub(super) fn evaluate_expression_input(&mut self) -> bool {
        let expr_text = self.expr_draft.trim().to_owned();
        if expr_text.is_empty() {
            return false;
        }
        let env = EvalEnv {
            angle: self.angle,
            ans: self.last_ans,
            mem: self.memory,
        };
        self.last_eval = Some(LastEval {
            expr: expr_text.clone(),
            ans: self.last_ans,
            mem: self.memory,
        });
        match expr::eval(&expr_text, env) {
            Ok(v) => self.commit_result(&expr_text, v, true),
            Err(msg) => {
                self.set_error(msg);
                false
            }
        }
    }

    fn commit_result(&mut self, expr_label: &str, v: f64, clear_draft: bool) -> bool {
        let res_str = format_f64(v);
        self.expr_line = format!("{expr_label} =");
        self.display = res_str.clone();
        self.status = None;
        if clear_draft {
            self.expr_draft.clear();
        }
        self.last_ans = v;
        self.acc = v;
        self.pending_op = None;
        self.fresh = true;
        self.push_history(expr_label, &res_str);
        true
    }

    fn push_history(&mut self, expr: &str, result: &str) {
        self.history.insert(
            0,
            HistoryEntry {
                expr: expr.to_owned(),
                result: result.to_owned(),
            },
        );
        self.history.truncate(MAX_HISTORY);
    }
}

fn apply_binop(lhs: f64, op: char, rhs: f64) -> Result<f64, &'static str> {
    match op {
        '+' => expr_funcs::check_finite(lhs + rhs),
        '-' => expr_funcs::check_finite(lhs - rhs),
        '*' => expr_funcs::check_finite(lhs * rhs),
        '/' => {
            if rhs == 0.0 {
                return Err("Division by zero");
            }
            expr_funcs::check_finite(lhs / rhs)
        }
        '^' => expr_funcs::eval_pow(lhs, rhs),
        _ => Ok(rhs),
    }
}

fn op_glyph(op: char) -> &'static str {
    match op {
        '+' => "+",
        '-' => "−",
        '*' => "×",
        '/' => "÷",
        '^' => "^",
        _ => "",
    }
}
