//! Auxiliary `FloatingLayer` popover and scrollable Library viewport builders for Palette Studio.

use singularity_plugin_sdk::kernel::{
    FloatingAnchor, FloatingBackdrop, FloatingFocus, FloatingLayerBuilder, FloatingPlacement,
    KernelLayerBuilder, LayerStyle, ScrollViewportOpts, ScrollbarPolicy, UiSize,
};

use crate::hud::{HudState, OpenMenu};
use crate::hud_paint_library::paint_library_surface;
use crate::hud_paint_popover::{paint_actions_popover, paint_harmony_popover};
use crate::hud_paint_top::harmony_menu_label;
use crate::layout::{
    LAYER_FLOATING_MENU, LAYER_LIBRARY_SURFACE, LAYER_LIBRARY_VP, LAYER_POPOVER_SURFACE, POPOVER_W,
    SURFACE_LIBRARY, SURFACE_POPOVER, TopLayout,
};
use crate::presets::starter_presets;
use crate::theme::StudioTheme;

/// Builds the anchored `FloatingLayer` popover (Harmony/Vision or Actions/Export) when open.
#[must_use]
pub(crate) fn build_popover(
    hud: &HudState,
    main_w: f32,
    top_h: f32,
    theme: &StudioTheme,
) -> Option<(FloatingLayerBuilder, Vec<u8>)> {
    if hud.open_menu == OpenMenu::None {
        return None;
    }
    let (_, h_w) = harmony_menu_label(&hud.palette);
    let top_layout = TopLayout::compute([main_w, top_h], h_w);
    let (shdl, hits, pop_h, anchor_rect) = match hud.open_menu {
        OpenMenu::Harmony => {
            let (dl, h, ph) = paint_harmony_popover(&hud.palette, theme);
            (dl, h, ph, top_layout.harmony_btn)
        }
        OpenMenu::Actions => {
            let (dl, h, ph) = paint_actions_popover(theme);
            let mb = top_layout.more_btn;
            let right_anchor = [
                (mb[0] + mb[2] - POPOVER_W).max(4.0),
                mb[1],
                POPOVER_W,
                mb[3],
            ];
            (dl, h, ph, right_anchor)
        }
        OpenMenu::None => return None,
    };
    let surf = KernelLayerBuilder::draw_surface_shdl(
        LAYER_POPOVER_SURFACE,
        SURFACE_POPOVER,
        hud.revision,
        &hits,
    )
    .style(LayerStyle::fill());
    let fl = FloatingLayerBuilder::new(
        LAYER_FLOATING_MENU,
        FloatingAnchor::PanelRect(anchor_rect),
        POPOVER_W,
        pop_h,
        surf,
    )
    .placement(FloatingPlacement::BottomStart)
    .offset([0.0, 6.0])
    .auto_flip(true)
    .transparent(true)
    .backdrop(FloatingBackdrop::ClickOutsideDismiss)
    .focus_policy(FloatingFocus::Passive);
    Some((fl, shdl))
}

/// Builds the scrollable Library sidebar viewport and its `SHDL` buffer.
#[must_use]
pub(crate) fn build_library_vp(
    hud: &HudState,
    dims: [f32; 2],
    theme: &StudioTheme,
) -> (KernelLayerBuilder, Vec<u8>) {
    let [lib_w, total_h] = dims;
    let presets = starter_presets();
    let (lib_shdl, lib_hits, vh) =
        paint_library_surface(&hud.saved, &presets, [lib_w, total_h], theme);
    let surf = KernelLayerBuilder::draw_surface_shdl(
        LAYER_LIBRARY_SURFACE,
        SURFACE_LIBRARY,
        hud.revision,
        &lib_hits,
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Px(lib_w))
            .height(UiSize::Px(vh)),
    );
    let vp = KernelLayerBuilder::scroll_viewport(
        LAYER_LIBRARY_VP,
        ScrollViewportOpts {
            vertical: true,
            horizontal: false,
            virtual_content_size: Some([lib_w, vh]),
            scrollbar: ScrollbarPolicy::Auto,
            scroll_offset: Some([0.0, hud.library_scroll_y]),
            scroll_sync_group_x: None,
            scroll_sync_group_y: None,
        },
    )
    .style(
        LayerStyle::default()
            .width(UiSize::Px(lib_w))
            .height(UiSize::Fill),
    )
    .child(surf);
    (vp, lib_shdl)
}
