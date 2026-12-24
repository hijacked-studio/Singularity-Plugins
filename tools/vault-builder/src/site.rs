use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::crypto::{sha256_hex, sign_vault_index, verify_vault_index_signature};
use crate::schema::{
    MAX_VAULT_INDEX_BYTES, PluginRegistryFile, RegistryRelease, VAULT_ID,
    VAULT_INDEX_SCHEMA_VERSION, VAULT_NAME, VaultIndex, VaultPluginEntry, VaultReleaseEntry,
};
use crate::splugin::{
    build_and_pack_plugin, extract_capability_previews, extract_surface_flags,
    inspect_and_verify_splugin,
};
use crate::validate::{
    compare_semver, load_and_validate_registry, validate_svg_icon,
};

pub struct BuildSiteArgs {
    pub registry_dir: PathBuf,
    pub out_dir: PathBuf,
    pub prev_sequence: u64,
    pub existing_packages_dir: Option<PathBuf>,
    pub signing_key: Option<[u8; 32]>,
    pub ttl_days: u64,
    pub site_dir: Option<PathBuf>,
    pub allow_unsigned_dry_run: bool,
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn build_site(args: &BuildSiteArgs) -> Result<u64, String> {
    if args.signing_key.is_none() && !args.allow_unsigned_dry_run {
        return Err(
            "build-site requires --sign-key-env or --sign-key-file (or --allow-unsigned-dry-run)"
                .to_owned(),
        );
    }
    let reg = load_and_validate_registry(&args.registry_dir)?;
    let trusted = reg.trusted_public_keys_hex();
    let repo_root = args.registry_dir.parent().unwrap_or(&args.registry_dir);
    let work_dir = args.out_dir.join(".tmp-checkout");
    let _ = fs::remove_dir_all(&work_dir);
    fs::create_dir_all(args.out_dir.join("packages"))
        .map_err(|e| format!("create packages dir: {e}"))?;
    fs::create_dir_all(args.out_dir.join("icons"))
        .map_err(|e| format!("create icons dir: {e}"))?;

    let mut plugins = Vec::with_capacity(reg.plugins.len());
    for entry in &reg.plugins {
        let icon_path = copy_plugin_icon(entry, &args.registry_dir, &args.out_dir)?;
        let mut releases = Vec::with_capacity(entry.releases.len());
        let mut surfaces = None;

        for rel in &entry.releases {
            let pkg_bytes = resolve_or_build_release(
                entry,
                rel,
                repo_root,
                &work_dir,
                args.existing_packages_dir.as_deref(),
                args.signing_key.as_ref(),
                &trusted,
            )?;
            let info = inspect_and_verify_splugin(&pkg_bytes, &trusted)?;
            if info.manifest.id != entry.id || info.manifest.version != rel.version {
                return Err(format!(
                    "built manifest {}@{} does not match registry {}@{}",
                    info.manifest.id, info.manifest.version, entry.id, rel.version
                ));
            }
            if args.signing_key.is_some() && !info.signer_trusted {
                return Err(format!(
                    "release {}@{} signature is not trusted by registry/keys.toml",
                    entry.id, rel.version
                ));
            }
            let rel_path = format!("packages/{}/{}.splugin", entry.id, rel.version);
            let out_pkg = args.out_dir.join(&rel_path);
            if let Some(parent) = out_pkg.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("create pkg parent: {e}"))?;
            }
            fs::write(&out_pkg, &pkg_bytes)
                .map_err(|e| format!("write '{}': {e}", out_pkg.display()))?;

            if surfaces.is_none() {
                surfaces = Some(extract_surface_flags(&info.manifest));
            }
            releases.push(VaultReleaseEntry {
                version: rel.version.clone(),
                api_version: info.manifest.api_version,
                published_at_unix: rel.published_at_unix,
                changelog: rel.changelog.clone(),
                archive_path: rel_path,
                archive_bytes: info.archive_bytes,
                archive_sha256: info.archive_sha256_hex,
                package_digest: info.package_digest_hex,
                signer_key_id: info.signer_key_id.unwrap_or_else(|| "0000000000000000".to_owned()),
                platforms: rel.platforms.clone(),
                capabilities: extract_capability_previews(&info.manifest),
            });
        }
        releases.sort_by(|a, b| compare_semver(&a.version, &b.version).unwrap_or(std::cmp::Ordering::Equal));
        plugins.push(VaultPluginEntry {
            id: entry.id.clone(),
            name: entry.name.clone(),
            tagline: entry.tagline.clone(),
            description: entry.description.clone(),
            author: entry.author.clone(),
            homepage: entry.homepage.clone(),
            repository: entry.repository.clone(),
            license: entry.license.clone(),
            trust_tier: entry.trust_tier,
            categories: entry.categories.clone(),
            tags: entry.tags.clone(),
            icon_path,
            surfaces: surfaces.unwrap_or_default(),
            featured: entry.featured,
            releases,
        });
    }
    let _ = fs::remove_dir_all(&work_dir);

    let sequence = args
        .prev_sequence
        .checked_add(1)
        .ok_or_else(|| "sequence overflow".to_owned())?;
    let generated_at_unix = now_unix_secs();
    let expires_at_unix = generated_at_unix.saturating_add(args.ttl_days.saturating_mul(86_400));
    let index = VaultIndex {
        schema_version: VAULT_INDEX_SCHEMA_VERSION,
        vault_id: VAULT_ID.to_owned(),
        vault_name: VAULT_NAME.to_owned(),
        sequence,
        generated_at_unix,
        plugins,
        revoked: reg.revocations.revoked,
    };
    let index_json =
        serde_json::to_vec_pretty(&index).map_err(|e| format!("serialize index.json: {e}"))?;
    if index_json.len() > MAX_VAULT_INDEX_BYTES {
        return Err(format!("index.json exceeds {MAX_VAULT_INDEX_BYTES} bytes"));
    }
    fs::write(args.out_dir.join("index.json"), &index_json)
        .map_err(|e| format!("write index.json: {e}"))?;

    if let Some(sk) = args.signing_key.as_ref() {
        let sig = sign_vault_index(&index_json, sequence, generated_at_unix, expires_at_unix, sk)?;
        let sig_json =
            serde_json::to_vec_pretty(&sig).map_err(|e| format!("serialize index.sig.json: {e}"))?;
        fs::write(args.out_dir.join("index.sig.json"), &sig_json)
            .map_err(|e| format!("write index.sig.json: {e}"))?;
    }
    if let Some(site_dir) = args.site_dir.as_deref()
        && site_dir.join("index.html").is_file()
    {
        fs::copy(site_dir.join("index.html"), args.out_dir.join("index.html"))
            .map_err(|e| format!("copy site/index.html: {e}"))?;
    }
    Ok(sequence)
}

