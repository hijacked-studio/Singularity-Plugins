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
    fn singularity_now_ms() -> f64;
    fn singularity_random_u64() -> i64;
}

/// Returns current Unix timestamp in milliseconds from `env.singularity_now_ms`.
#[must_use]
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: `singularity_now_ms` is a side-effect-free host import returning Unix ms.
        let ms = unsafe { singularity_now_ms() };
        if ms.is_finite() && ms >= 0.0 { ms } else { 0.0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
    }
}

/// Returns a 64-bit random value from `env.singularity_random_u64`.
#[must_use]
pub fn random_u64() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: `singularity_random_u64` is a host import returning 64 random bits.
        unsafe { singularity_random_u64() as u64 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1u128, |d| d.as_nanos());
        (nanos as u64) ^ ((nanos >> 64) as u64).rotate_left(17) ^ 0x9E37_79B9_7F4A_7C15
    }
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
