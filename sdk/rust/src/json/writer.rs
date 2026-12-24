/// Fluent zero-dependency JSON encoder writing directly into a single growable `String`.
#[derive(Debug, Default)]
pub struct JsonWriter {
    buf: String,
    need_comma: Vec<bool>,
}

impl JsonWriter {
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity(128)
    }

    #[must_use]
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: String::with_capacity(cap),
            need_comma: Vec::new(),
        }
    }

    #[must_use]
    pub fn into_string(self) -> String {
        self.buf
    }
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf.into_bytes()
    }
    #[must_use]
    pub fn finish_string(&mut self) -> String {
        self.need_comma.clear();
        std::mem::take(&mut self.buf)
    }
    #[must_use]
    pub fn finish_bytes(&mut self) -> Vec<u8> {
        self.finish_string().into_bytes()
    }
    fn sep(&mut self) {
        if let Some(last) = self.need_comma.last_mut() {
            if *last {
                self.buf.push(',');
            }
            *last = true;
        }
    }
    fn push_key(&mut self, key: &str) {
        self.sep();
        self.buf.push('"');
        json_escape_into(key, &mut self.buf);
        self.buf.push_str("\":");
    }
    pub fn begin_object(&mut self) -> &mut Self {
        self.sep();
        self.buf.push('{');
        self.need_comma.push(false);
        self
    }
    pub fn begin_field_object(&mut self, key: &str) -> &mut Self {
        self.push_key(key);
        self.buf.push('{');
        self.need_comma.push(false);
        self
    }
    pub fn end_object(&mut self) -> &mut Self {
        self.need_comma.pop();
        self.buf.push('}');
        self
    }
    pub fn begin_array(&mut self) -> &mut Self {
        self.sep();
        self.buf.push('[');
        self.need_comma.push(false);
        self
    }
    pub fn begin_field_array(&mut self, key: &str) -> &mut Self {
        self.push_key(key);
        self.buf.push('[');
        self.need_comma.push(false);
        self
    }
    pub fn end_array(&mut self) -> &mut Self {
        self.need_comma.pop();
        self.buf.push(']');
        self
    }
    pub fn field_str(&mut self, key: &str, val: &str) -> &mut Self {
        self.push_key(key);
        self.push_str_val(val);
        self
    }
    pub fn field_u32(&mut self, key: &str, val: u32) -> &mut Self {
        self.push_key(key);
        self.buf.push_str(&val.to_string());
        self
    }
    pub fn field_u64(&mut self, key: &str, val: u64) -> &mut Self {
        self.push_key(key);
        self.buf.push_str(&val.to_string());
        self
    }
    pub fn field_i64(&mut self, key: &str, val: i64) -> &mut Self {
        self.push_key(key);
        self.buf.push_str(&val.to_string());
        self
    }
    pub fn field_f32(&mut self, key: &str, val: f32) -> &mut Self {
        self.push_key(key);
        self.push_f32_val(val);
        self
    }
    pub fn field_bool(&mut self, key: &str, val: bool) -> &mut Self {
        self.push_key(key);
        self.buf.push_str(if val { "true" } else { "false" });
        self
    }
    pub fn field_null(&mut self, key: &str) -> &mut Self {
        self.push_key(key);
        self.buf.push_str("null");
        self
    }
    pub fn field_raw(&mut self, key: &str, raw_json: &str) -> &mut Self {
        self.push_key(key);
        self.buf.push_str(raw_json);
        self
    }
    pub fn field_raw_obj_tail(&mut self, raw_fields: &str) -> &mut Self {
        self.sep();
        self.buf.push_str(raw_fields);
        self
    }
    pub fn val_str(&mut self, val: &str) -> &mut Self {
        self.sep();
        self.push_str_val(val);
        self
    }
    pub fn val_u64(&mut self, val: u64) -> &mut Self {
        self.sep();
        self.buf.push_str(&val.to_string());
        self
    }
    pub fn val_f32(&mut self, val: f32) -> &mut Self {
        self.sep();
        self.push_f32_val(val);
        self
    }
    pub fn val_bool(&mut self, val: bool) -> &mut Self {
        self.sep();
        self.buf.push_str(if val { "true" } else { "false" });
        self
    }
    pub fn val_raw(&mut self, raw_json: &str) -> &mut Self {
        self.sep();
        self.buf.push_str(raw_json);
        self
    }
    fn push_str_val(&mut self, val: &str) {
        self.buf.push('"');
        json_escape_into(val, &mut self.buf);
        self.buf.push('"');
    }
    fn push_f32_val(&mut self, val: f32) {
        if val.is_finite() {
            self.buf.push_str(&val.to_string());
        } else {
            self.buf.push('0');
        }
    }
}

pub fn json_escape_into(src: &str, out: &mut String) {
    for ch in src.chars() {
        match ch {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\t' => out.push_str(r"\t"),
            c if c.is_control() => {
                out.push_str("\\u00");
                let b = c as u32;
                let hi = char::from_digit((b >> 4) & 0xF, 16).unwrap_or('0');
                let lo = char::from_digit(b & 0xF, 16).unwrap_or('0');
                out.push(hi);
                out.push(lo);
            }
            c => out.push(c),
        }
    }
}
