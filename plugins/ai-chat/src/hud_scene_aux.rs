//! Auxiliary scene builders for floating popovers and modals.

use singularity_plugin_sdk::kernel::{
    ClipShape, FlexAlign, FlexBoxOpts, FlexDirection, FloatingAnchor, FloatingBackdrop,
    FloatingFocus, FloatingLayerBuilder, FloatingPlacement, KernelLayerBuilder, LayerStyle,
    RawTextFieldSpec, ScrollViewportOpts, StackPos, UiSize,
};

use crate::hud::HudState;
use crate::hud_paint_popovers::{
    paint_more_menu, paint_picker_footer, paint_picker_header, paint_picker_input_bg,
    paint_picker_model_list, paint_picker_provider_list, paint_popover_frame,
    paint_sys_prompt_footer, paint_sys_prompt_header, paint_sys_prompt_input_bg,
};
use crate::layout::{
    LAYER_MORE_MENU_SURF, LAYER_POPOVER_COL, LAYER_POPOVER_FOOTER, LAYER_POPOVER_FRAME,
    LAYER_POPOVER_HEADER, LAYER_POPOVER_INPUT, LAYER_POPOVER_INPUT_BG, LAYER_POPOVER_INPUT_BOX,
    LAYER_POPOVER_ROOT, PickerTab, PopoverKind, SURFACE_MORE_MENU, SURFACE_POPOVER_FOOTER,
    SURFACE_POPOVER_FRAME, SURFACE_POPOVER_HEADER, SURFACE_POPOVER_INPUT_BG, SURFACE_POPOVER_LIST,
    TOP_BAR_H,
};
use crate::theme::ChatTheme;

pub(crate) type ShdlSurfaceList = Vec<(u32, Vec<u8>)>;
pub(crate) type PopoverOutput = (FloatingLayerBuilder, ShdlSurfaceList);

#[must_use]
pub(crate) fn build_popover(
    hud: &HudState,
    main_w: f32,
    theme: &ChatTheme,
) -> Option<PopoverOutput> {
    let fl_id = hud.active_floating_id?;
    let offset_x = if hud.settings.show_sidebar {
        (hud.panel_size[0] - main_w).max(0.0)
    } else {
        0.0
    };
    match hud.popover {
        PopoverKind::None => None,
        PopoverKind::ProviderPicker { tab } => Some(build_provider_picker(
            hud,
            fl_id,
            tab,
            [offset_x, main_w],
            theme,
        )),
        PopoverKind::MoreMenu => Some(build_more_menu(hud, fl_id, offset_x, main_w, theme)),
        PopoverKind::SystemPromptModal => Some(build_sys_prompt_modal(hud, fl_id, theme)),
    }
}

fn build_provider_picker(
    hud: &HudState,
    fl_id: u32,
    tab: PickerTab,
    horiz: [f32; 2],
    theme: &ChatTheme,
) -> PopoverOutput {
    let [offset_x, main_w] = horiz;
    let outer_w = (main_w - 20.0).clamp(260.0, 304.0);
    let inner_w = outer_w - 2.0;
    let (hdr_h, ftr_h, input_h): (f32, f32, f32) =
        (42.0, 36.0, if tab == PickerTab::Model { 40.0 } else { 0.0 });
    let max_h = (hud.panel_size[1] - TOP_BAR_H - 20.0).clamp(240.0, 384.0);
    let outer_h = (hdr_h + 264.0 + input_h + ftr_h + 2.0).min(max_h);
    let (hdr_shdl, hdr_hits) = paint_picker_header(tab, [inner_w, hdr_h], theme);
    let (list_shdl, list_hits, content_h) = match tab {
        PickerTab::Provider => paint_picker_provider_list(hud, inner_w, theme),
        PickerTab::Model => paint_picker_model_list(hud, inner_w, theme),
    };
    let (ftr_shdl, ftr_hits) =
        paint_picker_footer(hud.is_fetching_models(), [inner_w, ftr_h], theme);
    let mut shdl = vec![
        (SURFACE_POPOVER_HEADER, hdr_shdl),
        (SURFACE_POPOVER_LIST, list_shdl),
        (SURFACE_POPOVER_FOOTER, ftr_shdl),
    ];
    let hdr = shdl_bar(
        LAYER_POPOVER_HEADER,
        SURFACE_POPOVER_HEADER,
        hud.revision,
        &hdr_hits,
        hdr_h,
    );
    let vp = picker_list_vp(
        hud.popover_list_vp_id,
        hud.revision,
        inner_w,
        content_h,
        &list_hits,
    );
    let mut col = popover_col(9.0).child(hdr).child(vp);
    if tab == PickerTab::Model {
        let (in_bg, in_hits) = paint_picker_input_bg([inner_w, input_h], theme);
        let box_layer = popover_input_box(
            hud,
            [input_h, 24.0],
            &in_hits,
            "Custom model ID…",
            false,
            theme,
        );
        col = col.child(box_layer);
        shdl.push((SURFACE_POPOVER_INPUT_BG, in_bg));
    }
    let ftr = shdl_bar(
        LAYER_POPOVER_FOOTER,
        SURFACE_POPOVER_FOOTER,
        hud.revision,
        &ftr_hits,
        ftr_h,
    );
    col = col.child(ftr);
    let (root, frame) = framed_popover_root(hud.revision, [outer_w, outer_h], 10.0, col, theme);
    shdl.push(frame);
    let fl = FloatingLayerBuilder::new(
        fl_id,
        FloatingAnchor::PanelRect([offset_x + 12.0, 7.0, 220.0, 26.0]),
        outer_w,
        outer_h,
        root,
    )
    .placement(FloatingPlacement::BottomStart)
    .offset([0.0, 4.0])
    .auto_flip(true)
    .transparent(true)
    .backdrop(FloatingBackdrop::ClickOutsideDismiss)
    .focus_policy(FloatingFocus::Passive);
    (fl, shdl)
}

