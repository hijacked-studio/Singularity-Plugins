use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::checkout::{checkout_source, remove_dir_if_exists};
use crate::crypto::{sha256_hex, verify_vault_index_signature};
use crate::schema::{
    KeysFile, MAX_PLUGIN_ID_BYTES, MAX_VAULT_CAPABILITY_KEY_BYTES, MAX_VAULT_CAPABILITY_PREVIEWS,
    MAX_VAULT_CAPABILITY_SUMMARY_BYTES, MAX_VAULT_INDEX_BYTES, MAX_VAULT_PLUGINS,
    MAX_VAULT_REVOCATION_REASON_BYTES, MAX_VAULT_REVOCATIONS, VAULT_INDEX_SCHEMA_VERSION,
    VaultIndex, VaultPluginEntry, VaultReleaseEntry,
};
use crate::splugin::{build_and_pack_plugin, inspect_and_verify_splugin};
use crate::validate::{
    is_valid_semver_range, load_and_validate_registry, validate_identifier, validate_svg_icon,
};

pub(crate) fn verify_site(
    site_dir: &Path,
    keys_path: &Path,
    min_sequence: u64,
) -> Result<String, String> {
    let keys_raw = fs::read_to_string(keys_path).map_err(|e| format!("read keys.toml: {e}"))?;
    let keys: KeysFile = toml::from_str(&keys_raw).map_err(|e| format!("parse keys.toml: {e}"))?;
    let trusted: Vec<String> = keys
        .keys
        .iter()
        .filter(|k| matches!(k.status.as_str(), "active" | "standby"))
        .map(|k| k.public_key.to_ascii_lowercase())
        .collect();

    let sig_raw = fs::read(site_dir.join("index.sig.json"))
        .map_err(|e| format!("read index.sig.json: {e}"))?;
    let env = verify_vault_index_signature(&sig_raw, &trusted, min_sequence)?;

    let index_raw =
        fs::read(site_dir.join("index.json")).map_err(|e| format!("read index.json: {e}"))?;
    if index_raw.len() > MAX_VAULT_INDEX_BYTES {
        return Err("index.json exceeds 2 MiB".to_owned());
    }
    let actual_sha = sha256_hex(&index_raw);
    if !actual_sha.eq_ignore_ascii_case(&env.index_sha256) {
        return Err(format!(
            "index.json SHA-256 mismatch (expected {}, actual {actual_sha})",
            env.index_sha256
        ));
    }
    let index: VaultIndex =
        serde_json::from_slice(&index_raw).map_err(|e| format!("parse index.json: {e}"))?;
    if index.sequence != env.sequence {
        return Err("index.json sequence mismatch".to_owned());
    }
    validate_index_metadata(&index)?;
    let mut pkg_count = 0usize;
    for plugin in &index.plugins {
        pkg_count += verify_plugin_packages(site_dir, plugin, &trusted)?;
    }
    Ok(format!(
        "Verified Vault seq={} key_id={} plugins={} packages={}",
        env.sequence,
        env.key_id,
        index.plugins.len(),
        pkg_count
    ))
}

fn validate_index_metadata(index: &VaultIndex) -> Result<(), String> {
    if index.schema_version != VAULT_INDEX_SCHEMA_VERSION {
        return Err(format!(
            "unsupported vault schema_version {} (expected {VAULT_INDEX_SCHEMA_VERSION})",
            index.schema_version
        ));
    }
    if index.plugins.len() > MAX_VAULT_PLUGINS {
        return Err(format!(
            "plugin count {} exceeds {MAX_VAULT_PLUGINS}",
            index.plugins.len()
        ));
    }
    let mut seen_ids = BTreeSet::new();
    for plugin in &index.plugins {
        if !seen_ids.insert(plugin.id.as_str()) {
            return Err(format!("duplicate plugin id '{}' in index.json", plugin.id));
        }
    }
    if index.revoked.len() > MAX_VAULT_REVOCATIONS {
        return Err(format!(
            "revocation count {} exceeds {MAX_VAULT_REVOCATIONS}",
            index.revoked.len()
        ));
    }
    for rev in &index.revoked {
        validate_identifier(&rev.plugin_id, MAX_PLUGIN_ID_BYTES)?;
        if !is_valid_semver_range(&rev.version) {
            return Err(format!(
                "invalid revocation version range '{}' for '{}'",
                rev.version, rev.plugin_id
            ));
        }
        if rev.reason.trim().is_empty() || rev.reason.len() > MAX_VAULT_REVOCATION_REASON_BYTES {
            return Err(format!(
                "revocation.reason for '{}' must be 1..={MAX_VAULT_REVOCATION_REASON_BYTES} bytes",
                rev.plugin_id
            ));
        }
    }
    Ok(())
}

