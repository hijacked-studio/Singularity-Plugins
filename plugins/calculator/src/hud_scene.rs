//! Retained `HudScene` / `SHFE` v1 composition and scrollable history tape `SHDL` painter.

use singularity_plugin_sdk::kernel::{
    FlexAlign, FlexBoxOpts, FlexDirection, HitRegionBuilder, HudSceneInputSpec, KernelLayerBuilder,
    LayerStyle, SHDL_TEXT_FLAG_MONOSPACE, SceneBuilder, ScrollViewportOpts, ScrollbarPolicy,
    ShapedTextSpec, ShdlWriter, UiSize, UiTextAlign,
};
use singularity_plugin_sdk::{JsonWriter, PanelOutcomeBuilder};

use crate::hud::HudState;
use crate::hud_keys::{REGION_TAPE_CLEAR, REGION_TAPE_ROW_BASE};
use crate::hud_paint::{ChipSpec, btn_hit, paint_calculator_surface, paint_chip};
use crate::state::TapeEntry;
use crate::theme::{CalcPalette, truncate_left};

pub(crate) const TAPE_WIDTH: f32 = 176.0;
pub(crate) const HEADER_TAPE_ID: u32 = 902;
pub(crate) const HEADER_DROP_ID: u32 = 903;
pub(crate) const SURFACE_MAIN: u32 = 1;
pub(crate) const SURFACE_TAPE: u32 = 2;

const TAPE_ROW_HEIGHT: f32 = 34.0;
const TAPE_HEADER_HEIGHT: f32 = 28.0;

/// Encodes the full retained `HudScene` + inline `SHDL` v1 buffers into a 1-hop `SHFE` v1 frame.
#[must_use]
pub(crate) fn build_shfe_frame(
    hud: &HudState,
    panel_id: &str,
    host_requests: &[String],
) -> Vec<u8> {
    let pid = if panel_id.is_empty() {
        "main"
    } else {
        panel_id
    };
    let palette = hud.palette();
    let [total_w, total_h] = hud.panel_size;
    let main_w = hud.main_width(total_w);
    let (main_shdl, main_hits) =
        paint_calculator_surface(&hud.calc, hud.scientific, [main_w, total_h], &palette);
    let main_layer =
        KernelLayerBuilder::draw_surface_shdl(2, SURFACE_MAIN, hud.revision, &main_hits).style(
            LayerStyle::default()
                .width(UiSize::Fill)
                .height(UiSize::Fill)
                .flex_grow(1.0),
        );
    let mut root = KernelLayerBuilder::flex_box(
        1,
        &FlexBoxOpts {
            direction: FlexDirection::Row,
            gap: [0.0, 0.0],
            column_tracks: Vec::new(),
            justify: FlexAlign::Start,
            align: FlexAlign::Stretch,
        },
    )
    .style(LayerStyle::fill())
    .child(main_layer);
    let mut shdl_pairs = vec![(SURFACE_MAIN, main_shdl)];
    if hud.show_tape {
        let tape_w = (total_w - main_w).max(TAPE_WIDTH);
        let (vp, tape_shdl) = build_tape_viewport(
            &hud.calc.tape,
            [tape_w, total_h],
            hud.tape_scroll_y,
            SURFACE_TAPE,
            hud.revision,
            &palette,
        );
        root = root.child(vp);
        shdl_pairs.push((SURFACE_TAPE, tape_shdl));
    }
    let scene_json = build_scene_json(hud, pid, root);
    let mut outcome = PanelOutcomeBuilder::new();
    outcome.hud_scene_raw(&scene_json);
    for req in host_requests {
        outcome.host_request_raw(req);
    }
    let refs: Vec<(u32, &[u8])> = shdl_pairs
        .iter()
        .map(|(id, b)| (*id, b.as_slice()))
        .collect();
    outcome.finish_shfe(&refs, &[])
}

fn build_scene_json(hud: &HudState, pid: &str, root: KernelLayerBuilder) -> String {
    let badge = if hud.scientific { "SCI" } else { "STD" };
    let tone = if hud.scientific { "accent" } else { "neutral" };
    SceneBuilder::new(pid, "Calculator", root)
        .pill_badge(badge, Some(tone))
        .header_action_raw(header_action_json(
            HEADER_TAPE_ID,
            "file_text",
            "Toggle history tape",
            hud.show_tape,
        ))
        .header_action_raw(header_action_json(
            HEADER_DROP_ID,
            "pin",
            "Drop calculator card on board",
            false,
        ))
        .input(HudSceneInputSpec {
            wants_keyboard: true,
            intercept_shortcuts: vec!["clipboard".to_owned()],
            accept_os_files: false,
            accept_extensions: Vec::new(),
        })
        .finish_json()
}

fn header_action_json(id: u32, icon: &str, tooltip: &str, active: bool) -> String {
    let mut w = JsonWriter::new();
    w.begin_object()
        .field_u32("id", id)
        .field_str("icon", icon)
        .field_null("icon_asset")
        .field_str("tooltip", tooltip)
        .field_bool("active", active)
        .field_bool("disabled", false)
        .end_object();
    w.finish_string()
}

