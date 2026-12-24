//! Zero-dependency structural JSON writer and top-level extractor for `wasm32` guests.

mod extract;
mod writer;

pub use extract::{
    json_extract_bool, json_extract_f32, json_extract_i64, json_extract_str,
    json_extract_str_unescaped, json_extract_u32, json_extract_u64,
};
pub use writer::{JsonWriter, json_escape_into};
