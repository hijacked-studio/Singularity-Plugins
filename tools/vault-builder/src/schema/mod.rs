mod capability;
mod manifest_check;
mod manifest_schema;
mod manifest_surfaces;
mod registry;
mod wire;

#[cfg(test)]
pub(crate) use capability::PluginCapability;
pub(crate) use capability::{extract_capability_previews, extract_surface_flags};
pub(crate) use manifest_check::validate_manifest;

pub(crate) use registry::{
    BuildKind, KeysFile, PluginManifest, PluginRegistryFile, RegistryRelease, RevocationsFile,
    SignatureEnvelope, VerifiedPackageInfo,
};
pub(crate) use wire::{
    VaultCapabilityPreview, VaultIndex, VaultIndexSignature, VaultPluginEntry, VaultReleaseEntry,
    VaultSurfaceFlags,
};
#[cfg(test)]
pub(crate) use wire::{VaultRevocation, VaultRevocationSeverity};

pub(crate) const VAULT_INDEX_SCHEMA_VERSION: u32 = 1;
pub(crate) const VAULT_SIG_VERSION: u32 = 1;
pub(crate) const VAULT_ID: &str = "com.singularity.official-vault";
pub(crate) const VAULT_NAME: &str = "Singularity Official Plugin Vault";
pub(crate) const MAX_VAULT_SIG_BYTES: usize = 4_096;
pub(crate) const MAX_VAULT_INDEX_BYTES: usize = 2 * 1024 * 1024;
pub(crate) const MAX_VAULT_PLUGINS: usize = 512;
pub(crate) const MAX_VAULT_RELEASES_PER_PLUGIN: usize = 16;
pub(crate) const MAX_VAULT_REVOCATIONS: usize = 256;
pub(crate) const MAX_VAULT_ICON_BYTES: usize = 32 * 1024;
pub(crate) const MAX_VAULT_CATEGORIES: usize = 3;
pub(crate) const MAX_VAULT_TAGS: usize = 8;
pub(crate) const MAX_VAULT_CHANGELOG_BYTES: usize = 4_096;
pub(crate) const MAX_VAULT_CAPABILITY_PREVIEWS: usize = 24;
pub(crate) const MAX_VAULT_CAPABILITY_KEY_BYTES: usize = 64;
pub(crate) const MAX_VAULT_CAPABILITY_SUMMARY_BYTES: usize = 256;
pub(crate) const MAX_VAULT_REVOCATION_REASON_BYTES: usize = 512;
pub(crate) const MAX_VAULT_TEXT_FIELD_BYTES: usize = 4_096;
pub(crate) const MAX_PLUGIN_ID_BYTES: usize = 128;

pub(crate) const MAX_ARCHIVE_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const MAX_ARCHIVE_ENTRIES: usize = 128;
pub(crate) const MAX_MANIFEST_BYTES: usize = 64 * 1024;
pub(crate) const MAX_WASM_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_ASSET_BYTES: usize = 512 * 1024;
pub(crate) const MAX_TOTAL_EXTRACTED_BYTES: usize = 16 * 1024 * 1024;
