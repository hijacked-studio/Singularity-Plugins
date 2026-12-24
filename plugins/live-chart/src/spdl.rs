//! Binary `SPDL` v1 DisplayList encoder for the Live Chart canvas element.

use crate::json::push_f64;
use crate::state::{ChartMode, ChartState};

const MAGIC: u32 = 0x5350_444C;
const VERSION: u16 = 1;
const TOK_ELEMENT_BG: u16 = 1;
const TOK_ELEMENT_TEXT: u16 = 2;
const TOK_UI_ACCENT: u16 = 3;
const TOK_UI_BORDER: u16 = 4;
const TOK_UI_ICON: u16 = 5;
const TOK_ELEMENT_HIGHLIGHT: u16 = 6;

const REGION_TOGGLE_MODE: u32 = 1;
const REGION_CLEAR: u32 = 2;

struct SpdlBuilder {
    prims: Vec<u8>,
    prim_count: u16,
    hits: Vec<u8>,
    hit_count: u16,
    strings: Vec<u8>,
}

struct ChartCardSpec {
    rect: [f32; 4],
    radius: f32,
    border_w: f32,
    shadow: bool,
    fill: u16,
    border: u16,
}

struct ChartTextSpec<'a> {
    rect: [f32; 4],
    size: f32,
    align: u8,
    bold: bool,
    color: u16,
    text: &'a str,
}

impl SpdlBuilder {
    fn new() -> Self {
        Self {
            prims: Vec::with_capacity(2048),
            prim_count: 0,
            hits: Vec::with_capacity(64),
            hit_count: 0,
            strings: Vec::with_capacity(256),
        }
    }

    fn push_str(&mut self, s: &str) -> (u32, u32) {
        let off = self.strings.len() as u32;
        self.strings.extend_from_slice(s.as_bytes());
        (off, s.len() as u32)
    }

    fn push_token(buf: &mut Vec<u8>, tok: u16) {
        buf.push(1);
        buf.extend_from_slice(&tok.to_le_bytes());
        buf.extend_from_slice(&[0, 0, 0, 0, 0]);
    }

    fn push_rgba(buf: &mut Vec<u8>, r: u8, g: u8, b: u8, a: u8) {
        buf.extend_from_slice(&[0, r, g, b, a, 0, 0, 0]);
    }

    fn push_rect(buf: &mut Vec<u8>, r: [f32; 4]) {
        for v in r {
            buf.extend_from_slice(&v.to_le_bytes());
        }
    }

    fn card(&mut self, spec: &ChartCardSpec) {
        self.prims.extend_from_slice(&[0x01, 24, 0, 0]);
        Self::push_rect(&mut self.prims, spec.rect);
        self.prims.extend_from_slice(&spec.radius.to_le_bytes());
        self.prims.extend_from_slice(&spec.border_w.to_le_bytes());
        self.prims.push(0);
        self.prims.push(u8::from(spec.shadow));
        self.prims.extend_from_slice(&0u16.to_le_bytes());
        Self::push_token(&mut self.prims, spec.fill);
        Self::push_token(&mut self.prims, spec.border);
        self.prim_count += 1;
    }

    fn bar_card(&mut self, rect: [f32; 4], radius: f32, fill: [u8; 4]) {
        self.prims.extend_from_slice(&[0x01, 24, 0, 0]);
        Self::push_rect(&mut self.prims, rect);
        self.prims.extend_from_slice(&radius.to_le_bytes());
        self.prims.extend_from_slice(&0f32.to_le_bytes());
        self.prims.extend_from_slice(&[0, 0, 0, 0]);
        Self::push_rgba(&mut self.prims, fill[0], fill[1], fill[2], fill[3]);
        Self::push_rgba(&mut self.prims, 0, 0, 0, 0);
        self.prim_count += 1;
    }

    fn text(&mut self, spec: &ChartTextSpec<'_>) {
        let (off, len) = self.push_str(spec.text);
        self.prims.extend_from_slice(&[0x03, 24, 0, 0]);
        Self::push_rect(&mut self.prims, spec.rect);
        self.prims.extend_from_slice(&spec.size.to_le_bytes());
        self.prims.push(spec.align);
        self.prims.push(0);
        self.prims
            .extend_from_slice(&(if spec.bold { 700u16 } else { 400u16 }).to_le_bytes());
        Self::push_token(&mut self.prims, spec.color);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims.extend_from_slice(&len.to_le_bytes());
        self.prim_count += 1;
    }

