//! Translates incoming `singularity:plugin@2.0.0` JSON panel events into `egui::Event`s.

use egui::{
    Event, ImeEvent, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    TouchPhase, Vec2,
};
use singularity_plugin_sdk::{
    json_array_elements, json_extract_bool, json_extract_f32, json_extract_f32_2, json_extract_f64,
    json_extract_raw, json_extract_str, json_extract_str_unescaped, json_extract_u32_2,
};

use crate::EguiGuest;

pub(crate) fn ingest_panel_event_json(guest: &mut EguiGuest, raw: &str, out: &mut Vec<Event>) {
    let Some(kind) = json_extract_str(raw, "type") else {
        return;
    };
    if kind == "batch" {
        if let Some(arr) = json_extract_raw(raw, "events") {
            for elem in json_array_elements(arr) {
                ingest_panel_event_json(guest, elem, out);
            }
        }
        return;
    }
    match kind {
        "mount" => {
            if let Some(sz) = json_extract_f32_2(raw, "panel_size") {
                guest.panel_size = sz;
            }
            if let Some(sc) = json_extract_f32(raw, "scale_factor") {
                guest.scale_factor = sc.max(0.5);
            }
            if let Some(dark) = json_extract_bool(raw, "is_dark") {
                guest.is_dark = dark;
            }
            if let Some(foc) = json_extract_bool(raw, "focused") {
                guest.focused = foc;
            }
            if !guest.textures.is_empty() {
                guest.reupload_textures = true;
            }
        }
        "resized" => {
            if let (Some(w), Some(h)) = (
                json_extract_f32(raw, "width"),
                json_extract_f32(raw, "height"),
            ) {
                guest.panel_size = [w, h];
            }
        }
        "viewport_changed" => {
            if let Some(sc) = json_extract_f32(raw, "scale_factor") {
                guest.scale_factor = sc.max(0.5);
            }
        }
        "theme_changed" => {
            if let Some(dark) = json_extract_bool(raw, "is_dark") {
                guest.is_dark = dark;
            }
        }
        "panel_focus_changed" => {
            if let Some(foc) = json_extract_bool(raw, "focused") {
                guest.focused = foc;
                out.push(Event::WindowFocused(foc));
            }
        }
        "visibility_changed" => {
            if json_extract_bool(raw, "expanded") == Some(true) {
                guest.reupload_textures = true;
            }
        }
        "frame_tick" => {
            if let Some(ms) = json_extract_f64(raw, "now_ms") {
                guest.time_sec = ms * 0.001;
            }
        }
        _ => ingest_input_event(kind, raw, out),
    }
}

fn ingest_input_event(kind: &str, raw: &str, out: &mut Vec<Event>) {
    let mods = parse_modifiers(raw);
    match kind {
        "pointer_move" => {
            if let Some(pos) = json_extract_f32_2(raw, "panel_pos") {
                out.push(Event::PointerMoved(Pos2::new(pos[0], pos[1])));
            }
        }
        "pointer_down" | "pointer_up" => {
            if let Some(pos) = json_extract_f32_2(raw, "panel_pos") {
                let p = Pos2::new(pos[0], pos[1]);
                out.push(Event::PointerMoved(p));
                out.push(Event::PointerButton {
                    pos: p,
                    button: parse_button(json_extract_str(raw, "button")),
                    pressed: kind == "pointer_down",
                    modifiers: mods,
                });
            }
        }
        "pointer_leave" | "pointer_cancel" => out.push(Event::PointerGone),
        "wheel" => ingest_wheel(raw, mods, out),
        "key_down" | "key_up" => ingest_key(kind == "key_down", raw, mods, out),
        "clipboard_action" => match json_extract_str(raw, "action") {
            Some("copy") => out.push(Event::Copy),
            Some("cut") => out.push(Event::Cut),
            Some("paste") => {
                if let Some(text) = json_extract_str_unescaped(raw, "text") {
                    out.push(Event::Paste(text));
                }
            }
            _ => {}
        },
        "ime_preedit" => {
            let text = json_extract_str_unescaped(raw, "text").unwrap_or_default();
            let active_range_chars = json_extract_u32_2(raw, "cursor_utf8").map(|[s, e]| {
                byte_to_char_idx(&text, s as usize)..byte_to_char_idx(&text, e as usize)
            });
            out.push(Event::Ime(ImeEvent::Preedit {
                text,
                active_range_chars,
            }));
        }
        "ime_commit" => {
            if let Some(text) = json_extract_str_unescaped(raw, "text") {
                out.push(Event::Ime(ImeEvent::Commit(text)));
            }
        }
        _ => {}
    }
}

