//! Searchable `Combobox` using `RawTextField` + `PreserveOwnerFocus` `FloatingLayer`.

use crate::kernel::{
    FloatingAnchor, FloatingBackdrop, FloatingFocus, FloatingLayerBuilder, FloatingPlacement,
    HitRegionBuilder, HitSemantics, HitSemanticsRole, HitShape, KernelLayerBuilder, LayerStyle,
    RawTextFieldSpec, ShapedTextSpec, ShdlWriter, UiSize, UiTextAlign,
};
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone)]
pub struct ComboboxOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy)]
pub struct ComboboxRenderArgs {
    pub trigger_layer_id: u32,
    pub floating_layer_id: u32,
    pub popup_root_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub anchor_rect: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct Combobox {
    pub query: String,
    pub open: bool,
    pub options: Vec<ComboboxOption>,
    pub selected_index: Option<usize>,
    pub highlighted: usize,
}

impl Combobox {
    #[must_use]
    pub fn new(options: Vec<ComboboxOption>) -> Self {
        Self {
            query: String::new(),
            open: false,
            options,
            selected_index: None,
            highlighted: 0,
        }
    }

    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let needle = self.query.to_ascii_lowercase();
        self.options
            .iter()
            .enumerate()
            .filter(|(_, opt)| {
                needle.is_empty() || opt.label.to_ascii_lowercase().contains(&needle)
            })
            .map(|(idx, _)| idx)
            .collect()
    }

    #[must_use]
    pub fn render(&self, args: &ComboboxRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let trigger = KernelLayerBuilder::raw_text_field(
            args.trigger_layer_id,
            &RawTextFieldSpec {
                value: self.query.clone(),
                placeholder: Some("Search...".to_owned()),
                color: theme.text_primary,
                intercept_keys: vec![
                    "ArrowDown".to_owned(),
                    "ArrowUp".to_owned(),
                    "Enter".to_owned(),
                    "Escape".to_owned(),
                ],
                ..RawTextFieldSpec::default()
            },
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(args.anchor_rect[2].max(120.0)))
                .height(UiSize::Px(args.anchor_rect[3].max(26.0))),
        );

        let mut floating = Vec::new();
        let mut shdl_list = Vec::new();
        if self.open {
            let (fl, bytes) = self.build_popup(args, theme);
            floating.push(fl);
            shdl_list.push((args.surface_id, bytes));
        }
        WidgetOutput {
            layer: trigger,
            floating,
            shdl: shdl_list,
            host_requests: Vec::new(),
        }
    }

    fn build_popup(
        &self,
        args: &ComboboxRenderArgs,
        theme: &UiTheme,
    ) -> (FloatingLayerBuilder, Vec<u8>) {
        let filtered = self.filtered_indices();
        let row_h = 26.0f32;
        let w = args.anchor_rect[2].max(160.0);
        let h = (filtered.len().max(1) as f32) * row_h + 8.0;
        let mut shdl = ShdlWriter::new();
        shdl.fill_rect([0.0, 0.0, w, h], theme.surface_bg);
        shdl.rounded_rect([0.0, 0.0, w, h], 6.0, None, None);
        let mut hits = Vec::with_capacity(filtered.len());
        for (pos, idx) in filtered.iter().enumerate() {
            let y = 4.0 + (pos as f32) * row_h;
            let Some(opt) = self.options.get(*idx) else {
                continue;
            };
            if pos == self.highlighted {
                shdl.fill_rect([4.0, y, w - 8.0, row_h], theme.selection_bg);
            }
            shdl.shaped_text(&ShapedTextSpec {
                pos: [10.0, y + 6.0],
                text: &opt.label,
                font_size: 13.0,
                weight: 400,
                flags: 0,
                font_asset: None,
                color: theme.text_primary,
                max_width: Some((w - 20.0).max(8.0)),
                align: UiTextAlign::Left,
            });
            hits.push(
                HitRegionBuilder::new(100 + *idx as u32, HitShape::Rect([4.0, y, w - 8.0, row_h]))
                    .cursor(CursorKind::Pointer)
                    .hover_tint(theme.hover_tint)
                    .semantics(HitSemantics::labeled(
                        HitSemanticsRole::MenuItem,
                        &opt.label,
                    )),
            );
        }
        let popup_root = KernelLayerBuilder::draw_surface_shdl(
            args.popup_root_id,
            args.surface_id,
            args.revision,
            &hits,
        )
        .style(LayerStyle::fill());
        let fl = FloatingLayerBuilder::new(
            args.floating_layer_id,
            FloatingAnchor::PanelRect(args.anchor_rect),
            w,
            h,
            popup_root,
        )
        .placement(FloatingPlacement::BottomStart)
        .focus_policy(FloatingFocus::PreserveOwnerFocus)
        .backdrop(FloatingBackdrop::ClickOutsideDismiss);
        (fl, shdl.finish())
    }
}
