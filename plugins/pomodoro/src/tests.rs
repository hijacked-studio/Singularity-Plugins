use crate::spdl::{CardSpec, Spdl, rgba, token};
use crate::state::{FOCUS_SEC, Mode, TimerState};
use crate::ui::render_panel_tree;

#[test]
fn timer_state_roundtrip_and_tick_completion() {
    let mut st =
        TimerState::from_json(r#"{"mode":"focus","remaining_sec":2,"running":true,"sessions":1}"#);
    assert_eq!(st.mode, Mode::Focus);
    assert_eq!(st.format_mm_ss(), "00:02");
    assert!(!st.tick());
    assert_eq!(st.remaining_sec, 1);
    assert!(st.tick());
    assert_eq!(st.remaining_sec, 0);
    assert!(!st.running);
    assert_eq!(st.sessions, 2);

    let encoded = st.to_json();
    let decoded = TimerState::from_json(&encoded);
    assert_eq!(decoded.mode, Mode::Focus);
    assert_eq!(decoded.remaining_sec, 0);
    assert_eq!(decoded.sessions, 2);

    let default_st = TimerState::from_json("{}");
    assert_eq!(default_st.remaining_sec, FOCUS_SEC);
}

#[test]
fn spdl_header_and_panel_tree_are_valid() {
    let mut dl = Spdl::new(240.0, 120.0);
    dl.card(&CardSpec {
        rect: [0.0, 0.0, 240.0, 120.0],
        radius: 12.0,
        border_width: 1.0,
        fill: token(1),
        border: rgba(255, 255, 255, 32),
        shadow: true,
    });
    dl.hit(1, [10.0, 10.0, 60.0, 30.0], "Start");
    let bytes = dl.finish();
    assert_eq!(&bytes[0..4], &0x5350_444Cu32.to_le_bytes());
    assert_eq!(&bytes[4..6], &1u16.to_le_bytes());
    assert_eq!(&bytes[6..8], &1u16.to_le_bytes());
    assert_eq!(&bytes[8..10], &1u16.to_le_bytes());

    let tree = render_panel_tree(TimerState::default());
    assert!(tree.contains(r#""panel_id":"main""#));
    assert!(tree.contains("25:00"));
    assert!(tree.contains("FOCUS"));
}
