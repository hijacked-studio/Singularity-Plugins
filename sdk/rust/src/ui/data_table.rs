//! `DataTable` supporting `10,000+` rows x `N` columns, frozen leading columns
//! (`scroll_sync_group_y`), sticky header (`scroll_sync_group_x`), column resize handles,
//! sort indicators, inline `RawTextField` editing, and cell sparklines.

use crate::kernel::{
    FlexAlign, FlexBoxOpts, FlexDirection, HitRegionBuilder, KernelLayerBuilder, LayerStyle,
    RawTextFieldSpec, ScrollViewportOpts, ScrollbarPolicy, UiSize,
};
use crate::ui::{UiTheme, WidgetOutput};

use super::data_table_paint::{render_bodies, render_header};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

#[derive(Debug, Clone)]
pub struct DataColumn {
    pub title: String,
    pub width: f32,
    pub min_width: f32,
}

#[derive(Debug, Clone)]
pub struct DataTableRow {
    pub cells: Vec<String>,
    pub sparkline: Vec<f32>,
    pub selected: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct DataTableRenderArgs {
    pub base_layer_id: u32,
    pub base_surface_id: u32,
    pub revision: u64,
    pub viewport_size: [f32; 2],
    pub sync_group_x: u16,
    pub sync_group_y: u16,
}

#[derive(Debug, Clone)]
pub struct DataTable {
    pub columns: Vec<DataColumn>,
    pub frozen_cols: usize,
    pub row_count: usize,
    pub row_height: f32,
    pub header_height: f32,
    pub scroll_offset: [f32; 2],
    pub sort_col: Option<(usize, SortDir)>,
    pub editing_cell: Option<(usize, usize, String)>,
}

impl DataTable {
    #[must_use]
    pub fn new(columns: Vec<DataColumn>, frozen_cols: usize, row_count: usize) -> Self {
        let clamped_frozen = frozen_cols.min(columns.len());
        Self {
            columns,
            frozen_cols: clamped_frozen,
            row_count,
            row_height: 28.0,
            header_height: 30.0,
            scroll_offset: [0.0, 0.0],
            sort_col: None,
            editing_cell: None,
        }
    }

    pub fn resize_column(&mut self, col_idx: usize, new_width: f32) {
        if let Some(col) = self.columns.get_mut(col_idx) {
            col.width = new_width.max(col.min_width.max(36.0));
        }
    }

    fn split_widths(&self) -> (f32, f32) {
        let frozen_w: f32 = self
            .columns
            .iter()
            .take(self.frozen_cols)
            .map(|c| c.width)
            .sum();
        let body_w: f32 = self
            .columns
            .iter()
            .skip(self.frozen_cols)
            .map(|c| c.width)
            .sum();
        (frozen_w, body_w.max(1.0))
    }

    #[must_use]
    pub fn render(
        &self,
        args: &DataTableRenderArgs,
        theme: &UiTheme,
        mut row_fn: impl FnMut(usize) -> DataTableRow,
    ) -> WidgetOutput {
        let (frozen_w, body_w) = self.split_widths();
        let total_h = (self.row_count as f32) * self.row_height;
        let vis_start = ((self.scroll_offset[1] / self.row_height).floor().max(0.0) as usize)
            .min(self.row_count);
        let vis_count = ((args.viewport_size[1] / self.row_height).ceil().max(1.0) as usize) + 2;
        let vis_end = vis_start.saturating_add(vis_count).min(self.row_count);

        let (hdr_frozen_shdl, hdr_frozen_hits) =
            render_header(self, 0..self.frozen_cols, frozen_w, theme);
        let (hdr_body_shdl, hdr_body_hits) =
            render_header(self, self.frozen_cols..self.columns.len(), body_w, theme);
        let (frozen_body_shdl, body_shdl) = render_bodies(
            self,
            vis_start..vis_end,
            (frozen_w, body_w),
            theme,
            &mut row_fn,
        );

        let top_row =
            self.build_header_row(args, (frozen_w, body_w), (&hdr_frozen_hits, &hdr_body_hits));
        let body_row = self.build_body_row(args, (frozen_w, body_w), total_h, theme);
        let root = KernelLayerBuilder::flex_box(
            args.base_layer_id,
            &FlexBoxOpts {
                direction: FlexDirection::Column,
                align: FlexAlign::Stretch,
                ..FlexBoxOpts::default()
            },
        )
        .style(LayerStyle::fill())
        .child(top_row)
        .child(body_row);
        let s = args.base_surface_id;
        WidgetOutput::simple(
            root,
            vec![
                (s, hdr_frozen_shdl),
                (s + 1, hdr_body_shdl),
                (s + 2, frozen_body_shdl),
                (s + 3, body_shdl),
            ],
        )
    }

