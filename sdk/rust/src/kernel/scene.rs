//! Retained HUD compositor scene builders (`KernelLayerBuilder`, `SceneBuilder`).

use crate::json::JsonWriter;
use crate::kernel::floating::FloatingLayerBuilder;
use crate::kernel::hit::{HitRegionBuilder, write_f32_arr};
use crate::kernel::input::RawTextFieldSpec;
use crate::kernel::types::{
    CameraViewportOpts, FlexBoxOpts, FlexDirection, GridTrack, HudSceneInputSpec, HudWindowStyle,
    LayerStyle, ScrollViewportOpts, ScrollbarPolicy,
};

/// Builder for a single retained `KernelLayer` node.
#[derive(Debug, Clone)]
pub struct KernelLayerBuilder {
    pub id: u32,
    kind_json: String,
    pub style: LayerStyle,
    children: Vec<KernelLayerBuilder>,
}

impl KernelLayerBuilder {
    #[must_use]
    pub fn custom(id: u32, kind_json: impl Into<String>) -> Self {
        Self {
            id,
            kind_json: kind_json.into(),
            style: LayerStyle::default(),
            children: Vec::new(),
        }
    }
    #[must_use]
    pub fn flex_box(id: u32, opts: &FlexBoxOpts) -> Self {
        let dir = match opts.direction {
            FlexDirection::Row => "row",
            FlexDirection::Column => "column",
            FlexDirection::Wrap => "wrap",
            FlexDirection::Grid => "grid",
        };
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "flex_box")
            .field_str("direction", dir);
        write_f32_arr(&mut w, "gap", &opts.gap);
        if !opts.column_tracks.is_empty() {
            w.begin_field_array("column_tracks");
            for t in &opts.column_tracks {
                let mut tw = JsonWriter::new();
                tw.begin_object();
                match *t {
                    GridTrack::Px(v) => {
                        tw.field_str("kind", "px").field_f32("value", v);
                    }
                    GridTrack::Fr(v) => {
                        tw.field_str("kind", "fr").field_f32("value", v);
                    }
                    GridTrack::Auto => {
                        tw.field_str("kind", "auto");
                    }
                }
                tw.end_object();
                w.val_raw(&tw.finish_string());
            }
            w.end_array();
        }
        w.field_str("justify", opts.justify.as_wire_str())
            .field_str("align", opts.align.as_wire_str())
            .end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn stack_box(id: u32) -> Self {
        Self::custom(id, r#"{"type":"stack_box"}"#)
    }
    #[must_use]
    pub fn scroll_viewport(id: u32, opts: ScrollViewportOpts) -> Self {
        let sb = match opts.scrollbar {
            ScrollbarPolicy::Auto => "auto",
            ScrollbarPolicy::Hidden => "hidden",
            ScrollbarPolicy::Custom => "custom",
        };
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "scroll_viewport")
            .field_bool("vertical", opts.vertical)
            .field_bool("horizontal", opts.horizontal)
            .field_str("scrollbar", sb);
        if let Some(sz) = opts.virtual_content_size.as_ref() {
            write_f32_arr(&mut w, "virtual_content_size", sz);
        }
        if let Some(off) = opts.scroll_offset.as_ref() {
            write_f32_arr(&mut w, "scroll_offset", off);
        }
        if let Some(gx) = opts.scroll_sync_group_x {
            w.field_u32("scroll_sync_group_x", u32::from(gx));
        }
        if let Some(gy) = opts.scroll_sync_group_y {
            w.field_u32("scroll_sync_group_y", u32::from(gy));
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn camera_viewport(id: u32, opts: CameraViewportOpts) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("type", "camera_viewport");
        write_f32_arr(&mut w, "offset", &opts.offset);
        w.field_f32("zoom", opts.zoom)
            .field_f32("min_zoom", opts.min_zoom)
            .field_f32("max_zoom", opts.max_zoom)
            .field_bool("lock_x", opts.lock_x)
            .field_bool("lock_y", opts.lock_y);
        if let Some(gx) = opts.scroll_sync_group_x {
            w.field_u32("scroll_sync_group_x", u32::from(gx));
        }
        if let Some(gy) = opts.scroll_sync_group_y {
            w.field_u32("scroll_sync_group_y", u32::from(gy));
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn draw_surface_shdl(
        id: u32,
        surface_id: u32,
        revision: u64,
        hit_regions: &[HitRegionBuilder],
    ) -> Self {
        let mut pw = JsonWriter::new();
        pw.begin_object()
            .field_str("kind", "shdl_surface")
            .field_u32("surface_id", surface_id)
            .field_u64("revision", revision)
            .end_object();
        Self::draw_surface_raw(id, surface_id, &pw.finish_string(), hit_regions)
    }
    #[must_use]
    pub fn draw_surface_inline(
        id: u32,
        surface_id: u32,
        commands_json: &str,
        hit_regions: &[HitRegionBuilder],
    ) -> Self {
        let mut pw = JsonWriter::new();
        pw.begin_object()
            .field_str("kind", "inline")
            .field_raw("commands", commands_json)
            .end_object();
        Self::draw_surface_raw(id, surface_id, &pw.finish_string(), hit_regions)
    }
    fn draw_surface_raw(
        id: u32,
        surface_id: u32,
        payload_json: &str,
        hit_regions: &[HitRegionBuilder],
    ) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("type", "draw_surface")
            .field_u32("surface_id", surface_id)
            .field_raw("payload", payload_json);
        if !hit_regions.is_empty() {
            w.begin_field_array("hit_regions");
            for r in hit_regions {
                w.val_raw(&r.to_json());
            }
            w.end_array();
        }
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn raw_text_field(id: u32, spec: &RawTextFieldSpec) -> Self {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("type", "raw_text_field");
        spec.write_fields(&mut w);
        w.end_object();
        Self::custom(id, w.finish_string())
    }
    #[must_use]
    pub fn style(mut self, style: LayerStyle) -> Self {
        self.style = style;
        self
    }
    #[must_use]
    pub fn child(mut self, child: KernelLayerBuilder) -> Self {
        self.children.push(child);
        self
    }
    #[must_use]
    pub fn children(mut self, iter: impl IntoIterator<Item = KernelLayerBuilder>) -> Self {
        self.children.extend(iter);
        self
    }
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::with_capacity(self.kind_json.len() + 128);
        w.begin_object()
            .field_u32("id", self.id)
            .field_raw("kind", &self.kind_json)
            .field_raw("style", &self.style.to_json());
        if !self.children.is_empty() {
            w.begin_field_array("children");
            for ch in &self.children {
                w.val_raw(&ch.to_json());
            }
            w.end_array();
        }
        w.end_object();
        w.finish_string()
    }
}

/// Compact icon button declared inside a panel's native header bar (`<= 3` per panel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudHeaderAction<'a> {
    pub id: u32,
    pub icon: &'a str,
    pub icon_asset: Option<&'a str>,
    pub tooltip: &'a str,
    pub active: bool,
    pub disabled: bool,
}

impl HudHeaderAction<'_> {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_u32("id", self.id)
            .field_str("icon", self.icon);
        if let Some(asset) = self.icon_asset {
            w.field_str("icon_asset", asset);
        }
        w.field_str("tooltip", self.tooltip)
            .field_bool("active", self.active)
            .field_bool("disabled", self.disabled)
            .end_object();
        w.finish_string()
    }
}

