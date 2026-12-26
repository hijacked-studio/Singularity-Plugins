//! Constants, unary functions, multi-argument functions, and factorial for Calculator expressions.

use crate::expr::EvalEnv;
use crate::state::AngleUnit;

const MAX_EXACT_INT: f64 = 9_007_199_254_740_992.0; // 2^53

pub(crate) fn lookup_constant(name: &str, env: EvalEnv) -> Option<f64> {
    match name {
        "pi" => Some(std::f64::consts::PI),
        "e" => Some(std::f64::consts::E),
        "tau" => Some(std::f64::consts::TAU),
        "phi" => Some(std::f64::consts::GOLDEN_RATIO),
        "ans" => Some(env.ans),
        "mem" => Some(env.mem),
        _ => None,
    }
}

pub(crate) fn apply_func_args(
    name: &str,
    args: &[f64],
    angle: AngleUnit,
) -> Result<f64, &'static str> {
    if args.is_empty() {
        return Err("Missing function argument");
    }
    match name {
        "min" => Ok(args.iter().copied().fold(f64::INFINITY, f64::min)),
        "max" => Ok(args.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        "hypot" => check_finite(args.iter().copied().fold(0.0_f64, f64::hypot)),
        "log" if args.len() == 2 => log_with_base(args[0], args[1]),
        "round" if args.len() == 2 => round_digits(args[0], args[1]),
        "pow" => binary_arg(args, eval_pow),
        "atan2" => binary_arg(args, |y, x| Ok(snap_zero(from_rad(y.atan2(x), angle)))),
        "mod" => binary_arg(args, |a, b| {
            if b == 0.0 {
                Err("Division by zero")
            } else {
                check_finite(a % b)
            }
        }),
        "ncr" | "comb" => binary_arg(args, combinations),
        "npr" | "perm" => binary_arg(args, permutations),
        "gcd" => binary_arg(args, eval_gcd),
        "lcm" => binary_arg(args, eval_lcm),
        "clamp" => {
            if args.len() != 3 {
                return Err("Wrong number of arguments");
            }
            if args[1] > args[2] {
                return Err("Domain error");
            }
            Ok(args[0].clamp(args[1], args[2]))
        }
        _ if args.len() == 1 => apply_func(name, args[0], angle),
        _ => Err("Wrong number of arguments"),
    }
}

pub(crate) fn apply_func(name: &str, arg: f64, angle: AngleUnit) -> Result<f64, &'static str> {
    let res = match name {
        "sin" => snap_zero(to_rad(arg, angle).sin()),
        "cos" => snap_zero(to_rad(arg, angle).cos()),
        "tan" => return eval_tan(to_rad(arg, angle)),
        "sec" => return eval_recip_trig(to_rad(arg, angle).cos(), "Undefined secant"),
        "csc" => return eval_recip_trig(to_rad(arg, angle).sin(), "Undefined cosecant"),
        "cot" => return eval_cot(to_rad(arg, angle)),
        "asin" if (-1.0..=1.0).contains(&arg) => snap_zero(from_rad(arg.asin(), angle)),
        "acos" if (-1.0..=1.0).contains(&arg) => snap_zero(from_rad(arg.acos(), angle)),
        "atan" => snap_zero(from_rad(arg.atan(), angle)),
        "sinh" => snap_zero(arg.sinh()),
        "cosh" => arg.cosh(),
        "tanh" => snap_zero(arg.tanh()),
        "asinh" => snap_zero(arg.asinh()),
        "acosh" if arg >= 1.0 => arg.acosh(),
        "atanh" if arg > -1.0 && arg < 1.0 => snap_zero(arg.atanh()),
        "sqrt" if arg >= 0.0 => arg.sqrt(),
        "sqrt" => return Err("Negative square root"),
        "cbrt" => arg.cbrt(),
        "sqr" => arg * arg,
        "abs" => arg.abs(),
        "ln" if arg > 0.0 => arg.ln(),
        "log" | "log10" if arg > 0.0 => arg.log10(),
        "log2" if arg > 0.0 => arg.log2(),
        "asin" | "acos" | "acosh" | "atanh" | "ln" | "log" | "log10" | "log2" => {
            return Err("Domain error");
        }
        "exp" => arg.exp(),
        "exp2" => arg.exp2(),
        "fact" => return factorial(arg),
        "floor" => arg.floor(),
        "ceil" => arg.ceil(),
        "round" => arg.round(),
        "trunc" => arg.trunc(),
        "frac" | "fract" => arg.fract(),
        "sign" | "sgn" => eval_sign(arg),
        "deg" => arg.to_degrees(),
        "rad" => arg.to_radians(),
        _ => return Err("Unknown function"),
    };
    check_finite(res)
}

pub(crate) fn eval_pow(base: f64, exp: f64) -> Result<f64, &'static str> {
    if base == 0.0 && exp < 0.0 {
        return Err("Division by zero");
    }
    check_finite(base.powf(exp))
}