fn build_tape_viewport(
    tape: &[TapeEntry],
    dims: [f32; 2],
    scroll_y: f32,
    surface_id: u32,
    revision: u64,
    palette: &CalcPalette,
) -> (KernelLayerBuilder, Vec<u8>) {
    let [tape_w, total_h] = dims;
    let (shdl, hits, vh) = paint_tape_surface(tape, tape_w, total_h, palette);
    let surf = KernelLayerBuilder::draw_surface_shdl(11, surface_id, revision, &hits).style(
        LayerStyle::default()
            .width(UiSize::Px(tape_w))
            .height(UiSize::Px(vh)),
    );
    let vp = KernelLayerBuilder::scroll_viewport(
        10,
        ScrollViewportOpts {
            vertical: true,
            horizontal: false,
            virtual_content_size: Some([tape_w, vh]),
            scrollbar: ScrollbarPolicy::Auto,
            scroll_offset: Some([0.0, scroll_y]),
            scroll_sync_group_x: None,
            scroll_sync_group_y: None,
        },
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Px(tape_w))
            .height(UiSize::Fill),
    )
    .child(surf);
    (vp, shdl)
}

/// Renders the scrollable history tape as `SHDL` v1 + hit regions + virtual height.
#[must_use]
pub(crate) fn paint_tape_surface(
    tape: &[TapeEntry],
    width: f32,
    min_height: f32,
    palette: &CalcPalette,
) -> (Vec<u8>, Vec<HitRegionBuilder>, f32) {
    let w = width.max(120.0);
    let rows_h = if tape.is_empty() {
        42.0
    } else {
        (tape.len() as f32) * TAPE_ROW_HEIGHT
    };
    let total_h = (TAPE_HEADER_HEIGHT + rows_h).max(min_height);
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::with_capacity(tape.len() + 1);
    paint_tape_header(&mut shdl, &mut hits, tape.len(), w, total_h, palette);
    if tape.is_empty() {
        shdl.shaped_text(&ShapedTextSpec {
            pos: [w * 0.5, TAPE_HEADER_HEIGHT + 14.0],
            text: "No calculations yet",
            font_size: 11.0,
            weight: 400,
            flags: 0,
            font_asset: None,
            color: palette.text_muted,
            max_width: Some((w - 16.0).max(24.0)),
            align: UiTextAlign::Center,
        });
        return (shdl.finish(), hits, total_h);
    }
    paint_tape_rows(&mut shdl, &mut hits, tape, w, palette);
    (shdl.finish(), hits, total_h)
}

fn paint_tape_header(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    count: usize,
    w: f32,
    total_h: f32,
    palette: &CalcPalette,
) {
    shdl.fill_rect([0.0, 0.0, 1.0, total_h], palette.divider);
    shdl.fill_rect([0.0, TAPE_HEADER_HEIGHT - 1.0, w, 1.0], palette.divider);
    let heading = if count == 0 {
        "History".to_owned()
    } else {
        format!("History ({count})")
    };
    shdl.shaped_text(&ShapedTextSpec {
        pos: [10.0, 8.0],
        text: &heading,
        font_size: 11.5,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: palette.text_muted,
        max_width: Some((w - 64.0).max(24.0)),
        align: UiTextAlign::Left,
    });
    if count > 0 {
        let spec = ChipSpec {
            region_id: REGION_TAPE_CLEAR,
            rect: [w - 48.0, 5.0, 40.0, 18.0],
            label: "Clear",
            tooltip: "Clear history",
            active: false,
        };
        paint_chip(shdl, hits, &spec, palette);
    }
}

fn paint_tape_rows(
    shdl: &mut ShdlWriter,
    hits: &mut Vec<HitRegionBuilder>,
    tape: &[TapeEntry],
    w: f32,
    palette: &CalcPalette,
) {
    let max_c = ((w - 20.0) / 6.5).max(8.0) as usize;
    for (i, entry) in tape.iter().enumerate() {
        let y = TAPE_HEADER_HEIGHT + (i as f32) * TAPE_ROW_HEIGHT;
        if i % 2 == 1 {
            shdl.fill_rect([1.0, y, w - 1.0, TAPE_ROW_HEIGHT], palette.tape_row_alt);
        }
        shdl.fill_rect(
            [1.0, y + TAPE_ROW_HEIGHT - 1.0, w - 1.0, 1.0],
            palette.divider,
        );
        shdl.shaped_text(&ShapedTextSpec {
            pos: [w - 10.0, y + 4.0],
            text: &truncate_left(&entry.expr, max_c),
            font_size: 10.0,
            weight: 400,
            flags: SHDL_TEXT_FLAG_MONOSPACE,
            font_asset: None,
            color: palette.text_muted,
            max_width: Some((w - 16.0).max(24.0)),
            align: UiTextAlign::Right,
        });
        shdl.shaped_text(&ShapedTextSpec {
            pos: [w - 10.0, y + 17.0],
            text: &truncate_left(&format!("= {}", entry.result), max_c),
            font_size: 12.0,
            weight: 700,
            flags: SHDL_TEXT_FLAG_MONOSPACE,
            font_asset: None,
            color: palette.text_primary,
            max_width: Some((w - 16.0).max(24.0)),
            align: UiTextAlign::Right,
        });
        hits.push(btn_hit(
            REGION_TAPE_ROW_BASE + i as u32,
            [0.0, y, w, TAPE_ROW_HEIGHT],
            0.0,
            "Recall value",
            palette,
        ));
    }
}