/// Top-level `HudScene` builder serializing cleanly to `singularity:plugin@2.0.0`.
#[derive(Debug, Clone)]
pub struct SceneBuilder {
    panel_id: String,
    title: String,
    pill_badge: Option<String>,
    pill_badge_tone: Option<String>,
    window_style: Option<HudWindowStyle>,
    header_actions_raw: Vec<String>,
    floating_layers: Vec<FloatingLayerBuilder>,
    input: Option<HudSceneInputSpec>,
    root: KernelLayerBuilder,
}

impl SceneBuilder {
    #[must_use]
    pub fn new(
        panel_id: impl Into<String>,
        title: impl Into<String>,
        root: KernelLayerBuilder,
    ) -> Self {
        Self {
            panel_id: panel_id.into(),
            title: title.into(),
            pill_badge: None,
            pill_badge_tone: None,
            window_style: None,
            header_actions_raw: Vec::new(),
            floating_layers: Vec::new(),
            input: None,
            root,
        }
    }
    #[must_use]
    pub fn pill_badge(mut self, badge: impl Into<String>, tone: Option<&str>) -> Self {
        self.pill_badge = Some(badge.into());
        self.pill_badge_tone = tone.map(str::to_owned);
        self
    }
    #[must_use]
    pub fn window_style(mut self, style: HudWindowStyle) -> Self {
        self.window_style = Some(style);
        self
    }
    #[must_use]
    pub fn header_action_raw(mut self, action_json: impl Into<String>) -> Self {
        self.header_actions_raw.push(action_json.into());
        self
    }
    #[must_use]
    pub fn header_action(self, action: &HudHeaderAction<'_>) -> Self {
        self.header_action_raw(action.to_json())
    }
    #[must_use]
    pub fn floating_layer(mut self, layer: FloatingLayerBuilder) -> Self {
        self.floating_layers.push(layer);
        self
    }
    #[must_use]
    pub fn input(mut self, input: HudSceneInputSpec) -> Self {
        self.input = Some(input);
        self
    }
    #[must_use]
    pub fn finish_json(&self) -> String {
        let mut w = JsonWriter::with_capacity(256);
        w.begin_object()
            .field_str("panel_id", &self.panel_id)
            .field_str("title", &self.title);
        if let Some(b) = self.pill_badge.as_deref() {
            w.field_str("pill_badge", b);
        }
        if let Some(t) = self.pill_badge_tone.as_deref() {
            w.field_str("pill_badge_tone", t);
        }
        if let Some(ws) = self.window_style.as_ref() {
            w.field_raw("window_style", &ws.to_json());
        }
        if !self.header_actions_raw.is_empty() {
            w.begin_field_array("header_actions");
            for a in &self.header_actions_raw {
                w.val_raw(a);
            }
            w.end_array();
        }
        if !self.floating_layers.is_empty() {
            w.begin_field_array("floating_layers");
            for fl in &self.floating_layers {
                w.val_raw(&fl.to_json());
            }
            w.end_array();
        }
        if let Some(inp) = self.input.as_ref() {
            w.field_raw("input", &inp.to_json());
        }
        w.field_raw("root", &self.root.to_json()).end_object();
        w.finish_string()
    }
}