fn ingest_wheel(raw: &str, modifiers: Modifiers, out: &mut Vec<Event>) {
    if let Some(d) = json_extract_f32_2(raw, "delta_px") {
        out.push(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(d[0], d[1]),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers,
        });
    }
    if let Some(zoom) = json_extract_f32(raw, "pinch_zoom")
        && zoom.is_finite()
        && zoom > 0.0
    {
        out.push(Event::Zoom(zoom));
    }
}

fn ingest_key(pressed: bool, raw: &str, modifiers: Modifiers, out: &mut Vec<Event>) {
    let repeat = json_extract_bool(raw, "repeat").unwrap_or(false);
    let key_name = json_extract_str(raw, "key").unwrap_or("");
    if let Some(key) = map_key(key_name) {
        out.push(Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat,
            modifiers,
        });
    }
    if pressed
        && !modifiers.ctrl
        && !modifiers.mac_cmd
        && let Some(txt) = json_extract_str_unescaped(raw, "text")
        && !txt.is_empty()
        && txt != "\n"
        && txt != "\r"
        && txt != "\t"
    {
        out.push(Event::Text(txt));
    }
}

fn parse_modifiers(raw: &str) -> Modifiers {
    let Some(m) = json_extract_raw(raw, "modifiers") else {
        return Modifiers::default();
    };
    let shift = json_extract_bool(m, "shift").unwrap_or(false);
    let ctrl = json_extract_bool(m, "ctrl").unwrap_or(false);
    let alt = json_extract_bool(m, "alt").unwrap_or(false);
    let meta = json_extract_bool(m, "meta").unwrap_or(false);
    Modifiers {
        alt,
        ctrl,
        shift,
        mac_cmd: meta,
        command: ctrl || meta,
    }
}

fn parse_button(raw: Option<&str>) -> PointerButton {
    match raw {
        Some("secondary") => PointerButton::Secondary,
        Some("middle") => PointerButton::Middle,
        Some("back") => PointerButton::Extra1,
        Some("forward") => PointerButton::Extra2,
        _ => PointerButton::Primary,
    }
}

fn map_key(name: &str) -> Option<Key> {
    if name.len() == 1 {
        return Key::from_name(name);
    }
    match name {
        "ArrowDown" => Some(Key::ArrowDown),
        "ArrowLeft" => Some(Key::ArrowLeft),
        "ArrowRight" => Some(Key::ArrowRight),
        "ArrowUp" => Some(Key::ArrowUp),
        "Escape" => Some(Key::Escape),
        "Tab" => Some(Key::Tab),
        "Backspace" => Some(Key::Backspace),
        "Enter" => Some(Key::Enter),
        "Space" | " " => Some(Key::Space),
        "Delete" => Some(Key::Delete),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "PageUp" => Some(Key::PageUp),
        "PageDown" => Some(Key::PageDown),
        other => Key::from_name(other),
    }
}

fn byte_to_char_idx(text: &str, byte_idx: usize) -> usize {
    let clamped = byte_idx.min(text.len());
    text.char_indices()
        .take_while(|(b, _)| *b < clamped)
        .count()
}
