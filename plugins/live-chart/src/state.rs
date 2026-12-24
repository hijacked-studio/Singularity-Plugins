//! State container for a Live Chart canvas element (`mode`, `title`, ring buffer `<= 16` values).

use crate::json::{extract_f64_array, extract_str, push_f64, push_json_escaped};

pub(crate) const MAX_POINTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChartMode {
    Bars,
    Line,
}

impl ChartMode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Bars => "bars",
            Self::Line => "line",
        }
    }

    pub(crate) fn from_str(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case("line") {
            Self::Line
        } else {
            Self::Bars
        }
    }
}

#[derive(Clone)]
pub(crate) struct ChartState {
    pub(crate) title: String,
    pub(crate) mode: ChartMode,
    pub(crate) values: Vec<f64>,
}

impl ChartState {
    pub(crate) fn from_json(bytes: &[u8]) -> Self {
        let title = extract_str(bytes, b"\"title\"")
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Live Chart".to_owned());
        let mode =
            extract_str(bytes, b"\"mode\"").map_or(ChartMode::Bars, |s| ChartMode::from_str(&s));
        let values = extract_f64_array(bytes, b"\"values\"", MAX_POINTS);
        Self {
            title,
            mode,
            values,
        }
    }

    pub(crate) fn push_value(&mut self, v: f64) -> bool {
        if !v.is_finite() {
            return false;
        }
        if self.values.len() >= MAX_POINTS {
            self.values.remove(0);
        }
        self.values.push(v);
        true
    }

    pub(crate) fn latest(&self) -> Option<f64> {
        self.values.last().copied()
    }

    pub(crate) fn min_max(&self) -> (f64, f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &v in &self.values {
            lo = lo.min(v);
            hi = hi.max(v);
        }
        if !lo.is_finite() || !hi.is_finite() {
            (0.0, 1.0)
        } else if (hi - lo).abs() < 1e-6 {
            (lo.min(0.0), hi.max(lo + 1.0))
        } else {
            (lo.min(0.0), hi)
        }
    }

    pub(crate) fn write_json(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"{\"mode\":");
        push_json_escaped(out, self.mode.as_str());
        out.extend_from_slice(b",\"title\":");
        push_json_escaped(out, &self.title);
        out.extend_from_slice(b",\"values\":[");
        for (i, &v) in self.values.iter().enumerate() {
            if i > 0 {
                out.push(b',');
            }
            push_f64(out, v);
        }
        out.extend_from_slice(b"]}");
    }

    pub(crate) fn fallback_subtitle(&self) -> String {
        match self.latest() {
            Some(v) => {
                let mut buf = Vec::new();
                push_f64(&mut buf, v);
                let num = core::str::from_utf8(&buf).unwrap_or("0");
                format!("Latest: {num} ({} pts)", self.values.len())
            }
            None => "No data yet".to_owned(),
        }
    }
}