fn picker_list_vp(
    vp_id: u32,
    rev: u64,
    w: f32,
    content_h: f32,
    hits: &[singularity_plugin_sdk::kernel::HitRegionBuilder],
) -> KernelLayerBuilder {
    KernelLayerBuilder::scroll_viewport(
        vp_id,
        ScrollViewportOpts {
            virtual_content_size: Some([w, content_h]),
            scroll_offset: Some([0.0, 0.0]),
            ..ScrollViewportOpts::default()
        },
    )
    .style(LayerStyle::fill().flex_grow(1.0))
    .child(
        KernelLayerBuilder::draw_surface_shdl(vp_id + 1, SURFACE_POPOVER_LIST, rev, hits).style(
            LayerStyle::default()
                .width(UiSize::Px(w))
                .height(UiSize::Px(content_h)),
        ),
    )
}

fn popover_input_box(
    hud: &HudState,
    heights: [f32; 2],
    hits: &[singularity_plugin_sdk::kernel::HitRegionBuilder],
    placeholder: &str,
    multiline: bool,
    theme: &ChatTheme,
) -> KernelLayerBuilder {
    let [h, field_h] = heights;
    let (l, t, r, b) = if multiline {
        (20.0, 18.0, 20.0, Some(18.0))
    } else {
        (16.0, 10.0, 68.0, None)
    };
    let pos = StackPos {
        left: Some(l),
        top: Some(t),
        right: Some(r),
        bottom: b,
        z_index: 2,
    };
    let field_style = if multiline {
        LayerStyle::fill()
    } else {
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(field_h))
    }
    .position(pos);
    let keys = if multiline {
        vec!["Escape".to_owned()]
    } else {
        vec!["Enter".to_owned(), "Escape".to_owned()]
    };
    let bg = KernelLayerBuilder::draw_surface_shdl(
        LAYER_POPOVER_INPUT_BG,
        SURFACE_POPOVER_INPUT_BG,
        hud.revision,
        hits,
    )
    .style(LayerStyle::fill());
    let spec = RawTextFieldSpec {
        value: hud.popover_input.clone(),
        placeholder: Some(placeholder.to_owned()),
        font_size: if multiline { 12.0 } else { 11.5 },
        monospace: !multiline,
        multiline,
        color: theme.text_primary,
        caret_color: Some(theme.accent),
        intercept_keys: keys,
        ..RawTextFieldSpec::default()
    };
    let field = KernelLayerBuilder::raw_text_field(LAYER_POPOVER_INPUT, &spec).style(field_style);
    KernelLayerBuilder::stack_box(LAYER_POPOVER_INPUT_BOX)
        .style(
            LayerStyle::default()
                .width(UiSize::Fill)
                .height(UiSize::Px(h)),
        )
        .child(bg)
        .child(field)
}

fn build_more_menu(
    hud: &HudState,
    fl_id: u32,
    offset_x: f32,
    main_w: f32,
    theme: &ChatTheme,
) -> PopoverOutput {
    let (w, h) = (204.0, 162.0);
    let (shdl, hits) = paint_more_menu([w, h], theme);
    let root = KernelLayerBuilder::draw_surface_shdl(
        LAYER_MORE_MENU_SURF,
        SURFACE_MORE_MENU,
        hud.revision,
        &hits,
    )
    .style(LayerStyle::fill());
    let anchor_x = (offset_x + main_w - 10.0 - w).max(4.0);
    let fl = FloatingLayerBuilder::new(
        fl_id,
        FloatingAnchor::PanelRect([anchor_x, 7.0, w, 26.0]),
        w,
        h,
        root,
    )
    .placement(FloatingPlacement::BottomStart)
    .offset([0.0, 4.0])
    .auto_flip(true)
    .transparent(true)
    .backdrop(FloatingBackdrop::ClickOutsideDismiss)
    .focus_policy(FloatingFocus::Passive);
    (fl, vec![(SURFACE_MORE_MENU, shdl)])
}

