use singularity_plugin_sdk::SingularityStatefulPlugin;
use singularity_plugin_sdk::kernel::{SHDL_MAGIC, ShdlWriter};
use singularity_plugin_sdk::ui::{UiTheme, VirtualList, VirtualListRenderArgs, VirtualRow};

#[derive(Default)]
struct CounterStateful {
    count: u32,
}

impl SingularityStatefulPlugin for CounterStateful {
    fn on_panel_event(&mut self, _panel_id: &str, _event_json: &[u8]) -> Vec<u8> {
        self.count += 1;
        format!(r#"{{"count":{}}}"#, self.count).into_bytes()
    }

    fn on_hud_drawlist_render(
        &mut self,
        _panel_id: &str,
        _surface_id: u32,
        width_pt: f32,
        _height_pt: f32,
        _scale_factor: f32,
    ) -> Vec<u8> {
        let mut shdl = ShdlWriter::new();
        shdl.fill_rect([0.0, 0.0, width_pt, 16.0], [100, 140, 255, 255]);
        shdl.finish()
    }

    fn on_hud_surface_render(
        &mut self,
        _panel_id: &str,
        _surface_id: u32,
        max_width: u32,
        max_height: u32,
    ) -> Vec<u8> {
        let mut frame =
            singularity_plugin_sdk::SpsfWriter::hud_full(max_width.min(8), max_height.min(8), true);
        frame.set_pixel(0, 0, [255, 0, 0, 255]);
        frame.encode()
    }
}

singularity_plugin_sdk::export_plugin_stateful!(CounterStateful);

#[test]
fn stateful_export_macro_compiles_all_hooks_including_hud_v2_pulls() {
    assert_eq!(singularity_abi_version(), 1);
    let r1 = __with_plugin(|p| p.on_panel_event("main", b"{}"));
    let r2 = __with_plugin(|p| p.on_panel_event("main", b"{}"));
    assert_eq!(r1, br#"{"count":1}"#);
    assert_eq!(r2, br#"{"count":2}"#);
    let dl = __with_plugin(|p| p.on_hud_drawlist_render("main", 1, 120.0, 80.0, 1.0));
    assert_eq!(&dl[0..4], &SHDL_MAGIC.to_le_bytes());
    let spsf = __with_plugin(|p| p.on_hud_surface_render("main", 1, 2048, 2048));
    assert_eq!(
        &spsf[0..4],
        &singularity_plugin_sdk::PIXEL_SURFACE_MAGIC.to_le_bytes()
    );

    let _: extern "C" fn(i32, i32, i32, i32) -> i64 = on_panel_event;
    let _: extern "C" fn(i32, i32, i32, f32, f32, f32) -> i64 = on_hud_drawlist_render;
    let _: extern "C" fn(i32, i32, i32, i32, i32) -> i64 = on_hud_surface_render;
    let _: extern "C" fn(i32, i32) -> i64 = on_host_event;
    let _: extern "C" fn(i64, i32, i32, i32, i32) -> i64 = on_state_migrate;
}

#[test]
fn virtual_list_renders_only_visible_window_for_million_rows() {
    let mut list = VirtualList::new(1_000_000, 24.0);
    list.set_row_height(500_000, 60.0);
    list.scroll_y = list.row_y(500_000);
    let mut rendered = 0usize;
    let out = list.render(
        &VirtualListRenderArgs {
            viewport_layer_id: 1,
            surface_layer_id: 2,
            surface_id: 1,
            revision: 1,
            viewport_size: [320.0, 240.0],
            overscan: 2,
            region_base: 100,
        },
        &UiTheme::dark(),
        |idx| {
            rendered += 1;
            VirtualRow {
                label: format!("Row {idx}"),
                trailing: Some(format!("#{idx}")),
                selected: idx == 500_000,
            }
        },
    );
    assert!(
        rendered < 32,
        "expected small visible slice, got {rendered}"
    );
    assert_eq!(out.shdl.len(), 1);
    assert_eq!(&out.shdl[0].1[0..4], &SHDL_MAGIC.to_le_bytes());
}
