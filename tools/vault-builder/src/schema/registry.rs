use serde::{Deserialize, Serialize};

use super::capability::PluginCapability;
use super::wire::{
    PluginApiVersion, VaultAuthor, VaultCategory, VaultPlatform, VaultRevocation, VaultTrustTier,
};

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct KeysFile {
    #[serde(default)]
    pub(crate) keys: Vec<KeyEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct KeyEntry {
    pub(crate) role: String,
    pub(crate) key_id: String,
    pub(crate) public_key: String,
    pub(crate) status: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RevocationsFile {
    #[serde(default)]
    pub(crate) revoked: Vec<VaultRevocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BuildKind {
    RustWasm,
    JsScript,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RegistryRelease {
    pub(crate) version: String,
    pub(crate) published_at_unix: u64,
    #[serde(default)]
    pub(crate) changelog: String,
    pub(crate) source_repo: String,
    pub(crate) source_commit: String,
    #[serde(default)]
    pub(crate) source_subdir: String,
    pub(crate) build_kind: BuildKind,
    pub(crate) platforms: Vec<VaultPlatform>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct PluginRegistryFile {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) tagline: String,
    pub(crate) description: String,
    pub(crate) license: String,
    pub(crate) trust_tier: VaultTrustTier,
    #[serde(default)]
    pub(crate) featured: bool,
    #[serde(default)]
    pub(crate) categories: Vec<VaultCategory>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
    #[serde(default)]
    pub(crate) icon: Option<String>,
    #[serde(default)]
    pub(crate) repository: Option<String>,
    #[serde(default)]
    pub(crate) homepage: Option<String>,
    pub(crate) author: VaultAuthor,
    pub(crate) releases: Vec<RegistryRelease>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct PluginManifest {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) description: String,
    pub(crate) api_version: PluginApiVersion,
    #[serde(default)]
    pub(crate) capabilities: Vec<PluginCapability>,
    #[serde(default)]
    pub(crate) elements: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) hud_panels: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) canvas_tools: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) importers: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) exporters: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) url_unfurlers: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) mcp_tools: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) actions: Vec<toml::Value>,
    #[serde(default)]
    pub(crate) script_entry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SignatureEnvelope {
    pub(crate) version: u32,
    pub(crate) algorithm: String,
    pub(crate) key_id: String,
    pub(crate) public_key: String,
    pub(crate) package_digest: String,
    pub(crate) signature: String,
}

#[derive(Debug, Clone)]
pub(crate) struct VerifiedPackageInfo {
    pub(crate) manifest: PluginManifest,
    pub(crate) package_digest_hex: String,
    pub(crate) archive_sha256_hex: String,
    pub(crate) archive_bytes: u64,
    pub(crate) signer_key_id: Option<String>,
    pub(crate) signer_trusted: bool,
}