fn build_sys_prompt_modal(hud: &HudState, fl_id: u32, theme: &ChatTheme) -> PopoverOutput {
    let outer_w = (hud.panel_size[0] - 48.0).clamp(280.0, 420.0);
    let inner_w = outer_w - 2.0;
    let (hdr_h, body_h, ftr_h) = (38.0, 164.0, 42.0);
    let outer_h = hdr_h + body_h + ftr_h + 2.0;
    let (hdr_shdl, _) = paint_sys_prompt_header([inner_w, hdr_h], theme);
    let (in_bg, _) = paint_sys_prompt_input_bg([inner_w, body_h], theme);
    let (ftr_shdl, ftr_hits) = paint_sys_prompt_footer([inner_w, ftr_h], theme);
    let placeholder = "Extra instructions appended to every chat…";
    let input_box = popover_input_box(hud, [body_h, body_h], &[], placeholder, true, theme);
    let hdr = shdl_bar(
        LAYER_POPOVER_HEADER,
        SURFACE_POPOVER_HEADER,
        hud.revision,
        &[],
        hdr_h,
    );
    let ftr = shdl_bar(
        LAYER_POPOVER_FOOTER,
        SURFACE_POPOVER_FOOTER,
        hud.revision,
        &ftr_hits,
        ftr_h,
    );
    let col = popover_col(11.0).child(hdr).child(input_box).child(ftr);
    let (root, frame) = framed_popover_root(hud.revision, [outer_w, outer_h], 12.0, col, theme);
    let fl = FloatingLayerBuilder::new(fl_id, FloatingAnchor::PanelModal, outer_w, outer_h, root)
        .placement(FloatingPlacement::CenterOverlap)
        .transparent(true)
        .backdrop(FloatingBackdrop::Scrim {
            color: theme.scrim,
            dismiss: true,
        })
        .focus_policy(FloatingFocus::TrapFocus);
    (
        fl,
        vec![
            frame,
            (SURFACE_POPOVER_HEADER, hdr_shdl),
            (SURFACE_POPOVER_INPUT_BG, in_bg),
            (SURFACE_POPOVER_FOOTER, ftr_shdl),
        ],
    )
}

fn framed_popover_root(
    rev: u64,
    outer_size: [f32; 2],
    radius: f32,
    col: KernelLayerBuilder,
    theme: &ChatTheme,
) -> (KernelLayerBuilder, (u32, Vec<u8>)) {
    let frame_shdl = paint_popover_frame(outer_size, radius, theme);
    let bg_pos = StackPos {
        left: Some(0.0),
        top: Some(0.0),
        right: Some(0.0),
        bottom: Some(0.0),
        z_index: 0,
    };
    let fg_pos = StackPos {
        left: Some(1.0),
        top: Some(1.0),
        right: Some(1.0),
        bottom: Some(1.0),
        z_index: 1,
    };
    let bg =
        KernelLayerBuilder::draw_surface_shdl(LAYER_POPOVER_FRAME, SURFACE_POPOVER_FRAME, rev, &[])
            .style(LayerStyle::fill().position(bg_pos));
    let fg = col.style(
        LayerStyle::fill()
            .clip(ClipShape::RoundedRect((radius - 1.0).max(0.0)))
            .position(fg_pos),
    );
    let root = KernelLayerBuilder::stack_box(LAYER_POPOVER_ROOT)
        .style(LayerStyle::fill())
        .child(bg)
        .child(fg);
    (root, (SURFACE_POPOVER_FRAME, frame_shdl))
}

fn popover_col(radius: f32) -> KernelLayerBuilder {
    KernelLayerBuilder::flex_box(
        LAYER_POPOVER_COL,
        &FlexBoxOpts {
            direction: FlexDirection::Column,
            justify: FlexAlign::Start,
            align: FlexAlign::Stretch,
            ..FlexBoxOpts::default()
        },
    )
    .style(LayerStyle::fill().clip(ClipShape::RoundedRect(radius)))
}

fn shdl_bar(
    layer_id: u32,
    surface_id: u32,
    rev: u64,
    hits: &[singularity_plugin_sdk::kernel::HitRegionBuilder],
    h: f32,
) -> KernelLayerBuilder {
    KernelLayerBuilder::draw_surface_shdl(layer_id, surface_id, rev, hits).style(
        LayerStyle::default()
            .width(UiSize::Fill)
            .height(UiSize::Px(h)),
    )
}
