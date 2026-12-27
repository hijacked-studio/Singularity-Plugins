use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BoardReadScope {
    Selection,
    CurrentBoard,
    Workspace,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct SecretSlotBinding {
    pub(crate) slot_id: String,
    pub(crate) domain: String,
    pub(crate) header_name: String,
    pub(crate) header_prefix: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "capability", rename_all = "snake_case")]
pub(crate) enum PluginCapability {
    BoardRead {
        scope: BoardReadScope,
    },
    BoardWrite,
    HudPanel {
        max_panels: u8,
        #[serde(default)]
        default_shortcut: Option<String>,
    },
    CanvasTool {
        tool_ids: Vec<String>,
    },
    NetHttp {
        allowed_domains: Vec<String>,
    },
    NetLocal {
        loopback_ports: Vec<u16>,
    },
    SecretsInject {
        bindings: Vec<SecretSlotBinding>,
    },
    StorageKv {
        quota_bytes: u64,
    },
    CloudFiles {
        quota_bytes: u64,
        #[serde(default)]
        allowed_extensions: Vec<String>,
    },
    RenderPixelSurface {
        max_width: u32,
        max_height: u32,
    },
    RenderWgslShader {
        max_fps: u32,
    },
    McpTools {
        tool_ids: Vec<String>,
    },
    Clipboard {
        read: bool,
        write: bool,
    },
    FsUserPicker {
        allowed_extensions: Vec<String>,
    },
    BlobStorage {
        quota_bytes: u64,
    },
    AudioOutput,
}

impl PluginCapability {
    pub(crate) const fn canonical_key(&self) -> &'static str {
        match self {
            Self::BoardRead { .. } => "board.read",
            Self::BoardWrite => "board.write",
            Self::HudPanel { .. } => "hud.panel",
            Self::CanvasTool { .. } => "canvas.tool",
            Self::NetHttp { .. } => "net.http",
            Self::NetLocal { .. } => "net.local",
            Self::SecretsInject { .. } => "secrets.inject",
            Self::StorageKv { .. } => "storage.kv",
            Self::CloudFiles { .. } => "cloud.files",
            Self::RenderPixelSurface { .. } => "render.pixel_surface",
            Self::RenderWgslShader { .. } => "render.wgsl_shader",
            Self::McpTools { .. } => "mcp.tools",
            Self::Clipboard { .. } => "clipboard",
            Self::FsUserPicker { .. } => "fs.user_picker",
            Self::BlobStorage { .. } => "blob.storage",
            Self::AudioOutput => "audio.output",
        }
    }

    pub(crate) const fn risk_label(&self) -> &'static str {
        match self {
            Self::HudPanel { .. }
            | Self::StorageKv { .. }
            | Self::BoardRead {
                scope: BoardReadScope::Selection,
            }
            | Self::RenderPixelSurface { .. }
            | Self::BlobStorage { .. }
            | Self::AudioOutput => "Low",
            Self::BoardRead { .. }
            | Self::BoardWrite
            | Self::CanvasTool { .. }
            | Self::CloudFiles { .. }
            | Self::McpTools { .. }
            | Self::Clipboard { .. }
            | Self::FsUserPicker { .. } => "Medium",
            Self::NetHttp { .. }
            | Self::NetLocal { .. }
            | Self::SecretsInject { .. }
            | Self::RenderWgslShader { .. } => "High",
        }
    }

    pub(crate) fn describe(&self) -> String {
        match self {
            Self::BoardRead { scope } => match scope {
                BoardReadScope::Selection => "Read selected canvas elements".to_owned(),
                BoardReadScope::CurrentBoard => "Read current board contents".to_owned(),
                BoardReadScope::Workspace => "Read workspace metadata & boards".to_owned(),
            },
            Self::BoardWrite => "Create/modify board elements (atomic Undo)".to_owned(),
            Self::HudPanel { max_panels, .. } => {
                format!("Register up to {max_panels} floating HUD panel(s)")
            }
            Self::CanvasTool { tool_ids } => {
                format!("Add canvas tool(s): {}", tool_ids.join(", "))
            }
            Self::NetHttp { allowed_domains } => {
                format!("HTTPS access to: {}", allowed_domains.join(", "))
            }
            Self::NetLocal { loopback_ports } => {
                let ports: Vec<String> = loopback_ports.iter().map(u16::to_string).collect();
                format!("Local loopback HTTP port(s): {}", ports.join(", "))
            }
            Self::SecretsInject { bindings } => {
                let names: Vec<&str> = bindings.iter().map(|b| b.domain.as_str()).collect();
                format!("Blind API key injection for: {}", names.join(", "))
            }
            Self::StorageKv { quota_bytes } => {
                format!(
                    "Isolated local KV storage ({:.1} MiB quota)",
                    (*quota_bytes as f64) / (1024.0 * 1024.0)
                )
            }
            Self::CloudFiles {
                quota_bytes,
                allowed_extensions,
            } => {
                let mib = (*quota_bytes as f64) / (1024.0 * 1024.0);
                if allowed_extensions.is_empty() {
                    format!("Scoped Drive folder ({mib:.1} MiB quota)")
                } else {
                    format!(
                        "Scoped Drive folder ({mib:.1} MiB, .{})",
                        allowed_extensions.join(", .")
                    )
                }
            }
            Self::RenderPixelSurface {
                max_width,
                max_height,
            } => format!("Pixel surface up to {max_width}x{max_height}"),
            Self::RenderWgslShader { max_fps } => format!("Custom WGSL shader (<= {max_fps} FPS)"),
            Self::McpTools { tool_ids } => {
                format!("Register MCP tool(s): {}", tool_ids.join(", "))
            }
            Self::Clipboard { read, write } => match (*read, *write) {
                (true, true) => "Read & write clipboard".to_owned(),
                (true, false) => "Read clipboard".to_owned(),
                (false, true) => "Write clipboard".to_owned(),
                (false, false) => "No clipboard access".to_owned(),
            },
            Self::FsUserPicker { allowed_extensions } => {
                format!("Open user-picked files: {}", allowed_extensions.join(", "))
            }
            Self::BlobStorage { quota_bytes } => {
                format!(
                    "Isolated binary blob storage ({:.1} MiB quota)",
                    (*quota_bytes as f64) / (1024.0 * 1024.0)
                )
            }
            Self::AudioOutput => "Play polyphonic HUD audio via shared host mixer".to_owned(),
        }
    }
}

