//! Pure `no_std` calculator state machine and button/key dispatcher.

use crate::arena::BufWriter;
pub(crate) use crate::calc_input::{BUTTONS, apply_binop, event_json_to_key, op_glyph};
use crate::calc_json::{
    extract_json_bool, extract_json_number, extract_json_str, parse_f64_ascii, write_f64,
};

const MAX_DISP: usize = 24;
const MAX_EXPR: usize = 48;

#[derive(Clone, Copy)]
pub(crate) struct CalcState {
    pub(crate) acc: f64,
    pub(crate) op: u8,
    pub(crate) fresh: bool,
    disp: [u8; MAX_DISP],
    disp_len: usize,
    expr: [u8; MAX_EXPR],
    expr_len: usize,
}

impl CalcState {
    pub(crate) const fn initial() -> Self {
        let mut disp = [0u8; MAX_DISP];
        disp[0] = b'0';
        Self {
            acc: 0.0,
            op: 0,
            fresh: true,
            disp,
            disp_len: 1,
            expr: [0u8; MAX_EXPR],
            expr_len: 0,
        }
    }

    pub(crate) fn display_bytes(&self) -> &[u8] {
        &self.disp[..self.disp_len]
    }

    pub(crate) fn display_str(&self) -> &str {
        core::str::from_utf8(self.display_bytes()).unwrap_or("0")
    }

    pub(crate) fn expr_str(&self) -> &str {
        core::str::from_utf8(&self.expr[..self.expr_len]).unwrap_or("")
    }

    fn set_disp(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(MAX_DISP);
        self.disp[..n].copy_from_slice(&bytes[..n]);
        self.disp_len = n;
    }

    fn set_expr(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(MAX_EXPR);
        self.expr[..n].copy_from_slice(&bytes[..n]);
        self.expr_len = n;
    }

    pub(crate) fn from_state_json(json: &[u8]) -> Self {
        let mut st = Self::initial();
        if let Some(v) = extract_json_number(json, b"\"acc\"")
            && v.is_finite()
        {
            st.acc = v;
        }
        if let Some(s) = extract_json_str(json, b"\"disp\"")
            && !s.is_empty()
        {
            st.set_disp(s);
        }
        if let Some(s) = extract_json_str(json, b"\"expr\"") {
            st.set_expr(s);
        }
        if let Some(b) = extract_json_bool(json, b"\"fresh\"") {
            st.fresh = b;
        }
        if let Some(s) = extract_json_str(json, b"\"op\"")
            && let Some(&first) = s.first()
            && matches!(first, b'+' | b'-' | b'*' | b'/')
        {
            st.op = first;
        }
        st
    }

    pub(crate) fn write_state_json<const N: usize>(&self, out: &mut BufWriter<N>) {
        out.push_str("{\"acc\":");
        write_f64(out, self.acc);
        out.push_str(",\"disp\":");
        out.push_json_escaped(self.display_bytes());
        out.push_str(",\"expr\":");
        out.push_json_escaped(&self.expr[..self.expr_len]);
        out.push_str(",\"fresh\":");
        out.push_str(if self.fresh { "true" } else { "false" });
        out.push_str(",\"op\":");
        if self.op != 0 {
            out.push_json_escaped(&[self.op]);
        } else {
            out.push_str("\"\"");
        }
        out.push_u8(b'}');
    }

    pub(crate) fn apply_port_value(&mut self, val: f64) -> bool {
        if !val.is_finite() {
            return false;
        }
        if self.op != 0 {
            let lhs = self.acc;
            let op = self.op;
            let res = apply_binop(lhs, op, val);
            let mut ew = BufWriter::<MAX_EXPR>::new();
            write_f64(&mut ew, lhs);
            ew.push_u8(b' ');
            ew.push_bytes(op_glyph(op).as_bytes());
            ew.push_u8(b' ');
            write_f64(&mut ew, val);
            ew.push_str(" =");
            self.set_expr(ew.as_slice());
            self.acc = if res.is_finite() { res } else { 0.0 };
            self.set_value_disp(res);
            self.fresh = true;
        } else {
            self.acc = val;
            self.set_value_disp(val);
            self.set_expr(b"<- input");
            self.fresh = true;
        }
        true
    }

