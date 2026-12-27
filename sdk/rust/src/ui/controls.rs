//! `NumberScrubber`, `ColorWheel` (`ConicGradient` hue ring + SV `ClippedMesh` + `PickColor`),
//! and `Modal` (`PanelModal` + `Scrim` + `TrapFocus`).

use std::f32::consts::TAU;

use crate::kernel::{
    FillRule, FloatingAnchor, FloatingBackdrop, FloatingFocus, FloatingLayerBuilder,
    FloatingPlacement, GradientStop, HitRegionBuilder, HitSemantics, HitSemanticsRole, HitShape,
    KernelLayerBuilder, KernelPaint, KernelTextureRef, LayerStyle, PathCommand, RawTextFieldSpec,
    ShapedTextSpec, ShdlVertex, ShdlWriter, UiSize, UiTextAlign, hash_path_bytes,
};
use crate::protocol::HostRequest;
use crate::spdl_types::CursorKind;
use crate::ui::{UiTheme, WidgetOutput};

#[derive(Debug, Clone, Copy)]
pub struct NumberScrubberRenderArgs {
    pub layer_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub size: [f32; 2],
    pub region_id: u32,
}

#[derive(Debug, Clone)]
pub struct NumberScrubber {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub unit: String,
    pub editing: bool,
}

impl NumberScrubber {
    #[must_use]
    pub fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
        Self {
            value: value.clamp(min, max),
            min,
            max,
            step: step.max(0.001),
            unit: String::new(),
            editing: false,
        }
    }

    pub fn apply_drag(&mut self, delta_x: f32, shift_fine: bool) {
        let scale = if shift_fine { 0.1 } else { 1.0 };
        self.value = (self.value + delta_x * self.step * scale).clamp(self.min, self.max);
    }

    #[must_use]
    pub fn render(&self, args: &NumberScrubberRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let [w, h] = args.size;
        if self.editing {
            let field = KernelLayerBuilder::raw_text_field(
                args.layer_id,
                &RawTextFieldSpec {
                    value: format!("{:.2}", self.value),
                    monospace: true,
                    color: theme.text_primary,
                    intercept_keys: vec!["Escape".to_owned()],
                    ..RawTextFieldSpec::default()
                },
            )
            .style(
                LayerStyle::default()
                    .width(UiSize::Px(w))
                    .height(UiSize::Px(h)),
            );
            return WidgetOutput::simple(field, Vec::new());
        }
        let frac = ((self.value - self.min) / (self.max - self.min).max(0.001)).clamp(0.0, 1.0);
        let mut shdl = ShdlWriter::new();
        shdl.fill_rect([0.0, 0.0, w, h], theme.surface_bg);
        shdl.fill_rect([0.0, 0.0, w * frac, h], theme.selection_bg);
        let text = format!("{:.2}{}", self.value, self.unit);
        shdl.shaped_text(&ShapedTextSpec {
            pos: [w * 0.5, (h - 13.0) * 0.5],
            text: &text,
            font_size: 12.0,
            weight: 600,
            flags: 0,
            font_asset: None,
            color: theme.text_primary,
            max_width: None,
            align: UiTextAlign::Center,
        });
        let hit = HitRegionBuilder::new(args.region_id, HitShape::Rect([0.0, 0.0, w, h]))
            .cursor(CursorKind::ResizeHorizontal)
            .hover_tint(theme.hover_tint)
            .semantics(HitSemantics {
                role: HitSemanticsRole::Slider,
                label: text,
                value: Some(self.value.to_string()),
                checked: None,
            });
        let layer = KernelLayerBuilder::draw_surface_shdl(
            args.layer_id,
            args.surface_id,
            args.revision,
            &[hit],
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(w))
                .height(UiSize::Px(h)),
        );
        WidgetOutput::simple(layer, vec![(args.surface_id, shdl.finish())])
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorWheelRenderArgs {
    pub layer_id: u32,
    pub surface_id: u32,
    pub revision: u64,
    pub diameter: f32,
    pub region_base: u32,
    pub pick_req_id: Option<u64>,
}

#[derive(Debug, Clone, Copy)]
pub struct ColorWheel {
    pub hue_deg: f32,
    pub sat: f32,
    pub val: f32,
}

impl ColorWheel {
    #[must_use]
    pub fn render(&self, args: &ColorWheelRenderArgs, theme: &UiTheme) -> WidgetOutput {
        let d = args.diameter.max(80.0);
        let c = [d * 0.5, d * 0.5];
        let outer = d * 0.46;
        let inner = outer - 14.0;
        let sq = inner * 1.15;
        let [sx, sy] = [c[0] - sq * 0.5, c[1] - sq * 0.5];
        let btn_rect = [c[0] - 32.0, d - 18.0, 64.0, 18.0];
        let shdl = paint_color_wheel(self.hue_deg, c, [inner, outer, sq, d], btn_rect, theme);
        let hits = [
            HitRegionBuilder::new(
                args.region_base,
                HitShape::Circle {
                    center: c,
                    radius: outer,
                },
            )
            .cursor(CursorKind::Crosshair),
            HitRegionBuilder::new(args.region_base + 1, HitShape::Rect([sx, sy, sq, sq]))
                .cursor(CursorKind::Crosshair),
            HitRegionBuilder::new(args.region_base + 2, HitShape::Rect(btn_rect))
                .cursor(CursorKind::Pointer)
                .semantics(HitSemantics::labeled(
                    HitSemanticsRole::Button,
                    "Pick Color",
                )),
        ];
        let layer = KernelLayerBuilder::draw_surface_shdl(
            args.layer_id,
            args.surface_id,
            args.revision,
            &hits,
        )
        .style(
            LayerStyle::default()
                .width(UiSize::Px(d))
                .height(UiSize::Px(d)),
        );
        let host_requests = args
            .pick_req_id
            .map(HostRequest::pick_color)
            .into_iter()
            .collect();
        WidgetOutput {
            layer,
            floating: Vec::new(),
            shdl: vec![(args.surface_id, shdl)],
            host_requests,
        }
    }
}

