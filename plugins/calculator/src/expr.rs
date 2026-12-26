//! Bounded recursive-descent math expression evaluator (zero external crates, zero panics).

use crate::expr_funcs::{apply_func_args, check_finite, eval_pow, factorial, lookup_constant};
use crate::state::AngleUnit;

const MAX_EXPR_BYTES: usize = 512;
const MAX_DEPTH: usize = 32;
const MAX_CALL_ARGS: usize = 16;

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
    Square,
    Cube,
    Degree,
    Comma,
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
    check_finite(val)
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
        if ch == '*' && chars.get(i + 1) == Some(&'*') {
            out.push(Token::Caret);
            i += 2;
            continue;
        }
        let tok = match ch {
            '+' => Token::Plus,
            '-' | '−' | '–' => Token::Minus,
            '*' | '×' | '·' | '∗' => Token::Star,
            '/' | '÷' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '!' => Token::Bang,
            '²' => Token::Square,
            '³' => Token::Cube,
            '°' => Token::Degree,
            ',' => Token::Comma,
            '(' => Token::LParen,
            ')' => Token::RParen,
            'π' => Token::Ident("pi".to_owned()),
            'τ' => Token::Ident("tau".to_owned()),
            'φ' => Token::Ident("phi".to_owned()),
            '√' => Token::Ident("sqrt".to_owned()),
            _ => return Err("Invalid character"),
        };
        out.push(tok);
        i += 1;
    }
    Ok(out)
}

fn has_exponent_ahead(chars: &[char], idx: usize) -> bool {
    match chars.get(idx + 1) {
        Some(c) if c.is_ascii_digit() => true,
        Some('+' | '-') => matches!(chars.get(idx + 2), Some(d) if d.is_ascii_digit()),
        _ => false,
    }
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
        } else if matches!(c, 'e' | 'E') && i > start && has_exponent_ahead(chars, i) {
            i += 1;
            if i < chars.len() && matches!(chars[i], '+' | '-') {
                i += 1;
            }
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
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

    fn peek_at(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset)
    }

    fn prev(&self) -> Option<&Token> {
        self.pos.checked_sub(1).and_then(|i| self.tokens.get(i))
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
        let mut lhs = self.parse_mul_div(depth)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Plus => {
                    self.next();
                    lhs = check_finite(lhs + self.parse_mul_div(depth)?)?;
                }
                Token::Minus => {
                    self.next();
                    lhs = check_finite(lhs - self.parse_mul_div(depth)?)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let mut lhs = self.parse_unary(depth)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Star => {
                    self.next();
                    lhs = check_finite(lhs * self.parse_unary(depth)?)?;
                }
                Token::Slash => {
                    self.next();
                    let rhs = self.parse_unary(depth)?;
                    if rhs == 0.0 {
                        return Err("Division by zero");
                    }
                    lhs = check_finite(lhs / rhs)?;
                }
                Token::Percent => {
                    self.next();
                    let rhs = self.parse_unary(depth)?;
                    if rhs == 0.0 {
                        return Err("Division by zero");
                    }
                    lhs = check_finite(lhs % rhs)?;
                }
                Token::Ident(ref name)
                    if name == "mod" && !matches!(self.peek_at(1), Some(Token::LParen)) =>
                {
                    self.next();
                    let rhs = self.parse_unary(depth)?;
                    if rhs == 0.0 {
                        return Err("Division by zero");
                    }
                    lhs = check_finite(lhs % rhs)?;
                }
                Token::LParen | Token::Ident(_) => {
                    lhs = check_finite(lhs * self.parse_unary(depth)?)?;
                }
                Token::Num(_) if !matches!(self.prev(), Some(Token::Num(_))) => {
                    lhs = check_finite(lhs * self.parse_unary(depth)?)?;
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
            _ => self.parse_power(depth),
        }
    }

    fn parse_power(&mut self, depth: usize) -> Result<f64, &'static str> {
        Self::check_depth(depth)?;
        let base = self.parse_postfix(depth)?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_unary(depth + 1)?;
            return eval_pow(base, exp);
        }
        Ok(base)
    }

    fn parse_postfix(&mut self, depth: usize) -> Result<f64, &'static str> {
        let mut val = self.parse_primary(depth)?;
        loop {
            match self.peek() {
                Some(Token::Bang) => {
                    self.next();
                    val = factorial(val)?;
                }
                Some(Token::Square) => {
                    self.next();
                    val = check_finite(val * val)?;
                }
                Some(Token::Cube) => {
                    self.next();
                    val = check_finite(val * val * val)?;
                }
                Some(Token::Degree) => {
                    self.next();
                    if self.env.angle == AngleUnit::Rad {
                        val = val.to_radians();
                    }
                }
                Some(Token::Percent) if !self.percent_is_binary() => {
                    self.next();
                    val /= 100.0;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn percent_is_binary(&self) -> bool {
        matches!(
            self.peek_at(1),
            Some(Token::Num(_) | Token::Ident(_) | Token::LParen)
        )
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
        if let Some(c) = lookup_constant(name, self.env) {
            return Ok(c);
        }
        if matches!(self.peek(), Some(Token::LParen)) {
            self.next();
            let args = self.parse_arg_list(depth + 1)?;
            return apply_func_args(name, &args, self.env.angle);
        }
        let arg = self.parse_unary(depth + 1)?;
        apply_func_args(name, &[arg], self.env.angle)
    }

    fn parse_arg_list(&mut self, depth: usize) -> Result<Vec<f64>, &'static str> {
        if matches!(self.peek(), Some(Token::RParen)) {
            self.next();
            return Ok(Vec::new());
        }
        let mut args = Vec::new();
        loop {
            if args.len() >= MAX_CALL_ARGS {
                return Err("Too many arguments");
            }
            args.push(self.parse_add_sub(depth)?);
            match self.peek() {
                Some(Token::Comma) => {
                    self.next();
                }
                Some(Token::RParen) => {
                    self.next();
                    return Ok(args);
                }
                _ => return Err("Missing closing ')'"),
            }
        }
    }
}
