//! Key definitions, hit-region IDs, and keyboard mappings for the Calculator HUD panel.

use crate::state::CalcKey;

pub(crate) const REGION_KEY_BASE: u32 = 100;
pub(crate) const REGION_DEG_TOGGLE: u32 = 300;
pub(crate) const REGION_COPY: u32 = 301;
pub(crate) const REGION_PIN_STICKY: u32 = 302;
pub(crate) const REGION_SCI_TOGGLE: u32 = 303;
pub(crate) const REGION_MEM_BASE: u32 = 310;
pub(crate) const REGION_TAPE_CLEAR: u32 = 400;
pub(crate) const REGION_TAPE_ROW_BASE: u32 = 500;

pub(crate) const STD_COLS: usize = 4;
pub(crate) const SCI_COLS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyStyle {
    Num,
    Fn,
    Op,
    Clear,
    Equals,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct KeyDef {
    pub(crate) label: &'static str,
    pub(crate) tooltip: &'static str,
    pub(crate) key: CalcKey,
    pub(crate) style: KeyStyle,
}

const fn kd(label: &'static str, tooltip: &'static str, key: CalcKey, style: KeyStyle) -> KeyDef {
    KeyDef {
        label,
        tooltip,
        key,
        style,
    }
}

pub(crate) const STD_KEYS: &[KeyDef] = &[
    kd("C", "Clear", CalcKey::Clear, KeyStyle::Clear),
    kd("(", "Open parenthesis", CalcKey::LParen, KeyStyle::Fn),
    kd(")", "Close parenthesis", CalcKey::RParen, KeyStyle::Fn),
    kd("⌫", "Backspace", CalcKey::Backspace, KeyStyle::Fn),
    kd("7", "7", CalcKey::Digit('7'), KeyStyle::Num),
    kd("8", "8", CalcKey::Digit('8'), KeyStyle::Num),
    kd("9", "9", CalcKey::Digit('9'), KeyStyle::Num),
    kd("÷", "Divide", CalcKey::Div, KeyStyle::Op),
    kd("4", "4", CalcKey::Digit('4'), KeyStyle::Num),
    kd("5", "5", CalcKey::Digit('5'), KeyStyle::Num),
    kd("6", "6", CalcKey::Digit('6'), KeyStyle::Num),
    kd("×", "Multiply", CalcKey::Mul, KeyStyle::Op),
    kd("1", "1", CalcKey::Digit('1'), KeyStyle::Num),
    kd("2", "2", CalcKey::Digit('2'), KeyStyle::Num),
    kd("3", "3", CalcKey::Digit('3'), KeyStyle::Num),
    kd("−", "Subtract", CalcKey::Sub, KeyStyle::Op),
    kd("±", "Negate", CalcKey::Negate, KeyStyle::Fn),
    kd("0", "0", CalcKey::Digit('0'), KeyStyle::Num),
    kd(".", "Decimal point", CalcKey::Dot, KeyStyle::Num),
    kd("+", "Add", CalcKey::Add, KeyStyle::Op),
    kd("%", "Percent", CalcKey::Percent, KeyStyle::Fn),
    kd("√", "Square root", CalcKey::Sqrt, KeyStyle::Fn),
    kd("x²", "Square", CalcKey::Square, KeyStyle::Fn),
    kd("=", "Evaluate", CalcKey::Equals, KeyStyle::Equals),
];

pub(crate) const SCI_KEYS: &[KeyDef] = &[
    kd("sin", "Sine", CalcKey::Sin, KeyStyle::Fn),
    kd("cos", "Cosine", CalcKey::Cos, KeyStyle::Fn),
    kd("tan", "Tangent", CalcKey::Tan, KeyStyle::Fn),
    kd("C", "Clear", CalcKey::Clear, KeyStyle::Clear),
    kd("⌫", "Backspace", CalcKey::Backspace, KeyStyle::Fn),
    kd("ln", "Natural log", CalcKey::Ln, KeyStyle::Fn),
    kd("log", "Log base 10", CalcKey::Log, KeyStyle::Fn),
    kd("xʸ", "Power", CalcKey::Power, KeyStyle::Fn),
    kd("(", "Open parenthesis", CalcKey::LParen, KeyStyle::Fn),
    kd(")", "Close parenthesis", CalcKey::RParen, KeyStyle::Fn),
    kd("√", "Square root", CalcKey::Sqrt, KeyStyle::Fn),
    kd("x²", "Square", CalcKey::Square, KeyStyle::Fn),
    kd("1/x", "Reciprocal", CalcKey::Reciprocal, KeyStyle::Fn),
    kd("|x|", "Absolute value", CalcKey::Abs, KeyStyle::Fn),
    kd("n!", "Factorial", CalcKey::Factorial, KeyStyle::Fn),
    kd("π", "Pi constant", CalcKey::Pi, KeyStyle::Fn),
    kd("7", "7", CalcKey::Digit('7'), KeyStyle::Num),
    kd("8", "8", CalcKey::Digit('8'), KeyStyle::Num),
    kd("9", "9", CalcKey::Digit('9'), KeyStyle::Num),
    kd("÷", "Divide", CalcKey::Div, KeyStyle::Op),
    kd("e", "Euler's number", CalcKey::Euler, KeyStyle::Fn),
    kd("4", "4", CalcKey::Digit('4'), KeyStyle::Num),
    kd("5", "5", CalcKey::Digit('5'), KeyStyle::Num),
    kd("6", "6", CalcKey::Digit('6'), KeyStyle::Num),
    kd("×", "Multiply", CalcKey::Mul, KeyStyle::Op),
    kd("%", "Percent", CalcKey::Percent, KeyStyle::Fn),
    kd("1", "1", CalcKey::Digit('1'), KeyStyle::Num),
    kd("2", "2", CalcKey::Digit('2'), KeyStyle::Num),
    kd("3", "3", CalcKey::Digit('3'), KeyStyle::Num),
    kd("−", "Subtract", CalcKey::Sub, KeyStyle::Op),
    kd("±", "Negate", CalcKey::Negate, KeyStyle::Fn),
    kd("0", "0", CalcKey::Digit('0'), KeyStyle::Num),
    kd(".", "Decimal point", CalcKey::Dot, KeyStyle::Num),
    kd("=", "Evaluate", CalcKey::Equals, KeyStyle::Equals),
    kd("+", "Add", CalcKey::Add, KeyStyle::Op),
];

pub(crate) const MEM_KEYS: &[(&str, &str, CalcKey)] = &[
    ("MC", "Clear memory", CalcKey::MemClear),
    ("MR", "Recall memory", CalcKey::MemRecall),
    ("M+", "Add to memory", CalcKey::MemAdd),
    ("M−", "Subtract from memory", CalcKey::MemSub),
    ("ANS", "Insert last answer", CalcKey::Ans),
];

/// Maps a keypad hit-region ID back to its [`CalcKey`].
#[must_use]
pub(crate) fn region_to_key(region_id: u32, scientific: bool) -> Option<CalcKey> {
    if region_id == REGION_DEG_TOGGLE {
        return Some(CalcKey::ToggleDeg);
    }
    if let Some(entry) = region_id
        .checked_sub(REGION_MEM_BASE)
        .and_then(|i| MEM_KEYS.get(i as usize))
    {
        return Some(entry.2);
    }
    let keys = if scientific { SCI_KEYS } else { STD_KEYS };
    let idx = region_id.checked_sub(REGION_KEY_BASE)? as usize;
    keys.get(idx).map(|k| k.key)
}

/// Maps a single keyboard character string to its [`CalcKey`].
#[must_use]
pub(crate) fn char_to_calc_key(raw: &str) -> Option<CalcKey> {
    let mut chars = raw.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    match ch {
        '0'..='9' => Some(CalcKey::Digit(ch)),
        '.' => Some(CalcKey::Dot),
        '+' => Some(CalcKey::Add),
        '-' | '−' => Some(CalcKey::Sub),
        '*' | '×' => Some(CalcKey::Mul),
        '/' | '÷' => Some(CalcKey::Div),
        '^' => Some(CalcKey::Power),
        '%' => Some(CalcKey::Percent),
        '!' => Some(CalcKey::Factorial),
        '(' => Some(CalcKey::LParen),
        ')' => Some(CalcKey::RParen),
        _ => None,
    }
}
