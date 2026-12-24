//! Keypad layout descriptors and arithmetic / input helpers for `CalcState`.

use crate::calc_json::{contains_bytes, extract_json_number, extract_json_str};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct CalcButton {
    pub(crate) region_id: u32,
    pub(crate) label: &'static str,
    pub(crate) tooltip: &'static str,
    pub(crate) key: u8,
    pub(crate) accent: bool,
}

pub(crate) const BUTTONS: [CalcButton; 20] = [
    CalcButton {
        region_id: 1,
        label: "C",
        tooltip: "Clear",
        key: b'C',
        accent: false,
    },
    CalcButton {
        region_id: 2,
        label: "±",
        tooltip: "Toggle sign",
        key: b'S',
        accent: false,
    },
    CalcButton {
        region_id: 3,
        label: "%",
        tooltip: "Percent",
        key: b'%',
        accent: false,
    },
    CalcButton {
        region_id: 4,
        label: "÷",
        tooltip: "Divide",
        key: b'/',
        accent: true,
    },
    CalcButton {
        region_id: 5,
        label: "7",
        tooltip: "7",
        key: b'7',
        accent: false,
    },
    CalcButton {
        region_id: 6,
        label: "8",
        tooltip: "8",
        key: b'8',
        accent: false,
    },
    CalcButton {
        region_id: 7,
        label: "9",
        tooltip: "9",
        key: b'9',
        accent: false,
    },
    CalcButton {
        region_id: 8,
        label: "×",
        tooltip: "Multiply",
        key: b'*',
        accent: true,
    },
    CalcButton {
        region_id: 9,
        label: "4",
        tooltip: "4",
        key: b'4',
        accent: false,
    },
    CalcButton {
        region_id: 10,
        label: "5",
        tooltip: "5",
        key: b'5',
        accent: false,
    },
    CalcButton {
        region_id: 11,
        label: "6",
        tooltip: "6",
        key: b'6',
        accent: false,
    },
    CalcButton {
        region_id: 12,
        label: "−",
        tooltip: "Subtract",
        key: b'-',
        accent: true,
    },
    CalcButton {
        region_id: 13,
        label: "1",
        tooltip: "1",
        key: b'1',
        accent: false,
    },
    CalcButton {
        region_id: 14,
        label: "2",
        tooltip: "2",
        key: b'2',
        accent: false,
    },
    CalcButton {
        region_id: 15,
        label: "3",
        tooltip: "3",
        key: b'3',
        accent: false,
    },
    CalcButton {
        region_id: 16,
        label: "+",
        tooltip: "Add",
        key: b'+',
        accent: true,
    },
    CalcButton {
        region_id: 17,
        label: "0",
        tooltip: "0",
        key: b'0',
        accent: false,
    },
    CalcButton {
        region_id: 18,
        label: ".",
        tooltip: "Decimal point",
        key: b'.',
        accent: false,
    },
    CalcButton {
        region_id: 19,
        label: "⌫",
        tooltip: "Backspace",
        key: b'B',
        accent: false,
    },
    CalcButton {
        region_id: 20,
        label: "=",
        tooltip: "Equals",
        key: b'=',
        accent: true,
    },
];

pub(crate) fn apply_binop(lhs: f64, op: u8, rhs: f64) -> f64 {
    match op {
        b'+' => lhs + rhs,
        b'-' => lhs - rhs,
        b'*' => lhs * rhs,
        b'/' if rhs.abs() > 0.0 => lhs / rhs,
        b'/' => f64::NAN,
        _ => rhs,
    }
}

pub(crate) fn op_glyph(op: u8) -> &'static str {
    match op {
        b'+' => "+",
        b'-' => "−",
        b'*' => "×",
        b'/' => "÷",
        _ => "",
    }
}

pub(crate) fn region_to_key(region_id: u32) -> Option<u8> {
    BUTTONS
        .iter()
        .find(|b| b.region_id == region_id)
        .map(|b| b.key)
}

pub(crate) fn event_json_to_key(event_json: &[u8]) -> Option<u8> {
    if contains_bytes(event_json, b"\"type\":\"click\"")
        || contains_bytes(event_json, b"\"type\": \"click\"")
    {
        let rid = extract_json_number(event_json, b"\"region_id\"")?;
        if (1.0..=20.0).contains(&rid) {
            return region_to_key(rid as u32);
        }
        return None;
    }
    if contains_bytes(event_json, b"\"type\":\"key_down\"")
        || contains_bytes(event_json, b"\"type\": \"key_down\"")
    {
        let k = extract_json_str(event_json, b"\"key\"")?;
        return match k {
            b"0" | b"1" | b"2" | b"3" | b"4" | b"5" | b"6" | b"7" | b"8" | b"9" | b"." | b"+"
            | b"-" | b"*" | b"/" | b"=" | b"%" => k.first().copied(),
            b"Enter" => Some(b'='),
            b"Backspace" | b"Delete" => Some(b'B'),
            b"Escape" | b"c" | b"C" => Some(b'C'),
            b"s" | b"S" => Some(b'S'),
            _ => None,
        };
    }
    None
}
