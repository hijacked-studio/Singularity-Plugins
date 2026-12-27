//! Retained `HudScene` / `HudScenePatch` assembly with 1-hop `SHFE` v1 packing.

use singularity_plugin_sdk::PanelOutcomeBuilder;
use singularity_plugin_sdk::kernel::{
    FlexAlign, FlexBoxOpts, FlexDirection, FloatingLayerBuilder, HitRegionBuilder, HudHeaderAction,
    HudSceneInputSpec, KernelLayerBuilder, LayerStyle, SceneBuilder, ScenePatchBuilder,
    ScrollViewportOpts, ScrollbarPolicy, UiSize,
};

use crate::hud::HudState;
use crate::hud_paint_chat::paint_chat_surface;
use crate::hud_paint_chrome::{paint_composer_bg, paint_composer_btn, paint_top_bar};
use crate::hud_scene_aux::build_popover;
use crate::hud_scene_parts::{
    build_composer_dock, build_sidebar_vp, composer_dock_style, composer_input_style,
};
use crate::layout::{
    COMPOSER_CHIP_H, COMPOSER_DOCK_H, HEADER_NEW_CHAT_ID, HEADER_SIDEBAR_ID, LAYER_CHAT_SURFACE,
    LAYER_CHAT_VP, LAYER_COMPOSER_BG, LAYER_COMPOSER_BTN, LAYER_COMPOSER_DOCK,
    LAYER_COMPOSER_INPUT, LAYER_MAIN_COL, LAYER_POPOVER_INPUT, LAYER_ROOT, LAYER_TOP_BAR, PANEL_ID,
    SIDEBAR_W, SURFACE_CHAT, SURFACE_COMPOSER_BG, SURFACE_COMPOSER_BTN, SURFACE_SIDEBAR,
    SURFACE_TOP_BAR, TOP_BAR_H,
};
use crate::theme::ChatTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FloatingDelta {
    #[default]
    Unchanged,
    Upsert,
    Remove(u32),
    Replace(u32),
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PatchOpts {
    pub(crate) sync_composer: bool,
    pub(crate) sync_popover_input: bool,
    pub(crate) reset_chat_scroll: bool,
    pub(crate) floating: FloatingDelta,
}

/// Builds a full retained `HudScene` and packs all `SHDL` surfaces into 1-hop `SHFE` v1.
#[must_use]
pub(crate) fn build_shfe_full(hud: &mut HudState, panel_id: &str, reqs: &[String]) -> Vec<u8> {
    let pid = if panel_id.is_empty() {
        PANEL_ID
    } else {
        panel_id
    };
    let theme = hud.theme();
    let [total_w, total_h] = hud.panel_size;
    let main_w = hud.main_width(total_w);
    let comp_h = hud.composer_height();
    let chat_vp_h = (total_h - TOP_BAR_H - comp_h).max(120.0);

    let (top_shdl, top_hits) = paint_top_bar(hud, [main_w, TOP_BAR_H], &theme);
    let mut chat_res = paint_chat_surface(hud, [main_w, chat_vp_h], &theme);
    hud.apply_chat_paint_cache(&mut chat_res, chat_vp_h);
    let (comp_bg_shdl, comp_bg_hits) = paint_composer_bg(hud, [main_w, comp_h], &theme);
    let (comp_btn_shdl, comp_btn_hits) = paint_composer_btn(
        hud.is_busy(),
        !hud.composer_text.trim().is_empty(),
        [30.0, 30.0],
        &theme,
    );

    let chat_vp = build_chat_vp(hud, [main_w, chat_res.total_height], &chat_res.hits);
    let main_col = build_main_col(
        hud,
        comp_h,
        &top_hits,
        chat_vp,
        &comp_bg_hits,
        &comp_btn_hits,
        &theme,
    );
    let mut root = KernelLayerBuilder::flex_box(
        LAYER_ROOT,
        &FlexBoxOpts {
            direction: FlexDirection::Row,
            ..FlexBoxOpts::default()
        },
    )
    .style(LayerStyle::fill());
    let mut shdl_owned = vec![
        (SURFACE_TOP_BAR, top_shdl),
        (SURFACE_CHAT, chat_res.shdl),
        (SURFACE_COMPOSER_BG, comp_bg_shdl),
        (SURFACE_COMPOSER_BTN, comp_btn_shdl),
    ];
    if hud.settings.show_sidebar {
        let lib_w = SIDEBAR_W.min((total_w * 0.42).max(170.0));
        let (vp, lib_shdl) = build_sidebar_vp(hud, [lib_w, total_h], &theme);
        root = root.child(vp);
        shdl_owned.push((SURFACE_SIDEBAR, lib_shdl));
    }
    root = root.child(main_col);

    let floating = build_popover(hud, main_w, &theme).map(|(fl, extra)| {
        shdl_owned.extend(extra);
        fl
    });
    hud.rendered_composer_chip = hud.composer_has_chip();
    hud.selection_dirty = false;
    encode_full(hud, pid, root, floating, &shdl_owned, reqs)
}

/// Emits an incremental `HudScenePatch` updating chat/chrome while preserving composer focus.
#[must_use]
pub(crate) fn build_shfe_patch(
    hud: &mut HudState,
    panel_id: &str,
    opts: PatchOpts,
    reqs: &[String],
) -> Vec<u8> {
    let pid = if panel_id.is_empty() {
        PANEL_ID
    } else {
        panel_id
    };
    let theme = hud.theme();
    let [total_w, total_h] = hud.panel_size;
    let main_w = hud.main_width(total_w);
    let comp_h = hud.composer_height();
    let chat_vp_h = (total_h - TOP_BAR_H - comp_h).max(120.0);

    let (top_shdl, top_hits) = paint_top_bar(hud, [main_w, TOP_BAR_H], &theme);
    let prev_scroll = hud.chat_scroll_y;
    let mut chat_res = paint_chat_surface(hud, [main_w, chat_vp_h], &theme);
    hud.apply_chat_paint_cache(&mut chat_res, chat_vp_h);
    let (comp_bg_shdl, comp_bg_hits) = paint_composer_bg(hud, [main_w, comp_h], &theme);
    let (comp_btn_shdl, comp_btn_hits) = paint_composer_btn(
        hud.is_busy(),
        !hud.composer_text.trim().is_empty(),
        [30.0, 30.0],
        &theme,
    );

    let chat_vp = build_chat_vp(hud, [main_w, chat_res.total_height], &chat_res.hits);
    let (badge, tone) = hud.pill_badge();
    let mut patch = ScenePatchBuilder::new();
    patch
        .set_pill_badge(Some(badge), Some(tone))
        .invalidate_draw_surface(SURFACE_TOP_BAR, hud.revision)
        .set_hit_regions(LAYER_TOP_BAR, &top_hits)
        .replace_layer(&chat_vp)
        .invalidate_draw_surface(SURFACE_CHAT, hud.revision)
        .invalidate_draw_surface(SURFACE_COMPOSER_BG, hud.revision)
        .set_hit_regions(LAYER_COMPOSER_BG, &comp_bg_hits)
        .invalidate_draw_surface(SURFACE_COMPOSER_BTN, hud.revision)
        .set_hit_regions(LAYER_COMPOSER_BTN, &comp_btn_hits);
    let has_chip = hud.composer_has_chip();
    hud.selection_dirty = false;
    if has_chip != hud.rendered_composer_chip {
        patch
            .set_layer_style(LAYER_COMPOSER_DOCK, &composer_dock_style(comp_h))
            .set_layer_style(LAYER_COMPOSER_INPUT, &composer_input_style(has_chip));
        hud.rendered_composer_chip = has_chip;
    }
    if opts.reset_chat_scroll {
        patch.set_viewport_scroll(LAYER_CHAT_VP, [0.0, 0.0]);
    } else if hud.auto_scroll && (hud.chat_scroll_y - prev_scroll).abs() > 0.5 {
        patch.set_viewport_scroll(LAYER_CHAT_VP, [0.0, hud.chat_scroll_y]);
    }
    if opts.sync_composer {
        patch.set_raw_text_value(LAYER_COMPOSER_INPUT, &hud.composer_text);
    }
    if opts.sync_popover_input {
        patch.set_raw_text_value(LAYER_POPOVER_INPUT, &hud.popover_input);
    }

    let mut shdl_owned = vec![
        (SURFACE_TOP_BAR, top_shdl),
        (SURFACE_CHAT, chat_res.shdl),
        (SURFACE_COMPOSER_BG, comp_bg_shdl),
        (SURFACE_COMPOSER_BTN, comp_btn_shdl),
    ];
    apply_patch_floating(
        hud,
        main_w,
        opts.floating,
        &theme,
        &mut patch,
        &mut shdl_owned,
    );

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

fn apply_patch_floating(
    hud: &HudState,
    main_w: f32,
    floating: FloatingDelta,
    theme: &ChatTheme,
    patch: &mut ScenePatchBuilder,
    shdl_owned: &mut Vec<(u32, Vec<u8>)>,
) {
    match floating {
        FloatingDelta::Remove(id) => {
            patch.remove_floating_layer(id);
        }
        FloatingDelta::Upsert | FloatingDelta::Replace(_) => {
            if let FloatingDelta::Replace(old_id) = floating {
                patch.remove_floating_layer(old_id);
            }
            if let Some((fl, extra)) = build_popover(hud, main_w, theme) {
                patch.upsert_floating_layer(&fl);
                for (surf_id, _) in &extra {
                    patch.invalidate_draw_surface(*surf_id, hud.revision);
                }
                shdl_owned.extend(extra);
            }
        }
        FloatingDelta::Unchanged => {}
    }
}

fn encode_full(
    hud: &HudState,
    pid: &str,
    root: KernelLayerBuilder,
    floating: Option<FloatingLayerBuilder>,
    shdl_owned: &[(u32, Vec<u8>)],
    reqs: &[String],
) -> Vec<u8> {
    let (badge, tone) = hud.pill_badge();
    let mut builder = SceneBuilder::new(pid, "AI Chat", root)
        .pill_badge(badge, Some(tone))
        .header_action(&HudHeaderAction {
            id: HEADER_SIDEBAR_ID,
            icon: "sidebar",
            icon_asset: None,
            tooltip: "Toggle chat history",
            active: hud.settings.show_sidebar,
            disabled: false,
        })
        .header_action(&HudHeaderAction {
            id: HEADER_NEW_CHAT_ID,
            icon: "plus",
            icon_asset: None,
            tooltip: "New conversation",
            active: false,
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

fn build_chat_vp(
    hud: &HudState,
    content_size: [f32; 2],
    hits: &[HitRegionBuilder],
) -> KernelLayerBuilder {
    let surface =
        KernelLayerBuilder::draw_surface_shdl(LAYER_CHAT_SURFACE, SURFACE_CHAT, hud.revision, hits)
            .style(
                LayerStyle::default()
                    .width(UiSize::Px(content_size[0]))
                    .height(UiSize::Px(content_size[1])),
            );
    KernelLayerBuilder::scroll_viewport(
        LAYER_CHAT_VP,
        ScrollViewportOpts {
            vertical: true,
            horizontal: false,
            virtual_content_size: Some(content_size),
            scrollbar: ScrollbarPolicy::Auto,
            scroll_offset: Some([0.0, hud.chat_scroll_y]),
            scroll_sync_group_x: None,
            scroll_sync_group_y: None,
        },
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Fill)
            .flex_grow(1.0),
    )
    .child(surface)
}

#[expect(
    clippy::too_many_arguments,
    reason = "Main column assembler takes state, composer height, chat viewport, hit slices, and theme"
)]
fn build_main_col(
    hud: &HudState,
    comp_h: f32,
    top_hits: &[HitRegionBuilder],
    chat_vp: KernelLayerBuilder,
    comp_bg_hits: &[HitRegionBuilder],
    comp_btn_hits: &[HitRegionBuilder],
    theme: &ChatTheme,
) -> KernelLayerBuilder {
    let top_layer = KernelLayerBuilder::draw_surface_shdl(
        LAYER_TOP_BAR,
        SURFACE_TOP_BAR,
        hud.revision,
        top_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(TOP_BAR_H)),
    );
    let composer_dock = build_composer_dock(hud, comp_h, comp_bg_hits, comp_btn_hits, theme);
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
    .child(chat_vp)
    .child(composer_dock)
}

impl HudState {
    pub(crate) fn composer_height(&self) -> f32 {
        if self.composer_has_chip() {
            COMPOSER_DOCK_H + COMPOSER_CHIP_H
        } else {
            COMPOSER_DOCK_H
        }
    }
}
