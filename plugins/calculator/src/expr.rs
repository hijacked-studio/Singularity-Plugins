//! Recursive-descent mathematical expression tokenizer and parser.

pub(crate) use crate::expr_math::{EvalError, eval_preview, format_number};
use crate::expr_math::{apply_func, check_finite, factorial};

pub(crate) const MAX_EXPR_BYTES: usize = 512;
pub(crate) const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token<'a> {
    Number(f64),
    Ident(&'a str),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
}

/// Evaluates `input` using `ans` for the `ans` constant and `deg_mode` for trigonometry.
pub(crate) fn eval_expr(input: &str, ans: f64, deg_mode: bool) -> Result<f64, EvalError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(EvalError::Empty);
    }
    if trimmed.len() > MAX_EXPR_BYTES {
        return Err(EvalError::Syntax);
    }
    let tokens = tokenize(trimmed)?;
    if tokens.is_empty() {
        return Err(EvalError::Empty);
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        ans,
        deg_mode,
        depth: 0,
    };
    let value = parser.parse_add_sub()?;
    if parser.pos != parser.tokens.len() {
        return Err(EvalError::Syntax);
    }
    check_finite(value)
}

fn tokenize(input: &str) -> Result<Vec<Token<'_>>, EvalError> {
    let mut tokens = Vec::with_capacity(input.len().min(64));
    let mut idx = 0usize;
    let len = input.len();
    // BOUNDED: every branch advances `idx` by at least 1 UTF-8 char byte length.
    while idx < len {
        let rest = input.get(idx..).ok_or(EvalError::Syntax)?;
        let ch = rest.chars().next().ok_or(EvalError::Syntax)?;
        if ch.is_whitespace() {
            idx += ch.len_utf8();
        } else if rest.starts_with("**") {
            tokens.push(Token::Caret);
            idx += 2;
        } else if let Some(tok) = single_char_token(ch) {
            tokens.push(tok);
            idx += ch.len_utf8();
        } else if ch == 'π' {
            tokens.push(Token::Ident("pi"));
            idx += ch.len_utf8();
        } else if ch == 'τ' {
            tokens.push(Token::Ident("tau"));
            idx += ch.len_utf8();
        } else if ch.is_ascii_digit() || ch == '.' {
            let (val, consumed) = read_number(rest)?;
            tokens.push(Token::Number(val));
            idx += consumed;
        } else if ch.is_ascii_alphabetic() {
            let alpha_len = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
            let alnum_len = rest
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            let alpha = rest.get(..alpha_len).ok_or(EvalError::Syntax)?;
            let consumed = if alnum_len > alpha_len && !is_constant_ident(alpha) {
                alnum_len
            } else {
                alpha_len
            };
            tokens.push(Token::Ident(rest.get(..consumed).ok_or(EvalError::Syntax)?));
            idx += consumed;
        } else {
            return Err(EvalError::Syntax);
        }
    }
    Ok(tokens)
}

fn is_constant_ident(s: &str) -> bool {
    s.eq_ignore_ascii_case("pi")
        || s.eq_ignore_ascii_case("e")
        || s.eq_ignore_ascii_case("tau")
        || s.eq_ignore_ascii_case("ans")
}

fn single_char_token(ch: char) -> Option<Token<'static>> {
    match ch {
        '+' => Some(Token::Plus),
        '-' | '−' | '–' | '—' => Some(Token::Minus),
        '*' | '×' | '·' | '⋅' | '∗' => Some(Token::Star),
        '/' | '÷' | '⁄' | '∕' => Some(Token::Slash),
        '^' => Some(Token::Caret),
        '%' => Some(Token::Percent),
        '!' => Some(Token::Bang),
        '(' | '[' | '{' => Some(Token::LParen),
        ')' | ']' | '}' => Some(Token::RParen),
        _ => None,
    }
}

