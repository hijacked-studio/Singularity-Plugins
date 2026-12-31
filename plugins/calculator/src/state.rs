//! Pure calculator state machine shared by the HUD panel and Flyweight canvas card.

use singularity_plugin_sdk::{
    JsonWriter, json_extract_bool, json_extract_f64, json_extract_str_unescaped,
};

pub(crate) use crate::calc_types::{CalcKey, TapeEntry};
use crate::expr::{
    EvalError, MAX_EXPR_BYTES, append_sanitized_paste, eval_expr, eval_preview, format_number,
};

const MAX_EXPR_CHARS: usize = MAX_EXPR_BYTES;
pub(crate) const MAX_TAPE_ENTRIES: usize = 64;

/// Complete state of a calculator instance.
#[derive(Debug, Clone)]
pub(crate) struct CalcState {
    pub(crate) expr: String,
    pub(crate) display: String,
    pub(crate) last_expr: String,
    pub(crate) last_value: f64,
    pub(crate) memory: f64,
    pub(crate) deg_mode: bool,
    pub(crate) just_evaluated: bool,
    pub(crate) error: Option<&'static str>,
    pub(crate) tape: Vec<TapeEntry>,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            expr: String::new(),
            display: "0".to_owned(),
            last_expr: String::new(),
            last_value: 0.0,
            memory: 0.0,
            deg_mode: true,
            just_evaluated: false,
            error: None,
            tape: Vec::new(),
        }
    }
}

impl CalcState {
    /// Applies a calculator key and updates expression/result/error state.
    pub(crate) fn press_key(&mut self, key: CalcKey) {
        match key {
            CalcKey::Digit(d) => self.push_digit(d),
            CalcKey::Dot => self.push_dot(),
            CalcKey::Add => self.push_operator('+'),
            CalcKey::Sub => self.push_operator('-'),
            CalcKey::Mul => self.push_operator('*'),
            CalcKey::Div => self.push_operator('/'),
            CalcKey::Power => self.push_operator('^'),
            CalcKey::Equals => self.evaluate(),
            CalcKey::Clear => self.clear_all(),
            CalcKey::Backspace => self.backspace(),
            CalcKey::Negate => self.negate(),
            CalcKey::Percent => self.push_postfix('%'),
            CalcKey::Factorial => self.push_postfix('!'),
            CalcKey::LParen => self.push_token("(", true),
            CalcKey::RParen => self.push_token(")", false),
            CalcKey::Sqrt => self.push_token("sqrt(", true),
            CalcKey::Sin => self.push_token("sin(", true),
            CalcKey::Cos => self.push_token("cos(", true),
            CalcKey::Tan => self.push_token("tan(", true),
            CalcKey::Ln => self.push_token("ln(", true),
            CalcKey::Log => self.push_token("log(", true),
            CalcKey::Abs => self.push_token("abs(", true),
            CalcKey::Square => self.push_token("^2", false),
            CalcKey::Reciprocal => self.apply_reciprocal(),
            CalcKey::Pi => self.push_token("pi", true),
            CalcKey::Euler => self.push_token("e", true),
            CalcKey::Ans => self.push_token("ans", true),
            CalcKey::ToggleDeg => {
                self.deg_mode = !self.deg_mode;
                self.error = None;
            }
            CalcKey::MemClear | CalcKey::MemRecall | CalcKey::MemAdd | CalcKey::MemSub => {
                self.apply_memory_key(key);
            }
        }
    }

    /// Sanitizes and appends pasted text containing math characters.
    pub(crate) fn apply_text_paste(&mut self, text: &str) {
        self.reset_if_finished();
        append_sanitized_paste(&mut self.expr, text, MAX_EXPR_CHARS);
    }

    /// Recalls a tape entry by newest-first display index.
    pub(crate) fn recall_tape(&mut self, idx: usize) {
        let Some(e) = self.tape.get(idx) else { return };
        self.expr.clone_from(&e.result);
        self.display.clone_from(&e.result);
        self.last_expr.clone_from(&e.expr);
        self.last_value = e.value;
        self.just_evaluated = false;
        self.error = None;
    }

