//! Viewport-clamped `FloatingLayer` builder (popups, cascading menus, comboboxes, modals, pie menus).

use crate::json::JsonWriter;
use crate::kernel::hit::write_f32_arr;
use crate::kernel::scene::KernelLayerBuilder;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FloatingAnchor {
    PanelRect([f32; 4]),
    Cursor,
    PanelModal,
    ViewportCenter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatingPlacement {
    #[default]
    BottomStart,
    Bottom,
    Top,
    Left,
    Right,
    CenterOverlap,
}

impl FloatingPlacement {
    const fn as_wire_str(self) -> &'static str {
        match self {
            Self::BottomStart => "bottom_start",
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
            Self::CenterOverlap => "center_overlap",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatingBackdrop {
    None,
    #[default]
    ClickOutsideDismiss,
    Scrim {
        color: [u8; 4],
        dismiss: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatingFocus {
    #[default]
    Passive,
    PreserveOwnerFocus,
    TrapFocus,
}

impl FloatingFocus {
    const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Passive => "passive",
            Self::PreserveOwnerFocus => "preserve_owner_focus",
            Self::TrapFocus => "trap_focus",
        }
    }
}

/// Builder for a `HudFloatingLayer` escaping parent clip rects while staying inside safe viewport.
#[derive(Debug, Clone)]
pub struct FloatingLayerBuilder {
    pub layer_id: u32,
    pub anchor: FloatingAnchor,
    pub placement: FloatingPlacement,
    pub offset: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub auto_flip: bool,
    pub transparent: bool,
    pub backdrop: FloatingBackdrop,
    pub focus_policy: FloatingFocus,
    pub root: KernelLayerBuilder,
}

impl FloatingLayerBuilder {
    #[must_use]
    pub fn new(
        layer_id: u32,
        anchor: FloatingAnchor,
        width: f32,
        height: f32,
        root: KernelLayerBuilder,
    ) -> Self {
        Self {
            layer_id,
            anchor,
            placement: FloatingPlacement::BottomStart,
            offset: [0.0, 0.0],
            width,
            height,
            auto_flip: true,
            transparent: false,
            backdrop: FloatingBackdrop::ClickOutsideDismiss,
            focus_policy: FloatingFocus::Passive,
            root,
        }
    }
    #[must_use]
    pub fn placement(mut self, placement: FloatingPlacement) -> Self {
        self.placement = placement;
        self
    }
    #[must_use]
    pub fn offset(mut self, offset: [f32; 2]) -> Self {
        self.offset = offset;
        self
    }
    #[must_use]
    pub fn auto_flip(mut self, auto_flip: bool) -> Self {
        self.auto_flip = auto_flip;
        self
    }
    #[must_use]
    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }
    #[must_use]
    pub fn backdrop(mut self, backdrop: FloatingBackdrop) -> Self {
        self.backdrop = backdrop;
        self
    }
    #[must_use]
    pub fn focus_policy(mut self, focus_policy: FloatingFocus) -> Self {
        self.focus_policy = focus_policy;
        self
    }
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_u32("layer_id", self.layer_id);
        let mut aw = JsonWriter::new();
        aw.begin_object();
        match self.anchor {
            FloatingAnchor::PanelRect(rect) => {
                aw.field_str("kind", "panel_rect");
                write_f32_arr(&mut aw, "rect", &rect);
            }
            FloatingAnchor::Cursor => {
                aw.field_str("kind", "cursor");
            }
            FloatingAnchor::PanelModal => {
                aw.field_str("kind", "panel_modal");
            }
            FloatingAnchor::ViewportCenter => {
                aw.field_str("kind", "viewport_center");
            }
        }
        aw.end_object();
        w.field_raw("anchor", &aw.finish_string())
            .field_str("placement", self.placement.as_wire_str());
        write_f32_arr(&mut w, "offset", &self.offset);
        w.field_f32("width", self.width)
            .field_f32("height", self.height)
            .field_bool("auto_flip", self.auto_flip)
            .field_bool("transparent", self.transparent);
        let mut bw = JsonWriter::new();
        bw.begin_object();
        match self.backdrop {
            FloatingBackdrop::None => {
                bw.field_str("kind", "none");
            }
            FloatingBackdrop::ClickOutsideDismiss => {
                bw.field_str("kind", "click_outside_dismiss");
            }
            FloatingBackdrop::Scrim { color, dismiss } => {
                bw.field_str("kind", "scrim")
                    .begin_field_array("color")
                    .val_u64(u64::from(color[0]))
                    .val_u64(u64::from(color[1]))
                    .val_u64(u64::from(color[2]))
                    .val_u64(u64::from(color[3]))
                    .end_array()
                    .field_bool("dismiss", dismiss);
            }
        }
        bw.end_object();
        w.field_raw("backdrop", &bw.finish_string())
            .field_str("focus_policy", self.focus_policy.as_wire_str())
            .field_raw("root", &self.root.to_json())
            .end_object();
        w.finish_string()
    }
}
