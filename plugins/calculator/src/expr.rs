//! Bounded recursive-descent math expression evaluator (zero external crates, zero panics).

use crate::state::AngleUnit;

const MAX_EXPR_BYTES: usize = 256;
const MAX_DEPTH: usize = 32;

#[derive(Clone, Copy)]
pub(crate) struct EvalEnv {
    pub(crate) angle: AngleUnit,
    pub(crate) ans: f64,
    pub(crate) mem: f64,
}

#[derive(Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Bang,
    LParen,
    RParen,
}

pub(crate) fn eval(input: &str, env: EvalEnv) -> Result<f64, &'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty expression");
    }
    if trimmed.len() > MAX_EXPR_BYTES {
        return Err("Expression too long");
    }
    let tokens = tokenize(trimmed)?;
    if tokens.is_empty() {
        return Err("Empty expression");
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        env,
    };
    let val = parser.parse_add_sub(0)?;
    if parser.pos < parser.tokens.len() {
        return Err("Unexpected trailing token");
    }
    if val.is_infinite() {
        return Err("Overflow");
    }
    if !val.is_finite() {
        return Err("Math domain error");
    }
    Ok(if val == 0.0 { 0.0 } else { val })
}

fn tokenize(input: &str) -> Result<Vec<Token>, &'static str> {
    let mut out = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let (num, next) = read_number(&chars, i)?;
            out.push(Token::Num(num));
            i = next;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let (ident, next) = read_ident(&chars, i);
            out.push(Token::Ident(ident));
            i = next;
            continue;
        }
        let tok = match ch {
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '×' => Token::Star,
            '/' | '÷' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '!' => Token::Bang,
            '(' => Token::LParen,
            ')' => Token::RParen,
            'π' => Token::Ident("pi".to_owned()),
            '√' => Token::Ident("sqrt".to_owned()),
            ',' => {
                i += 1;
                continue;
            }
            _ => return Err("Invalid character"),
        };
        out.push(tok);
        i += 1;
    }
    Ok(out)
}

fn read_number(chars: &[char], start: usize) -> Result<(f64, usize), &'static str> {
    let mut i = start;
    let mut seen_dot = false;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            i += 1;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
            i += 1;
        } else if matches!(c, 'e' | 'E') && i > start {
            i += 1;
            if i < chars.len() && matches!(chars[i], '+' | '-') {
                i += 1;
            }
            let exp_start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == exp_start {
                return Err("Invalid exponent");
            }
            break;
        } else {
            break;
        }
    }
    let slice: String = chars[start..i].iter().collect();
    let val = slice.parse::<f64>().map_err(|_| "Invalid number")?;
    if !val.is_finite() {
        return Err("Overflow");
    }
    Ok((val, i))
}

