//! Header and body `SHDL` painting helpers for [`super::DataTable`].

use crate::kernel::{
    HitRegionBuilder, HitShape, ShapedTextSpec, ShdlBatchLine, ShdlWriter, UiTextAlign,
};
use crate::spdl_types::CursorKind;
use crate::ui::UiTheme;

use super::{DataTable, DataTableRow, SortDir};

struct RowPaintCtx {
    y: f32,
    width: f32,
    bg: [u8; 4],
}

pub(super) fn render_header(
    table: &DataTable,
    cols: std::ops::Range<usize>,
    total_w: f32,
    theme: &UiTheme,
) -> (Vec<u8>, Vec<HitRegionBuilder>) {
    let mut shdl = ShdlWriter::new();
    let mut hits = Vec::new();
    shdl.fill_rect([0.0, 0.0, total_w, table.header_height], theme.panel_bg);
    shdl.fill_rect([0.0, table.header_height - 1.0, total_w, 1.0], theme.border);
    let mut x = 0.0f32;
    for idx in cols {
        let Some(col) = table.columns.get(idx) else {
            continue;
        };
        let arrow = match table.sort_col {
            Some((c, SortDir::Asc)) if c == idx => " ^",
            Some((c, SortDir::Desc)) if c == idx => " v",
            _ => "",
        };
        let label = format!("{}{arrow}", col.title);
        shdl.shaped_text(&ShapedTextSpec {
            pos: [x + 8.0, (table.header_height - 13.0) * 0.5],
            text: &label,
            font_size: 12.0,
            weight: 600,
            flags: 0,
            font_asset: None,
            color: theme.text_muted,
            max_width: Some((col.width - 16.0).max(8.0)),
            align: UiTextAlign::Left,
        });
        hits.push(
            HitRegionBuilder::new(
                1000 + idx as u32,
                HitShape::Rect([x, 0.0, col.width - 6.0, table.header_height]),
            )
            .cursor(CursorKind::Pointer),
        );
        hits.push(
            HitRegionBuilder::new(
                2000 + idx as u32,
                HitShape::Rect([x + col.width - 6.0, 0.0, 6.0, table.header_height]),
            )
            .cursor(CursorKind::ResizeHorizontal),
        );
        x += col.width;
    }
    (shdl.finish(), hits)
}

pub(super) fn render_bodies(
    table: &DataTable,
    rows: std::ops::Range<usize>,
    widths: (f32, f32),
    theme: &UiTheme,
    row_fn: &mut impl FnMut(usize) -> DataTableRow,
) -> (Vec<u8>, Vec<u8>) {
    let (frozen_w, body_w) = widths;
    let (mut f_shdl, mut b_shdl) = (ShdlWriter::new(), ShdlWriter::new());
    for row_idx in rows {
        let y = (row_idx as f32) * table.row_height;
        let row = row_fn(row_idx);
        let bg = if row.selected {
            theme.selection_bg
        } else if row_idx.is_multiple_of(2) {
            theme.surface_bg
        } else {
            theme.surface_alt_bg
        };
        paint_row_slice(
            table,
            &mut f_shdl,
            0..table.frozen_cols,
            &RowPaintCtx {
                y,
                width: frozen_w,
                bg,
            },
            &row,
            theme,
        );
        paint_row_slice(
            table,
            &mut b_shdl,
            table.frozen_cols..table.columns.len(),
            &RowPaintCtx {
                y,
                width: body_w,
                bg,
            },
            &row,
            theme,
        );
    }
    (f_shdl.finish(), b_shdl.finish())
}

fn paint_row_slice(
    table: &DataTable,
    shdl: &mut ShdlWriter,
    cols: std::ops::Range<usize>,
    ctx: &RowPaintCtx,
    row: &DataTableRow,
    theme: &UiTheme,
) {
    shdl.fill_rect([0.0, ctx.y, ctx.width, table.row_height], ctx.bg);
    shdl.fill_rect(
        [0.0, ctx.y + table.row_height - 1.0, ctx.width, 1.0],
        theme.border,
    );
    let mut x = 0.0f32;
    for c_idx in cols {
        let Some(col) = table.columns.get(c_idx) else {
            continue;
        };
        if let Some(val) = row.cells.get(c_idx) {
            shdl.shaped_text(&ShapedTextSpec {
                pos: [x + 8.0, ctx.y + (table.row_height - 13.0) * 0.5],
                text: val,
                font_size: 12.0,
                weight: 400,
                flags: 0,
                font_asset: None,
                color: theme.text_primary,
                max_width: Some((col.width - 14.0).max(8.0)),
                align: UiTextAlign::Left,
            });
        } else if !row.sparkline.is_empty() && c_idx + 1 == table.columns.len() {
            paint_sparkline(
                shdl,
                [
                    x + 6.0,
                    ctx.y + 5.0,
                    col.width - 12.0,
                    table.row_height - 10.0,
                ],
                &row.sparkline,
                theme.accent,
            );
        }
        x += col.width;
    }
}

fn paint_sparkline(shdl: &mut ShdlWriter, rect: [f32; 4], samples: &[f32], color: [u8; 4]) {
    if samples.len() < 2 {
        return;
    }
    let step = rect[2] / ((samples.len() - 1) as f32).max(1.0);
    let mut lines = Vec::with_capacity(samples.len() - 1);
    for (i, pair) in samples.windows(2).enumerate() {
        let a = pair[0].clamp(0.0, 1.0);
        let b = pair[1].clamp(0.0, 1.0);
        lines.push(ShdlBatchLine {
            p0: [rect[0] + (i as f32) * step, rect[1] + rect[3] * (1.0 - a)],
            p1: [
                rect[0] + ((i + 1) as f32) * step,
                rect[1] + rect[3] * (1.0 - b),
            ],
            rgba: color,
            width: 1.5,
        });
    }
    shdl.batch_lines(&lines);
}
