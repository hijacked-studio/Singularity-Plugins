//! HUD Kernel `2.0.0` `HostRequest` constructors (Phases 2A–2D).

use crate::json::JsonWriter;
use crate::kernel::{HudDragSpec, ImeStateSpec, ResizeEdge, TextureFilterMode};

use super::HostRequest;
use super::hud_specs::{
    HudAudioSource, HudShaderRegisterSpec, HudShaderUniformUpdate, MeasureTextItem, UiPanelAnchor,
};

/// Optional audio voice playback options for [`HostRequest::play_audio_raw`].
#[derive(Debug, Clone, Copy)]
pub struct AudioPlayOpts {
    pub gain: f32,
    pub pan: f32,
    pub pitch: f32,
    pub looped: bool,
}

impl Default for AudioPlayOpts {
    fn default() -> Self {
        Self {
            gain: 1.0,
            pan: 0.0,
            pitch: 1.0,
            looped: false,
        }
    }
}

impl HostRequest {
    #[must_use]
    pub fn resize_panel(panel_id: Option<&str>, width: Option<f32>, height: Option<f32>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "resize_panel");
        opt_panel(&mut w, panel_id);
        if let Some(val) = width {
            w.field_f32("width", val);
        }
        if let Some(val) = height {
            w.field_f32("height", val);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn position_panel_raw(panel_id: Option<&str>, anchor_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "position_panel");
        opt_panel(&mut w, panel_id);
        w.field_raw("anchor", anchor_json).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn position_panel(panel_id: Option<&str>, anchor: &UiPanelAnchor<'_>) -> String {
        Self::position_panel_raw(panel_id, &anchor.to_json())
    }

    #[must_use]
    pub fn start_window_drag(panel_id: Option<&str>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "start_window_drag");
        opt_panel(&mut w, panel_id);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn start_window_resize(panel_id: Option<&str>, edge: ResizeEdge) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "start_window_resize");
        opt_panel(&mut w, panel_id);
        w.field_str("edge", edge.as_wire_str()).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn measure_text_batch_raw(req_id: u64, items_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "measure_text_batch")
            .field_u64("req_id", req_id)
            .field_raw("items", items_json)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn measure_text_batch(req_id: u64, items: &[MeasureTextItem<'_>]) -> String {
        let mut iw = JsonWriter::new();
        iw.begin_array();
        for item in items {
            item.write_json(&mut iw);
        }
        iw.end_array();
        Self::measure_text_batch_raw(req_id, &iw.finish_string())
    }

    #[must_use]
    pub fn pick_color(req_id: u64) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "pick_color")
            .field_u64("req_id", req_id)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn request_repaint_after(panel_id: Option<&str>, delay_ms: u32) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "request_repaint_after");
        opt_panel(&mut w, panel_id);
        w.field_u32("delay_ms", delay_ms).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn subscribe_frame_tick(panel_id: Option<&str>, max_fps: u8) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "subscribe_frame_tick");
        opt_panel(&mut w, panel_id);
        w.field_u32("max_fps", u32::from(max_fps)).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn play_audio_raw(voice_id: u32, source_json: &str, opts: AudioPlayOpts) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "play_audio")
            .field_u32("voice_id", voice_id)
            .field_raw("source", source_json)
            .field_f32("gain", opts.gain)
            .field_f32("pan", opts.pan)
            .field_f32("pitch", opts.pitch)
            .field_bool("looped", opts.looped)
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn play_audio(voice_id: u32, source: &HudAudioSource<'_>, opts: AudioPlayOpts) -> String {
        Self::play_audio_raw(voice_id, &source.to_json(), opts)
    }

    #[must_use]
    pub fn set_audio_params(
        voice_id: u32,
        gain: Option<f32>,
        pan: Option<f32>,
        pitch: Option<f32>,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object()
            .field_str("op", "set_audio_params")
            .field_u32("voice_id", voice_id);
        if let Some(g) = gain {
            w.field_f32("gain", g);
        }
        if let Some(p) = pan {
            w.field_f32("pan", p);
        }
        if let Some(r) = pitch {
            w.field_f32("pitch", r);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn stop_audio(voice_id: Option<u32>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "stop_audio");
        if let Some(id) = voice_id {
            w.field_u32("voice_id", id);
        }
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn invalidate_hud_surface(
        panel_id: Option<&str>,
        surface_id: u32,
        filter: TextureFilterMode,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "invalidate_hud_surface");
        opt_panel(&mut w, panel_id);
        w.field_u32("surface_id", surface_id)
            .field_str("filter", filter.as_wire_str())
            .end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn register_hud_shader_raw(panel_id: Option<&str>, spec_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "register_hud_shader");
        opt_panel(&mut w, panel_id);
        w.field_raw("spec", spec_json).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn register_hud_shader(panel_id: Option<&str>, spec: &HudShaderRegisterSpec<'_>) -> String {
        Self::register_hud_shader_raw(panel_id, &spec.to_json())
    }

    #[must_use]
    pub fn unregister_hud_shader(panel_id: Option<&str>, shader_id: u32) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "unregister_hud_shader");
        opt_panel(&mut w, panel_id);
        w.field_u32("shader_id", shader_id).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn set_shader_uniforms_raw(panel_id: Option<&str>, update_json: &str) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_shader_uniforms");
        opt_panel(&mut w, panel_id);
        w.field_raw("update", update_json).end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn set_shader_uniforms(
        panel_id: Option<&str>,
        update: &HudShaderUniformUpdate<'_>,
    ) -> String {
        Self::set_shader_uniforms_raw(panel_id, &update.to_json())
    }

    #[must_use]
    pub fn set_ime_state(panel_id: Option<&str>, state: &ImeStateSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_ime_state");
        opt_panel(&mut w, panel_id);
        state.write_fields(&mut w);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn start_hud_drag(panel_id: Option<&str>, spec: &HudDragSpec<'_>) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "start_hud_drag");
        opt_panel(&mut w, panel_id);
        spec.write_fields(&mut w);
        w.end_object();
        w.finish_string()
    }

    #[must_use]
    pub fn cancel_hud_drag() -> String {
        r#"{"op":"cancel_hud_drag"}"#.to_owned()
    }

    #[must_use]
    pub fn set_text_selection(
        panel_id: Option<&str>,
        layer_id: u32,
        start: u32,
        end: u32,
    ) -> String {
        let mut w = JsonWriter::new();
        w.begin_object().field_str("op", "set_text_selection");
        opt_panel(&mut w, panel_id);
        w.field_u32("layer_id", layer_id)
            .field_u32("start", start)
            .field_u32("end", end)
            .end_object();
        w.finish_string()
    }
}

fn opt_panel(w: &mut JsonWriter, panel_id: Option<&str>) {
    if let Some(pid) = panel_id {
        w.field_str("panel_id", pid);
    }
}