fn read_number(rest: &str) -> Result<(f64, usize), EvalError> {
    let bytes = rest.as_bytes();
    let mut end = 0usize;
    let mut seen_dot = false;
    // BOUNDED: `end` increments strictly up to `bytes.len()`.
    while end < bytes.len() {
        let b = bytes[end];
        if b.is_ascii_digit() {
            end += 1;
        } else if b == b'.' && !seen_dot {
            seen_dot = true;
            end += 1;
        } else {
            break;
        }
    }
    if let Some(&b'e' | &b'E') = bytes.get(end) {
        let mut e_end = end + 1;
        if let Some(&b'+' | &b'-') = bytes.get(e_end) {
            e_end += 1;
        }
        let digits_start = e_end;
        // BOUNDED: `e_end` increments strictly up to `bytes.len()`.
        while e_end < bytes.len() && bytes[e_end].is_ascii_digit() {
            e_end += 1;
        }
        if e_end > digits_start {
            end = e_end;
        }
    }
    if bytes.get(end) == Some(&b'.') {
        return Err(EvalError::Syntax);
    }
    let slice = rest.get(..end).ok_or(EvalError::Syntax)?;
    if slice == "." {
        return Err(EvalError::Syntax);
    }
    let val = slice.parse::<f64>().map_err(|_| EvalError::Syntax)?;
    Ok((check_finite(val)?, end))
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    pos: usize,
    ans: f64,
    deg_mode: bool,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Token<'a>> {
        self.tokens.get(self.pos).copied()
    }

    fn enter_depth(&mut self) -> Result<(), EvalError> {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_DEPTH {
            return Err(EvalError::Syntax);
        }
        Ok(())
    }

    fn leave_depth(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn parse_add_sub(&mut self) -> Result<f64, EvalError> {
        let mut left = self.parse_mul_div()?;
        // BOUNDED: consumes at least one operator token per iteration.
        while let Some(op) = self.peek() {
            match op {
                Token::Plus => {
                    self.pos += 1;
                    left = check_finite(left + self.parse_mul_div()?)?;
                }
                Token::Minus => {
                    self.pos += 1;
                    left = check_finite(left - self.parse_mul_div()?)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul_div(&mut self) -> Result<f64, EvalError> {
        let mut left = self.parse_unary()?;
        // BOUNDED: every branch advances `self.pos` or terminates.
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.pos += 1;
                    left = check_finite(left * self.parse_unary()?)?;
                }
                Token::Slash => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    if rhs == 0.0 {
                        return Err(EvalError::DivByZero);
                    }
                    left = check_finite(left / rhs)?;
                }
                Token::LParen | Token::Ident(_) | Token::Number(_) => {
                    left = check_finite(left * self.parse_unary()?)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<f64, EvalError> {
        let neg = match self.peek() {
            Some(Token::Plus) => false,
            Some(Token::Minus) => true,
            _ => return self.parse_power(),
        };
        self.pos += 1;
        self.enter_depth()?;
        let res = self.parse_unary();
        self.leave_depth();
        res.map(|v| if neg { -v } else { v })
    }

    fn parse_power(&mut self) -> Result<f64, EvalError> {
        let base = self.parse_postfix()?;
        if self.peek() != Some(Token::Caret) {
            return Ok(base);
        }
        self.pos += 1;
        self.enter_depth()?;
        let exp = self.parse_unary();
        self.leave_depth();
        let exp = exp?;
        if base < 0.0 && exp.fract() != 0.0 {
            return Err(EvalError::Domain);
        }
        if base == 0.0 && exp < 0.0 {
            return Err(EvalError::DivByZero);
        }
        check_finite(base.powf(exp))
    }

    fn parse_postfix(&mut self) -> Result<f64, EvalError> {
        let mut val = self.parse_primary()?;
        // BOUNDED: each iteration consumes a `%` or `!` token.
        while let Some(tok) = self.peek() {
            match tok {
                Token::Percent => {
                    self.pos += 1;
                    val = check_finite(val / 100.0)?;
                }
                Token::Bang => {
                    self.pos += 1;
                    val = factorial(val)?;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<f64, EvalError> {
        match self.peek().ok_or(EvalError::Syntax)? {
            Token::Number(n) => {
                self.pos += 1;
                Ok(n)
            }
            Token::LParen => {
                self.pos += 1;
                self.enter_depth()?;
                let val = self.parse_add_sub();
                self.leave_depth();
                let val = val?;
                if self.peek() != Some(Token::RParen) {
                    return Err(EvalError::Syntax);
                }
                self.pos += 1;
                Ok(val)
            }
            Token::Ident(name) => {
                self.pos += 1;
                self.parse_ident(name)
            }
            _ => Err(EvalError::Syntax),
        }
    }

    fn parse_ident(&mut self, name: &str) -> Result<f64, EvalError> {
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "pi" => return Ok(std::f64::consts::PI),
            "tau" => return Ok(std::f64::consts::TAU),
            "e" => return Ok(std::f64::consts::E),
            "ans" => return check_finite(self.ans),
            _ => {}
        }
        if self.peek() != Some(Token::LParen) {
            return Err(EvalError::Syntax);
        }
        self.pos += 1;
        self.enter_depth()?;
        let arg = self.parse_add_sub();
        self.leave_depth();
        let arg = arg?;
        if self.peek() != Some(Token::RParen) {
            return Err(EvalError::Syntax);
        }
        self.pos += 1;
        apply_func(&lower, arg, self.deg_mode)
    }
}

/// Sanitizes pasted math text into `buf`, keeping spaces only where needed to avoid merging tokens.
pub(crate) fn append_sanitized_paste(buf: &mut String, text: &str, max_chars: usize) {
    let mut pending_space = false;
    let mut tmp = [0u8; 4];
    for ch in text.chars() {
        if ch.is_whitespace() {
            pending_space = true;
            continue;
        }
        let Some(tok) = normalize_paste_char(ch, &mut tmp) else {
            continue;
        };
        let Some(next_ch) = tok.chars().next() else {
            continue;
        };
        let need_space = pending_space && needs_space_sep(buf.chars().last(), next_ch);
        let extra = usize::from(need_space) + tok.len();
        if buf.len() + extra > max_chars {
            break;
        }
        if need_space {
            buf.push(' ');
        }
        buf.push_str(tok);
        pending_space = false;
    }
}

fn normalize_paste_char(ch: char, tmp: &mut [u8; 4]) -> Option<&str> {
    match ch {
        '×' | '·' | '⋅' | '∗' => Some("*"),
        '÷' | '⁄' | '∕' => Some("/"),
        '−' | '–' | '—' => Some("-"),
        '[' | '{' => Some("("),
        ']' | '}' => Some(")"),
        'π' => Some("pi"),
        'τ' => Some("tau"),
        c if c.is_ascii_alphanumeric()
            || matches!(c, '.' | '+' | '-' | '*' | '/' | '^' | '%' | '!' | '(' | ')') =>
        {
            Some(c.encode_utf8(tmp))
        }
        _ => None,
    }
}

fn needs_space_sep(prev: Option<char>, next: char) -> bool {
    let Some(p) = prev else {
        return false;
    };
    let prev_word = p.is_ascii_alphanumeric() || p == '.';
    let next_word = next.is_ascii_alphanumeric() || next == '.';
    let exp_sign = matches!(p, 'e' | 'E') && matches!(next, '+' | '-');
    prev_word && (next_word || exp_sign)
}
