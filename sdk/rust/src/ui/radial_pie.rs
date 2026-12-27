//! Transparent cursor-anchored `RadialPieMenu` emitting `ArcTo` wedges + polygon hit masks.

use std::f32::consts::{PI, TAU};

use crate::kernel::{
    FillRule, FloatingAnchor, FloatingBackdrop, FloatingLayerBuilder, FloatingPlacement,
    HitRegionBuilder, HitSemantics, HitSemanticsRole, HitShape, KernelLayerBuilder, KernelPaint,
    LayerStyle, PathCommand, ShapedTextSpec, ShdlWriter, StrokeCap, StrokeJoin, StrokeStyle,
    UiTextAlign, hash_path_bytes,
};
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone)]
pub struct RadialSlice {
    pub id: u32,
    pub label: String,
    pub color: Option<[u8; 4]>,
}

#[derive(Debug, Clone, Copy)]
pub struct RadialPieRenderArgs {
    pub floating_layer_id: u32,
    pub root_layer_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub inner_radius: f32,
    pub outer_radius: f32,
}

/// Transparent cursor-anchored `RadialPieMenu` emitting `ArcTo` wedges + polygon hit masks.
#[derive(Debug, Clone)]
pub struct RadialPieMenu {
    pub slices: Vec<RadialSlice>,
    pub active_index: Option<usize>,
}

impl RadialPieMenu {
    #[must_use]
    pub fn render(&self, args: &RadialPieRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let outer = args.outer_radius.max(36.0);
        let inner = args.inner_radius.clamp(8.0, outer - 12.0);
        let size = outer * 2.0 + 16.0;
        let center = [size * 0.5, size * 0.5];
        let step = TAU / (self.slices.len().max(1) as f32);
        let mut shdl = ShdlWriter::new();
        let mut hits = Vec::with_capacity(self.slices.len());
        let border_paint = KernelPaint::Solid(theme.border);
        for (i, slice) in self.slices.iter().enumerate() {
            let a0 = -PI * 0.5 + (i as f32) * step;
            let a1 = a0 + step - 0.04;
            let fill = slice.color.unwrap_or(if self.active_index == Some(i) {
                theme.accent
            } else {
                theme.surface_bg
            });
            hits.push(emit_radial_wedge(
                &mut shdl,
                slice,
                &WedgeGeom {
                    center,
                    inner,
                    outer,
                    a0,
                    a1,
                },
                (fill, &border_paint),
                theme,
            ));
        }
        let root = KernelLayerBuilder::draw_surface_shdl(
            args.root_layer_id,
            args.surface_id,
            args.revision,
            &hits,
        )
        .style(LayerStyle::fill());
        let fl = FloatingLayerBuilder::new(
            args.floating_layer_id,
            FloatingAnchor::Cursor,
            size,
            size,
            root,
        )
        .placement(FloatingPlacement::CenterOverlap)
        .transparent(true)
        .backdrop(FloatingBackdrop::ClickOutsideDismiss);
        WidgetOutput {
            layer: KernelLayerBuilder::stack_box(args.root_layer_id + 100),
            floating: vec![fl],
            shdl: vec![(args.surface_id, shdl.finish())],
            host_requests: Vec::new(),
        }
    }
}

struct WedgeGeom {
    center: [f32; 2],
    inner: f32,
    outer: f32,
    a0: f32,
    a1: f32,
}

fn emit_radial_wedge(
    shdl: &mut ShdlWriter,
    slice: &RadialSlice,
    g: &WedgeGeom,
    paints: ([u8; 4], &KernelPaint<'_>),
    theme: &UiTheme,
) -> HitRegionBuilder {
    let [cx, cy] = g.center;
    let cmds = [
        PathCommand::MoveTo([cx + g.inner * g.a0.cos(), cy + g.inner * g.a0.sin()]),
        PathCommand::LineTo([cx + g.outer * g.a0.cos(), cy + g.outer * g.a0.sin()]),
        PathCommand::ArcTo {
            center: g.center,
            radius: g.outer,
            start_angle: g.a0,
            end_angle: g.a1,
        },
        PathCommand::LineTo([cx + g.inner * g.a1.cos(), cy + g.inner * g.a1.sin()]),
        PathCommand::ArcTo {
            center: g.center,
            radius: g.inner,
            start_angle: g.a1,
            end_angle: g.a0,
        },
        PathCommand::Close,
    ];
    let fill = KernelPaint::Solid(paints.0);
    shdl.vector_path(
        hash_path_bytes(&[cx, cy, g.inner, g.outer, g.a0, g.a1]),
        FillRule::NonZero,
        Some(&fill),
        Some(StrokeStyle {
            width: 1.0,
            paint: paints.1,
            cap: StrokeCap::Round,
            join: StrokeJoin::Round,
            dash: &[],
        }),
        &cmds,
    );
    let amid = (g.a0 + g.a1) * 0.5;
    let rmid = (g.inner + g.outer) * 0.5;
    shdl.shaped_text(&ShapedTextSpec {
        pos: [cx + rmid * amid.cos(), cy + rmid * amid.sin() - 6.0],
        text: &slice.label,
        font_size: 11.0,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: None,
        align: UiTextAlign::Center,
    });
    let poly = vec![
        [cx + g.inner * g.a0.cos(), cy + g.inner * g.a0.sin()],
        [cx + g.outer * g.a0.cos(), cy + g.outer * g.a0.sin()],
        [cx + g.outer * amid.cos(), cy + g.outer * amid.sin()],
        [cx + g.outer * g.a1.cos(), cy + g.outer * g.a1.sin()],
        [cx + g.inner * g.a1.cos(), cy + g.inner * g.a1.sin()],
    ];
    HitRegionBuilder::new(slice.id, HitShape::Polygon(poly))
        .cursor(CursorKind::Pointer)
        .hover_tint(theme.hover_tint)
        .semantics(HitSemantics::labeled(
            HitSemanticsRole::MenuItem,
            &slice.label,
        ))
}
