mod spdl;
mod state;
#[cfg(test)]
mod tests;
mod ui;

use std::cell::RefCell;

use spdl::{CardSpec, Spdl, TextSpec, rgba, token};
use state::{Mode, TimerState, extract_str, extract_u32};
use ui::render_panel_tree;

const PANEL_TIMER_ID: u64 = 1;

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static PANEL_STATE: RefCell<TimerState> = RefCell::new(TimerState::default());
}

fn return_bytes(bytes: &[u8]) -> i64 {
    OUT_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        buf.extend_from_slice(bytes);
        let ptr = buf.as_ptr() as usize as u64;
        let len = buf.len() as u64;
        (ptr | (len << 32)) as i64
    })
}

fn read_utf8(ptr: i32, len: i32) -> &'static str {
    if ptr == 0 || len <= 0 {
        return "";
    }
    // SAFETY: Core ABI v1 host contract guarantees `ptr..ptr+len` is a valid guest allocation.
    let bytes = unsafe { std::slice::from_raw_parts(ptr as u32 as *const u8, len as usize) };
    std::str::from_utf8(bytes).unwrap_or("")
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_abi_version() -> i32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_alloc(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let mut b = Vec::<u8>::with_capacity(len as usize);
    let p = b.as_mut_ptr();
    std::mem::forget(b);
    p as usize as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn singularity_dealloc(ptr: i32, len: i32) {
    if ptr != 0 && len > 0 {
        // SAFETY: Reclaims an allocation returned by `singularity_alloc` with matching capacity.
        unsafe {
            let _ = Vec::from_raw_parts(ptr as u32 as *mut u8, 0, len as usize);
        }
    }
}

fn elem_timer_id(elem_id: i64) -> u64 {
    2 + ((elem_id as u64) % 4000)
}

fn timer_req_json(timer_id: u64, running: bool) -> String {
    if running {
        format!(r#"{{"op":"schedule_timer","timer_id":{timer_id},"delay_ms":1000,"repeat":true}}"#)
    } else {
        format!(r#"{{"op":"cancel_timer","timer_id":{timer_id}}}"#)
    }
}

fn apply_element_click(st: &mut TimerState, region_id: Option<u32>, tid: u64) -> Option<String> {
    match region_id {
        Some(1) => {
            st.running = !st.running;
            if st.running && st.remaining_sec == 0 {
                st.remaining_sec = st.mode.duration_sec();
            }
            Some(timer_req_json(tid, st.running))
        }
        Some(2) => {
            st.running = false;
            st.remaining_sec = st.mode.duration_sec();
            Some(timer_req_json(tid, false))
        }
        Some(3) => {
            st.running = false;
            st.mode = st.mode.next();
            st.remaining_sec = st.mode.duration_sec();
            Some(timer_req_json(tid, false))
        }
        _ => None,
    }
}

fn apply_panel_click(st: &mut TimerState, node_id: Option<u32>) -> Option<String> {
    match node_id {
        Some(10) => {
            st.running = !st.running;
            if st.running && st.remaining_sec == 0 {
                st.remaining_sec = st.mode.duration_sec();
            }
            Some(timer_req_json(PANEL_TIMER_ID, st.running))
        }
        Some(11) => {
            st.running = false;
            st.remaining_sec = st.mode.duration_sec();
            Some(timer_req_json(PANEL_TIMER_ID, false))
        }
        Some(20..=22) => {
            let next = match node_id {
                Some(21) => Mode::Short,
                Some(22) => Mode::Long,
                _ => Mode::Focus,
            };
            st.running = false;
            st.mode = next;
            st.remaining_sec = next.duration_sec();
            Some(timer_req_json(PANEL_TIMER_ID, false))
        }
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn on_element_render(_id: i64, sp: i32, sl: i32, w: f32, h: f32) -> i64 {
    let st = TimerState::from_json(read_utf8(sp, sl));
    let time_str = st.format_mm_ss();
    let badge = if st.running {
        format!("{} · RUNNING", st.mode.label())
    } else {
        st.mode.label().to_owned()
    };
    let toggle_lbl = if st.running { "Pause" } else { "Start" };
    let total = st.mode.duration_sec().max(1) as f32;
    let frac = (st.remaining_sec as f32 / total).clamp(0.0, 1.0);
    let bar_w = (w - 32.0).max(20.0);
    let bw = ((w - 40.0) / 3.0).max(40.0);
    let by = (h - 42.0).max(60.0);

    let mut dl = Spdl::new(w, h);
    dl.card(&CardSpec {
        rect: [0.0, 0.0, w, h],
        radius: 12.0,
        border_width: 1.0,
        fill: token(1),
        border: token(4),
        shadow: true,
    });
    dl.text(&TextSpec {
        rect: [14.0, 10.0, w - 28.0, 20.0],
        size: 11.0,
        align: 1,
        weight: 700,
        color: token(3),
        value: &badge,
    });
    dl.text(&TextSpec {
        rect: [14.0, 30.0, w - 28.0, 44.0],
        size: 32.0,
        align: 1,
        weight: 700,
        color: token(2),
        value: &time_str,
    });
    dl.card(&CardSpec {
        rect: [16.0, 78.0, bar_w, 6.0],
        radius: 3.0,
        border_width: 0.0,
        fill: rgba(128, 128, 128, 60),
        border: rgba(0, 0, 0, 0),
        shadow: false,
    });
    if frac > 0.01 {
        dl.card(&CardSpec {
            rect: [16.0, 78.0, (bar_w * frac).max(6.0), 6.0],
            radius: 3.0,
            border_width: 0.0,
            fill: token(3),
            border: rgba(0, 0, 0, 0),
            shadow: false,
        });
    }
    draw_button(&mut dl, 1, [14.0, by, bw, 30.0], toggle_lbl, true);
    draw_button(&mut dl, 2, [20.0 + bw, by, bw, 30.0], "Reset", false);
    draw_button(&mut dl, 3, [26.0 + bw * 2.0, by, bw, 30.0], "Mode", false);
    return_bytes(&dl.finish())
}

fn draw_button(dl: &mut Spdl, id: u32, rect: [f32; 4], label: &str, primary: bool) {
    let tip = match id {
        1 => "Start or pause timer",
        2 => "Reset timer",
        _ => "Cycle focus / break mode",
    };
    dl.card(&CardSpec {
        rect,
        radius: 7.0,
        border_width: 1.0,
        fill: if primary {
            token(3)
        } else {
            rgba(255, 255, 255, 24)
        },
        border: token(4),
        shadow: false,
    });
    dl.text(&TextSpec {
        rect,
        size: 12.0,
        align: 1,
        weight: 600,
        color: if primary {
            rgba(255, 255, 255, 255)
        } else {
            token(2)
        },
        value: label,
    });
    dl.hit(id, rect, tip);
}

#[unsafe(no_mangle)]
pub extern "C" fn on_element_event(id: i64, sp: i32, sl: i32, ep: i32, el: i32) -> i64 {
    let mut st = TimerState::from_json(read_utf8(sp, sl));
    let ev = read_utf8(ep, el);
    let tid = elem_timer_id(id);
    let (handled, host_req) = match extract_str(ev, "type").unwrap_or("") {
        "click" => {
            let req = apply_element_click(&mut st, extract_u32(ev, "region_id"), tid);
            (req.is_some(), req)
        }
        "host_reply" if ev.contains("timer_fired") && st.running => {
            let done = st.tick();
            (true, done.then(|| timer_req_json(tid, false)))
        }
        _ => (false, None),
    };
    if !handled {
        return return_bytes(br#"{"handled":false}"#);
    }
    let reqs = host_req
        .map(|r| format!(r#","host_requests":[{r}]"#))
        .unwrap_or_default();
    let sub = format!("{} · {}", st.mode.label(), st.format_mm_ss());
    let resp = format!(
        r#"{{"handled":true,"undo_label":"Pomodoro Update","new_state":{},"new_fallback":{{"title":"Pomodoro Timer","subtitle":"{sub}","searchable_text":"Pomodoro {sub}"}}{reqs}}}"#,
        st.to_json()
    );
    return_bytes(resp.as_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn on_panel_event(_pp: i32, _pl: i32, ep: i32, el: i32) -> i64 {
    let ev = read_utf8(ep, el);
    let mut host_req = None;
    let tree = PANEL_STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if ev.contains("timer_fired") && st.running {
            if st.tick() {
                host_req = Some(timer_req_json(PANEL_TIMER_ID, false));
            }
        } else if ev.contains("clicked") {
            host_req = apply_panel_click(&mut st, extract_u32(ev, "node_id"));
        }
        render_panel_tree(*st)
    });
    let reqs = host_req
        .map(|r| format!(r#","host_requests":[{r}]"#))
        .unwrap_or_default();
    let resp = format!(r#"{{"ui_tree":{tree}{reqs}}}"#);
    return_bytes(resp.as_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(_rp: i32, _rl: i32) -> i64 {
    return_bytes(br#"{"handled":true,"open_panel_id":"main"}"#)
}