fn read_ident(chars: &[char], start: usize) -> (String, usize) {
    let mut i = start;
    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
        i += 1;
    }
    let s: String = chars[start..i]
        .iter()
        .map(char::to_ascii_lowercase)
        .collect();
    (s, i)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    env: EvalEnv,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn check_depth(depth: usize) -> Result<(), &'static str> {
        if depth > MAX_DEPTH {
            return Err("Expression too deeply nested");
        }
        Ok(())
    }

    fn parse_add_sub(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let mut lhs = self.parse_mul_div(depth + 1)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Plus => {
                    self.next();
                    lhs += self.parse_mul_div(depth + 1)?;
                }
                Token::Minus => {
                    self.next();
                    lhs -= self.parse_mul_div(depth + 1)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let mut lhs = self.parse_unary(depth + 1)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Star => {
                    self.next();
                    lhs *= self.parse_unary(depth + 1)?;
                }
                Token::Slash => {
                    self.next();
                    let rhs = self.parse_unary(depth + 1)?;
                    if rhs == 0.0 {
                        return Err("Division by zero");
                    }
                    lhs /= rhs;
                }
                Token::Percent => {
                    self.next();
                    let rhs = self.parse_unary(depth + 1)?;
                    if rhs == 0.0 {
                        return Err("Division by zero");
                    }
                    lhs %= rhs;
                }
                Token::LParen | Token::Ident(_) | Token::Num(_) => {
                    lhs *= self.parse_unary(depth + 1)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary(depth + 1)
            }
            Some(Token::Minus) => {
                self.next();
                Ok(-self.parse_unary(depth + 1)?)
            }
            _ => self.parse_power(depth + 1),
        }
    }

    fn parse_power(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let base = self.parse_postfix(depth + 1)?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_unary(depth + 1)?;
            let res = base.powf(exp);
            if res.is_infinite() {
                return Err("Overflow");
            }
            if !res.is_finite() {
                return Err("Math domain error");
            }
            return Ok(res);
        }
        Ok(base)
    }

    fn parse_postfix(&mut self, depth: usize) -> Result<f64, &'static str> {
        let mut val = self.parse_primary(depth + 1)?;
        while matches!(self.peek(), Some(Token::Bang)) {
            self.next();
            val = factorial(val)?;
        }
        Ok(val)
    }

    fn parse_primary(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let Some(tok) = self.next().cloned() else {
            return Err("Invalid expression");
        };
        match tok {
            Token::Num(v) => Ok(v),
            Token::LParen => {
                let inner = self.parse_add_sub(depth + 1)?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err("Missing closing ')'");
                }
                Ok(inner)
            }
            Token::Ident(name) => self.parse_ident(&name, depth),
            _ => Err("Invalid expression"),
        }
    }

    fn parse_ident(&mut self, name: &str, depth: usize) -> Result<f64, &'static str> {
        match name {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            "ans" => return Ok(self.env.ans),
            "mem" => return Ok(self.env.mem),
            _ => {}
        }
        let arg = if matches!(self.peek(), Some(Token::LParen)) {
            self.next();
            let inner = self.parse_add_sub(depth + 1)?;
            if !matches!(self.next(), Some(Token::RParen)) {
                return Err("Missing closing ')'");
            }
            inner
        } else {
            self.parse_unary(depth + 1)?
        };
        apply_func(name, arg, self.env.angle)
    }
}

pub(crate) fn apply_func(name: &str, arg: f64, angle: AngleUnit) -> Result<f64, &'static str> {
    let to_rad = |v: f64| match angle {
        AngleUnit::Deg => v.to_radians(),
        AngleUnit::Rad => v,
    };
    let from_rad = |v: f64| match angle {
        AngleUnit::Deg => v.to_degrees(),
        AngleUnit::Rad => v,
    };
    let res = match name {
        "sin" => snap_zero(to_rad(arg).sin()),
        "cos" => snap_zero(to_rad(arg).cos()),
        "tan" => {
            let rad = to_rad(arg);
            if rad.cos().abs() < 1e-13 {
                return Err("Undefined tangent");
            }
            snap_zero(rad.tan())
        }
        "asin" if (-1.0..=1.0).contains(&arg) => snap_zero(from_rad(arg.asin())),
        "acos" if (-1.0..=1.0).contains(&arg) => snap_zero(from_rad(arg.acos())),
        "atan" => snap_zero(from_rad(arg.atan())),
        "sqrt" if arg >= 0.0 => arg.sqrt(),
        "sqrt" => return Err("Negative square root"),
        "abs" => arg.abs(),
        "ln" if arg > 0.0 => arg.ln(),
        "log" if arg > 0.0 => arg.log10(),
        "asin" | "acos" | "ln" | "log" => return Err("Domain error"),
        "exp" => arg.exp(),
        "floor" => arg.floor(),
        "ceil" => arg.ceil(),
        "round" => arg.round(),
        _ => return Err("Unknown function"),
    };
    if res.is_infinite() {
        Err("Overflow")
    } else if !res.is_finite() {
        Err("Math domain error")
    } else {
        Ok(res)
    }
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

fn snap_zero(v: f64) -> f64 {
    if v.abs() < 1e-13 { 0.0 } else { v }
}