pub(crate) fn extract_surface_flags(m: &super::PluginManifest) -> super::VaultSurfaceFlags {
    super::VaultSurfaceFlags {
        elements: m.elements.len() as u16,
        hud_panels: m.hud_panels.len() as u16,
        canvas_tools: m.canvas_tools.len() as u16,
        importers: m.importers.len() as u16,
        exporters: m.exporters.len() as u16,
        url_unfurlers: m.url_unfurlers.len() as u16,
        mcp_tools: m.mcp_tools.len() as u16,
        actions: m.actions.len() as u16,
        script_based: m.script_entry.is_some(),
    }
}

pub(crate) fn extract_capability_previews(
    m: &super::PluginManifest,
) -> Vec<super::VaultCapabilityPreview> {
    m.capabilities
        .iter()
        .take(super::MAX_VAULT_CAPABILITY_PREVIEWS)
        .map(|cap| super::VaultCapabilityPreview {
            key: cap.canonical_key().to_owned(),
            risk: cap.risk_label().to_owned(),
            summary: truncate_utf8_with_ellipsis(
                &cap.describe(),
                super::MAX_VAULT_CAPABILITY_SUMMARY_BYTES,
            ),
        })
        .collect()
}

pub(crate) fn truncate_utf8_with_ellipsis(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    const ELLIPSIS: &str = "...";
    if max_bytes <= ELLIPSIS.len() {
        let mut end = max_bytes;
        // BOUNDED: end decrements toward 0 until hitting a valid UTF-8 boundary
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        return s.get(..end).unwrap_or("").to_owned();
    }
    let mut end = max_bytes - ELLIPSIS.len();
    // BOUNDED: end decrements toward 0 until hitting a valid UTF-8 boundary
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = String::with_capacity(end + ELLIPSIS.len());
    out.push_str(s.get(..end).unwrap_or(""));
    out.push_str(ELLIPSIS);
    out
}
