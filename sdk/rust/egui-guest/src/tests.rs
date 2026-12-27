use egui::{Color32, Pos2, Stroke};
use singularity_plugin_sdk::PIXEL_SURFACE_MAGIC;
use singularity_plugin_sdk::kernel::{SHDL_MAGIC, SHFE_MAGIC};

use crate::EguiGuest;

fn draw_plot_and_editor(ui: &mut egui::Ui, text: &mut String) {
    egui::Window::new("Plot")
        .default_pos(Pos2::new(8.0, 8.0))
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 60.0), egui::Sense::hover());
            let pts: Vec<Pos2> = (0..12)
                .map(|i| {
                    let t = (i as f32) / 11.0;
                    Pos2::new(
                        rect.min.x + t * rect.width(),
                        rect.center().y + (t * std::f32::consts::TAU).sin() * 20.0,
                    )
                })
                .collect();
            ui.painter().add(egui::Shape::line(
                pts,
                Stroke::new(2.0, Color32::LIGHT_BLUE),
            ));
        });
    egui::Window::new("Editor")
        .default_pos(Pos2::new(8.0, 120.0))
        .show(ui.ctx(), |ui| {
            let resp = ui.text_edit_singleline(text);
            resp.request_focus();
        });
}

#[test]
fn egui_guest_emits_valid_shfe_shdl_spsf_and_ime_for_windows_plot_and_text_edit() {
    let mut guest = EguiGuest::new();
    let mut text = String::from("hello");
    let mut draw = |ui: &mut egui::Ui| draw_plot_and_editor(ui, &mut text);

    let shfe = guest.handle_panel_event(
        "studio",
        "Egui Studio",
        br#"{"type":"mount","panel_size":[480,360],"scale_factor":1.0,"is_dark":true,"focused":true}"#,
        &mut draw,
    );
    assert!(shfe.len() > 32);
    assert_eq!(&shfe[0..4], &SHFE_MAGIC.to_le_bytes());
    let shfe_focus = guest.handle_panel_event(
        "studio",
        "Egui Studio",
        br#"{"type":"frame_tick","now_ms":16.0,"dt_ms":16.0}"#,
        &mut draw,
    );
    let shdl_count = u16::from_le_bytes([shfe_focus[6], shfe_focus[7]]);
    let json_len =
        u32::from_le_bytes([shfe_focus[8], shfe_focus[9], shfe_focus[10], shfe_focus[11]]) as usize;
    let json = std::str::from_utf8(&shfe_focus[16..16 + json_len]).expect("utf8 json");
    assert_eq!(shdl_count, 1);
    assert!(
        json.contains(r#""op":"set_ime_state""#),
        "missing ime request: {json}"
    );
    let shdl_off = 16 + json_len + 8;
    assert_eq!(
        &shfe_focus[shdl_off..shdl_off + 4],
        &SHDL_MAGIC.to_le_bytes()
    );
    assert_eq!(&guest.render_drawlist()[0..4], &SHDL_MAGIC.to_le_bytes());
    assert_eq!(
        &guest.render_surface(0)[0..4],
        &PIXEL_SURFACE_MAGIC.to_le_bytes()
    );
    assert!(
        u16::from_le_bytes([shfe[12], shfe[13]]) >= 1,
        "expected font atlas SPSF on mount"
    );

    let shfe2 = guest.handle_panel_event(
        "studio",
        "Egui Studio",
        br#"{"type":"batch","events":[{"type":"ime_commit","text":"!"}]}"#,
        &mut draw,
    );
    assert_eq!(&shfe2[0..4], &SHFE_MAGIC.to_le_bytes());

    let shfe_reexpand = guest.handle_panel_event(
        "studio",
        "Egui Studio",
        br#"{"type":"visibility_changed","expanded":true,"minimized":false}"#,
        &mut draw,
    );
    assert!(
        u16::from_le_bytes([shfe_reexpand[12], shfe_reexpand[13]]) >= 1,
        "expected cached textures to re-upload on visibility_changed expanded=true"
    );
    let shfe_remount = guest.handle_panel_event(
        "studio",
        "Egui Studio",
        br#"{"type":"mount","panel_size":[480,360],"scale_factor":1.0,"is_dark":true,"focused":true}"#,
        &mut draw,
    );
    assert!(
        u16::from_le_bytes([shfe_remount[12], shfe_remount[13]]) >= 1,
        "expected cached textures to re-upload on re-mount"
    );
    assert_eq!(text, "hello!");
}

#[test]
fn shadow_texture_encodes_unmultiplied_srgba_pixels() {
    let mut cache = std::collections::BTreeMap::new();
    let chromatic = Color32::from_rgba_unmultiplied(200, 100, 50, 128);
    let img = egui::ColorImage::new(
        [2, 2],
        vec![
            Color32::TRANSPARENT,
            Color32::from_rgb(10, 20, 30),
            Color32::from_rgba_premultiplied(128, 128, 128, 128),
            chromatic,
        ],
    );
    let mut delta = egui::TexturesDelta::default();
    delta.set.insert(
        egui::TextureId::Managed(0),
        vec![egui::epaint::ImageDelta::full(
            img,
            egui::TextureOptions::LINEAR,
        )]
        .into(),
    );
    let frames = crate::output::apply_textures_delta(&mut cache, &delta);
    delta.clear();
    assert_eq!(frames.len(), 1);
    let full = &frames[0].1;
    assert_eq!(&full[0..4], &PIXEL_SURFACE_MAGIC.to_le_bytes());
    assert_eq!(u16::from_le_bytes([full[6], full[7]]), 1);
    assert_eq!(&full[32..36], &[0, 0, 0, 0]);
    assert_eq!(&full[36..40], &[10, 20, 30, 255]);
    assert_eq!(&full[40..44], &[255, 255, 255, 128]);
    assert_eq!(&full[44..48], &chromatic.to_srgba_unmultiplied());

    let mut partial_delta = egui::TexturesDelta::default();
    partial_delta.set.insert(
        egui::TextureId::Managed(0),
        vec![egui::epaint::ImageDelta::partial(
            [1, 0],
            egui::ColorImage::new(
                [1, 1],
                vec![Color32::from_rgba_premultiplied(64, 64, 64, 64)],
            ),
            egui::TextureOptions::LINEAR,
        )]
        .into(),
    );
    let partial_frames = crate::output::apply_textures_delta(&mut cache, &partial_delta);
    partial_delta.clear();
    assert_eq!(partial_frames.len(), 1);
    let part = &partial_frames[0].1;
    assert_eq!(u16::from_le_bytes([part[6], part[7]]), 0);
    assert_eq!(
        u32::from_le_bytes([part[16], part[17], part[18], part[19]]),
        1
    );
    assert_eq!(
        u32::from_le_bytes([part[20], part[21], part[22], part[23]]),
        0
    );
    assert_eq!(
        u32::from_le_bytes([part[24], part[25], part[26], part[27]]),
        1
    );
    assert_eq!(
        u32::from_le_bytes([part[28], part[29], part[30], part[31]]),
        1
    );
    assert_eq!(&part[32..36], &[255, 255, 255, 64]);
}
