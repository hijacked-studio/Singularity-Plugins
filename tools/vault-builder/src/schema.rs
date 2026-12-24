use serde::{Deserialize, Serialize};

pub const VAULT_INDEX_SCHEMA_VERSION: u32 = 1;
pub const VAULT_SIG_VERSION: u32 = 1;
pub const VAULT_ID: &str = "com.singularity.official-vault";
pub const VAULT_NAME: &str = "Singularity Official Plugin Vault";
pub const MAX_VAULT_SIG_BYTES: usize = 4_096;
pub const MAX_VAULT_INDEX_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_VAULT_PLUGINS: usize = 512;
pub const MAX_VAULT_RELEASES_PER_PLUGIN: usize = 16;
pub const MAX_VAULT_REVOCATIONS: usize = 256;
pub const MAX_VAULT_ICON_BYTES: usize = 32 * 1024;
pub const MAX_VAULT_CATEGORIES: usize = 3;
pub const MAX_VAULT_TAGS: usize = 8;
pub const MAX_VAULT_CHANGELOG_BYTES: usize = 4_096;
pub const MAX_VAULT_CAPABILITY_PREVIEWS: usize = 24;
pub const MAX_VAULT_TEXT_FIELD_BYTES: usize = 4_096;
pub const MAX_PLUGIN_ID_BYTES: usize = 128;