pub fn verify_site(site_dir: &Path, keys_path: &Path, min_sequence: u64) -> Result<String, String> {
    let keys_raw = fs::read_to_string(keys_path).map_err(|e| format!("read keys.toml: {e}"))?;
    let keys: crate::schema::KeysFile =
        toml::from_str(&keys_raw).map_err(|e| format!("parse keys.toml: {e}"))?;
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
    let mut pkg_count = 0usize;
    for plugin in &index.plugins {
        if let Some(icon_rel) = plugin.icon_path.as_deref() {
            let icon_bytes = fs::read(site_dir.join(icon_rel))
                .map_err(|e| format!("read icon '{icon_rel}': {e}"))?;
            validate_svg_icon(&icon_bytes, icon_rel)?;
        }
        for rel in &plugin.releases {
            let bytes = fs::read(site_dir.join(&rel.archive_path))
                .map_err(|e| format!("read '{}': {e}", rel.archive_path))?;
            if bytes.len() as u64 != rel.archive_bytes {
                return Err(format!("archive_bytes mismatch for '{}'", rel.archive_path));
            }
            let info = inspect_and_verify_splugin(&bytes, &trusted)?;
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
            pkg_count += 1;
        }
    }
    Ok(format!(
        "Verified Vault seq={} key_id={} plugins={} packages={}",
        env.sequence,
        env.key_id,
        index.plugins.len(),
        pkg_count
    ))
}

pub fn pr_audit(registry_dir: &Path, out_md: &Path, work_dir: &Path) -> Result<String, String> {
    let reg = load_and_validate_registry(registry_dir)?;
    let repo_root = registry_dir.parent().unwrap_or(registry_dir);
    let _ = fs::remove_dir_all(work_dir);
    fs::create_dir_all(work_dir).map_err(|e| format!("create work dir: {e}"))?;
    let mut md = String::from("## Singularity Plugin Vault — PR Validation Audit\n\n");
    md.push_str("| Plugin | Version | API | Size | SHA-256 | Capabilities |\n");
    md.push_str("| :--- | :--- | :--- | ---: | :--- | :--- |\n");
    for entry in &reg.plugins {
        for rel in &entry.releases {
            let src = checkout_source(repo_root, rel, work_dir)?;
            let (manifest, archive) = build_and_pack_plugin(&src, rel.build_kind, None)?;
            if manifest.id != entry.id || manifest.version != rel.version {
                return Err(format!(
                    "manifest mismatch: expected {}@{}, got {}@{}",
                    entry.id, rel.version, manifest.id, manifest.version
                ));
            }
            let sha = sha256_hex(&archive);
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
                "| `{}` | `{}` | `{}.{}.{}` | {} B | `{}` | {} |",
                entry.id,
                rel.version,
                manifest.api_version.major,
                manifest.api_version.minor,
                manifest.api_version.patch,
                archive.len(),
                &sha[..16],
                caps
            );
        }
    }
    let _ = fs::remove_dir_all(work_dir);
    if let Some(parent) = out_md.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create audit parent: {e}"))?;
    }
    fs::write(out_md, md).map_err(|e| format!("write audit markdown: {e}"))?;
    Ok(format!("PR audit passed ({} plugins)", reg.plugins.len()))
}

