//! N-way recursive `SplitDock` layout built purely on `FlexBox` + draggable sash `DrawSurface`.

use crate::kernel::{
    FlexBoxOpts, FlexDirection, HitRegionBuilder, HitShape, KernelLayerBuilder, LayerStyle,
    ShdlWriter, UiSize,
};
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone)]
pub enum SplitNode {
    Leaf {
        pane_id: u32,
    },
    Split {
        sash_id: u32,
        axis: SplitAxis,
        ratio: f32,
        first: Box<SplitNode>,
        second: Box<SplitNode>,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct SplitDockRenderArgs {
    pub base_layer_id: u32,
    pub base_surface_id: u32,
    pub revision: u64,
    pub sash_thickness: f32,
}

#[derive(Debug, Clone)]
pub struct SplitDock {
    pub root: SplitNode,
}

impl SplitDock {
    #[must_use]
    pub fn new(root: SplitNode) -> Self {
        Self { root }
    }

    /// Updates split ratio for `sash_id`, clamped strictly to `0.1..=0.9`.
    pub fn apply_sash_drag(
        &mut self,
        sash_id: u32,
        pointer_pos: [f32; 2],
        bounds: [f32; 4],
    ) -> bool {
        update_sash_rec(&mut self.root, sash_id, pointer_pos, bounds)
    }

    #[must_use]
    pub fn render(
        &self,
        args: &SplitDockRenderArgs,
        theme: &UiTheme,
        mut pane_fn: impl FnMut(u32) -> KernelLayerBuilder,
    ) -> WidgetOutput {
        let mut next_layer = args.base_layer_id;
        let mut next_surf = args.base_surface_id;
        let mut shdl_list = Vec::new();
        let layer = render_node(
            &self.root,
            args.sash_thickness.max(4.0),
            args.revision,
            theme,
            (
                &mut next_layer,
                &mut next_surf,
                &mut shdl_list,
                &mut pane_fn,
            ),
        );
        WidgetOutput::simple(layer, shdl_list)
    }
}

fn update_sash_rec(node: &mut SplitNode, target: u32, pos: [f32; 2], bounds: [f32; 4]) -> bool {
    let SplitNode::Split {
        sash_id,
        axis,
        ratio,
        first,
        second,
    } = node
    else {
        return false;
    };
    if *sash_id == target {
        let next = match axis {
            SplitAxis::Horizontal => (pos[0] - bounds[0]) / bounds[2].max(1.0),
            SplitAxis::Vertical => (pos[1] - bounds[1]) / bounds[3].max(1.0),
        };
        *ratio = next.clamp(0.1, 0.9);
        return true;
    }
    let [x, y, w, h] = bounds;
    let (b1, b2) = match axis {
        SplitAxis::Horizontal => {
            let w1 = w * *ratio;
            ([x, y, w1, h], [x + w1, y, w - w1, h])
        }
        SplitAxis::Vertical => {
            let h1 = h * *ratio;
            ([x, y, w, h1], [x, y + h1, w, h - h1])
        }
    };
    update_sash_rec(first, target, pos, b1) || update_sash_rec(second, target, pos, b2)
}

type DockBuildState<'a> = (
    &'a mut u32,
    &'a mut u32,
    &'a mut Vec<(u32, Vec<u8>)>,
    &'a mut dyn FnMut(u32) -> KernelLayerBuilder,
);

fn render_node(
    node: &SplitNode,
    sash_t: f32,
    revision: u64,
    theme: &UiTheme,
    state: DockBuildState<'_>,
) -> KernelLayerBuilder {
    let (next_layer, next_surf, shdl_list, pane_fn) = state;
    match node {
        SplitNode::Leaf { pane_id } => pane_fn(*pane_id),
        SplitNode::Split {
            sash_id,
            axis,
            ratio,
            first,
            second,
        } => {
            let r = ratio.clamp(0.1, 0.9);
            let box_id = *next_layer;
            *next_layer += 1;
            let sash_layer_id = *next_layer;
            *next_layer += 1;
            let sash_surf = *next_surf;
            *next_surf += 1;
            let c1 = render_node(
                first,
                sash_t,
                revision,
                theme,
                (next_layer, next_surf, shdl_list, pane_fn),
            )
            .style(LayerStyle::fill().flex_grow(r));
            let c2 = render_node(
                second,
                sash_t,
                revision,
                theme,
                (next_layer, next_surf, shdl_list, pane_fn),
            )
            .style(LayerStyle::fill().flex_grow(1.0 - r));
            let ax = axis_layout(*axis, sash_t);
            let mut shdl = ShdlWriter::new();
            shdl.fill_rect(ax.sash_rect, theme.border);
            shdl_list.push((sash_surf, shdl.finish()));
            let hit = HitRegionBuilder::new(*sash_id, HitShape::Rect(ax.hit_rect))
                .cursor(ax.cursor)
                .hover_tint(theme.hover_tint);
            let sash =
                KernelLayerBuilder::draw_surface_shdl(sash_layer_id, sash_surf, revision, &[hit])
                    .style(ax.sash_style);
            let box_opts = FlexBoxOpts {
                direction: ax.dir,
                ..FlexBoxOpts::default()
            };
            KernelLayerBuilder::flex_box(box_id, &box_opts)
                .style(LayerStyle::fill())
                .child(c1)
                .child(sash)
                .child(c2)
        }
    }
}

struct AxisLayout {
    dir: FlexDirection,
    cursor: CursorKind,
    sash_style: LayerStyle,
    sash_rect: [f32; 4],
    hit_rect: [f32; 4],
}

fn axis_layout(axis: SplitAxis, sash_t: f32) -> AxisLayout {
    match axis {
        SplitAxis::Horizontal => AxisLayout {
            dir: FlexDirection::Row,
            cursor: CursorKind::ResizeHorizontal,
            sash_style: LayerStyle::default()
                .width(UiSize::Px(sash_t))
                .height(UiSize::Fill),
            sash_rect: [0.0, 0.0, sash_t, 4096.0],
            hit_rect: [0.0, 0.0, sash_t.max(12.0), 4096.0],
        },
        SplitAxis::Vertical => AxisLayout {
            dir: FlexDirection::Column,
            cursor: CursorKind::ResizeVertical,
            sash_style: LayerStyle::default()
                .width(UiSize::Fill)
                .height(UiSize::Px(sash_t)),
            sash_rect: [0.0, 0.0, 4096.0, sash_t],
            hit_rect: [0.0, 0.0, 4096.0, sash_t.max(12.0)],
        },
    }
}