pub const MAX_ARCHIVE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_ARCHIVE_ENTRIES: usize = 128;
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;
pub const MAX_WASM_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ASSET_BYTES: usize = 512 * 1024;
pub const MAX_TOTAL_EXTRACTED_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PluginApiVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultIndexSignature {
    pub version: u32,
    pub algorithm: String,
    pub key_id: String,
    pub public_key: String,
    pub sequence: u64,
    pub generated_at_unix: u64,
    pub expires_at_unix: u64,
    pub index_sha256: String,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultIndex {
    pub schema_version: u32,
    pub vault_id: String,
    pub vault_name: String,
    pub sequence: u64,
    pub generated_at_unix: u64,
    pub plugins: Vec<VaultPluginEntry>,
    #[serde(default)]
    pub revoked: Vec<VaultRevocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultAuthor {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultTrustTier {
    Official,
    VerifiedCommunity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultCategory {
    Productivity,
    CanvasElements,
    HudPanels,
    Ai,
    Notes,
    Charts,
    Shaders,
    Tools,
    ImportExport,
    Mcp,
    Utilities,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultPlatform {
    Desktop,
    Web,
    Android,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSurfaceFlags {
    #[serde(default)]
    pub elements: u16,
    #[serde(default)]
    pub hud_panels: u16,
    #[serde(default)]
    pub canvas_tools: u16,
    #[serde(default)]
    pub importers: u16,
    #[serde(default)]
    pub exporters: u16,
    #[serde(default)]
    pub url_unfurlers: u16,
    #[serde(default)]
    pub mcp_tools: u16,
    #[serde(default)]
    pub actions: u16,
    #[serde(default)]
    pub script_based: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultCapabilityPreview {
    pub key: String,
    pub risk: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultReleaseEntry {
    pub version: String,
    pub api_version: PluginApiVersion,
    pub published_at_unix: u64,
    #[serde(default)]
    pub changelog: String,
    pub archive_path: String,
    pub archive_bytes: u64,
    pub archive_sha256: String,
    pub package_digest: String,
    pub signer_key_id: String,
    pub platforms: Vec<VaultPlatform>,
    #[serde(default)]
    pub capabilities: Vec<VaultCapabilityPreview>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultPluginEntry {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub author: VaultAuthor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub license: String,
    pub trust_tier: VaultTrustTier,
    #[serde(default)]
    pub categories: Vec<VaultCategory>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_path: Option<String>,
    #[serde(default)]
    pub surfaces: VaultSurfaceFlags,
    #[serde(default)]
    pub featured: bool,
    pub releases: Vec<VaultReleaseEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultRevocationSeverity {
    Warning,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultRevocation {
    pub plugin_id: String,
    pub version: String,
    pub severity: VaultRevocationSeverity,
    pub reason: String,
    pub revoked_at_unix: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeysFile {
    #[serde(default)]
    pub keys: Vec<KeyEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeyEntry {
    pub role: String,
    pub key_id: String,
    pub public_key: String,
    pub status: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RevocationsFile {
    #[serde(default)]
    pub revoked: Vec<VaultRevocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildKind {
    RustWasm,
    JsScript,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegistryRelease {
    pub version: String,
    pub published_at_unix: u64,
    #[serde(default)]
    pub changelog: String,
    pub source_repo: String,
    pub source_commit: String,
    #[serde(default)]
    pub source_subdir: String,
    pub build_kind: BuildKind,
    pub platforms: Vec<VaultPlatform>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PluginRegistryFile {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub license: String,
    pub trust_tier: VaultTrustTier,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub categories: Vec<VaultCategory>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    pub author: VaultAuthor,
    pub releases: Vec<RegistryRelease>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardReadScope {
    Selection,
    CurrentBoard,
    Workspace,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SecretSlotBinding {
    pub domain: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "capability", rename_all = "snake_case")]
pub enum PluginCapability {
    BoardRead {
        scope: BoardReadScope,
    },
    BoardWrite,
    HudPanel {
        max_panels: u8,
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
}

impl PluginCapability {
    pub const fn canonical_key(&self) -> &'static str {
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
        }
    }

    pub const fn risk_label(&self) -> &'static str {
        match self {
            Self::HudPanel { .. }
            | Self::StorageKv { .. }
            | Self::BoardRead {
                scope: BoardReadScope::Selection,
            }
            | Self::RenderPixelSurface { .. } => "Low",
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

    pub fn describe(&self) -> String {
        match self {
            Self::BoardRead { scope } => match scope {
                BoardReadScope::Selection => "Read selected canvas elements".to_owned(),
                BoardReadScope::CurrentBoard => "Read current board contents".to_owned(),
                BoardReadScope::Workspace => "Read workspace metadata & boards".to_owned(),
            },
            Self::BoardWrite => "Create/modify board elements (atomic Undo)".to_owned(),
            Self::HudPanel { max_panels } => {
                format!("Register up to {max_panels} floating HUD panel(s)")
            }
            Self::CanvasTool { tool_ids } => format!("Add canvas tool(s): {}", tool_ids.join(", ")),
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
            Self::McpTools { tool_ids } => format!("Register MCP tool(s): {}", tool_ids.join(", ")),
            Self::Clipboard { read, write } => match (*read, *write) {
                (true, true) => "Read & write clipboard".to_owned(),
                (true, false) => "Read clipboard".to_owned(),
                (false, true) => "Write clipboard".to_owned(),
                (false, false) => "No clipboard access".to_owned(),
            },
            Self::FsUserPicker { allowed_extensions } => {
                format!("Open user-picked files: {}", allowed_extensions.join(", "))
            }
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub version: String,
    pub api_version: PluginApiVersion,
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
    #[serde(default)]
    pub elements: Vec<toml::Value>,
    #[serde(default)]
    pub hud_panels: Vec<toml::Value>,
    #[serde(default)]
    pub canvas_tools: Vec<toml::Value>,
    #[serde(default)]
    pub importers: Vec<toml::Value>,
    #[serde(default)]
    pub exporters: Vec<toml::Value>,
    #[serde(default)]
    pub url_unfurlers: Vec<toml::Value>,
    #[serde(default)]
    pub mcp_tools: Vec<toml::Value>,
    #[serde(default)]
    pub actions: Vec<toml::Value>,
    #[serde(default)]
    pub script_entry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureEnvelope {
    pub version: u32,
    pub algorithm: String,
    pub key_id: String,
    pub public_key: String,
    pub package_digest: String,
    pub signature: String,
}

#[derive(Debug, Clone)]
pub struct VerifiedPackageInfo {
    pub manifest: PluginManifest,
    pub package_digest_hex: String,
    pub archive_sha256_hex: String,
    pub archive_bytes: u64,
    pub signer_key_id: Option<String>,
    pub signer_trusted: bool,
}
