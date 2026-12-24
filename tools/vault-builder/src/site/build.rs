use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::checkout::{ReleaseBuildCtx, remove_dir_if_exists, resolve_or_build_release};
use crate::crypto::sign_vault_index;
use crate::schema::{
    MAX_VAULT_INDEX_BYTES, PluginRegistryFile, RegistryRelease, VAULT_ID,
    VAULT_INDEX_SCHEMA_VERSION, VAULT_NAME, VaultIndex, VaultPluginEntry, VaultReleaseEntry,
};
use crate::splugin::{
    extract_capability_previews, extract_surface_flags, inspect_and_verify_splugin,
};
use crate::validate::{compare_semver, load_and_validate_registry};

pub(crate) struct BuildSiteArgs {
    pub(crate) registry_dir: std::path::PathBuf,
    pub(crate) out_dir: std::path::PathBuf,
    pub(crate) prev_sequence: u64,
    pub(crate) existing_packages_dir: Option<std::path::PathBuf>,
    pub(crate) signing_key: Option<[u8; 32]>,
    pub(crate) ttl_days: u64,
    pub(crate) site_dir: Option<std::path::PathBuf>,
    pub(crate) allow_unsigned_dry_run: bool,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub(crate) fn build_site(args: &BuildSiteArgs) -> Result<u64, String> {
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
    remove_dir_if_exists(&work_dir)?;
    fs::create_dir_all(args.out_dir.join("packages"))
        .map_err(|e| format!("create packages dir: {e}"))?;
    fs::create_dir_all(args.out_dir.join("icons")).map_err(|e| format!("create icons dir: {e}"))?;

    let ctx = ReleaseBuildCtx {
        repo_root,
        work_dir: &work_dir,
        out_dir: &args.out_dir,
        existing_packages_dir: args.existing_packages_dir.as_deref(),
        signing_key: args.signing_key.as_ref(),
        trusted_keys: &trusted,
    };
    let mut plugins = Vec::with_capacity(reg.plugins.len());
    for entry in &reg.plugins {
        plugins.push(build_plugin_entry(&ctx, &args.registry_dir, entry)?);
    }
    remove_dir_if_exists(&work_dir)?;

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
    write_site_outputs(&index, args, sequence, generated_at_unix, expires_at_unix)?;
    Ok(sequence)
}

fn write_site_outputs(
    index: &VaultIndex,
    args: &BuildSiteArgs,
    sequence: u64,
    generated_at_unix: u64,
    expires_at_unix: u64,
) -> Result<(), String> {
    let index_json =
        serde_json::to_vec_pretty(index).map_err(|e| format!("serialize index.json: {e}"))?;
    if index_json.len() > MAX_VAULT_INDEX_BYTES {
        return Err(format!("index.json exceeds {MAX_VAULT_INDEX_BYTES} bytes"));
    }
    fs::write(args.out_dir.join("index.json"), &index_json)
        .map_err(|e| format!("write index.json: {e}"))?;
    if let Some(sk) = args.signing_key.as_ref() {
        let sig = sign_vault_index(
            &index_json,
            sequence,
            generated_at_unix,
            expires_at_unix,
            sk,
        )?;
        let sig_json = serde_json::to_vec_pretty(&sig)
            .map_err(|e| format!("serialize index.sig.json: {e}"))?;
        fs::write(args.out_dir.join("index.sig.json"), &sig_json)
            .map_err(|e| format!("write index.sig.json: {e}"))?;
    }
    if let Some(site_dir) = args.site_dir.as_deref()
        && site_dir.join("index.html").is_file()
    {
        fs::copy(site_dir.join("index.html"), args.out_dir.join("index.html"))
            .map_err(|e| format!("copy site/index.html: {e}"))?;
    }
    Ok(())
}

fn build_plugin_entry(
    ctx: &ReleaseBuildCtx<'_>,
    registry_dir: &Path,
    entry: &PluginRegistryFile,
) -> Result<VaultPluginEntry, String> {
    let icon_path = copy_plugin_icon(entry, registry_dir, ctx.out_dir)?;
    let mut releases = Vec::with_capacity(entry.releases.len());
    let mut surfaces = None;
    for rel in &entry.releases {
        let (release_entry, pkg_surfaces) = build_release_entry(ctx, entry, rel)?;
        if surfaces.is_none() {
            surfaces = Some(pkg_surfaces);
        }
        releases.push(release_entry);
    }
    releases.sort_by(|a, b| {
        compare_semver(&a.version, &b.version).unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(VaultPluginEntry {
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
    })
}

fn build_release_entry(
    ctx: &ReleaseBuildCtx<'_>,
    entry: &PluginRegistryFile,
    rel: &RegistryRelease,
) -> Result<(VaultReleaseEntry, crate::schema::VaultSurfaceFlags), String> {
    let pkg_bytes = resolve_or_build_release(ctx, entry, rel)?;
    let info = inspect_and_verify_splugin(&pkg_bytes, ctx.trusted_keys)?;
    if info.manifest.id != entry.id || info.manifest.version != rel.version {
        return Err(format!(
            "built manifest {}@{} does not match registry {}@{}",
            info.manifest.id, info.manifest.version, entry.id, rel.version
        ));
    }
    if ctx.signing_key.is_some() && !info.signer_trusted {
        return Err(format!(
            "release {}@{} signature is not trusted by registry/keys.toml",
            entry.id, rel.version
        ));
    }
    let rel_path = format!("packages/{}/{}.splugin", entry.id, rel.version);
    let out_pkg = ctx.out_dir.join(&rel_path);
    if let Some(parent) = out_pkg.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create pkg parent: {e}"))?;
    }
    fs::write(&out_pkg, &pkg_bytes).map_err(|e| format!("write '{}': {e}", out_pkg.display()))?;
    let surfaces = extract_surface_flags(&info.manifest);
    let release_entry = VaultReleaseEntry {
        version: rel.version.clone(),
        api_version: info.manifest.api_version,
        published_at_unix: rel.published_at_unix,
        changelog: rel.changelog.clone(),
        archive_path: rel_path,
        archive_bytes: info.archive_bytes,
        archive_sha256: info.archive_sha256_hex,
        package_digest: info.package_digest_hex,
        signer_key_id: info
            .signer_key_id
            .unwrap_or_else(|| "0000000000000000".to_owned()),
        platforms: rel.platforms.clone(),
        capabilities: extract_capability_previews(&info.manifest),
    };
    Ok((release_entry, surfaces))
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
