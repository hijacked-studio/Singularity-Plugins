use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) struct PluginApiVersion {
    pub(crate) major: u16,
    pub(crate) minor: u16,
    pub(crate) patch: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultIndexSignature {
    pub(crate) version: u32,
    pub(crate) algorithm: String,
    pub(crate) key_id: String,
    pub(crate) public_key: String,
    pub(crate) sequence: u64,
    pub(crate) generated_at_unix: u64,
    pub(crate) expires_at_unix: u64,
    pub(crate) index_sha256: String,
    pub(crate) signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultIndex {
    pub(crate) schema_version: u32,
    pub(crate) vault_id: String,
    pub(crate) vault_name: String,
    pub(crate) sequence: u64,
    pub(crate) generated_at_unix: u64,
    pub(crate) plugins: Vec<VaultPluginEntry>,
    #[serde(default)]
    pub(crate) revoked: Vec<VaultRevocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultAuthor {
    pub(crate) name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) github: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VaultTrustTier {
    Official,
    VerifiedCommunity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VaultCategory {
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
pub(crate) enum VaultPlatform {
    Desktop,
    Web,
    Android,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultSurfaceFlags {
    #[serde(default)]
    pub(crate) elements: u16,
    #[serde(default)]
    pub(crate) hud_panels: u16,
    #[serde(default)]
    pub(crate) canvas_tools: u16,
    #[serde(default)]
    pub(crate) importers: u16,
    #[serde(default)]
    pub(crate) exporters: u16,
    #[serde(default)]
    pub(crate) url_unfurlers: u16,
    #[serde(default)]
    pub(crate) mcp_tools: u16,
    #[serde(default)]
    pub(crate) actions: u16,
    #[serde(default)]
    pub(crate) script_based: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultCapabilityPreview {
    pub(crate) key: String,
    pub(crate) risk: String,
    pub(crate) summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultReleaseEntry {
    pub(crate) version: String,
    pub(crate) api_version: PluginApiVersion,
    pub(crate) published_at_unix: u64,
    #[serde(default)]
    pub(crate) changelog: String,
    pub(crate) archive_path: String,
    pub(crate) archive_bytes: u64,
    pub(crate) archive_sha256: String,
    pub(crate) package_digest: String,
    pub(crate) signer_key_id: String,
    pub(crate) platforms: Vec<VaultPlatform>,
    #[serde(default)]
    pub(crate) capabilities: Vec<VaultCapabilityPreview>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultPluginEntry {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) tagline: String,
    pub(crate) description: String,
    pub(crate) author: VaultAuthor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) homepage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) repository: Option<String>,
    pub(crate) license: String,
    pub(crate) trust_tier: VaultTrustTier,
    #[serde(default)]
    pub(crate) categories: Vec<VaultCategory>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) icon_path: Option<String>,
    #[serde(default)]
    pub(crate) surfaces: VaultSurfaceFlags,
    #[serde(default)]
    pub(crate) featured: bool,
    pub(crate) releases: Vec<VaultReleaseEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VaultRevocationSeverity {
    Warning,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VaultRevocation {
    pub(crate) plugin_id: String,
    pub(crate) version: String,
    pub(crate) severity: VaultRevocationSeverity,
    pub(crate) reason: String,
    pub(crate) revoked_at_unix: u64,
}
