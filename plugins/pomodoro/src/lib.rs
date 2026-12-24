use std::cell::RefCell;

const FOCUS_SEC: u32 = 25 * 60;
const SHORT_SEC: u32 = 5 * 60;
const LONG_SEC: u32 = 15 * 60;
const PANEL_TIMER_ID: u64 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Focus,
    Short,
    Long,
}

impl Mode {
    fn from_slug(s: &str) -> Self {
        match s {
            "short" => Self::Short,
            "long" => Self::Long,
            _ => Self::Focus,
        }
    }
    fn slug(self) -> &'static str {
        match self {
            Self::Focus => "focus",
            Self::Short => "short",
            Self::Long => "long",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Focus => "FOCUS",
            Self::Short => "SHORT BREAK",
            Self::Long => "LONG BREAK",
        }
    }
    fn duration_sec(self) -> u32 {
        match self {
            Self::Focus => FOCUS_SEC,
            Self::Short => SHORT_SEC,
            Self::Long => LONG_SEC,
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Focus => Self::Short,
            Self::Short => Self::Long,
            Self::Long => Self::Focus,
        }
    }
}

#[derive(Clone, Copy)]
struct TimerState {
    mode: Mode,
    remaining_sec: u32,
    running: bool,
    sessions: u32,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            mode: Mode::Focus,
            remaining_sec: FOCUS_SEC,
            running: false,
            sessions: 0,
        }
    }
}

impl TimerState {
    fn from_json(json: &str) -> Self {
        let mode = extract_str(json, "mode")
            .map(Mode::from_slug)
            .unwrap_or(Mode::Focus);
        let remaining_sec = extract_u32(json, "remaining_sec").unwrap_or_else(|| mode.duration_sec());
        let running = extract_bool(json, "running").unwrap_or(false);
        let sessions = extract_u32(json, "sessions").unwrap_or(0);
        Self {
            mode,
            remaining_sec: remaining_sec.min(LONG_SEC.max(FOCUS_SEC)),
            running,
            sessions,
        }
    }

    fn to_json(self) -> String {
        format!(
            r#"{{"mode":"{}","remaining_sec":{},"running":{},"sessions":{}}}"#,
            self.mode.slug(),
            self.remaining_sec,
            self.running,
            self.sessions
        )
    }

    fn format_mm_ss(self) -> String {
        let m = self.remaining_sec / 60;
        let s = self.remaining_sec % 60;
        format!("{m:02}:{s:02}")
    }

    fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        if self.remaining_sec > 1 {
            self.remaining_sec -= 1;
            return false;
        }
        if self.mode == Mode::Focus {
            self.sessions = self.sessions.saturating_add(1);
        }
        self.running = false;
        self.remaining_sec = 0;
        true
    }
}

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
    // SAFETY: Core ABI v1 host contract guarantees ptr..ptr+len is a valid guest allocation.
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
    dl.card([0.0, 0.0, w, h], 12.0, 1.0, token(1), token(4), true);
    dl.text([14.0, 10.0, w - 28.0, 20.0], 11.0, 1, 700, token(3), &badge);
    dl.text([14.0, 30.0, w - 28.0, 44.0], 32.0, 1, 700, token(2), &time_str);
    // Progress track & fill
    dl.card([16.0, 78.0, bar_w, 6.0], 3.0, 0.0, rgba(128, 128, 128, 60), rgba(0, 0, 0, 0), false);
    if frac > 0.01 {
        dl.card([16.0, 78.0, (bar_w * frac).max(6.0), 6.0], 3.0, 0.0, token(3), rgba(0, 0, 0, 0), false);
    }
    // 3 buttons: Start/Pause (1), Reset (2), Mode (3)
    dl.card([14.0, by, bw, 30.0], 7.0, 1.0, token(3), token(4), false);
    dl.text([14.0, by, bw, 30.0], 12.0, 1, 600, rgba(255, 255, 255, 255), toggle_lbl);
    dl.hit(1, [14.0, by, bw, 30.0], "Start or pause timer");

    dl.card([20.0 + bw, by, bw, 30.0], 7.0, 1.0, rgba(255, 255, 255, 24), token(4), false);
    dl.text([20.0 + bw, by, bw, 30.0], 12.0, 1, 600, token(2), "Reset");
    dl.hit(2, [20.0 + bw, by, bw, 30.0], "Reset timer");

    dl.card([26.0 + bw * 2.0, by, bw, 30.0], 7.0, 1.0, rgba(255, 255, 255, 24), token(4), false);
    dl.text([26.0 + bw * 2.0, by, bw, 30.0], 12.0, 1, 600, token(2), "Mode");
    dl.hit(3, [26.0 + bw * 2.0, by, bw, 30.0], "Cycle focus / break mode");

    return_bytes(&dl.finish())
}

