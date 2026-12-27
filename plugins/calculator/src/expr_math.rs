//! Math error types, scientific functions, factorial, live preview, and number formatting.

use crate::expr::{MAX_DEPTH, MAX_EXPR_BYTES, eval_expr};

/// Typed expression evaluation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EvalError {
    Empty,
    Syntax,
    DivByZero,
    Domain,
    Overflow,
}

impl EvalError {
    #[must_use]
    pub(crate) const fn message(self) -> &'static str {
        match self {
            Self::Empty => "Enter expression",
            Self::Syntax => "Syntax error",
            Self::DivByZero => "Cannot divide by zero",
            Self::Domain => "Math domain error",
            Self::Overflow => "Overflow",
        }
    }
}

/// Evaluates a live preview, automatically closing unbalanced `(` when safe.
pub(crate) fn eval_preview(input: &str, ans: f64, deg_mode: bool) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_EXPR_BYTES {
        return None;
    }
    let mut balance = 0isize;
    for ch in trimmed.chars() {
        if ch == '(' {
            balance += 1;
        } else if ch == ')' {
            balance -= 1;
        }
    }
    if balance < 0 || balance > MAX_DEPTH as isize {
        return None;
    }
    let mut closed = trimmed.to_owned();
    for _ in 0..balance {
        closed.push(')');
    }
    eval_expr(&closed, ans, deg_mode).ok()
}

/// Formats finite floats cleanly, suppressing `-0.0` and binary rounding noise.
#[must_use]
pub(crate) fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "Error".to_owned();
    }
    let v = if value.abs() < 1e-14 { 0.0 } else { value };
    let abs = v.abs();
    if abs > 0.0 && !(1e-7..1e12).contains(&abs) {
        return format_scientific(v);
    }
    let Ok(parsed) = format!("{v:.11}").parse::<f64>() else {
        return "Error".to_owned();
    };
    let p_abs = parsed.abs();
    if p_abs < 1e-14 {
        return "0".to_owned();
    }
    if parsed.fract().abs() < 1e-11 && p_abs < 1e12 {
        return format!("{parsed:.0}");
    }
    let sig = trim_float_str(&format!("{parsed:.11}"));
    trim_sig_digits(&sig, parsed)
}

pub(crate) fn check_finite(val: f64) -> Result<f64, EvalError> {
    if val.is_finite() {
        Ok(val)
    } else {
        Err(EvalError::Overflow)
    }
}

pub(crate) fn apply_func(name: &str, arg: f64, deg_mode: bool) -> Result<f64, EvalError> {
    let out = apply_trig(name, arg, deg_mode)
        .or_else(|| apply_hyperbolic(name, arg))
        .or_else(|| apply_log_and_misc(name, arg))
        .unwrap_or(Err(EvalError::Syntax))?;
    check_finite(out)
}

fn apply_trig(name: &str, arg: f64, deg_mode: bool) -> Option<Result<f64, EvalError>> {
    let to_rad = |a: f64| if deg_mode { a.to_radians() } else { a };
    let from_rad = |r: f64| if deg_mode { r.to_degrees() } else { r };
    let out = match name {
        "sin" if deg_mode && (arg % 180.0).abs() < 1e-12 => 0.0,
        "sin" => to_rad(arg).sin(),
        "cos" if deg_mode && ((arg - 90.0) % 180.0).abs() < 1e-12 => 0.0,
        "cos" => to_rad(arg).cos(),
        "tan" if deg_mode && ((arg - 90.0) % 180.0).abs() < 1e-12 => {
            return Some(Err(EvalError::Domain));
        }
        "tan" => to_rad(arg).tan(),
        "asin" | "acos" if !(-1.0..=1.0).contains(&arg) => return Some(Err(EvalError::Domain)),
        "asin" => from_rad(arg.asin()),
        "acos" => from_rad(arg.acos()),
        "atan" => from_rad(arg.atan()),
        _ => return None,
    };
    Some(Ok(out))
}

fn apply_hyperbolic(name: &str, arg: f64) -> Option<Result<f64, EvalError>> {
    let out = match name {
        "sinh" => arg.sinh(),
        "cosh" => arg.cosh(),
        "tanh" => arg.tanh(),
        "asinh" => arg.asinh(),
        "acosh" if arg < 1.0 => return Some(Err(EvalError::Domain)),
        "acosh" => arg.acosh(),
        "atanh" if arg.abs() >= 1.0 => return Some(Err(EvalError::Domain)),
        "atanh" => arg.atanh(),
        _ => return None,
    };
    Some(Ok(out))
}

fn apply_log_and_misc(name: &str, arg: f64) -> Option<Result<f64, EvalError>> {
    let out = match name {
        "ln" | "log" | "log10" | "log2" if arg <= 0.0 => return Some(Err(EvalError::Domain)),
        "ln" => arg.ln(),
        "log" | "log10" => arg.log10(),
        "log2" => arg.log2(),
        "sqrt" if arg < 0.0 => return Some(Err(EvalError::Domain)),
        "sqrt" => arg.sqrt(),
        "cbrt" => arg.cbrt(),
        "abs" => arg.abs(),
        "exp" => arg.exp(),
        "exp2" => arg.exp2(),
        "floor" => arg.floor(),
        "ceil" => arg.ceil(),
        "round" => arg.round(),
        "trunc" => arg.trunc(),
        "sign" | "sgn" if arg == 0.0 => 0.0,
        "sign" | "sgn" => arg.signum(),
        "rad" => arg.to_radians(),
        "deg" => arg.to_degrees(),
        _ => return None,
    };
    Some(Ok(out))
}

pub(crate) fn factorial(value: f64) -> Result<f64, EvalError> {
    if value < 0.0 || value.fract() != 0.0 || !value.is_finite() {
        return Err(EvalError::Domain);
    }
    if value > 170.0 {
        return Err(EvalError::Overflow);
    }
    let mut acc = 1.0_f64;
    for i in 2..=(value as u32) {
        acc *= f64::from(i);
    }
    check_finite(acc)
}

fn format_scientific(v: f64) -> String {
    let raw = format!("{v:.9e}");
    let Some((mant, exp)) = raw.split_once('e') else {
        return raw;
    };
    format!("{}e{exp}", trim_float_str(mant))
}

fn trim_float_str(s: &str) -> String {
    if !s.contains('.') {
        return s.to_owned();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn trim_sig_digits(candidate: &str, value: f64) -> String {
    let digits = candidate.chars().filter(char::is_ascii_digit).count();
    if digits <= 12 {
        return candidate.to_owned();
    }
    let sci = format!("{value:.11e}");
    if let Ok(reparsed) = sci.parse::<f64>() {
        return trim_float_str(&format!("{reparsed:.11}"));
    }
    candidate.to_owned()
}