    fn stroke(&mut self, width: f32, color: u16, pts: &[[f32; 2]]) {
        if pts.len() < 2 {
            return;
        }
        self.prims.extend_from_slice(&[0x05, 24, 0, 0]);
        self.prims
            .extend_from_slice(&(pts.len() as u16).to_le_bytes());
        self.prims.extend_from_slice(&0u16.to_le_bytes());
        self.prims.extend_from_slice(&width.to_le_bytes());
        Self::push_token(&mut self.prims, color);
        for p in pts {
            self.prims.extend_from_slice(&p[0].to_le_bytes());
            self.prims.extend_from_slice(&p[1].to_le_bytes());
        }
        self.prim_count += 1;
    }

    fn hit_region(&mut self, id: u32, rect: [f32; 4], tip: &str) {
        let (off, len) = self.push_str(tip);
        self.hits.extend_from_slice(&id.to_le_bytes());
        Self::push_rect(&mut self.hits, rect);
        self.hits.push(1);
        self.hits.push(32);
        self.hits.extend_from_slice(&0u16.to_le_bytes());
        self.hits.extend_from_slice(&off.to_le_bytes());
        self.hits.extend_from_slice(&len.to_le_bytes());
        self.hit_count += 1;
    }

    fn finish(self, w: f32, h: f32, out: &mut Vec<u8>) {
        out.clear();
        out.extend_from_slice(&MAGIC.to_le_bytes());
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&self.prim_count.to_le_bytes());
        out.extend_from_slice(&self.hit_count.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        // Mandatory 48-byte ImposterCard
        Self::push_rect(out, [0.0, 0.0, w, h]);
        out.extend_from_slice(&12f32.to_le_bytes());
        out.extend_from_slice(&1f32.to_le_bytes());
        out.extend_from_slice(&[0, 1, 0, 0]);
        Self::push_token(out, TOK_ELEMENT_BG);
        Self::push_token(out, TOK_UI_BORDER);
        out.extend_from_slice(&32f32.to_le_bytes());

        out.extend_from_slice(&self.prims);
        out.extend_from_slice(&self.hits);
        out.extend_from_slice(&(self.strings.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.strings);
    }
}

pub(crate) fn encode_chart_spdl(state: &ChartState, w: f32, h: f32, out: &mut Vec<u8>) {
    let w = if w.is_finite() { w.max(120.0) } else { 320.0 };
    let h = if h.is_finite() { h.max(100.0) } else { 220.0 };
    let mut b = SpdlBuilder::new();
    draw_header_controls(&mut b, state, w, h);

    let px = 14.0;
    let py = 40.0;
    let pw = (w - 28.0).max(60.0);
    let ph = (h - 68.0).max(40.0);
    b.bar_card([px, py, pw, ph], 6.0, [120, 130, 150, 20]);
    b.stroke(
        1.0,
        TOK_UI_BORDER,
        &[[px, py + ph * 0.5], [px + pw, py + ph * 0.5]],
    );
    if state.values.is_empty() {
        b.text(&ChartTextSpec {
            rect: [px, py, pw, ph],
            size: 12.0,
            align: 1,
            bold: false,
            color: TOK_UI_ICON,
            text: "Connect a Calculator output port",
        });
    } else {
        draw_series(&mut b, state, [px + 6.0, py + 6.0, pw - 12.0, ph - 12.0]);
    }
    draw_footer(&mut b, state, w, h);
    b.finish(w, h, out);
}

fn draw_header_controls(b: &mut SpdlBuilder, state: &ChartState, w: f32, h: f32) {
    b.card(&ChartCardSpec {
        rect: [0.0, 0.0, w, h],
        radius: 12.0,
        border_w: 1.0,
        shadow: true,
        fill: TOK_ELEMENT_BG,
        border: TOK_UI_BORDER,
    });
    b.text(&ChartTextSpec {
        rect: [14.0, 10.0, (w - 140.0).max(60.0), 22.0],
        size: 14.0,
        align: 0,
        bold: true,
        color: TOK_ELEMENT_TEXT,
        text: &state.title,
    });
    let mode_rect = [w - 110.0, 10.0, 52.0, 22.0];
    b.card(&ChartCardSpec {
        rect: mode_rect,
        radius: 6.0,
        border_w: 1.0,
        shadow: false,
        fill: TOK_ELEMENT_BG,
        border: TOK_UI_BORDER,
    });
    let mode_lbl = match state.mode {
        ChartMode::Bars => "Bars",
        ChartMode::Line => "Line",
    };
    b.text(&ChartTextSpec {
        rect: mode_rect,
        size: 11.0,
        align: 1,
        bold: true,
        color: TOK_UI_ACCENT,
        text: mode_lbl,
    });
    b.hit_region(REGION_TOGGLE_MODE, mode_rect, "Toggle Bars / Line");

    let clear_rect = [w - 52.0, 10.0, 40.0, 22.0];
    b.card(&ChartCardSpec {
        rect: clear_rect,
        radius: 6.0,
        border_w: 1.0,
        shadow: false,
        fill: TOK_ELEMENT_BG,
        border: TOK_UI_BORDER,
    });
    b.text(&ChartTextSpec {
        rect: clear_rect,
        size: 11.0,
        align: 1,
        bold: false,
        color: TOK_UI_ICON,
        text: "Clr",
    });
    b.hit_region(REGION_CLEAR, clear_rect, "Clear chart data");
}

fn draw_footer(b: &mut SpdlBuilder, state: &ChartState, w: f32, h: f32) {
    let (lo, hi) = state.min_max();
    let range_txt = if state.values.is_empty() {
        "0 pts".to_owned()
    } else {
        format!(
            "min {} · max {} · {} pts",
            fmt_num(lo),
            fmt_num(hi),
            state.values.len()
        )
    };
    b.text(&ChartTextSpec {
        rect: [14.0, h - 22.0, (w - 110.0).max(40.0), 16.0],
        size: 10.5,
        align: 0,
        bold: false,
        color: TOK_UI_ICON,
        text: &range_txt,
    });
    if let Some(last) = state.latest() {
        let lbl = format!("Latest: {}", fmt_num(last));
        b.text(&ChartTextSpec {
            rect: [w - 104.0, h - 22.0, 90.0, 16.0],
            size: 10.5,
            align: 2,
            bold: true,
            color: TOK_ELEMENT_HIGHLIGHT,
            text: &lbl,
        });
    }
}

fn draw_series(b: &mut SpdlBuilder, state: &ChartState, area: [f32; 4]) {
    let [ax, ay, aw, ah] = area;
    let (lo, hi) = state.min_max();
    let span = (hi - lo).max(1e-6);
    let n = state.values.len();
    match state.mode {
        ChartMode::Bars => {
            let slot = aw / n.max(1) as f32;
            let bar_w = (slot * 0.68).max(4.0);
            for (i, &v) in state.values.iter().enumerate() {
                let norm = ((v - lo) / span).clamp(0.04, 1.0) as f32;
                let bh = (ah * norm).max(3.0);
                let bx = ax + i as f32 * slot + (slot - bar_w) * 0.5;
                let by = ay + ah - bh;
                let is_last = i + 1 == n;
                let rgba = if is_last {
                    [127, 86, 217, 255]
                } else {
                    [99, 102, 241, 195]
                };
                b.bar_card([bx, by, bar_w, bh], 3.0, rgba);
            }
        }
        ChartMode::Line => {
            let mut pts = Vec::with_capacity(n);
            for (i, &v) in state.values.iter().enumerate() {
                let t = if n <= 1 {
                    0.5
                } else {
                    i as f32 / (n - 1) as f32
                };
                let norm = ((v - lo) / span).clamp(0.0, 1.0) as f32;
                pts.push([ax + aw * t, ay + ah - ah * norm]);
            }
            if pts.len() == 1 {
                b.bar_card(
                    [pts[0][0] - 4.0, pts[0][1] - 4.0, 8.0, 8.0],
                    4.0,
                    [127, 86, 217, 255],
                );
            } else {
                b.stroke(2.5, TOK_ELEMENT_HIGHLIGHT, &pts);
            }
        }
    }
}

fn fmt_num(v: f64) -> String {
    let mut buf = Vec::new();
    push_f64(&mut buf, v);
    String::from_utf8(buf).unwrap_or_else(|_| "0".to_owned())
}

pub(crate) fn region_toggle_mode() -> u32 {
    REGION_TOGGLE_MODE
}

pub(crate) fn region_clear() -> u32 {
    REGION_CLEAR
}
