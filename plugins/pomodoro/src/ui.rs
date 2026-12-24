use crate::state::{Mode, TimerState};

pub(crate) fn render_panel_tree(st: TimerState) -> String {
    let time = st.format_mm_ss();
    let (status, tone) = if st.running {
        ("Running", "accent")
    } else if st.remaining_sec == 0 {
        ("Finished!", "success")
    } else {
        ("Paused", "neutral")
    };
    let toggle = if st.running { "Pause" } else { "Start" };
    let v_focus = if st.mode == Mode::Focus {
        "secondary"
    } else {
        "ghost"
    };
    let v_short = if st.mode == Mode::Short {
        "secondary"
    } else {
        "ghost"
    };
    let v_long = if st.mode == Mode::Long {
        "secondary"
    } else {
        "ghost"
    };
    format!(
        r#"{{"panel_id":"main","title":"Pomodoro Timer","root":{{"id":1,"kind":{{"type":"column","spacing":10.0}},"children":[{{"id":2,"kind":{{"type":"card","variant":"well","padding":14.0,"spacing":6.0}},"children":[{{"id":3,"kind":{{"type":"row","spacing":8.0,"wrap":false}},"children":[{{"id":4,"kind":{{"type":"badge","text":"{}","tone":"accent"}},"children":[]}},{{"id":5,"kind":{{"type":"badge","text":"{status}","tone":"{tone}"}},"children":[]}}]}},{{"id":6,"kind":{{"type":"label","text":"{time}","muted":false,"role":"title"}},"children":[]}},{{"id":7,"kind":{{"type":"label","text":"Completed focus sessions: {}","muted":true,"role":"caption"}},"children":[]}}]}},{{"id":8,"kind":{{"type":"row","spacing":6.0,"wrap":false}},"children":[{{"id":10,"kind":{{"type":"button","label":"{toggle}","primary":true,"variant":"primary"}},"children":[]}},{{"id":11,"kind":{{"type":"button","label":"Reset","primary":false,"variant":"secondary"}},"children":[]}}]}},{{"id":19,"kind":{{"type":"row","spacing":6.0,"wrap":true}},"children":[{{"id":20,"kind":{{"type":"button","label":"Focus 25m","primary":false,"variant":"{v_focus}"}},"children":[]}},{{"id":21,"kind":{{"type":"button","label":"Short 5m","primary":false,"variant":"{v_short}"}},"children":[]}},{{"id":22,"kind":{{"type":"button","label":"Long 15m","primary":false,"variant":"{v_long}"}},"children":[]}}]}}]}}}}"#,
        st.mode.label(),
        st.sessions,
    )
}
