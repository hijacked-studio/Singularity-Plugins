//! Multi-level cascading `ContextMenu` and `MenuBar` built entirely from `FloatingLayer`.

use crate::kernel::{
    FloatingAnchor, FloatingBackdrop, FloatingFocus, FloatingLayerBuilder, FloatingPlacement,
    HitRegionBuilder, HitSemantics, HitSemanticsRole, HitShape, KernelLayerBuilder, LayerStyle,
    ShapedTextSpec, ShdlWriter, UiSize, UiTextAlign,
};
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub id: u32,
    pub label: String,
    pub shortcut: Option<String>,
    pub submenu: Vec<MenuItem>,
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuRenderArgs {
    pub floating_layer_id: u32,
    pub root_layer_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub width: f32,
    pub anchor: FloatingAnchor,
    pub placement: FloatingPlacement,
}

/// Cascading context menu rendered inside viewport-clamped `FloatingLayer`s.
#[derive(Debug, Clone)]
pub struct ContextMenu {
    pub items: Vec<MenuItem>,
    pub open_submenu_id: Option<u32>,
}

impl ContextMenu {
    #[must_use]
    pub fn render(&self, args: &ContextMenuRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let mut floating = Vec::new();
        let mut shdl = Vec::new();
        let (fl, bytes) = build_menu_layer(
            &MenuLayerSpec {
                floating_layer_id: args.floating_layer_id,
                root_layer_id: args.root_layer_id,
                surface_id: args.surface_id,
                revision: args.revision,
                width: args.width.max(140.0),
                anchor: args.anchor,
                placement: args.placement,
            },
            &self.items,
            theme,
        );
        floating.push(fl);
        shdl.push((args.surface_id, bytes));

        if let Some(sub_id) = self.open_submenu_id
            && let Some((idx, parent)) = self
                .items
                .iter()
                .enumerate()
                .find(|(_, it)| it.id == sub_id)
            && !parent.submenu.is_empty()
        {
            let sub_anchor = FloatingAnchor::PanelRect([
                0.0,
                4.0 + (idx as f32) * 26.0,
                args.width.max(140.0),
                26.0,
            ]);
            let (sub_fl, sub_bytes) = build_menu_layer(
                &MenuLayerSpec {
                    floating_layer_id: args.floating_layer_id + 1,
                    root_layer_id: args.root_layer_id + 1,
                    surface_id: args.surface_id + 1,
                    revision: args.revision,
                    width: args.width.max(140.0),
                    anchor: sub_anchor,
                    placement: FloatingPlacement::Right,
                },
                &parent.submenu,
                theme,
            );
            floating.push(sub_fl);
            shdl.push((args.surface_id + 1, sub_bytes));
        }

        WidgetOutput {
            layer: KernelLayerBuilder::stack_box(args.root_layer_id + 100),
            floating,
            shdl,
            host_requests: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuBarItem {
    pub id: u32,
    pub label: String,
    pub items: Vec<MenuItem>,
}

#[derive(Debug, Clone, Copy)]
pub struct MenuBarRenderArgs {
    pub layer_id: u32,
    pub surface_id: u32,
    pub floating_layer_id: u32,
    pub revision: u64,
    pub width: f32,
}

#[derive(Debug, Clone)]
pub struct MenuBar {
    pub menus: Vec<MenuBarItem>,
    pub open_menu_id: Option<u32>,
}

impl MenuBar {
    #[must_use]
    pub fn render(&self, args: &MenuBarRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let mut shdl = ShdlWriter::new();
        shdl.fill_rect([0.0, 0.0, args.width, 26.0], theme.panel_bg);
        let mut hits = Vec::with_capacity(self.menus.len());
        let mut floating = Vec::new();
        let mut shdl_list = Vec::new();
        let mut x = 6.0f32;
        for m in &self.menus {
            let item_w = (m.label.len() as f32 * 8.0 + 18.0).max(48.0);
            if self.open_menu_id == Some(m.id) {
                shdl.fill_rect([x, 2.0, item_w, 22.0], theme.selection_bg);
                let (fl, bytes) = build_menu_layer(
                    &MenuLayerSpec {
                        floating_layer_id: args.floating_layer_id,
                        root_layer_id: args.layer_id + 1,
                        surface_id: args.surface_id + 1,
                        revision: args.revision,
                        width: 180.0,
                        anchor: FloatingAnchor::PanelRect([x, 0.0, item_w, 26.0]),
                        placement: FloatingPlacement::BottomStart,
                    },
                    &m.items,
                    theme,
                );
                floating.push(fl);
                shdl_list.push((args.surface_id + 1, bytes));
            }
            shdl.shaped_text(&ShapedTextSpec {
                pos: [x + 9.0, 6.0],
                text: &m.label,
                font_size: 13.0,
                weight: 500,
                flags: 0,
                font_asset: None,
                color: theme.text_primary,
                max_width: Some(item_w - 8.0),
                align: UiTextAlign::Left,
            });
            hits.push(
                HitRegionBuilder::new(m.id, HitShape::Rect([x, 2.0, item_w, 22.0]))
                    .cursor(CursorKind::Pointer)
                    .hover_tint(theme.hover_tint)
                    .semantics(HitSemantics::labeled(HitSemanticsRole::MenuItem, &m.label)),
            );
            x += item_w + 4.0;
        }
        shdl_list.insert(0, (args.surface_id, shdl.finish()));
        let bar = KernelLayerBuilder::draw_surface_shdl(
            args.layer_id,
            args.surface_id,
            args.revision,
            &hits,
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(args.width))
                .height(UiSize::Px(26.0)),
        );
        WidgetOutput {
            layer: bar,
            floating,
            shdl: shdl_list,
            host_requests: Vec::new(),
        }
    }
}

struct MenuLayerSpec {
    floating_layer_id: u32,
    root_layer_id: u32,
    surface_id: u32,
    revision: u64,
    width: f32,
    anchor: FloatingAnchor,
    placement: FloatingPlacement,
}

fn build_menu_layer(
    spec: &MenuLayerSpec,
    items: &[MenuItem],
    theme: &UiTheme,
) -> (FloatingLayerBuilder, Vec<u8>) {
    let width = spec.width;
    let row_h = 26.0f32;
    let h = (items.len().max(1) as f32) * row_h + 8.0;
    let mut shdl = ShdlWriter::new();
    shdl.fill_rect([0.0, 0.0, width, h], theme.surface_bg);
    let mut hits = Vec::with_capacity(items.len());
    for (idx, it) in items.iter().enumerate() {
        let y = 4.0 + (idx as f32) * row_h;
        shdl.shaped_text(&ShapedTextSpec {
            pos: [10.0, y + 6.0],
            text: &it.label,
            font_size: 13.0,
            weight: 400,
            flags: 0,
            font_asset: None,
            color: theme.text_primary,
            max_width: Some((width - 48.0).max(16.0)),
            align: UiTextAlign::Left,
        });
        let right = if !it.submenu.is_empty() {
            ">"
        } else {
            it.shortcut.as_deref().unwrap_or("")
        };
        if !right.is_empty() {
            shdl.shaped_text(&ShapedTextSpec {
                pos: [width - 10.0, y + 6.0],
                text: right,
                font_size: 11.0,
                weight: 400,
                flags: 0,
                font_asset: None,
                color: theme.text_muted,
                max_width: None,
                align: UiTextAlign::Right,
            });
        }
        hits.push(
            HitRegionBuilder::new(it.id, HitShape::Rect([4.0, y, width - 8.0, row_h]))
                .cursor(CursorKind::Pointer)
                .hover_tint(theme.hover_tint)
                .semantics(HitSemantics::labeled(HitSemanticsRole::MenuItem, &it.label)),
        );
    }
    let root = KernelLayerBuilder::draw_surface_shdl(
        spec.root_layer_id,
        spec.surface_id,
        spec.revision,
        &hits,
    )
    .style(LayerStyle::fill());
    let fl = FloatingLayerBuilder::new(spec.floating_layer_id, spec.anchor, width, h, root)
        .placement(spec.placement)
        .focus_policy(FloatingFocus::Passive)
        .backdrop(FloatingBackdrop::ClickOutsideDismiss);
    (fl, shdl.finish())
}
