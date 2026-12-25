use singularity_plugin_sdk::SingularityStatefulPlugin;

#[derive(Default)]
struct CounterStateful {
    count: u32,
}

impl SingularityStatefulPlugin for CounterStateful {
    fn on_panel_event(&mut self, _panel_id: &str, _event_json: &[u8]) -> Vec<u8> {
        self.count += 1;
        format!(r#"{{"count":{}}}"#, self.count).into_bytes()
    }
}

singularity_plugin_sdk::export_plugin_stateful!(CounterStateful);

#[test]
fn stateful_export_macro_compiles_all_17_hooks_and_persists_state() {
    assert_eq!(singularity_abi_version(), 1);
    let r1 = __with_plugin(|p| p.on_panel_event("main", b"{}"));
    let r2 = __with_plugin(|p| p.on_panel_event("main", b"{}"));
    assert_eq!(r1, br#"{"count":1}"#);
    assert_eq!(r2, br#"{"count":2}"#);
    // Verify exported symbol signature matches Core ABI v1.
    let _: extern "C" fn(i32, i32, i32, i32) -> i64 = on_panel_event;
    let _: extern "C" fn(i32, i32) -> i64 = on_host_event;
    let _: extern "C" fn(i64, i32, i32, i32, i32) -> i64 = on_state_migrate;
}