    pub(crate) fn clear_tape(&mut self) {
        self.tape.clear();
    }

    /// Computes a live preview string when the active expression differs from the display.
    #[must_use]
    pub(crate) fn live_preview(&self) -> Option<String> {
        if self.expr.is_empty() || self.just_evaluated || self.error.is_some() {
            return None;
        }
        let val = format_number(eval_preview(&self.expr, self.last_value, self.deg_mode)?);
        (val != self.expr).then_some(val)
    }

    /// Replaces ASCII operators with readable math glyphs for display.
    #[must_use]
    pub(crate) fn pretty_text(src: &str) -> String {
        src.chars()
            .map(|ch| match ch {
                '*' => '×',
                '/' => '÷',
                '-' => '−',
                other => other,
            })
            .collect()
    }

    /// Current numeric value if finite, used for reactive output ports.
    #[must_use]
    pub(crate) fn active_number(&self) -> Option<f64> {
        if self.error.is_some() {
            return None;
        }
        if self.expr.is_empty() || self.just_evaluated {
            return self.last_value.is_finite().then_some(self.last_value);
        }
        eval_preview(&self.expr, self.last_value, self.deg_mode)
    }

    /// Serializes minimal persisted element JSON for Flyweight canvas elements.
    #[must_use]
    pub(crate) fn export_element_state_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("expr", &self.expr)
            .field_str("result", &self.display)
            .field_bool("deg", self.deg_mode)
            .field_bool("evaluated", self.just_evaluated)
            .field_f32("ans", self.last_value as f32);
        if let Some(err) = self.error {
            w.field_str("error", err);
        }
        w.end_object();
        w.finish_string()
    }

    /// Reconstructs a stateless canvas element's [`CalcState`] from JSON.
    #[must_use]
    pub(crate) fn from_element_state_json(raw: &str) -> Self {
        let display = json_extract_str_unescaped(raw, "result").unwrap_or_else(|| "0".to_owned());
        let last_value = json_extract_f64(raw, "ans")
            .filter(|v| v.is_finite())
            .or_else(|| display.parse::<f64>().ok().filter(|v| v.is_finite()))
            .unwrap_or(0.0);
        Self {
            expr: json_extract_str_unescaped(raw, "expr").unwrap_or_default(),
            display,
            last_value,
            deg_mode: json_extract_bool(raw, "deg").unwrap_or(true),
            just_evaluated: json_extract_bool(raw, "evaluated").unwrap_or(false),
            ..Self::default()
        }
    }

    fn reset_if_finished(&mut self) {
        if self.just_evaluated || self.error.is_some() {
            self.expr.clear();
            self.just_evaluated = false;
            self.error = None;
        }
    }

    fn push_digit(&mut self, d: char) {
        self.reset_if_finished();
        if self.expr.chars().count() < MAX_EXPR_CHARS {
            self.expr.push(d);
        }
    }

    fn push_dot(&mut self) {
        self.reset_if_finished();
        let seg = self
            .expr
            .rsplit(['+', '-', '*', '/', '^', '(', ')', ' '])
            .next()
            .unwrap_or("");
        if seg.contains('.') {
            return;
        }
        if seg.is_empty() {
            self.expr.push('0');
        }
        if self.expr.chars().count() < MAX_EXPR_CHARS {
            self.expr.push('.');
        }
    }

    fn push_operator(&mut self, op: char) {
        if self.error.is_some() {
            self.error = None;
            self.expr.clear();
        }
        if self.just_evaluated {
            self.expr.clone_from(&self.display);
            self.just_evaluated = false;
        } else if self.expr.is_empty() {
            if op == '-' {
                self.expr.push('-');
                return;
            }
            self.expr.clone_from(&self.display);
        }
        if matches!(self.expr.chars().last(), Some('+' | '-' | '*' | '/' | '^')) {
            self.expr.pop();
        }
        if self.expr.chars().count() < MAX_EXPR_CHARS {
            self.expr.push(op);
        }
    }

    fn push_postfix(&mut self, ch: char) {
        if self.error.is_some() {
            return;
        }
        if self.just_evaluated {
            self.expr.clone_from(&self.display);
            self.just_evaluated = false;
        }
        if !self.expr.is_empty() && self.expr.chars().count() < MAX_EXPR_CHARS {
            self.expr.push(ch);
        }
    }

    fn push_token(&mut self, token: &str, reset_on_eval: bool) {
        if self.error.is_some() && !reset_on_eval {
            return;
        }
        if self.error.is_some() || (reset_on_eval && self.just_evaluated) {
            self.expr.clear();
            self.just_evaluated = false;
            self.error = None;
        } else if self.just_evaluated {
            self.expr.clone_from(&self.display);
            self.just_evaluated = false;
        }
        if self.expr.chars().count() + token.len() <= MAX_EXPR_CHARS {
            self.expr.push_str(token);
        }
    }

    fn apply_reciprocal(&mut self) {
        if self.error.is_some() {
            return;
        }
        let base = if self.expr.is_empty() || self.just_evaluated {
            &self.display
        } else {
            &self.expr
        };
        let next = format!("1/({base})");
        if next.chars().count() <= MAX_EXPR_CHARS {
            self.expr = next;
            self.just_evaluated = false;
            self.evaluate();
        }
    }

    fn negate(&mut self) {
        if self.error.is_some() {
            self.error = None;
            return;
        }
        if self.expr.is_empty() || self.just_evaluated {
            if self.last_value != 0.0 {
                self.last_value = -self.last_value;
                self.display = format_number(self.last_value);
                self.expr.clone_from(&self.display);
                self.just_evaluated = false;
            } else {
                self.expr = "-".to_owned();
            }
        } else if let Some(s) = self
            .expr
            .strip_prefix("-(")
            .and_then(|s| s.strip_suffix(')'))
        {
            self.expr = s.to_owned();
        } else if let Some(s) = self.expr.strip_prefix('-') {
            self.expr = s.to_owned();
        } else if self.expr.chars().count() + 3 <= MAX_EXPR_CHARS {
            self.expr = format!("-({})", self.expr);
        }
    }

    fn clear_all(&mut self) {
        self.expr.clear();
        self.display = "0".to_owned();
        self.last_expr.clear();
        self.just_evaluated = false;
        self.error = None;
    }

    fn backspace(&mut self) {
        if self.error.is_some() || self.just_evaluated {
            self.error = None;
            self.just_evaluated = false;
            self.expr.clear();
        } else {
            self.expr.pop();
        }
    }

    fn evaluate(&mut self) {
        if self.expr.is_empty() {
            return;
        }
        let source = self.expr.clone();
        match eval_expr(&source, self.last_value, self.deg_mode) {
            Ok(val) => {
                let result = format_number(val);
                let expr = Self::pretty_text(&source);
                self.last_expr.clone_from(&expr);
                self.last_value = val;
                self.display.clone_from(&result);
                self.expr.clone_from(&result);
                self.just_evaluated = true;
                self.error = None;
                self.tape.insert(
                    0,
                    TapeEntry {
                        expr,
                        result,
                        value: val,
                    },
                );
                self.tape.truncate(MAX_TAPE_ENTRIES);
            }
            Err(EvalError::Empty) => {}
            Err(err) => {
                self.error = Some(err.message());
                self.just_evaluated = false;
            }
        }
    }

    fn apply_memory_key(&mut self, key: CalcKey) {
        match key {
            CalcKey::MemClear => self.memory = 0.0,
            CalcKey::MemRecall => {
                let f = format_number(self.memory);
                self.expr.clone_from(&f);
                self.display = f;
                self.just_evaluated = false;
                self.error = None;
            }
            CalcKey::MemAdd | CalcKey::MemSub => {
                let Some(v) = self.active_number() else {
                    return;
                };
                let next = if key == CalcKey::MemAdd {
                    self.memory + v
                } else {
                    self.memory - v
                };
                if next.is_finite() {
                    self.memory = next;
                }
            }
            _ => {}
        }
    }
}
