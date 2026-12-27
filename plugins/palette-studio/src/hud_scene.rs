//! Retained `HudScene` / `HudScenePatch` assembly with `FloatingLayer` menus and 1-hop `SHFE` v1.

use singularity_plugin_sdk::PanelOutcomeBuilder;
use singularity_plugin_sdk::kernel::{
    FlexAlign, FlexBoxOpts, FlexDirection, FloatingLayerBuilder, HitRegionBuilder, HudHeaderAction,
    HudSceneInputSpec, KernelLayerBuilder, LayerStyle, RawTextFieldSpec, SceneBuilder,
    ScenePatchBuilder, StackPos, UiSize,
};

use crate::hud::HudState;
use crate::hud_paint_bottom::paint_bottom_surface;
use crate::hud_paint_top::{
    paint_hex_bg_surface, paint_hex_copy_surface, paint_identity_surface, paint_top_surface,
};
use crate::hud_scene_aux::{build_library_vp, build_popover};
use crate::layout::{
    HEADER_LIBRARY_ID, HEX_BOX_W, HEX_COPY_W, HEX_ROW_H, LAYER_BOTTOM_SURFACE, LAYER_FLOATING_MENU,
    LAYER_HEX_BG, LAYER_HEX_BOX, LAYER_HEX_COPY, LAYER_HEX_INPUT, LAYER_HEX_ROW, LAYER_IDENTITY,
    LAYER_MAIN_COL, LAYER_ROOT, LAYER_TOP_SURFACE, LIBRARY_WIDTH, SURFACE_BOTTOM, SURFACE_HEX_BG,
    SURFACE_HEX_COPY, SURFACE_IDENTITY, SURFACE_LIBRARY, SURFACE_POPOVER, SURFACE_TOP,
    compute_section_heights,
};
use crate::theme::StudioTheme;

/// Controls whether a `HudScenePatch` leaves, opens/updates, or dismisses the floating menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FloatingDelta {
    Unchanged,
    Upsert,
    Remove,
}

/// Builds the full retained `HudScene` and packs all `SHDL` v1 surfaces into 1-hop `SHFE` v1.
#[must_use]
pub(crate) fn build_shfe_full(hud: &HudState, panel_id: &str, reqs: &[String]) -> Vec<u8> {
    let pid = if panel_id.is_empty() {
        "main"
    } else {
        panel_id
    };
    let theme = hud.theme();
    let [total_w, total_h] = hud.panel_size;
    let main_w = hud.main_width(total_w);
    let (top_h, bot_h) = compute_section_heights(total_h);
    let id_w = (main_w - HEX_BOX_W - HEX_COPY_W).max(120.0);

    let (top_shdl, top_hits) = paint_top_surface(&hud.palette, [main_w, top_h], &theme);
    let (id_shdl, id_hits) = paint_identity_surface(&hud.palette, [id_w, HEX_ROW_H], &theme);
    let bg_shdl = paint_hex_bg_surface([HEX_BOX_W, HEX_ROW_H], &theme);
    let (copy_shdl, copy_hits) = paint_hex_copy_surface([HEX_COPY_W, HEX_ROW_H], &theme);
    let (bot_shdl, bot_hits) = paint_bottom_surface(&hud.palette, hud.tab, [main_w, bot_h], &theme);

    let main_col = build_main_col(
        hud,
        [top_h, bot_h],
        &top_hits,
        &id_hits,
        &copy_hits,
        &bot_hits,
        &theme,
    );
    let mut root = KernelLayerBuilder::flex_box(
        LAYER_ROOT,
        &FlexBoxOpts {
            direction: FlexDirection::Row,
            ..FlexBoxOpts::default()
        },
    )
    .style(LayerStyle::fill())
    .child(main_col);
    let mut shdl_owned = vec![
        (SURFACE_TOP, top_shdl),
        (SURFACE_IDENTITY, id_shdl),
        (SURFACE_HEX_BG, bg_shdl),
        (SURFACE_HEX_COPY, copy_shdl),
        (SURFACE_BOTTOM, bot_shdl),
    ];
    if hud.show_library {
        let lib_w = (total_w - main_w).max(LIBRARY_WIDTH);
        let (vp, lib_shdl) = build_library_vp(hud, [lib_w, total_h], &theme);
        root = root.child(vp);
        shdl_owned.push((SURFACE_LIBRARY, lib_shdl));
    }
    let floating = build_popover(hud, main_w, top_h, &theme).map(|(fl, pop_shdl)| {
        shdl_owned.push((SURFACE_POPOVER, pop_shdl));
        fl
    });
    encode_full_outcome(hud, pid, root, floating, &shdl_owned, reqs)
}