#[unsafe(no_mangle)]
pub extern "C" fn on_element_event(id: i64, sp: i32, sl: i32, ep: i32, el: i32) -> i64 {
    let mut st = TimerState::from_json(read_utf8(sp, sl));
    let ev = read_utf8(ep, el);
    let tid = elem_timer_id(id);
    let mut host_req = String::new();
    let ev_type = extract_str(ev, "type").unwrap_or("");
    let handled = match ev_type {
        "click" => match extract_u32(ev, "region_id") {
            Some(1) => {
                st.running = !st.running;
                if st.running && st.remaining_sec == 0 {
                    st.remaining_sec = st.mode.duration_sec();
                }
                host_req = if st.running {
                    format!(r#"{{"op":"schedule_timer","timer_id":{tid},"delay_ms":1000,"repeat":true}}"#)
                } else {
                    format!(r#"{{"op":"cancel_timer","timer_id":{tid}}}"#)
                };
                true
            }
            Some(2) => {
                st.running = false;
                st.remaining_sec = st.mode.duration_sec();
                host_req = format!(r#"{{"op":"cancel_timer","timer_id":{tid}}}"#);
                true
            }
            Some(3) => {
                st.running = false;
                st.mode = st.mode.next();
                st.remaining_sec = st.mode.duration_sec();
                host_req = format!(r#"{{"op":"cancel_timer","timer_id":{tid}}}"#);
                true
            }
            _ => false,
        },
        "host_reply" if ev.contains("timer_fired") && st.running => {
            let done = st.tick();
            if done {
                host_req = format!(r#"{{"op":"cancel_timer","timer_id":{tid}}}"#);
            }
            true
        }
        _ => false,
    };
    if !handled {
        return return_bytes(br#"{"handled":false}"#);
    }
    let reqs = if host_req.is_empty() {
        String::new()
    } else {
        format!(r#","host_requests":[{host_req}]"#)
    };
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
    let mut host_req = String::new();
    let tree = PANEL_STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if ev.contains("timer_fired") && st.running {
            let done = st.tick();
            if done {
                host_req = format!(r#"{{"op":"cancel_timer","timer_id":{PANEL_TIMER_ID}}}"#);
            }
        } else if ev.contains("clicked") {
            match extract_u32(ev, "node_id") {
                Some(10) => {
                    st.running = !st.running;
                    if st.running && st.remaining_sec == 0 {
                        st.remaining_sec = st.mode.duration_sec();
                    }
                    host_req = if st.running {
                        format!(r#"{{"op":"schedule_timer","timer_id":{PANEL_TIMER_ID},"delay_ms":1000,"repeat":true}}"#)
                    } else {
                        format!(r#"{{"op":"cancel_timer","timer_id":{PANEL_TIMER_ID}}}"#)
                    };
                }
                Some(11) => {
                    st.running = false;
                    st.remaining_sec = st.mode.duration_sec();
                    host_req = format!(r#"{{"op":"cancel_timer","timer_id":{PANEL_TIMER_ID}}}"#);
                }
                Some(20) | Some(21) | Some(22) => {
                    let next = match extract_u32(ev, "node_id") {
                        Some(21) => Mode::Short,
                        Some(22) => Mode::Long,
                        _ => Mode::Focus,
                    };
                    st.running = false;
                    st.mode = next;
                    st.remaining_sec = next.duration_sec();
                    host_req = format!(r#"{{"op":"cancel_timer","timer_id":{PANEL_TIMER_ID}}}"#);
                }
                _ => {}
            }
        }
        render_panel_tree(*st)
    });
    let reqs = if host_req.is_empty() {
        String::new()
    } else {
        format!(r#","host_requests":[{host_req}]"#)
    };
    let resp = format!(r#"{{"ui_tree":{tree}{reqs}}}"#);
    return_bytes(resp.as_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn on_action_triggered(_rp: i32, _rl: i32) -> i64 {
    return_bytes(br#"{"handled":true,"open_panel_id":"main"}"#)
}

fn render_panel_tree(st: TimerState) -> String {
    let time = st.format_mm_ss();
    let status = if st.running { "Running" } else if st.remaining_sec == 0 { "Finished!" } else { "Paused" };
    let tone = if st.running { "accent" } else if st.remaining_sec == 0 { "success" } else { "neutral" };
    let toggle = if st.running { "Pause" } else { "Start" };
    format!(
        r#"{{"panel_id":"main","title":"Pomodoro Timer","root":{{"id":1,"kind":{{"type":"column","spacing":10.0}},"children":[{{"id":2,"kind":{{"type":"card","variant":"well","padding":14.0,"spacing":6.0}},"children":[{{"id":3,"kind":{{"type":"row","spacing":8.0,"wrap":false}},"children":[{{"id":4,"kind":{{"type":"badge","text":"{}","tone":"accent"}},"children":[]}},{{"id":5,"kind":{{"type":"badge","text":"{status}","tone":"{tone}"}},"children":[]}}]}},{{"id":6,"kind":{{"type":"label","text":"{time}","muted":false,"role":"title"}},"children":[]}},{{"id":7,"kind":{{"type":"label","text":"Completed focus sessions: {}","muted":true,"role":"caption"}},"children":[]}}]}},{{"id":8,"kind":{{"type":"row","spacing":6.0,"wrap":false}},"children":[{{"id":10,"kind":{{"type":"button","label":"{toggle}","primary":true,"variant":"primary"}},"children":[]}},{{"id":11,"kind":{{"type":"button","label":"Reset","primary":false,"variant":"secondary"}},"children":[]}}]}},{{"id":19,"kind":{{"type":"row","spacing":6.0,"wrap":true}},"children":[{{"id":20,"kind":{{"type":"button","label":"Focus 25m","primary":false,"variant":"{}"}},"children":[]}},{{"id":21,"kind":{{"type":"button","label":"Short 5m","primary":false,"variant":"{}"}},"children":[]}},{{"id":22,"kind":{{"type":"button","label":"Long 15m","primary":false,"variant":"{}"}},"children":[]}}]}}]}}}}"#,
        st.mode.label(),
        st.sessions,
        if st.mode == Mode::Focus { "secondary" } else { "ghost" },
        if st.mode == Mode::Short { "secondary" } else { "ghost" },
        if st.mode == Mode::Long { "secondary" } else { "ghost" },
    )
}

fn token(id: u16) -> [u8; 8] {
    let b = id.to_le_bytes();
    [1, b[0], b[1], 0, 0, 0, 0, 0]
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 8] {
    [0, r, g, b, a, 0, 0, 0]
}

struct Spdl {
    w: f32,
    h: f32,
    prims: Vec<u8>,
    hits: Vec<u8>,
    strs: Vec<u8>,
    prim_count: u16,
    hit_count: u16,
}

impl Spdl {
    fn new(w: f32, h: f32) -> Self {
        Self { w, h, prims: Vec::new(), hits: Vec::new(), strs: Vec::new(), prim_count: 0, hit_count: 0 }
    }
    fn card(&mut self, r: [f32; 4], rad: f32, bw: f32, fill: [u8; 8], border: [u8; 8], shadow: bool) {
        self.prim_count += 1;
        self.prims.extend_from_slice(&[0x01, 0, 0, 0]);
        push_rect(&mut self.prims, r);
        self.prims.extend_from_slice(&rad.to_le_bytes());
        self.prims.extend_from_slice(&bw.to_le_bytes());
        self.prims.extend_from_slice(&[0, u8::from(shadow), 0, 0]);
        self.prims.extend_from_slice(&fill);
        self.prims.extend_from_slice(&border);
    }
    fn text(&mut self, r: [f32; 4], size: f32, align: u8, weight: u16, color: [u8; 8], s: &str) {
        let off = self.strs.len() as u32;
        self.strs.extend_from_slice(s.as_bytes());
        self.prim_count += 1;
        self.prims.extend_from_slice(&[0x03, 0, 0, 0]);
        push_rect(&mut self.prims, r);
        self.prims.extend_from_slice(&size.to_le_bytes());
        self.prims.extend_from_slice(&[align, 0]);
        self.prims.extend_from_slice(&weight.to_le_bytes());
        self.prims.extend_from_slice(&color);
        self.prims.extend_from_slice(&off.to_le_bytes());
        self.prims.extend_from_slice(&(s.len() as u32).to_le_bytes());
    }
    fn hit(&mut self, id: u32, r: [f32; 4], tip: &str) {
        let off = self.strs.len() as u32;
        self.strs.extend_from_slice(tip.as_bytes());
        self.hit_count += 1;
        self.hits.extend_from_slice(&id.to_le_bytes());
        push_rect(&mut self.hits, r);
        self.hits.extend_from_slice(&[1, 28, 0, 0]); // Pointer cursor, hover alpha 28
        self.hits.extend_from_slice(&off.to_le_bytes());
        self.hits.extend_from_slice(&(tip.len() as u32).to_le_bytes());
    }
    fn finish(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.prims.len() + self.hits.len() + self.strs.len());
        out.extend_from_slice(&0x5350_444Cu32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&self.prim_count.to_le_bytes());
        out.extend_from_slice(&self.hit_count.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        push_rect(&mut out, [0.0, 0.0, self.w, self.h]);
        out.extend_from_slice(&12.0f32.to_le_bytes());
        out.extend_from_slice(&1.0f32.to_le_bytes());
        out.extend_from_slice(&[0, 1, 0, 0]);
        out.extend_from_slice(&token(1));
        out.extend_from_slice(&token(4));
        out.extend_from_slice(&32.0f32.to_le_bytes());
        out.extend_from_slice(&self.prims);
        out.extend_from_slice(&self.hits);
        out.extend_from_slice(&(self.strs.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.strs);
        out
    }
}

fn push_rect(out: &mut Vec<u8>, rect: [f32; 4]) {
    for v in rect {
        out.extend_from_slice(&v.to_le_bytes());
    }
}

fn extract_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json.get(idx..)?.trim_start().strip_prefix(':')?.trim_start();
    let body = rest.strip_prefix('"')?;
    let end = body.find('"')?;
    body.get(..end)
}

fn extract_u32(json: &str, key: &str) -> Option<u32> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json.get(idx..)?.trim_start().strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u32>().ok()
}

fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json.get(idx..)?.trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