    fn build_header_row(
        &self,
        args: &DataTableRenderArgs,
        widths: (f32, f32),
        hits: (&[HitRegionBuilder], &[HitRegionBuilder]),
    ) -> KernelLayerBuilder {
        let (b, s) = (args.base_layer_id, args.base_surface_id);
        let ((frozen_w, body_w), (hdr_frozen_hits, hdr_body_hits)) = (widths, hits);
        KernelLayerBuilder::flex_box(
            b + 1,
            &FlexBoxOpts {
                direction: FlexDirection::Row,
                ..FlexBoxOpts::default()
            },
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Fill)
                .height(UiSize::Px(self.header_height)),
        )
        .child(
            KernelLayerBuilder::draw_surface_shdl(b + 2, s, args.revision, hdr_frozen_hits).style(
                LayerStyle::default()
                    .width(UiSize::Px(frozen_w))
                    .height(UiSize::Fill),
            ),
        )
        .child(
            KernelLayerBuilder::scroll_viewport(
                b + 3,
                ScrollViewportOpts {
                    vertical: false,
                    horizontal: true,
                    virtual_content_size: Some([body_w, self.header_height]),
                    scrollbar: ScrollbarPolicy::Hidden,
                    scroll_offset: Some([self.scroll_offset[0], 0.0]),
                    scroll_sync_group_x: Some(args.sync_group_x),
                    scroll_sync_group_y: None,
                },
            )
            .style(LayerStyle::fill().flex_grow(1.0))
            .child(
                KernelLayerBuilder::draw_surface_shdl(b + 4, s + 1, args.revision, hdr_body_hits)
                    .style(
                        LayerStyle::default()
                            .width(UiSize::Px(body_w))
                            .height(UiSize::Fill),
                    ),
            ),
        )
    }

    fn build_body_row(
        &self,
        args: &DataTableRenderArgs,
        widths: (f32, f32),
        total_h: f32,
        theme: &UiTheme,
    ) -> KernelLayerBuilder {
        let (b, s) = (args.base_layer_id, args.base_surface_id);
        let (frozen_w, body_w) = widths;
        let frozen_pane = scroll_pane(
            (b + 6, b + 7, s + 2, args.revision),
            ScrollViewportOpts {
                vertical: true,
                horizontal: false,
                virtual_content_size: Some([frozen_w, total_h]),
                scrollbar: ScrollbarPolicy::Hidden,
                scroll_offset: Some([0.0, self.scroll_offset[1]]),
                scroll_sync_group_x: None,
                scroll_sync_group_y: Some(args.sync_group_y),
            },
            [frozen_w, total_h],
            LayerStyle::default()
                .width(UiSize::Px(frozen_w))
                .height(UiSize::Fill),
        );
        let body_pane = scroll_pane(
            (b + 8, b + 9, s + 3, args.revision),
            ScrollViewportOpts {
                vertical: true,
                horizontal: true,
                virtual_content_size: Some([body_w, total_h]),
                scrollbar: ScrollbarPolicy::Auto,
                scroll_offset: Some(self.scroll_offset),
                scroll_sync_group_x: Some(args.sync_group_x),
                scroll_sync_group_y: Some(args.sync_group_y),
            },
            [body_w, total_h],
            LayerStyle::fill().flex_grow(1.0),
        );
        let mut row = KernelLayerBuilder::flex_box(
            b + 5,
            &FlexBoxOpts {
                direction: FlexDirection::Row,
                ..FlexBoxOpts::default()
            },
        )
        .style(LayerStyle::fill().flex_grow(1.0))
        .child(frozen_pane)
        .child(body_pane);
        if let Some((_, _, ref draft)) = self.editing_cell {
            row = row.child(
                KernelLayerBuilder::raw_text_field(
                    b + 10,
                    &RawTextFieldSpec {
                        value: draft.clone(),
                        color: theme.text_primary,
                        intercept_keys: vec!["Escape".to_owned()],
                        ..RawTextFieldSpec::default()
                    },
                )
                .style(
                    LayerStyle::default()
                        .width(UiSize::Px(140.0))
                        .height(UiSize::Px(self.row_height)),
                ),
            );
        }
        row
    }
}

fn scroll_pane(
    ids: (u32, u32, u32, u64),
    opts: ScrollViewportOpts,
    content_size: [f32; 2],
    style: LayerStyle,
) -> KernelLayerBuilder {
    let (vp_id, surf_layer_id, surface_id, revision) = ids;
    KernelLayerBuilder::scroll_viewport(vp_id, opts)
        .style(style)
        .child(
            KernelLayerBuilder::draw_surface_shdl(surf_layer_id, surface_id, revision, &[]).style(
                LayerStyle::default()
                    .width(UiSize::Px(content_size[0]))
                    .height(UiSize::Px(content_size[1])),
            ),
        )
}