fn validate_release_metadata(plugin_id: &str, rel: &VaultReleaseEntry) -> Result<(), String> {
    let expected_path = format!("packages/{plugin_id}/{}.splugin", rel.version);
    if rel.archive_path != expected_path {
        return Err(format!(
            "archive_path '{}' must equal '{expected_path}'",
            rel.archive_path
        ));
    }
    if rel.platforms.is_empty() {
        return Err(format!(
            "release '{plugin_id}@{}' must declare at least one platform",
            rel.version
        ));
    }
    if rel.capabilities.len() > MAX_VAULT_CAPABILITY_PREVIEWS {
        return Err(format!(
            "release '{plugin_id}@{}' capability preview count exceeds {MAX_VAULT_CAPABILITY_PREVIEWS}",
            rel.version
        ));
    }
    for cap in &rel.capabilities {
        if cap.key.trim().is_empty() || cap.key.len() > MAX_VAULT_CAPABILITY_KEY_BYTES {
            return Err(format!(
                "capability key for '{plugin_id}@{}' must be 1..={MAX_VAULT_CAPABILITY_KEY_BYTES} bytes",
                rel.version
            ));
        }
        if cap.summary.trim().is_empty() || cap.summary.len() > MAX_VAULT_CAPABILITY_SUMMARY_BYTES {
            return Err(format!(
                "capability summary for '{plugin_id}@{}' must be 1..={MAX_VAULT_CAPABILITY_SUMMARY_BYTES} bytes",
                rel.version
            ));
        }
        if !matches!(cap.risk.as_str(), "Low" | "Medium" | "High") {
            return Err(format!(
                "invalid capability risk '{}' (expected Low/Medium/High)",
                cap.risk
            ));
        }
    }
    Ok(())
}

fn verify_plugin_packages(
    site_dir: &Path,
    plugin: &VaultPluginEntry,
    trusted: &[String],
) -> Result<usize, String> {
    if let Some(icon_rel) = plugin.icon_path.as_deref() {
        let icon_bytes = fs::read(site_dir.join(icon_rel))
            .map_err(|e| format!("read icon '{icon_rel}': {e}"))?;
        validate_svg_icon(&icon_bytes, icon_rel)?;
    }
    let mut count = 0usize;
    for rel in &plugin.releases {
        validate_release_metadata(&plugin.id, rel)?;
        let bytes = fs::read(site_dir.join(&rel.archive_path))
            .map_err(|e| format!("read '{}': {e}", rel.archive_path))?;
        if bytes.len() as u64 != rel.archive_bytes {
            return Err(format!("archive_bytes mismatch for '{}'", rel.archive_path));
        }
        let info = inspect_and_verify_splugin(&bytes, trusted)?;
        if !info.signer_trusted {
            return Err(format!("untrusted signature on '{}'", rel.archive_path));
        }
        if info.archive_sha256_hex != rel.archive_sha256
            || info.package_digest_hex != rel.package_digest
            || info.signer_key_id.as_deref() != Some(rel.signer_key_id.as_str())
            || info.manifest.id != plugin.id
            || info.manifest.version != rel.version
        {
            return Err(format!("metadata mismatch on '{}'", rel.archive_path));
        }
        count += 1;
    }
    Ok(count)
}

pub(crate) fn pr_audit(
    registry_dir: &Path,
    out_md: &Path,
    work_dir: &Path,
) -> Result<String, String> {
    let reg = load_and_validate_registry(registry_dir)?;
    let repo_root = registry_dir.parent().unwrap_or(registry_dir);
    remove_dir_if_exists(work_dir)?;
    fs::create_dir_all(work_dir).map_err(|e| format!("create work dir: {e}"))?;
    let mut md = String::from("## Singularity Plugin Vault — PR Validation Audit\n\n");
    md.push_str("| Plugin | Version | API | Size | SHA-256 | Capabilities |\n");
    md.push_str("| :--- | :--- | :--- | ---: | :--- | :--- |\n");
    if reg.plugins.is_empty() {
        md.push_str("| _No plugins registered yet._ | — | — | — | — | — |\n");
    }
    let mut readiness_rows = Vec::new();
    for entry in &reg.plugins {
        for rel in &entry.releases {
            let src = checkout_source(repo_root, rel, work_dir)?;
            let (manifest, archive) =
                build_and_pack_plugin(&src, rel.build_kind, None, &crate::dev_mode::DevMode::Off)?;
            let info = inspect_and_verify_splugin(&archive, &[])?;
            if manifest.id != entry.id
                || manifest.version != rel.version
                || info.manifest.id != entry.id
                || info.manifest.version != rel.version
            {
                return Err(format!(
                    "manifest mismatch: expected {}@{}, got {}@{}",
                    entry.id, rel.version, manifest.id, manifest.version
                ));
            }
            let sha = sha256_hex(&archive);
            let sha_short = sha.get(..16).unwrap_or(&sha);
            let caps = if manifest.capabilities.is_empty() {
                "None (zero permissions)".to_owned()
            } else {
                manifest
                    .capabilities
                    .iter()
                    .map(|c| format!("`{}` ({})", c.canonical_key(), c.risk_label()))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let _ = writeln!(
                md,
                "| `{}` | `{}` | `{}.{}.{}` | {} B | `{sha_short}` | {caps} |",
                entry.id,
                rel.version,
                manifest.api_version.major,
                manifest.api_version.minor,
                manifest.api_version.patch,
                archive.len(),
            );
            readiness_rows.push(super::mcp_audit::summarize_manifest(
                &entry.id,
                &rel.version,
                &manifest,
            ));
        }
    }
    super::mcp_audit::append_mcp_readiness_section(&mut md, &readiness_rows);
    remove_dir_if_exists(work_dir)?;
    if let Some(parent) = out_md.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create audit parent: {e}"))?;
    }
    fs::write(out_md, md).map_err(|e| format!("write audit markdown: {e}"))?;
    Ok(format!("PR audit passed ({} plugins)", reg.plugins.len()))
}
