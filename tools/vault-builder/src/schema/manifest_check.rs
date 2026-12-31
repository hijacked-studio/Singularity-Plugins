//! Manifest and capability validation enforcing parity with Singularity's `plugin-api` (`2.0.0`).

use std::collections::BTreeSet;
use std::net::IpAddr;

use crate::semver_range::is_valid_semver;
use crate::validate::validate_identifier;

use super::MAX_PLUGIN_ID_BYTES;
use super::capability::{PluginCapability, SecretSlotBinding};
use super::registry::PluginManifest;

const MAX_PLUGIN_TYPE_BYTES: usize = 64;
const MAX_DECL_DESCRIPTION_BYTES: usize = 512;
const MAX_STORAGE_KV_QUOTA_BYTES: u64 = 128 * 1024 * 1024;
const MAX_CLOUD_FILES_QUOTA_BYTES: u64 = 512 * 1024 * 1024;
const MAX_BLOB_STORAGE_QUOTA_BYTES: u64 = 64 * 1024 * 1024;
const MAX_HUD_HERO_PIXEL_SURFACE_DIM: u32 = 2048;
const MAX_WGSL_FPS: u32 = 60;
const MAX_DECL_DOMAINS: usize = 16;
const MAX_DECL_EXTENSIONS: usize = 16;
const MAX_DECL_EXT_BYTES: usize = 16;
const API_MAJOR: u16 = 2;
const API_MINOR: u16 = 0;

pub(crate) fn validate_manifest(m: &PluginManifest) -> Result<(), String> {
    validate_identifier(&m.id, MAX_PLUGIN_ID_BYTES)?;
    if m.name.trim().is_empty() {
        return Err("plugin name must not be empty".to_owned());
    }
    if m.description.trim().is_empty() {
        return Err("plugin description must not be empty".to_owned());
    }
    if m.description.len() > MAX_DECL_DESCRIPTION_BYTES {
        return Err(format!(
            "plugin description length {} exceeds {MAX_DECL_DESCRIPTION_BYTES} bytes",
            m.description.len()
        ));
    }
    if m.version.trim().is_empty() || !is_valid_semver(&m.version) {
        return Err(format!("invalid plugin version '{}'", m.version));
    }
    if m.api_version.major != API_MAJOR || m.api_version.minor != API_MINOR {
        return Err(format!(
            "incompatible api_version {}.{}.{} (supported: {API_MAJOR}.{API_MINOR})",
            m.api_version.major, m.api_version.minor, m.api_version.patch
        ));
    }
    if let Some(script_path) = m.script_entry.as_deref() {
        validate_script_entry(script_path)?;
    }
    let mut seen_caps = BTreeSet::new();
    for cap in &m.capabilities {
        if !seen_caps.insert(cap.canonical_key()) {
            return Err(format!("duplicate capability '{}'", cap.canonical_key()));
        }
        validate_capability(cap)?;
    }
    super::manifest_surfaces::validate_surfaces(m)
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
        PluginCapability::HudPanel {
            max_panels,
            default_shortcut,
        } => validate_hud_panel_cap(*max_panels, default_shortcut.as_deref()),
        PluginCapability::NetHttp { allowed_domains } => validate_net_http_cap(allowed_domains),
        PluginCapability::NetLocal { loopback_ports } => {
            if loopback_ports.len() > 16 || loopback_ports.contains(&0) {
                return Err("net.local loopback_ports must have <= 16 non-zero ports".to_owned());
            }
            Ok(())
        }
        PluginCapability::SecretsInject { bindings } => validate_secrets_cap(bindings),
        PluginCapability::StorageKv { quota_bytes }
            if *quota_bytes > MAX_STORAGE_KV_QUOTA_BYTES =>
        {
            Err(format!(
                "storage.kv quota {quota_bytes} exceeds max {MAX_STORAGE_KV_QUOTA_BYTES}"
            ))
        }
        PluginCapability::CloudFiles {
            quota_bytes,
            allowed_extensions,
        } => validate_cloud_files_cap(*quota_bytes, allowed_extensions),
        PluginCapability::RenderPixelSurface {
            max_width,
            max_height,
        } if *max_width == 0
            || *max_height == 0
            || *max_width > MAX_HUD_HERO_PIXEL_SURFACE_DIM
            || *max_height > MAX_HUD_HERO_PIXEL_SURFACE_DIM =>
        {
            Err(format!(
                "pixel_surface dimensions must be in 1..={MAX_HUD_HERO_PIXEL_SURFACE_DIM}"
            ))
        }
        PluginCapability::BlobStorage { quota_bytes }
            if *quota_bytes == 0 || *quota_bytes > MAX_BLOB_STORAGE_QUOTA_BYTES =>
        {
            Err(format!(
                "blob.storage quota {quota_bytes} must be in 1..={MAX_BLOB_STORAGE_QUOTA_BYTES}"
            ))
        }
        PluginCapability::RenderWgslShader { max_fps }
            if *max_fps == 0 || *max_fps > MAX_WGSL_FPS =>
        {
            Err(format!("wgsl_shader max_fps must be in 1..={MAX_WGSL_FPS}"))
        }
        PluginCapability::CanvasTool { tool_ids } | PluginCapability::McpTools { tool_ids } => {
            for id in tool_ids {
                validate_identifier(id, MAX_PLUGIN_TYPE_BYTES)?;
            }
            Ok(())
        }
        PluginCapability::FsUserPicker { allowed_extensions } => {
            validate_fs_picker_cap(allowed_extensions)
        }
        _ => Ok(()),
    }
}

