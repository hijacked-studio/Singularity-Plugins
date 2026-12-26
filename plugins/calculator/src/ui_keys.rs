//! Static Scientific and Standard keypad button tables for Calculator UI.

pub(crate) const NODE_SCI_BASE: u32 = 100;
pub(crate) const NODE_KEY_BASE: u32 = 200;

pub(crate) fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_owned();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub(crate) fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut end = 0usize;
    for (idx, ch) in s.char_indices() {
        let next = idx + ch.len_utf8();
        if next + 3 > max_bytes {
            break;
        }
        end = next;
    }
    format!("{}…", &s[..end])
}

pub(crate) struct SciButton {
    pub(crate) label: &'static str,
    pub(crate) key: &'static str,
    pub(crate) tooltip: &'static str,
}

pub(crate) struct KeypadButton {
    pub(crate) label: &'static str,
    pub(crate) key: char,
    pub(crate) tooltip: &'static str,
}

const fn sci(label: &'static str, key: &'static str, tooltip: &'static str) -> SciButton {
    SciButton {
        label,
        key,
        tooltip,
    }
}

const fn key_btn(label: &'static str, key: char, tooltip: &'static str) -> KeypadButton {
    KeypadButton {
        label,
        key,
        tooltip,
    }
}

pub(crate) const SCI_ROWS: [[SciButton; 5]; 3] = [
    [
        sci("sin", "sin", "Sine"),
        sci("cos", "cos", "Cosine"),
        sci("tan", "tan", "Tangent"),
        sci("π", "pi", "Pi constant"),
        sci("e", "e", "Euler's constant"),
    ],
    [
        sci("√", "sqrt", "Square root"),
        sci("x²", "sq", "Square"),
        sci("xʸ", "pow", "Power"),
        sci("1/x", "inv", "Reciprocal"),
        sci("|x|", "abs", "Absolute value"),
    ],
    [
        sci("ln", "ln", "Natural log"),
        sci("log", "log", "Log base 10"),
        sci("n!", "fact", "Factorial"),
        sci("(", "(", "Open parenthesis"),
        sci(")", ")", "Close parenthesis"),
    ],
];

pub(crate) const KEYPAD_ROWS: [[KeypadButton; 4]; 5] = [
    [
        key_btn("AC", 'C', "Clear"),
        key_btn("±", 'S', "Toggle sign"),
        key_btn("%", '%', "Percent"),
        key_btn("÷", '/', "Divide"),
    ],
    [
        key_btn("7", '7', "7"),
        key_btn("8", '8', "8"),
        key_btn("9", '9', "9"),
        key_btn("×", '*', "Multiply"),
    ],
    [
        key_btn("4", '4', "4"),
        key_btn("5", '5', "5"),
        key_btn("6", '6', "6"),
        key_btn("−", '-', "Subtract"),
    ],
    [
        key_btn("1", '1', "1"),
        key_btn("2", '2', "2"),
        key_btn("3", '3', "3"),
        key_btn("+", '+', "Add"),
    ],
    [
        key_btn("0", '0', "0"),
        key_btn(".", '.', "Decimal point"),
        key_btn("⌫", 'B', "Backspace"),
        key_btn("=", '=', "Evaluate"),
    ],
];

pub(crate) fn sci_key_for_node(node_id: u32) -> Option<&'static str> {
    let idx = node_id.checked_sub(NODE_SCI_BASE)? as usize;
    Some(SCI_ROWS.get(idx / 5)?.get(idx % 5)?.key)
}

pub(crate) fn keypad_key_for_node(node_id: u32) -> Option<char> {
    let idx = node_id.checked_sub(NODE_KEY_BASE)? as usize;
    Some(KEYPAD_ROWS.get(idx / 4)?.get(idx % 4)?.key)
}