pub(crate) fn factorial(v: f64) -> Result<f64, &'static str> {
    if !v.is_finite() || v < 0.0 || v.fract().abs() > 1e-12 {
        return Err("Invalid factorial");
    }
    let n = v.round() as u32;
    if n > 170 {
        return Err("Overflow");
    }
    let mut acc = 1.0_f64;
    for k in 2..=n {
        acc *= f64::from(k);
    }
    Ok(acc)
}

fn binary_arg(
    args: &[f64],
    f: impl FnOnce(f64, f64) -> Result<f64, &'static str>,
) -> Result<f64, &'static str> {
    if args.len() != 2 {
        return Err("Wrong number of arguments");
    }
    f(args[0], args[1])
}

fn eval_tan(rad: f64) -> Result<f64, &'static str> {
    if rad.cos().abs() < 1e-13 {
        return Err("Undefined tangent");
    }
    check_finite(snap_zero(rad.tan()))
}

fn eval_recip_trig(denom: f64, err: &'static str) -> Result<f64, &'static str> {
    if denom.abs() < 1e-13 {
        return Err(err);
    }
    check_finite(snap_zero(1.0 / denom))
}

fn eval_cot(rad: f64) -> Result<f64, &'static str> {
    let s = rad.sin();
    if s.abs() < 1e-13 {
        return Err("Undefined cotangent");
    }
    check_finite(snap_zero(rad.cos() / s))
}

fn log_with_base(x: f64, base: f64) -> Result<f64, &'static str> {
    if x <= 0.0 || base <= 0.0 || (base - 1.0).abs() < 1e-15 {
        return Err("Domain error");
    }
    check_finite(x.log(base))
}

fn round_digits(x: f64, digits: f64) -> Result<f64, &'static str> {
    if !digits.is_finite() || digits.fract().abs() > 1e-12 {
        return Err("Domain error");
    }
    let d = digits.round() as i32;
    if !(-15..=15).contains(&d) {
        return Err("Domain error");
    }
    let scale = 10_f64.powi(d);
    check_finite((x * scale).round() / scale)
}

fn eval_sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn combinations(n_val: f64, r_val: f64) -> Result<f64, &'static str> {
    let (n, r) = parse_comb_pair(n_val, r_val)?;
    let k = r.min(n - r);
    let mut acc = 1.0_f64;
    for i in 1..=k {
        acc = acc * f64::from(n - k + i) / f64::from(i);
    }
    check_finite(acc.round())
}

fn permutations(n_val: f64, r_val: f64) -> Result<f64, &'static str> {
    let (n, r) = parse_comb_pair(n_val, r_val)?;
    let mut acc = 1.0_f64;
    for i in 0..r {
        acc *= f64::from(n - i);
    }
    check_finite(acc)
}

fn parse_comb_pair(n_val: f64, r_val: f64) -> Result<(u32, u32), &'static str> {
    if !n_val.is_finite()
        || !r_val.is_finite()
        || n_val < 0.0
        || r_val < 0.0
        || n_val.fract().abs() > 1e-12
        || r_val.fract().abs() > 1e-12
    {
        return Err("Domain error");
    }
    let n = n_val.round() as u32;
    let r = r_val.round() as u32;
    if r > n {
        return Err("Domain error");
    }
    if n > 170 {
        return Err("Overflow");
    }
    Ok((n, r))
}

fn eval_gcd(a_val: f64, b_val: f64) -> Result<f64, &'static str> {
    let a = parse_exact_u64(a_val)?;
    let b = parse_exact_u64(b_val)?;
    Ok(gcd_u64(a, b) as f64)
}

fn eval_lcm(a_val: f64, b_val: f64) -> Result<f64, &'static str> {
    let a = parse_exact_u64(a_val)?;
    let b = parse_exact_u64(b_val)?;
    if a == 0 || b == 0 {
        return Ok(0.0);
    }
    let g = gcd_u64(a, b);
    check_finite((a / g) as f64 * (b as f64))
}

fn parse_exact_u64(v: f64) -> Result<u64, &'static str> {
    let abs = v.abs();
    if !v.is_finite() || abs > MAX_EXACT_INT || v.fract().abs() > 1e-12 {
        return Err("Domain error");
    }
    Ok(abs.round() as u64)
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn to_rad(v: f64, angle: AngleUnit) -> f64 {
    match angle {
        AngleUnit::Deg => v.to_radians(),
        AngleUnit::Rad => v,
    }
}

fn from_rad(v: f64, angle: AngleUnit) -> f64 {
    match angle {
        AngleUnit::Deg => v.to_degrees(),
        AngleUnit::Rad => v,
    }
}

fn snap_zero(v: f64) -> f64 {
    if v.abs() < 1e-13 { 0.0 } else { v }
}

pub(crate) fn check_finite(res: f64) -> Result<f64, &'static str> {
    if res.is_infinite() {
        Err("Overflow")
    } else if !res.is_finite() {
        Err("Math domain error")
    } else {
        Ok(if res == 0.0 { 0.0 } else { res })
    }
}