fn copy_plugin_icon(
    entry: &PluginRegistryFile,
    registry_dir: &Path,
    out_dir: &Path,
) -> Result<Option<String>, String> {
    if entry.icon.is_none() {
        return Ok(None);
    }
    let src = registry_dir.join("icons").join(format!("{}.svg", entry.id));
    let rel = format!("icons/{}.svg", entry.id);
    let dst = out_dir.join(&rel);
    fs::copy(&src, &dst).map_err(|e| format!("copy icon '{}': {e}", src.display()))?;
    Ok(Some(rel))
}

fn resolve_or_build_release(
    entry: &PluginRegistryFile,
    rel: &RegistryRelease,
    repo_root: &Path,
    work_dir: &Path,
    existing_dir: Option<&Path>,
    signing_key: Option<&[u8; 32]>,
    trusted: &[String],
) -> Result<Vec<u8>, String> {
    if let Some(base) = existing_dir {
        let candidate = base
            .join("packages")
            .join(&entry.id)
            .join(format!("{}.splugin", rel.version));
        if candidate.is_file()
            && let Ok(bytes) = fs::read(&candidate)
            && let Ok(info) = inspect_and_verify_splugin(&bytes, trusted)
            && info.signer_trusted
            && info.manifest.id == entry.id
            && info.manifest.version == rel.version
        {
            return Ok(bytes);
        }
    }
    let src = checkout_source(repo_root, rel, work_dir)?;
    let (_, bytes) = build_and_pack_plugin(&src, rel.build_kind, signing_key)?;
    Ok(bytes)
}

pub fn checkout_source(
    repo_root: &Path,
    rel: &RegistryRelease,
    work_dir: &Path,
) -> Result<PathBuf, String> {
    let dest = work_dir.join(&rel.source_commit);
    if !dest.is_dir() {
        fs::create_dir_all(&dest).map_err(|e| format!("create checkout dir: {e}"))?;
        let has_local = Command::new("git")
            .arg("-C")
            .arg(repo_root)
            .args(["cat-file", "-e", &format!("{}^{{commit}}", rel.source_commit)])
            .status()
            .is_ok_and(|s| s.success());
        if has_local {
            export_local_commit(repo_root, &rel.source_commit, &dest)?;
        } else {
            fetch_remote_commit(&rel.source_repo, &rel.source_commit, &dest)?;
        }
    }
    let sub = if rel.source_subdir.is_empty() {
        dest
    } else {
        dest.join(&rel.source_subdir)
    };
    if !sub.is_dir() {
        return Err(format!("source_subdir missing at commit {}: '{}'", rel.source_commit, rel.source_subdir));
    }
    Ok(sub)
}

fn export_local_commit(repo_root: &Path, commit: &str, dest: &Path) -> Result<(), String> {
    let tar_path = dest.with_extension("tar");
    let status = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["archive", "--format=tar", "-o"])
        .arg(&tar_path)
        .arg(commit)
        .status()
        .map_err(|e| format!("git archive failed: {e}"))?;
    if !status.success() {
        return Err(format!("git archive failed for {commit}"));
    }
    let untar = Command::new("tar")
        .args(["-xf"])
        .arg(&tar_path)
        .arg("-C")
        .arg(dest)
        .status()
        .map_err(|e| format!("tar extract failed: {e}"))?;
    let _ = fs::remove_file(&tar_path);
    if !untar.success() {
        return Err(format!("tar extract failed for {commit}"));
    }
    Ok(())
}

fn fetch_remote_commit(repo_url: &str, commit: &str, dest: &Path) -> Result<(), String> {
    let run = |args: &[&str]| -> Result<(), String> {
        let s = Command::new("git")
            .arg("-C")
            .arg(dest)
            .args(args)
            .status()
            .map_err(|e| format!("git {:?}: {e}", args))?;
        if !s.success() {
            return Err(format!("git {:?} failed for {repo_url}@{commit}", args));
        }
        Ok(())
    };
    run(&["init", "-q"])?;
    run(&["remote", "add", "origin", repo_url])?;
    run(&["fetch", "-q", "--depth", "1", "origin", commit])?;
    run(&["checkout", "-q", "FETCH_HEAD"])
}
