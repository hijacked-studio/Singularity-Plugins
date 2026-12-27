//! Extracted composer dock and history sidebar scene builders for AI Chat.

use singularity_plugin_sdk::kernel::{
    HitRegionBuilder, KernelLayerBuilder, LayerStyle, RawTextFieldSpec, ScrollViewportOpts,
    StackPos, UiSize,
};

use crate::hud::HudState;
use crate::hud_paint_chrome::paint_sidebar;
use crate::layout::{
    COMPOSER_CHIP_H, LAYER_COMPOSER_BG, LAYER_COMPOSER_BTN, LAYER_COMPOSER_DOCK,
    LAYER_COMPOSER_INPUT, LAYER_SIDEBAR_SURFACE, LAYER_SIDEBAR_VP, SURFACE_COMPOSER_BG,
    SURFACE_COMPOSER_BTN, SURFACE_SIDEBAR,
};
use crate::theme::ChatTheme;

#[must_use]
pub(crate) fn composer_card_top(has_chip: bool) -> f32 {
    if has_chip {
        COMPOSER_CHIP_H + 10.0
    } else {
        10.0
    }
}

#[must_use]
pub(crate) fn composer_dock_style(comp_h: f32) -> LayerStyle {
    LayerStyle::default()
        .width(UiSize::Fill)
        .height(UiSize::Px(comp_h))
}

#[must_use]
pub(crate) fn composer_input_style(has_chip: bool) -> LayerStyle {
    LayerStyle::fill().position(StackPos {
        left: Some(22.0),
        top: Some(composer_card_top(has_chip) + 8.0),
        right: Some(58.0),
        bottom: Some(16.0),
        z_index: 2,
    })
}

#[must_use]
pub(crate) fn build_composer_dock(
    hud: &HudState,
    comp_h: f32,
    bg_hits: &[HitRegionBuilder],
    btn_hits: &[HitRegionBuilder],
    theme: &ChatTheme,
) -> KernelLayerBuilder {
    let has_chip = hud.composer_has_chip();
    let bg = KernelLayerBuilder::draw_surface_shdl(
        LAYER_COMPOSER_BG,
        SURFACE_COMPOSER_BG,
        hud.revision,
        bg_hits,
    )
    .style(LayerStyle::fill());
    let input = KernelLayerBuilder::raw_text_field(
        LAYER_COMPOSER_INPUT,
        &RawTextFieldSpec {
            value: hud.composer_text.clone(),
            placeholder: Some("Message AI or ask to edit the board…".to_owned()),
            font_size: 13.0,
            multiline: true,
            color: theme.text_primary,
            caret_color: Some(theme.accent),
            selection_color: Some([theme.accent[0], theme.accent[1], theme.accent[2], 90]),
            intercept_keys: vec!["Enter".to_owned(), "Escape".to_owned()],
            ..RawTextFieldSpec::default()
        },
    )
    .style(composer_input_style(has_chip));
    let btn = KernelLayerBuilder::draw_surface_shdl(
        LAYER_COMPOSER_BTN,
        SURFACE_COMPOSER_BTN,
        hud.revision,
        btn_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Px(30.0))
            .height(UiSize::Px(30.0))
            .position(StackPos {
                right: Some(20.0),
                bottom: Some(18.0),
                z_index: 3,
                ..StackPos::default()
            }),
    );
    KernelLayerBuilder::stack_box(LAYER_COMPOSER_DOCK)
        .style(composer_dock_style(comp_h))
        .child(bg)
        .child(input)
        .child(btn)
}

#[must_use]
pub(crate) fn build_sidebar_vp(
    hud: &HudState,
    size: [f32; 2],
    theme: &ChatTheme,
) -> (KernelLayerBuilder, Vec<u8>) {
    let (shdl, hits, content_h) = paint_sidebar(hud, size, theme);
    let vp = ScrollViewportOpts {
        virtual_content_size: Some([size[0], content_h]),
        scroll_offset: Some([0.0, 0.0]),
        ..ScrollViewportOpts::default()
    };
    let s_style = LayerStyle::default()
        .width(UiSize::Px(size[0]))
        .height(UiSize::Px(content_h));
    let v_style = LayerStyle::default()
        .width(UiSize::Px(size[0]))
        .height(UiSize::Fill);
    let surface = KernelLayerBuilder::draw_surface_shdl(
        LAYER_SIDEBAR_SURFACE,
        SURFACE_SIDEBAR,
        hud.revision,
        &hits,
    )
    .style(s_style);
    (
        KernelLayerBuilder::scroll_viewport(LAYER_SIDEBAR_VP, vp)
            .style(v_style)
            .child(surface),
        shdl,
    )
}
