//! Manifest and capability validation enforcing parity with Singularity's `plugin-api`.

use crate::semver_range::is_valid_semver;
use crate::validate::validate_identifier;

use super::MAX_PLUGIN_ID_BYTES;
use super::capability::{PluginCapability, SecretSlotBinding};
use super::registry::PluginManifest;

const MAX_PLUGIN_TYPE_BYTES: usize = 64;
const MAX_STORAGE_KV_QUOTA_BYTES: u64 = 128 * 1024 * 1024;
const MAX_CLOUD_FILES_QUOTA_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PIXEL_SURFACE_DIM: u32 = 1024;
const MAX_WGSL_FPS: u32 = 60;
const MAX_DECL_EXTENSIONS: usize = 16;
const MAX_DECL_EXT_BYTES: usize = 16;
const SUPPORTED_API_MAJOR: u16 = 0;
const SUPPORTED_API_MAX_MINOR: u16 = 3;

pub(crate) fn validate_manifest(m: &PluginManifest) -> Result<(), String> {
    validate_identifier(&m.id, MAX_PLUGIN_ID_BYTES)?;
    if m.name.trim().is_empty() {
        return Err("plugin name must not be empty".to_owned());
    }
    if m.version.trim().is_empty() || !is_valid_semver(&m.version) {
        return Err(format!("invalid plugin version '{}'", m.version));
    }
    if m.api_version.major != SUPPORTED_API_MAJOR || m.api_version.minor > SUPPORTED_API_MAX_MINOR {
        return Err(format!(
            "incompatible api_version {}.{}.{} (host supports {SUPPORTED_API_MAJOR}.{SUPPORTED_API_MAX_MINOR})",
            m.api_version.major, m.api_version.minor, m.api_version.patch
        ));
    }
    if let Some(script_path) = m.script_entry.as_deref() {
        validate_script_entry(script_path)?;
    }
    for cap in &m.capabilities {
        validate_capability(cap)?;
    }
    Ok(())
}

fn validate_script_entry(path: &str) -> Result<(), String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains("..")
        || path.chars().any(char::is_whitespace)
    {
        return Err(format!("invalid script_entry path '{path}'"));
    }
    if !path.ends_with(".js") {
        return Err(format!(
            "script_entry '{path}' must end with lowercase '.js'"
        ));
    }
    Ok(())
}

fn validate_capability(cap: &PluginCapability) -> Result<(), String> {
    match cap {
        PluginCapability::NetHttp { allowed_domains } => {
            for domain in allowed_domains {
                validate_https_domain(domain)?;
            }
        }
        PluginCapability::NetLocal { loopback_ports } => {
            if loopback_ports.contains(&0) {
                return Err("net.local loopback_ports must not contain port 0".to_owned());
            }
        }
        PluginCapability::SecretsInject { bindings } => {
            for binding in bindings {
                validate_secret_binding(binding)?;
            }
        }
        PluginCapability::StorageKv { quota_bytes }
            if *quota_bytes > MAX_STORAGE_KV_QUOTA_BYTES =>
        {
            return Err(format!(
                "storage.kv quota {quota_bytes} exceeds max {MAX_STORAGE_KV_QUOTA_BYTES}"
            ));
        }
        PluginCapability::CloudFiles { quota_bytes, .. }
            if *quota_bytes > MAX_CLOUD_FILES_QUOTA_BYTES =>
        {
            return Err(format!(
                "cloud.files quota {quota_bytes} exceeds max {MAX_CLOUD_FILES_QUOTA_BYTES}"
            ));
        }
        PluginCapability::RenderPixelSurface {
            max_width,
            max_height,
        } if *max_width == 0
            || *max_height == 0
            || *max_width > MAX_PIXEL_SURFACE_DIM
            || *max_height > MAX_PIXEL_SURFACE_DIM =>
        {
            return Err(format!(
                "pixel_surface dimensions must be in 1..={MAX_PIXEL_SURFACE_DIM}"
            ));
        }
        PluginCapability::RenderWgslShader { max_fps }
            if *max_fps == 0 || *max_fps > MAX_WGSL_FPS =>
        {
            return Err(format!("wgsl_shader max_fps must be in 1..={MAX_WGSL_FPS}"));
        }
        PluginCapability::CanvasTool { tool_ids } | PluginCapability::McpTools { tool_ids } => {
            for id in tool_ids {
                validate_identifier(id, MAX_PLUGIN_TYPE_BYTES)?;
            }
        }
        PluginCapability::FsUserPicker { allowed_extensions } => {
            if allowed_extensions.is_empty() || allowed_extensions.len() > MAX_DECL_EXTENSIONS {
                return Err(format!(
                    "fs.user_picker allowed_extensions count must be in 1..={MAX_DECL_EXTENSIONS}"
                ));
            }
            for ext in allowed_extensions {
                validate_extension_slug(ext)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_secret_binding(binding: &SecretSlotBinding) -> Result<(), String> {
    validate_identifier(&binding.slot_id, MAX_PLUGIN_TYPE_BYTES)?;
    validate_https_domain(&binding.domain)?;
    let header_name = binding.header_name.as_str();
    let valid_name = !header_name.is_empty()
        && header_name
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b':' | b' ' | b'\t'));
    if !valid_name {
        return Err(
            "secret binding header_name must be non-empty ASCII token chars without ':' or whitespace"
                .to_owned(),
        );
    }
    let lower = header_name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "host"
            | "cookie"
            | "proxy-authorization"
            | "content-length"
            | "transfer-encoding"
            | "connection"
            | "te"
            | "trailer"
            | "upgrade"
    ) {
        return Err(format!(
            "secret binding header_name '{header_name}' is forbidden"
        ));
    }
    if binding.header_prefix.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err("secret binding header_prefix must not contain control characters".to_owned());
    }
    Ok(())
}

fn validate_https_domain(domain: &str) -> Result<(), String> {
    if domain.is_empty()
        || domain.contains("://")
        || domain.contains('/')
        || domain.contains('*')
        || domain.chars().any(char::is_whitespace)
        || !domain.contains('.')
    {
        return Err(format!("invalid exact HTTPS domain '{domain}'"));
    }
    Ok(())
}

fn validate_extension_slug(ext: &str) -> Result<(), String> {
    let ok = !ext.is_empty()
        && ext.len() <= MAX_DECL_EXT_BYTES
        && ext
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if !ok {
        return Err(format!(
            "invalid extension '{ext}' (lowercase ASCII alphanumeric 1..={MAX_DECL_EXT_BYTES})"
        ));
    }
    Ok(())
}
