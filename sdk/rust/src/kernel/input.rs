//! Guest IME, cross-surface drag, and chromeless `RawTextField` specifications.

use crate::json::JsonWriter;
use crate::kernel::hit::{write_f32_arr, write_u8_arr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImePurpose {
    #[default]
    Normal,
    Code,
    Number,
    Password,
    Search,
}

impl ImePurpose {
    const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Code => "code",
            Self::Number => "number",
            Self::Password => "password",
            Self::Search => "search",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImeStateSpec<'a> {
    pub active: bool,
    pub cursor_rect: [f32; 4],
    pub purpose: ImePurpose,
    pub surrounding_text: Option<&'a str>,
    pub selection_utf8: Option<[u32; 2]>,
}

impl ImeStateSpec<'_> {
    pub(crate) fn write_fields(&self, w: &mut JsonWriter) {
        w.field_bool("active", self.active);
        write_f32_arr(w, "cursor_rect", &self.cursor_rect);
        w.field_str("purpose", self.purpose.as_wire_str());
        if let Some(txt) = self.surrounding_text {
            w.field_str("surrounding_text", txt);
        }
        if let Some([s, e]) = self.selection_utf8 {
            w.begin_field_array("selection_utf8")
                .val_u64(u64::from(s))
                .val_u64(u64::from(e))
                .end_array();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudDragSpec<'a> {
    pub payload: &'a str,
    pub label: &'a str,
    pub ghost_floating_layer_id: Option<u32>,
    pub allow_board_drop: bool,
}

impl HudDragSpec<'_> {
    pub(crate) fn write_fields(&self, w: &mut JsonWriter) {
        w.field_str("payload", self.payload)
            .field_str("label", self.label)
            .field_bool("allow_board_drop", self.allow_board_drop);
        if let Some(id) = self.ghost_floating_layer_id {
            w.field_u32("ghost_floating_layer_id", id);
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawTextFieldSpec {
    pub value: String,
    pub placeholder: Option<String>,
    pub font_size: f32,
    pub font_asset: Option<String>,
    pub monospace: bool,
    pub color: [u8; 4],
    pub caret_color: Option<[u8; 4]>,
    pub selection_color: Option<[u8; 4]>,
    pub multiline: bool,
    pub password: bool,
    pub read_only: bool,
    pub intercept_keys: Vec<String>,
}

impl Default for RawTextFieldSpec {
    fn default() -> Self {
        Self {
            value: String::new(),
            placeholder: None,
            font_size: 13.0,
            font_asset: None,
            monospace: false,
            color: [235, 235, 240, 255],
            caret_color: None,
            selection_color: None,
            multiline: false,
            password: false,
            read_only: false,
            intercept_keys: Vec::new(),
        }
    }
}

impl RawTextFieldSpec {
    pub(crate) fn write_fields(&self, w: &mut JsonWriter) {
        w.field_str("value", &self.value)
            .field_f32("font_size", self.font_size)
            .field_bool("monospace", self.monospace)
            .field_bool("multiline", self.multiline)
            .field_bool("password", self.password)
            .field_bool("read_only", self.read_only);
        write_u8_arr(w, "color", &self.color);
        if let Some(ph) = self.placeholder.as_deref() {
            w.field_str("placeholder", ph);
        }
        if let Some(fa) = self.font_asset.as_deref() {
            w.field_str("font_asset", fa);
        }
        if let Some(c) = self.caret_color.as_ref() {
            write_u8_arr(w, "caret_color", c);
        }
        if let Some(c) = self.selection_color.as_ref() {
            write_u8_arr(w, "selection_color", c);
        }
        if !self.intercept_keys.is_empty() {
            w.begin_field_array("intercept_keys");
            for k in &self.intercept_keys {
                w.val_str(k);
            }
            w.end_array();
        }
    }
}
