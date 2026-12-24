//! Host logging bridge (`env.singularity_log`) for Singularity WASM plugins.

/// Log severity accepted by `env.singularity_log(level, ptr, len)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LogLevel {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn singularity_log(level: i32, ptr: i32, len: i32);
}

fn emit_log(level: LogLevel, msg: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: `msg.as_ptr()` is valid for `msg.len()` bytes for the duration of this synchronous host call.
        unsafe {
            singularity_log(level as i32, msg.as_ptr() as i32, msg.len() as i32);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (level, msg);
    }
}

pub fn log_debug(msg: &str) {
    emit_log(LogLevel::Debug, msg);
}

pub fn log_info(msg: &str) {
    emit_log(LogLevel::Info, msg);
}

pub fn log_warn(msg: &str) {
    emit_log(LogLevel::Warn, msg);
}

pub fn log_error(msg: &str) {
    emit_log(LogLevel::Error, msg);
}