    pub(crate) fn apply_button_key(&mut self, key: u8) -> bool {
        match key {
            b'0'..=b'9' => {
                self.push_digit(key);
                true
            }
            b'.' => {
                self.push_decimal();
                true
            }
            b'+' | b'-' | b'*' | b'/' => {
                self.push_op(key);
                true
            }
            b'=' => {
                self.evaluate();
                true
            }
            b'C' => {
                *self = Self::initial();
                true
            }
            b'S' => {
                self.toggle_sign();
                true
            }
            b'%' => {
                let cur = self.current_value();
                self.set_value_disp(cur / 100.0);
                true
            }
            b'B' => {
                self.backspace();
                true
            }
            _ => false,
        }
    }

    fn current_value(&self) -> f64 {
        parse_f64_ascii(self.display_bytes()).unwrap_or(0.0)
    }

    fn set_value_disp(&mut self, v: f64) {
        if !v.is_finite() {
            self.set_disp(b"Error");
            self.op = 0;
            self.fresh = true;
            return;
        }
        let mut w = BufWriter::<MAX_DISP>::new();
        write_f64(&mut w, if v == 0.0 { 0.0 } else { v });
        self.set_disp(w.as_slice());
    }

    fn push_digit(&mut self, d: u8) {
        if self.fresh || self.display_bytes() == b"0" || self.display_bytes() == b"Error" {
            self.disp[0] = d;
            self.disp_len = 1;
            self.fresh = false;
            return;
        }
        if self.disp_len < 16 {
            self.disp[self.disp_len] = d;
            self.disp_len += 1;
        }
    }

    fn push_decimal(&mut self) {
        if self.fresh || self.display_bytes() == b"Error" {
            self.set_disp(b"0.");
            self.fresh = false;
            return;
        }
        if !self.display_bytes().contains(&b'.') && self.disp_len < 15 {
            self.disp[self.disp_len] = b'.';
            self.disp_len += 1;
        }
    }

    fn backspace(&mut self) {
        if self.fresh || self.display_bytes() == b"Error" {
            return;
        }
        if self.disp_len <= 1 || (self.disp_len == 2 && self.disp[0] == b'-') {
            self.set_disp(b"0");
            self.fresh = true;
        } else {
            self.disp_len -= 1;
        }
    }

    fn toggle_sign(&mut self) {
        if self.display_bytes() == b"0" || self.display_bytes() == b"Error" {
            return;
        }
        let v = -self.current_value();
        self.set_value_disp(v);
    }

    fn push_op(&mut self, next_op: u8) {
        if self.display_bytes() == b"Error" {
            *self = Self::initial();
        }
        if self.op != 0 && !self.fresh {
            let res = apply_binop(self.acc, self.op, self.current_value());
            self.acc = if res.is_finite() { res } else { 0.0 };
            self.set_value_disp(res);
            if self.display_bytes() == b"Error" {
                return;
            }
        } else {
            self.acc = self.current_value();
        }
        self.op = next_op;
        self.fresh = true;
        let mut ew = BufWriter::<MAX_EXPR>::new();
        write_f64(&mut ew, self.acc);
        ew.push_u8(b' ');
        ew.push_bytes(op_glyph(next_op).as_bytes());
        self.set_expr(ew.as_slice());
    }

    fn evaluate(&mut self) {
        if self.op == 0 {
            return;
        }
        let rhs = self.current_value();
        let op = self.op;
        let lhs = self.acc;
        let res = apply_binop(lhs, op, rhs);
        let mut ew = BufWriter::<MAX_EXPR>::new();
        write_f64(&mut ew, lhs);
        ew.push_u8(b' ');
        ew.push_bytes(op_glyph(op).as_bytes());
        ew.push_u8(b' ');
        write_f64(&mut ew, rhs);
        ew.push_str(" =");
        self.set_expr(ew.as_slice());
        self.op = 0;
        self.fresh = true;
        self.acc = if res.is_finite() { res } else { 0.0 };
        self.set_value_disp(res);
    }
}
