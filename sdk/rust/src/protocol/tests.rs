use super::{
    BoardOp, ConflictResolutionChoice, ConnectElementsSpec, FsPickReadSpec, HostRequest,
    HttpStreamStartSpec, MarkdownNoteCardSpec, MindmapBranchSpec, PluginElementCreateSpec,
    UrlCardCreateSpec,
};

#[test]
fn extended_board_op_create_builders_emit_expected_wire_tags() {
    let mm = BoardOp::create_mindmap_tree(
        "Root",
        &[MindmapBranchSpec {
            title: "Branch A",
            children: &["Leaf 1", "Leaf 2"],
        }],
    );
    assert!(mm.contains(r#""kind":"create_mindmap_tree""#));
    assert!(mm.contains(r#""children":["Leaf 1","Leaf 2"]"#));

    let md = BoardOp::create_markdown_note_card(&MarkdownNoteCardSpec {
        title: "Note",
        markdown: "# Hi",
        vault_path: Some("Notes/hi.md"),
        offset: [10.0, 20.0],
        pos: Some([100.0, 200.0]),
    });
    assert!(md.contains(r#""kind":"create_markdown_note_card""#));
    assert!(md.contains(r#""vault_path":"Notes/hi.md""#));
    assert!(md.contains(r#""x":100"#));

    let pe = BoardOp::create_plugin_element(&PluginElementCreateSpec {
        plugin_id: "com.example.demo",
        element_type: "widget",
        rect: [1.0, 2.0, 120.0, 80.0],
        state_json: r#"{"v":1}"#,
        fallback_json: r#"{"title":"Widget"}"#,
        caps_json: Some(r#"{"ports":[]}"#),
    });
    assert!(pe.contains(r#""kind":"create_plugin_element""#));
    assert!(pe.contains(r#""caps":{"ports":[]}"#));

    let url = BoardOp::create_url_card(&UrlCardCreateSpec {
        url: "https://example.com",
        title: "Example",
        description: Some("Desc"),
        pos: [5.0, 6.0],
        size: Some([320.0, 120.0]),
    });
    assert!(url.contains(r#""kind":"create_url_card""#));
    assert!(url.contains(r#""w":320"#));

    let native = BoardOp::create_element(
        "color_swatch",
        [0.0, 0.0, 80.0, 80.0],
        r##"{"color":"#ff0000"}"##,
    );
    assert!(native.contains(r#""kind":"create_element""#));
    assert!(native.contains(r#""element_kind":"color_swatch""#));
    assert!(native.contains(r##""color":"#ff0000""##));
}

#[test]
fn extended_board_op_graph_and_layer_builders_emit_expected_wire_tags() {
    let conn = BoardOp::connect_elements(&ConnectElementsSpec {
        from_element_id: 1,
        to_element_id: 2,
        from_side: Some("right"),
        to_side: Some("left"),
        from_port: Some("out"),
        to_port: Some("in"),
        label: Some("data"),
    });
    assert!(conn.contains(r#""kind":"connect_elements""#));
    assert!(conn.contains(r#""from_port":"out""#));

    let upd_clear = BoardOp::update_connector(7, Some(1), None, Some(None));
    assert!(upd_clear.contains(r#""label":null"#));
    let upd_set = BoardOp::update_connector(7, None, Some(3), Some(Some("next")));
    assert!(upd_set.contains(r#""label":"next""#));

    assert!(BoardOp::manage_layer_create("Overlay").contains(r#""action":"create""#));
    assert!(BoardOp::manage_layer_rename(4, "Notes").contains(r#""action":"rename""#));
    assert!(BoardOp::manage_layer_set_visible(4, false).contains(r#""visible":false"#));
    assert!(BoardOp::manage_layer_set_locked(4, true).contains(r#""locked":true"#));
    assert!(BoardOp::manage_layer_reorder(4, 2).contains(r#""index":2"#));
}

#[test]
fn extended_host_request_builders_emit_expected_wire_tags() {
    let http = HostRequest::http_stream_start(&HttpStreamStartSpec {
        stream_id: 9,
        method: "POST",
        url: "https://api.example.com/v1",
        headers: &[("Content-Type", "application/json")],
        secret_slot: Some("api_key"),
        body: "{}",
        body_base64: None,
        binary_response: true,
    });
    assert!(http.contains(r#""op":"http_stream_start""#));
    assert!(http.contains(r#""headers":[["Content-Type","application/json"]]"#));
    assert!(http.contains(r#""binary_response":true"#));

    let pick = HostRequest::fs_pick_read_file(&FsPickReadSpec {
        req_id: 3,
        title: "Open",
        extensions: &["md", "txt"],
        binary: false,
        multiple: true,
    });
    assert!(pick.contains(r#""op":"fs_pick_read_file""#));
    assert!(pick.contains(r#""extensions":["md","txt"]"#));

    assert!(
        HostRequest::fs_pick_save_file(4, "out.csv", "a,b").contains(r#""op":"fs_pick_save_file""#)
    );
    assert!(
        HostRequest::fs_pick_save_file_base64(5, "x.bin", "AQI=")
            .contains(r#""content_base64":"AQI=""#)
    );
    assert!(
        HostRequest::cloud_files_rename(6, "a.md", "b.md").contains(r#""op":"cloud_files_rename""#)
    );
    assert!(
        HostRequest::cloud_files_resolve_conflict(7, "a.md", ConflictResolutionChoice::KeepRemote)
            .contains(r#""choice":"keep_remote""#)
    );
    assert!(
        HostRequest::cloud_files_write_base64(8, "bin", "AQ==", Some("etag1"))
            .contains(r#""expected_etag":"etag1""#)
    );
    assert!(HostRequest::show_notice("Saved!", "success").contains(r#""op":"show_notice""#));
    assert!(HostRequest::open_panel("studio").contains(r#""panel_id":"studio""#));
    assert!(HostRequest::close_panel(None).contains(r#""op":"close_panel""#));
    let styled_note = BoardOp::create_sticky_note_styled(
        "Hello",
        [100.0, 200.0],
        &super::CreateStyleOpts {
            world_coords: true,
            surface_json: Some(r##"{"background":"#112233"}"##),
            text_style_json: Some(r#"{"bold":true}"#),
        },
    );
    assert!(styled_note.contains(r#""world_coords":true"#));
    let styled_conn = BoardOp::connect_created_styled(
        0,
        1,
        Some("flow"),
        &super::ConnectorStyleOpts {
            color: Some("#7f56d9"),
            line_style: Some("dashed"),
            arrow_end: Some("triangle"),
        },
    );
    assert!(styled_conn.contains(r#""line_style":"dashed""#));
    assert!(styled_conn.contains(r#""arrow_end":"triangle""#));
}

#[test]
fn hud_v2_host_request_builders_emit_expected_wire_tags() {
    assert!(
        HostRequest::resize_panel(Some("main"), Some(420.0), Some(300.0))
            .contains(r#""op":"resize_panel""#)
    );
    assert!(HostRequest::pick_color(11).contains(r#""op":"pick_color""#));
    assert!(
        HostRequest::request_repaint_after(Some("main"), 16)
            .contains(r#""op":"request_repaint_after""#)
    );
    let ime = HostRequest::set_ime_state(
        Some("main"),
        &crate::kernel::ImeStateSpec {
            active: true,
            cursor_rect: [10.0, 20.0, 2.0, 16.0],
            purpose: crate::kernel::ImePurpose::Code,
            surrounding_text: Some("let x = 1;"),
            selection_utf8: Some([4, 4]),
        },
    );
    assert!(ime.contains(r#""op":"set_ime_state""#));
}
