//! Incremental atomic `HudScenePatch` builder matching `singularity:plugin@2.0.0`.

use crate::json::JsonWriter;
use crate::kernel::floating::FloatingLayerBuilder;
use crate::kernel::hit::{HitRegionBuilder, write_f32_arr};
use crate::kernel::scene::{HudHeaderAction, KernelLayerBuilder};
use crate::kernel::types::{HudWindowStyle, LayerStyle};
use crate::protocol::HudShaderUniformUpdate;

/// Builds a JSON `HudScenePatch` containing incremental `ScenePatchOp` entries.
#[derive(Debug, Default)]
pub struct ScenePatchBuilder {
    ops: Vec<String>,
}

impl ScenePatchBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_title(&mut self, title: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_title")
            .field_str("title", title)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_pill_badge(&mut self, pill_badge: Option<&str>, tone: Option<&str>) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_pill_badge");
        match pill_badge {
            Some(b) => {
                w.field_str("pill_badge", b);
            }
            None => {
                w.field_null("pill_badge");
            }
        }
        if let Some(t) = tone {
            w.field_str("pill_badge_tone", t);
        }
        w.end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_window_style(&mut self, style: Option<HudWindowStyle>) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_window_style");
        match style {
            Some(ws) => {
                w.field_raw("window_style", &ws.to_json());
            }
            None => {
                w.field_null("window_style");
            }
        }
        w.end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_header_actions(&mut self, actions: &[HudHeaderAction<'_>]) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_header_actions")
            .begin_field_array("header_actions");
        for action in actions {
            w.val_raw(&action.to_json());
        }
        w.end_array().end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn replace_layer(&mut self, layer: &KernelLayerBuilder) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "replace_layer")
            .field_raw("layer", &layer.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn insert_layer(
        &mut self,
        parent_id: u32,
        index: usize,
        layer: &KernelLayerBuilder,
    ) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "insert_layer")
            .field_u32("parent_id", parent_id)
            .field_u64("index", index as u64)
            .field_raw("layer", &layer.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn remove_layer(&mut self, layer_id: u32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "remove_layer")
            .field_u32("layer_id", layer_id)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_layer_transform(&mut self, layer_id: u32, transform: Option<[f32; 6]>) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_layer_transform")
            .field_u32("layer_id", layer_id);
        match transform {
            Some(m) => write_f32_arr(&mut w, "transform", &m),
            None => {
                w.field_null("transform");
            }
        }
        w.end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_layer_style(&mut self, layer_id: u32, style: &LayerStyle) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_layer_style")
            .field_u32("layer_id", layer_id)
            .field_raw("style", &style.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_hit_regions(&mut self, layer_id: u32, regions: &[HitRegionBuilder]) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_hit_regions")
            .field_u32("layer_id", layer_id)
            .begin_field_array("hit_regions");
        for r in regions {
            w.val_raw(&r.to_json());
        }
        w.end_array().end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_viewport_scroll(&mut self, layer_id: u32, offset: [f32; 2]) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_viewport_scroll")
            .field_u32("layer_id", layer_id);
        write_f32_arr(&mut w, "offset", &offset);
        w.end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_viewport_camera(&mut self, layer_id: u32, offset: [f32; 2], zoom: f32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_viewport_camera")
            .field_u32("layer_id", layer_id);
        write_f32_arr(&mut w, "offset", &offset);
        w.field_f32("zoom", zoom).end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn upsert_floating_layer(&mut self, layer: &FloatingLayerBuilder) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "upsert_floating_layer")
            .field_raw("layer", &layer.to_json())
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn remove_floating_layer(&mut self, layer_id: u32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "remove_floating_layer")
            .field_u32("layer_id", layer_id)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn invalidate_draw_surface(&mut self, surface_id: u32, revision: u64) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "invalidate_draw_surface")
            .field_u32("surface_id", surface_id)
            .field_u64("revision", revision)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_shader_uniforms_raw(&mut self, fields_json: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_shader_uniforms")
            .field_raw_obj_tail(fields_json)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_shader_uniforms(&mut self, update: &HudShaderUniformUpdate<'_>) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_shader_uniforms");
        update.write_fields(&mut w);
        w.end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_text_selection(&mut self, layer_id: u32, start: u32, end: u32) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_text_selection")
            .field_u32("layer_id", layer_id)
            .field_u32("start", start)
            .field_u32("end", end)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    pub fn set_raw_text_value(&mut self, layer_id: u32, value: &str) -> &mut Self {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_raw_text_value")
            .field_u32("layer_id", layer_id)
            .field_str("value", value)
            .end_object();
        self.ops.push(w.finish_string());
        self
    }
    #[must_use]
    pub fn finish(&self, panel_id: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("panel_id", panel_id)
            .begin_field_array("ops");
        for op in &self.ops {
            w.val_raw(op);
        }
        w.end_array().end_object();
        w.finish_string()
    }
}
