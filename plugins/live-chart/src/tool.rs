//! Custom canvas tool handler (`draw_chart`): click-drag to place a sized Live Chart element.

use std::cell::Cell;

use crate::json::{contains_bytes, extract_f64, push_f64, push_json_escaped};

#[derive(Clone, Copy)]
struct DragAnchor {
    active: bool,
    start_x: f32,
    start_y: f32,
}

thread_local! {
    static TOOL_ANCHOR: Cell<DragAnchor> = const {
        Cell::new(DragAnchor {
            active: false,
            start_x: 0.0,
            start_y: 0.0,
        })
    };
}

pub(crate) fn handle_tool_event(tool_id: &[u8], event: &[u8], out: &mut Vec<u8>) {
    out.clear();
    if tool_id != b"draw_chart" {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    let wx = extract_f64(event, b"\"world_x\"").unwrap_or(0.0) as f32;
    let wy = extract_f64(event, b"\"world_y\"").unwrap_or(0.0) as f32;

    if contains_bytes(event, b"\"pointer_down\"") {
        TOOL_ANCHOR.with(|c| {
            c.set(DragAnchor {
                active: true,
                start_x: wx,
                start_y: wy,
            });
        });
        emit_preview(wx, wy, 10.0, 10.0, out);
        return;
    }
    if contains_bytes(event, b"\"pointer_move\"") {
        let a = TOOL_ANCHOR.with(Cell::get);
        if !a.active {
            out.extend_from_slice(b"{\"handled\":true,\"cursor\":\"Crosshair\"}");
            return;
        }
        let (x, y, w, h) = norm_rect(a.start_x, a.start_y, wx, wy);
        emit_preview(x, y, w, h, out);
        return;
    }
    if contains_bytes(event, b"\"pointer_up\"") {
        let a = TOOL_ANCHOR.with(|c| {
            let prev = c.get();
            c.set(DragAnchor {
                active: false,
                start_x: 0.0,
                start_y: 0.0,
            });
            prev
        });
        let (x, y, rw, rh) = if a.active {
            norm_rect(a.start_x, a.start_y, wx, wy)
        } else {
            (wx - 160.0, wy - 110.0, 320.0, 220.0)
        };
        let w = rw.max(240.0);
        let h = rh.max(180.0);
        emit_commit(x, y, w, h, out);
        return;
    }
    if contains_bytes(event, b"\"cancel\"") || contains_bytes(event, b"\"deactivated\"") {
        TOOL_ANCHOR.with(|c| {
            c.set(DragAnchor {
                active: false,
                start_x: 0.0,
                start_y: 0.0,
            });
        });
        out.extend_from_slice(b"{\"handled\":true,\"clear_preview\":true}");
        return;
    }
    out.extend_from_slice(b"{\"handled\":true,\"cursor\":\"Crosshair\"}");
}

fn norm_rect(x0: f32, y0: f32, x1: f32, y1: f32) -> (f32, f32, f32, f32) {
    (x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs())
}

fn emit_preview(x: f32, y: f32, w: f32, h: f32, out: &mut Vec<u8>) {
    out.extend_from_slice(
        b"{\"handled\":true,\"cursor\":\"Crosshair\",\"preview\":[{\"kind\":\"rect\",\"rect\":[",
    );
    push_f64(out, f64::from(x));
    out.push(b',');
    push_f64(out, f64::from(y));
    out.push(b',');
    push_f64(out, f64::from(w));
    out.push(b',');
    push_f64(out, f64::from(h));
    out.extend_from_slice(
        b"],\"stroke_width\":2.0,\"dashed\":true,\"stroke\":{\"ThemeToken\":\"UiAccent\"},\"fill\":{\"Rgba\":[127,86,217,32]}},{\"kind\":\"label\",\"pos\":[",
    );
    push_f64(out, f64::from(x + 6.0));
    out.push(b',');
    push_f64(out, f64::from(y - 18.0));
    out.extend_from_slice(b"],\"text\":");
    push_json_escaped(
        out,
        &format!("Live Chart {:.0}×{:.0}", w.max(240.0), h.max(180.0)),
    );
    out.extend_from_slice(b",\"color\":{\"ThemeToken\":\"UiAccent\"}}]}");
}

fn emit_commit(x: f32, y: f32, w: f32, h: f32, out: &mut Vec<u8>) {
    out.extend_from_slice(b"{\"handled\":true,\"clear_preview\":true,\"deactivate_tool\":true,\"commit\":{\"undo_label\":\"Draw Live Chart\",\"ops\":[{\"kind\":\"create_plugin_element\",\"plugin_id\":\"com.singularity.live-chart\",\"element_type\":\"chart\",\"x\":");
    push_f64(out, f64::from(x));
    out.extend_from_slice(b",\"y\":");
    push_f64(out, f64::from(y));
    out.extend_from_slice(b",\"w\":");
    push_f64(out, f64::from(w));
    out.extend_from_slice(b",\"h\":");
    push_f64(out, f64::from(h));
    out.extend_from_slice(b",\"state\":{\"mode\":\"bars\",\"title\":\"Live Chart\",\"values\":[]},\"fallback\":{\"title\":\"Live Chart\",\"subtitle\":\"No data yet\",\"searchable_text\":\"Live Chart\"}}]}}");
}