fn encode_full_outcome(
    hud: &HudState,
    pid: &str,
    root: KernelLayerBuilder,
    floating: Option<FloatingLayerBuilder>,
    shdl_owned: &[(u32, Vec<u8>)],
    reqs: &[String],
) -> Vec<u8> {
    let mut builder = SceneBuilder::new(pid, "Palette Studio", root)
        .pill_badge(hud.palette.mode.short_badge(), Some("accent"))
        .header_action(&HudHeaderAction {
            id: HEADER_LIBRARY_ID,
            icon: "layers",
            icon_asset: None,
            tooltip: "Toggle saved palettes & presets",
            active: hud.show_library,
            disabled: false,
        })
        .input(HudSceneInputSpec {
            wants_keyboard: true,
            intercept_shortcuts: vec!["clipboard".to_owned()],
            accept_os_files: false,
            accept_extensions: Vec::new(),
        });
    if let Some(fl) = floating {
        builder = builder.floating_layer(fl);
    }
    let scene = builder.finish_json();
    let mut outcome = PanelOutcomeBuilder::new();
    outcome.hud_scene_raw(&scene);
    for req in reqs {
        outcome.host_request_raw(req);
    }
    let refs: Vec<(u32, &[u8])> = shdl_owned
        .iter()
        .map(|(id, b)| (*id, b.as_slice()))
        .collect();
    outcome.finish_shfe(&refs, &[])
}

/// Emits an incremental `HudScenePatch` + updated `SHDL` buffers (keeps `RawTextField` alive).
#[must_use]
pub(crate) fn build_shfe_patch(
    hud: &HudState,
    panel_id: &str,
    sync_hex_field: bool,
    floating_delta: FloatingDelta,
    reqs: &[String],
) -> Vec<u8> {
    let pid = if panel_id.is_empty() {
        "main"
    } else {
        panel_id
    };
    let theme = hud.theme();
    let [total_w, total_h] = hud.panel_size;
    let main_w = hud.main_width(total_w);
    let (top_h, bot_h) = compute_section_heights(total_h);
    let id_w = (main_w - HEX_BOX_W - HEX_COPY_W).max(120.0);

    let (top_shdl, top_hits) = paint_top_surface(&hud.palette, [main_w, top_h], &theme);
    let (id_shdl, id_hits) = paint_identity_surface(&hud.palette, [id_w, HEX_ROW_H], &theme);
    let (copy_shdl, copy_hits) = paint_hex_copy_surface([HEX_COPY_W, HEX_ROW_H], &theme);
    let (bot_shdl, bot_hits) = paint_bottom_surface(&hud.palette, hud.tab, [main_w, bot_h], &theme);

    let mut patch = ScenePatchBuilder::new();
    patch
        .set_pill_badge(Some(hud.palette.mode.short_badge()), Some("accent"))
        .invalidate_draw_surface(SURFACE_TOP, hud.revision)
        .set_hit_regions(LAYER_TOP_SURFACE, &top_hits)
        .invalidate_draw_surface(SURFACE_IDENTITY, hud.revision)
        .set_hit_regions(LAYER_IDENTITY, &id_hits)
        .invalidate_draw_surface(SURFACE_HEX_COPY, hud.revision)
        .set_hit_regions(LAYER_HEX_COPY, &copy_hits)
        .invalidate_draw_surface(SURFACE_BOTTOM, hud.revision)
        .set_hit_regions(LAYER_BOTTOM_SURFACE, &bot_hits);
    if sync_hex_field {
        patch.set_raw_text_value(LAYER_HEX_INPUT, &hud.hex_input);
    }

    let mut shdl_owned = vec![
        (SURFACE_TOP, top_shdl),
        (SURFACE_IDENTITY, id_shdl),
        (SURFACE_HEX_COPY, copy_shdl),
        (SURFACE_BOTTOM, bot_shdl),
    ];
    match floating_delta {
        FloatingDelta::Upsert => {
            if let Some((fl, pop_shdl)) = build_popover(hud, main_w, top_h, &theme) {
                patch.upsert_floating_layer(&fl);
                shdl_owned.push((SURFACE_POPOVER, pop_shdl));
            }
        }
        FloatingDelta::Remove => {
            patch.remove_floating_layer(LAYER_FLOATING_MENU);
        }
        FloatingDelta::Unchanged => {}
    }

    let mut outcome = PanelOutcomeBuilder::new();
    outcome.scene_patch_raw(&patch.finish(pid));
    for req in reqs {
        outcome.host_request_raw(req);
    }
    let refs: Vec<(u32, &[u8])> = shdl_owned
        .iter()
        .map(|(id, b)| (*id, b.as_slice()))
        .collect();
    outcome.finish_shfe(&refs, &[])
}