fn validate_hud_panel_cap(max_panels: u8, default_shortcut: Option<&str>) -> Result<(), String> {
    if max_panels == 0 || max_panels > 16 {
        return Err("hud.panel max_panels must be in 1..=16".to_owned());
    }
    if let Some(sc) = default_shortcut
        && (sc.trim().is_empty() || sc.len() > 64)
    {
        return Err("hud.panel default_shortcut must be 1..=64 bytes".to_owned());
    }
    Ok(())
}

fn validate_net_http_cap(allowed_domains: &[String]) -> Result<(), String> {
    if allowed_domains.len() > MAX_DECL_DOMAINS {
        return Err(format!(
            "net.http allowed_domains count {} exceeds max {MAX_DECL_DOMAINS}",
            allowed_domains.len()
        ));
    }
    for domain in allowed_domains {
        validate_https_domain(domain)?;
    }
    Ok(())
}

fn validate_secrets_cap(bindings: &[SecretSlotBinding]) -> Result<(), String> {
    if bindings.len() > 32 {
        return Err(format!(
            "secrets.inject bindings count {} exceeds max 32",
            bindings.len()
        ));
    }
    let mut seen_slots = BTreeSet::new();
    for binding in bindings {
        validate_identifier(&binding.slot_id, MAX_PLUGIN_TYPE_BYTES)?;
        if !seen_slots.insert(binding.slot_id.as_str()) {
            return Err(format!(
                "duplicate secrets.inject slot_id '{}'",
                binding.slot_id
            ));
        }
        validate_https_domain(&binding.domain)?;
        validate_secret_header_binding(&binding.header_name, &binding.header_prefix)?;
    }
    Ok(())
}

fn validate_cloud_files_cap(quota_bytes: u64, allowed_extensions: &[String]) -> Result<(), String> {
    if quota_bytes > MAX_CLOUD_FILES_QUOTA_BYTES {
        return Err(format!(
            "cloud.files quota {quota_bytes} exceeds max {MAX_CLOUD_FILES_QUOTA_BYTES}"
        ));
    }
    if allowed_extensions.len() > MAX_DECL_EXTENSIONS {
        return Err(format!(
            "cloud.files allowed_extensions count {} exceeds max {MAX_DECL_EXTENSIONS}",
            allowed_extensions.len()
        ));
    }
    for ext in allowed_extensions {
        validate_extension_slug(ext)?;
    }
    Ok(())
}

fn validate_fs_picker_cap(allowed_extensions: &[String]) -> Result<(), String> {
    if allowed_extensions.is_empty() || allowed_extensions.len() > MAX_DECL_EXTENSIONS {
        return Err(format!(
            "fs.user_picker allowed_extensions count must be in 1..={MAX_DECL_EXTENSIONS}"
        ));
    }
    for ext in allowed_extensions {
        validate_extension_slug(ext)?;
    }
    Ok(())
}

fn validate_secret_header_binding(header_name: &str, header_prefix: &str) -> Result<(), String> {
    let valid_name = !header_name.is_empty()
        && header_name.len() <= 128
        && header_name.bytes().all(is_http_tchar);
    if !valid_name {
        return Err("secret binding header_name must be valid RFC-9110 token chars".to_owned());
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
    if header_prefix.len() > 64 || header_prefix.bytes().any(|b| !(0x20..0x7f).contains(&b)) {
        return Err("secret binding header_prefix must be <= 64 printable ASCII bytes".to_owned());
    }
    Ok(())
}

fn is_http_tchar(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn validate_https_domain(domain: &str) -> Result<(), String> {
    let bad_chars = domain
        .bytes()
        .any(|b| !(b.is_ascii_alphanumeric() || b == b'.' || b == b'-'));
    let is_ip_literal = domain.parse::<IpAddr>().is_ok();
    let valid_labels = domain
        .split('.')
        .all(|l| !l.is_empty() && !l.starts_with('-') && !l.ends_with('-'));
    if domain.is_empty()
        || domain.len() > 253
        || bad_chars
        || is_ip_literal
        || !domain.contains('.')
        || !valid_labels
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