const HUE_STOPS: [GradientStop; 7] = [
    GradientStop {
        offset: 0.0,
        rgba: [255, 0, 0, 255],
    },
    GradientStop {
        offset: 1.0 / 6.0,
        rgba: [255, 255, 0, 255],
    },
    GradientStop {
        offset: 2.0 / 6.0,
        rgba: [0, 255, 0, 255],
    },
    GradientStop {
        offset: 3.0 / 6.0,
        rgba: [0, 255, 255, 255],
    },
    GradientStop {
        offset: 4.0 / 6.0,
        rgba: [0, 0, 255, 255],
    },
    GradientStop {
        offset: 5.0 / 6.0,
        rgba: [255, 0, 255, 255],
    },
    GradientStop {
        offset: 1.0,
        rgba: [255, 0, 0, 255],
    },
];

fn paint_color_wheel(
    hue_deg: f32,
    c: [f32; 2],
    dims: [f32; 4],
    btn_rect: [f32; 4],
    theme: &UiTheme,
) -> Vec<u8> {
    let [inner, outer, sq, d] = dims;
    let [sx, sy] = [c[0] - sq * 0.5, c[1] - sq * 0.5];
    let mut shdl = ShdlWriter::new();
    let hue_paint = KernelPaint::ConicGradient {
        center: c,
        start_angle: 0.0,
        stops: &HUE_STOPS,
    };
    let ring = [
        PathCommand::ArcTo {
            center: c,
            radius: outer,
            start_angle: 0.0,
            end_angle: TAU,
        },
        PathCommand::Close,
        PathCommand::ArcTo {
            center: c,
            radius: inner,
            start_angle: 0.0,
            end_angle: TAU,
        },
        PathCommand::Close,
    ];
    shdl.vector_path(
        hash_path_bytes(&[c[0], c[1], inner, outer]),
        FillRule::EvenOdd,
        Some(&hue_paint),
        None,
        &ring,
    );
    let pure = hsv_to_rgba(hue_deg, 1.0, 1.0);
    let verts = [
        ShdlVertex {
            pos: [sx, sy],
            uv: [0.0, 0.0],
            rgba: [255, 255, 255, 255],
        },
        ShdlVertex {
            pos: [sx + sq, sy],
            uv: [1.0, 0.0],
            rgba: pure,
        },
        ShdlVertex {
            pos: [sx + sq, sy + sq],
            uv: [1.0, 1.0],
            rgba: [0, 0, 0, 255],
        },
        ShdlVertex {
            pos: [sx, sy + sq],
            uv: [0.0, 1.0],
            rgba: [0, 0, 0, 255],
        },
    ];
    shdl.clipped_mesh(
        [sx, sy, sq, sq],
        KernelTextureRef::White,
        &verts,
        &[0, 1, 2, 0, 2, 3],
    );
    shdl.fill_rect(btn_rect, theme.surface_bg);
    shdl.shaped_text(&ShapedTextSpec {
        pos: [c[0], d - 15.0],
        text: "Pick",
        font_size: 11.0,
        weight: 600,
        flags: 0,
        font_asset: None,
        color: theme.text_primary,
        max_width: None,
        align: UiTextAlign::Center,
    });
    shdl.finish()
}

fn hsv_to_rgba(h_deg: f32, s: f32, v: f32) -> [u8; 4] {
    let h = h_deg.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
        255,
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct ModalRenderArgs {
    pub floating_layer_id: u32,
    pub host_layer_id: u32,
    pub width: f32,
    pub height: f32,
    pub dismiss_on_scrim: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Modal;

impl Modal {
    #[must_use]
    pub fn render(
        args: &ModalRenderArgs,
        content: KernelLayerBuilder,
        scrim_color: [u8; 4],
    ) -> WidgetOutput {
        let fl = FloatingLayerBuilder::new(
            args.floating_layer_id,
            FloatingAnchor::PanelModal,
            args.width.max(120.0),
            args.height.max(80.0),
            content,
        )
        .placement(FloatingPlacement::CenterOverlap)
        .backdrop(FloatingBackdrop::Scrim {
            color: scrim_color,
            dismiss: args.dismiss_on_scrim,
        })
        .focus_policy(FloatingFocus::TrapFocus);
        WidgetOutput {
            layer: KernelLayerBuilder::stack_box(args.host_layer_id),
            floating: vec![fl],
            shdl: Vec::new(),
            host_requests: Vec::new(),
        }
    }
}