#[expect(
    clippy::too_many_arguments,
    reason = "Column builder takes HUD state, section heights, 4 hit slices, and resolved theme"
)]
fn build_main_col(
    hud: &HudState,
    heights: [f32; 2],
    top_hits: &[HitRegionBuilder],
    id_hits: &[HitRegionBuilder],
    copy_hits: &[HitRegionBuilder],
    bot_hits: &[HitRegionBuilder],
    theme: &StudioTheme,
) -> KernelLayerBuilder {
    let [top_h, bot_h] = heights;
    let top_layer = KernelLayerBuilder::draw_surface_shdl(
        LAYER_TOP_SURFACE,
        SURFACE_TOP,
        hud.revision,
        top_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(top_h)),
    );
    let hex_row = build_hex_row(hud, id_hits, copy_hits, theme);
    let bot_layer = KernelLayerBuilder::draw_surface_shdl(
        LAYER_BOTTOM_SURFACE,
        SURFACE_BOTTOM,
        hud.revision,
        bot_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(bot_h))
            .flex_grow(1.0),
    );
    KernelLayerBuilder::flex_box(
        LAYER_MAIN_COL,
        &FlexBoxOpts {
            direction: FlexDirection::Column,
            justify: FlexAlign::Start,
            align: FlexAlign::Stretch,
            ..FlexBoxOpts::default()
        },
    )
    .style(LayerStyle::fill().flex_grow(1.0))
    .child(top_layer)
    .child(hex_row)
    .child(bot_layer)
}

fn build_hex_row(
    hud: &HudState,
    id_hits: &[HitRegionBuilder],
    copy_hits: &[HitRegionBuilder],
    theme: &StudioTheme,
) -> KernelLayerBuilder {
    let identity = KernelLayerBuilder::draw_surface_shdl(
        LAYER_IDENTITY,
        SURFACE_IDENTITY,
        hud.revision,
        id_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(HEX_ROW_H))
            .flex_grow(1.0),
    );
    let hex_bg =
        KernelLayerBuilder::draw_surface_shdl(LAYER_HEX_BG, SURFACE_HEX_BG, hud.revision, &[])
            .style(LayerStyle::fill());
    let hex_input = KernelLayerBuilder::raw_text_field(
        LAYER_HEX_INPUT,
        &RawTextFieldSpec {
            value: hud.hex_input.clone(),
            placeholder: Some("#6366F1".to_owned()),
            font_size: 12.0,
            monospace: true,
            color: theme.text_primary,
            caret_color: Some(theme.accent),
            selection_color: Some([theme.accent[0], theme.accent[1], theme.accent[2], 90]),
            intercept_keys: vec!["Escape".to_owned()],
            ..RawTextFieldSpec::default()
        },
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(22.0))
            .padding([6.0, 3.0, 6.0, 0.0])
            .position(StackPos {
                left: Some(8.0),
                top: Some(6.0),
                right: Some(8.0),
                bottom: Some(6.0),
                z_index: 2,
            }),
    );
    let hex_box = KernelLayerBuilder::stack_box(LAYER_HEX_BOX)
        .style(
            LayerStyle::default()
                .width(UiSize::Px(HEX_BOX_W))
                .height(UiSize::Px(HEX_ROW_H)),
        )
        .child(hex_bg)
        .child(hex_input);
    let copy_btn = KernelLayerBuilder::draw_surface_shdl(
        LAYER_HEX_COPY,
        SURFACE_HEX_COPY,
        hud.revision,
        copy_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Px(HEX_COPY_W))
            .height(UiSize::Px(HEX_ROW_H)),
    );
    KernelLayerBuilder::flex_box(
        LAYER_HEX_ROW,
        &FlexBoxOpts {
            direction: FlexDirection::Row,
            justify: FlexAlign::Start,
            align: FlexAlign::Center,
            ..FlexBoxOpts::default()
        },
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(HEX_ROW_H)),
    )
    .child(identity)
    .child(hex_box)
    .child(copy_btn)
}
