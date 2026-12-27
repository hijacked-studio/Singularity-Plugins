//! `VirtualList` supporting `1,000,000+` fixed or variable-height rows over `ScrollViewport`.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::kernel::{
    HitRegionBuilder, HitRole, HitSemantics, HitSemanticsRole, HitShape, KernelLayerBuilder,
    LayerStyle, ScrollViewportOpts, ScrollbarPolicy, ShapedTextSpec, ShdlWriter, UiSize,
    UiTextAlign,
};
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

/// Rendered row descriptor returned by the caller's visible-slice callback.
#[derive(Debug, Clone)]
pub struct VirtualRow {
    pub label: String,
    pub trailing: Option<String>,
    pub selected: bool,
}

/// Identifiers and geometry passed to [`VirtualList::render`].
#[derive(Debug, Clone, Copy)]
pub struct VirtualListRenderArgs {
    pub viewport_layer_id: u32,
    pub surface_layer_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub viewport_size: [f32; 2],
    pub overscan: usize,
    pub region_base: u32,
}

/// Sparse-height virtualized list capable of scrolling `1,000,000+` rows in O(overrides + visible).
#[derive(Debug, Clone)]
pub struct VirtualList {
    pub row_count: usize,
    pub default_row_height: f32,
    pub height_overrides: BTreeMap<usize, f32>,
    pub scroll_y: f32,
    pub sync_group_y: Option<u16>,
}

impl VirtualList {
    #[must_use]
    pub fn new(row_count: usize, default_row_height: f32) -> Self {
        Self {
            row_count,
            default_row_height: default_row_height.max(12.0),
            height_overrides: BTreeMap::new(),
            scroll_y: 0.0,
            sync_group_y: None,
        }
    }

    pub fn set_row_height(&mut self, row: usize, height: f32) {
        let clamped = height.max(12.0);
        if (clamped - self.default_row_height).abs() < 0.01 {
            self.height_overrides.remove(&row);
        } else {
            self.height_overrides.insert(row, clamped);
        }
    }

    #[must_use]
    pub fn row_height(&self, row: usize) -> f32 {
        self.height_overrides
            .get(&row)
            .copied()
            .unwrap_or(self.default_row_height)
    }

    #[must_use]
    pub fn total_height(&self) -> f32 {
        let base = (self.row_count as f32) * self.default_row_height;
        let delta: f32 = self
            .height_overrides
            .iter()
            .filter(|&(&idx, _)| idx < self.row_count)
            .map(|(_, &h)| h - self.default_row_height)
            .sum();
        (base + delta).max(0.0)
    }

    /// Computes exact top Y coordinate of `row` in `O(overrides < row)`.
    #[must_use]
    pub fn row_y(&self, row: usize) -> f32 {
        let clamped = row.min(self.row_count);
        let base = (clamped as f32) * self.default_row_height;
        let delta: f32 = self
            .height_overrides
            .range(..clamped)
            .map(|(_, &h)| h - self.default_row_height)
            .sum();
        (base + delta).max(0.0)
    }

    /// Finds the visible `[start..end)` row slice overlapping `[scroll_y, scroll_y + viewport_h]`.
    #[must_use]
    pub fn visible_range(&self, viewport_h: f32, overscan: usize) -> Range<usize> {
        if self.row_count == 0 {
            return 0..0;
        }
        let target_top = self.scroll_y.max(0.0);
        let target_bot = target_top + viewport_h.max(1.0);
        let start = self.find_row_at_y(target_top).saturating_sub(overscan);
        let mut y = self.row_y(start);
        let mut end = start;
        // BOUNDED: strictly advances `end` until `y >= target_bot + overscan` or `row_count`.
        while end < self.row_count && y < target_bot {
            y += self.row_height(end);
            end += 1;
        }
        let end_with_os = end.saturating_add(overscan).min(self.row_count);
        start..end_with_os
    }

    fn find_row_at_y(&self, target_y: f32) -> usize {
        if self.height_overrides.is_empty() {
            return ((target_y / self.default_row_height).floor().max(0.0) as usize)
                .min(self.row_count.saturating_sub(1));
        }
        let mut lo = 0usize;
        let mut hi = self.row_count.saturating_sub(1);
        // BOUNDED: binary search halves `[lo, hi]` on every step (`<= 64` iterations).
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let bot = self.row_y(mid) + self.row_height(mid);
            if bot <= target_y {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }

    #[must_use]
    pub fn render(
        &self,
        args: &VirtualListRenderArgs,
        theme: &UiTheme,
        mut row_fn: impl FnMut(usize) -> VirtualRow,
    ) -> WidgetOutput {
        let range = self.visible_range(args.viewport_size[1], args.overscan);
        let width = args.viewport_size[0].max(1.0);
        let total_h = self.total_height();
        let mut shdl = ShdlWriter::new();
        let mut hits = Vec::with_capacity(range.len());
        let mut y = self.row_y(range.start);
        for (offset, row_idx) in range.enumerate() {
            let h = self.row_height(row_idx);
            let row = row_fn(row_idx);
            let bg = if row.selected {
                theme.selection_bg
            } else if row_idx.is_multiple_of(2) {
                theme.surface_bg
            } else {
                theme.surface_alt_bg
            };
            shdl.fill_rect([0.0, y, width, h], bg);
            shdl.fill_rect([0.0, y + h - 1.0, width, 1.0], theme.border);
            shdl.shaped_text(&ShapedTextSpec {
                pos: [10.0, y + (h - 14.0) * 0.5],
                text: &row.label,
                font_size: 13.0,
                weight: 400,
                flags: 0,
                font_asset: None,
                color: theme.text_primary,
                max_width: Some((width - 20.0).max(8.0)),
                align: UiTextAlign::Left,
            });
            if let Some(tr) = row.trailing.as_deref() {
                shdl.shaped_text(&ShapedTextSpec {
                    pos: [width - 10.0, y + (h - 12.0) * 0.5],
                    text: tr,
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
                HitRegionBuilder::new(
                    args.region_base.saturating_add(offset as u32),
                    HitShape::Rect([0.0, y, width, h]),
                )
                .role(HitRole::Interactive)
                .cursor(CursorKind::Pointer)
                .hover_tint(theme.hover_tint)
                .semantics(HitSemantics::labeled(HitSemanticsRole::Cell, &row.label)),
            );
            y += h;
        }
        let surface = KernelLayerBuilder::draw_surface_shdl(
            args.surface_layer_id,
            args.surface_id,
            args.revision,
            &hits,
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(width))
                .height(UiSize::Px(total_h)),
        );
        let viewport = KernelLayerBuilder::scroll_viewport(
            args.viewport_layer_id,
            ScrollViewportOpts {
                vertical: true,
                horizontal: false,
                virtual_content_size: Some([width, total_h]),
                scrollbar: ScrollbarPolicy::Auto,
                scroll_offset: Some([0.0, self.scroll_y]),
                scroll_sync_group_x: None,
                scroll_sync_group_y: self.sync_group_y,
            },
        )
        .style(LayerStyle::fill())
        .child(surface);
        WidgetOutput::simple(viewport, vec![(args.surface_id, shdl.finish())])
    }
}
