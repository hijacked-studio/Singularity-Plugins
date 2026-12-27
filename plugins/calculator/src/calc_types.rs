//! Domain value types for calculator input keys and history tape entries.

/// Logical calculator button or command action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CalcKey {
    Digit(char),
    Dot,
    Add,
    Sub,
    Mul,
    Div,
    Equals,
    Clear,
    Backspace,
    Negate,
    Percent,
    LParen,
    RParen,
    Power,
    Sqrt,
    Square,
    Reciprocal,
    Abs,
    Factorial,
    Pi,
    Euler,
    Sin,
    Cos,
    Tan,
    Ln,
    Log,
    Ans,
    ToggleDeg,
    MemClear,
    MemRecall,
    MemAdd,
    MemSub,
}

/// Completed calculation entry shown in the scrollable history tape.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TapeEntry {
    pub(crate) expr: String,
    pub(crate) result: String,
    pub(crate) value: f64,
}
