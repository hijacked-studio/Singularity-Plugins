//! Layout, viewport, window-style, and input-config value types for retained HUD scenes.

use crate::json::JsonWriter;
use crate::kernel::hit::write_f32_arr;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum UiSize {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
    Fill,
}

impl UiSize {
    fn write_json(self, w: &mut JsonWriter, key: &str) {
        let mut sw = JsonWriter::new();
        sw.begin_object();
        match self {
            Self::Auto => {
                sw.field_str("kind", "auto");
            }
            Self::Px(v) => {
                sw.field_str("kind", "px").field_f32("value", v);
            }
            Self::Percent(v) => {
                sw.field_str("kind", "percent").field_f32("value", v);
            }
            Self::Fill => {
                sw.field_str("kind", "fill");
            }
        }
        sw.end_object();
        w.field_raw(key, &sw.finish_string());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ClipShape {
    #[default]
    None,
    Rect,
    RoundedRect(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StackPos {
    pub left: Option<f32>,
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub z_index: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerStyle {
    pub width: UiSize,
    pub height: UiSize,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub padding: [f32; 4],
    pub opacity: f32,
    pub transform: Option<[f32; 6]>,
    pub clip: ClipShape,
    pub position: Option<StackPos>,
}

impl Default for LayerStyle {
    fn default() -> Self {
        Self {
            width: UiSize::Auto,
            height: UiSize::Auto,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            flex_grow: 0.0,
            flex_shrink: 0.0,
            padding: [0.0; 4],
            opacity: 1.0,
            transform: None,
            clip: ClipShape::None,
            position: None,
        }
    }
}

impl LayerStyle {
    #[must_use]
    pub fn fill() -> Self {
        Self {
            width: UiSize::Fill,
            height: UiSize::Fill,
            ..Self::default()
        }
    }
    #[must_use]
    pub fn width(mut self, width: UiSize) -> Self {
        self.width = width;
        self
    }
    #[must_use]
    pub fn height(mut self, height: UiSize) -> Self {
        self.height = height;
        self
    }
    #[must_use]
    pub fn flex_grow(mut self, grow: f32) -> Self {
        self.flex_grow = grow;
        self
    }
    #[must_use]
    pub fn padding(mut self, padding: [f32; 4]) -> Self {
        self.padding = padding;
        self
    }
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
    #[must_use]
    pub fn transform(mut self, matrix: [f32; 6]) -> Self {
        self.transform = Some(matrix);
        self
    }
    #[must_use]
    pub fn clip(mut self, clip: ClipShape) -> Self {
        self.clip = clip;
        self
    }
    #[must_use]
    pub fn position(mut self, pos: StackPos) -> Self {
        self.position = Some(pos);
        self
    }
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object();
        self.width.write_json(&mut w, "width");
        self.height.write_json(&mut w, "height");
        for (k, v) in [
            ("min_width", self.min_width),
            ("max_width", self.max_width),
            ("min_height", self.min_height),
            ("max_height", self.max_height),
        ] {
            if let Some(val) = v {
                w.field_f32(k, val);
            }
        }
        w.field_f32("flex_grow", self.flex_grow)
            .field_f32("flex_shrink", self.flex_shrink);
        write_f32_arr(&mut w, "padding", &self.padding);
        w.field_f32("opacity", self.opacity);
        if let Some(m) = self.transform.as_ref() {
            write_f32_arr(&mut w, "transform", m);
        }
        let mut cw = JsonWriter::new();
        cw.begin_object();
        match self.clip {
            ClipShape::None => {
                cw.field_str("kind", "none");
            }
            ClipShape::Rect => {
                cw.field_str("kind", "rect");
            }
            ClipShape::RoundedRect(r) => {
                cw.field_str("kind", "rounded_rect").field_f32("radius", r);
            }
        }
        cw.end_object();
        w.field_raw("clip", &cw.finish_string());
        if let Some(pos) = self.position {
            let mut pw = JsonWriter::new();
            pw.begin_object()
                .field_i64("z_index", i64::from(pos.z_index));
            for (k, v) in [
                ("left", pos.left),
                ("top", pos.top),
                ("right", pos.right),
                ("bottom", pos.bottom),
            ] {
                if let Some(val) = v {
                    pw.field_f32(k, val);
                }
            }
            pw.end_object();
            w.field_raw("position", &pw.finish_string());
        }
        w.end_object();
        w.finish_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDirection {
    Row,
    #[default]
    Column,
    Wrap,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexAlign {
    #[default]
    Start,
    Center,
    End,
    Stretch,
    SpaceBetween,
}

impl FlexAlign {
    pub(crate) const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Stretch => "stretch",
            Self::SpaceBetween => "space_between",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridTrack {
    Px(f32),
    Fr(f32),
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollbarPolicy {
    #[default]
    Auto,
    Hidden,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlexBoxOpts {
    pub direction: FlexDirection,
    pub gap: [f32; 2],
    pub column_tracks: Vec<GridTrack>,
    pub justify: FlexAlign,
    pub align: FlexAlign,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollViewportOpts {
    pub vertical: bool,
    pub horizontal: bool,
    pub virtual_content_size: Option<[f32; 2]>,
    pub scrollbar: ScrollbarPolicy,
    pub scroll_offset: Option<[f32; 2]>,
    pub scroll_sync_group_x: Option<u16>,
    pub scroll_sync_group_y: Option<u16>,
}

impl Default for ScrollViewportOpts {
    fn default() -> Self {
        Self {
            vertical: true,
            horizontal: false,
            virtual_content_size: None,
            scrollbar: ScrollbarPolicy::Auto,
            scroll_offset: None,
            scroll_sync_group_x: None,
            scroll_sync_group_y: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraViewportOpts {
    pub offset: [f32; 2],
    pub zoom: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub lock_x: bool,
    pub lock_y: bool,
    pub scroll_sync_group_x: Option<u16>,
    pub scroll_sync_group_y: Option<u16>,
}

impl Default for CameraViewportOpts {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            zoom: 1.0,
            min_zoom: 0.1,
            max_zoom: 16.0,
            lock_x: false,
            lock_y: false,
            scroll_sync_group_x: None,
            scroll_sync_group_y: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HudChromeMode {
    #[default]
    Standard,
    Compact,
    Frameless,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudWindowStyle {
    pub chrome: HudChromeMode,
    pub transparent: bool,
    pub pass_through_unhit: bool,
    pub corner_radius: Option<f32>,
    pub show_border: bool,
    pub show_shadow: bool,
}

impl Default for HudWindowStyle {
    fn default() -> Self {
        Self {
            chrome: HudChromeMode::Standard,
            transparent: false,
            pass_through_unhit: false,
            corner_radius: None,
            show_border: true,
            show_shadow: true,
        }
    }
}

impl HudWindowStyle {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        let chrome = match self.chrome {
            HudChromeMode::Standard => "standard",
            HudChromeMode::Compact => "compact",
            HudChromeMode::Frameless => "frameless",
        };
        w.begin_object()
            .field_str("chrome", chrome)
            .field_bool("transparent", self.transparent)
            .field_bool("pass_through_unhit", self.pass_through_unhit)
            .field_bool("show_border", self.show_border)
            .field_bool("show_shadow", self.show_shadow);
        if let Some(r) = self.corner_radius {
            w.field_f32("corner_radius", r);
        }
        w.end_object();
        w.finish_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HudSceneInputSpec {
    pub wants_keyboard: bool,
    pub intercept_shortcuts: Vec<String>,
    pub accept_os_files: bool,
    pub accept_extensions: Vec<String>,
}

impl HudSceneInputSpec {
    pub(crate) fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_bool("wants_keyboard", self.wants_keyboard)
            .field_bool("accept_os_files", self.accept_os_files);
        if !self.intercept_shortcuts.is_empty() {
            w.begin_field_array("intercept_shortcuts");
            for s in &self.intercept_shortcuts {
                w.val_str(s);
            }
            w.end_array();
        }
        if !self.accept_extensions.is_empty() {
            w.begin_field_array("accept_extensions");
            for e in &self.accept_extensions {
                w.val_str(e);
            }
            w.end_array();
        }
        w.end_object();
        w.finish_string()
    }
}
