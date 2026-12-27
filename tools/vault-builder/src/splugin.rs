use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::crypto::{
    SigStatus, compute_package_digest, sha256_hex, sign_package_digest, verify_signature_entry,
};
use crate::dev_mode::{DevMode, rewrite_manifest_for_dev};
use crate::schema::{
    BuildKind, MAX_ARCHIVE_BYTES, MAX_ARCHIVE_ENTRIES, MAX_ASSET_BYTES, MAX_MANIFEST_BYTES,
    MAX_TOTAL_EXTRACTED_BYTES, MAX_WASM_BYTES, PluginManifest, VerifiedPackageInfo,
    validate_manifest,
};
use crate::zip_dedup::reject_duplicate_zip_entries;

const WASM_MAGIC: &[u8; 4] = b"\0asm";

pub(crate) fn build_and_pack_plugin(
    source_dir: &Path,
    build_kind: BuildKind,
    signing_key: Option<&[u8; 32]>,
    dev_mode: &DevMode,
) -> Result<(PluginManifest, Vec<u8>), String> {
    let manifest_path = source_dir.join("manifest.toml");
    let manifest_raw = fs::read(&manifest_path)
        .map_err(|e| format!("read manifest '{}': {e}", manifest_path.display()))?;
    if manifest_raw.len() > MAX_MANIFEST_BYTES {
        return Err("manifest.toml exceeds 64 KiB cap".to_owned());
    }
    let manifest_str =
        std::str::from_utf8(&manifest_raw).map_err(|_| "manifest.toml is not UTF-8".to_owned())?;
    let manifest: PluginManifest =
        toml::from_str(manifest_str).map_err(|e| format!("parse manifest.toml: {e}"))?;
    validate_manifest(&manifest)?;
    let (manifest, manifest_bytes) = rewrite_manifest_for_dev(manifest_str, manifest, dev_mode)?;

    let assets = collect_assets(&source_dir.join("assets"))?;
    let wasm_bytes = match build_kind {
        BuildKind::RustWasm => {
            if manifest.script_entry.is_some() {
                return Err("rust_wasm build_kind cannot declare script_entry".to_owned());
            }
            build_rust_wasm(source_dir)?
        }
        BuildKind::JsScript => {
            let entry = manifest
                .script_entry
                .as_deref()
                .ok_or_else(|| "js_script build_kind requires manifest.script_entry".to_owned())?;
            let src = assets
                .get(entry)
                .ok_or_else(|| format!("missing script_entry asset 'assets/{entry}'"))?;
            if std::str::from_utf8(src).is_err() || src.len() > MAX_ASSET_BYTES {
                return Err(format!(
                    "script_entry 'assets/{entry}' must be valid UTF-8 <= {MAX_ASSET_BYTES} B"
                ));
            }
            Vec::new()
        }
    };

    let archive = pack_zip(&manifest_bytes, &wasm_bytes, &assets, signing_key)?;
    Ok((manifest, archive))
}

fn build_rust_wasm(dir: &Path) -> Result<Vec<u8>, String> {
    let cargo_toml = dir.join("Cargo.toml");
    if !cargo_toml.is_file() {
        return Err(format!("missing Cargo.toml in '{}'", dir.display()));
    }
    let status = Command::new("cargo")
        .args([
            "build",
            "--manifest-path",
            &cargo_toml.to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .status()
        .map_err(|e| format!("failed invoking cargo: {e}"))?;
    if !status.success() {
        return Err(format!("cargo wasm32 build failed for '{}'", dir.display()));
    }
    let wasm_path = find_built_wasm(dir, &cargo_toml)?;
    let bytes =
        fs::read(&wasm_path).map_err(|e| format!("read wasm '{}': {e}", wasm_path.display()))?;
    if bytes.len() > MAX_WASM_BYTES || !bytes.starts_with(WASM_MAGIC) {
        return Err("built plugin.wasm must start with \\0asm and be <= 8 MiB".to_owned());
    }
    Ok(bytes)
}

fn find_built_wasm(dir: &Path, cargo_toml: &Path) -> Result<PathBuf, String> {
    let rel_dir = dir.join("target/wasm32-unknown-unknown/release");
    let raw = fs::read_to_string(cargo_toml).map_err(|e| format!("read Cargo.toml: {e}"))?;
    let val: toml::Value = toml::from_str(&raw).map_err(|e| format!("parse Cargo.toml: {e}"))?;
    if let Some(name) = val
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(toml::Value::as_str)
    {
        let candidate = rel_dir.join(format!("{}.wasm", name.replace('-', "_")));
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(&rel_dir)
        .map_err(|e| format!("read release wasm dir '{}': {e}", rel_dir.display()))?
        .flatten()
    {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("wasm") {
            found.push(path);
        }
    }
    found.sort();
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("no .wasm output found in '{}'", rel_dir.display()))
}

fn collect_assets(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut out = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    walk_assets(dir, dir, &mut out)?;
    Ok(out)
}

fn walk_assets(root: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(cur)
        .map_err(|e| format!("read assets dir '{}': {e}", cur.display()))?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk_assets(root, &path, out)?;
        } else {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            validate_archive_entry_name(&format!("assets/{rel}"))?;
            let bytes = fs::read(&path).map_err(|e| format!("read asset '{rel}': {e}"))?;
            if bytes.len() > MAX_ASSET_BYTES {
                return Err(format!("asset '{rel}' exceeds {MAX_ASSET_BYTES} bytes"));
            }
            out.insert(rel, bytes);
        }
    }
    Ok(())
}

pub(crate) fn pack_zip(
    manifest_raw: &[u8],
    wasm_bytes: &[u8],
    assets: &BTreeMap<String, Vec<u8>>,
    signing_key: Option<&[u8; 32]>,
) -> Result<Vec<u8>, String> {
    let sig_toml = match signing_key {
        Some(sk) => {
            let digest = compute_package_digest(manifest_raw, wasm_bytes, assets);
            Some(sign_package_digest(&digest, sk)?)
        }
        None => None,
    };
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        write_entry(&mut writer, "manifest.toml", manifest_raw, opts)?;
        if !wasm_bytes.is_empty() {
            write_entry(&mut writer, "plugin.wasm", wasm_bytes, opts)?;
        }
        for (rel, bytes) in assets {
            let name = format!("assets/{rel}");
            validate_archive_entry_name(&name)?;
            write_entry(&mut writer, &name, bytes, opts)?;
        }
        if let Some(sig) = sig_toml.as_deref() {
            write_entry(&mut writer, "SIGNATURE", sig.as_bytes(), opts)?;
        }
        writer.finish().map_err(|e| format!("finish zip: {e}"))?;
    }
    let out = cursor.into_inner();
    if out.len() > MAX_ARCHIVE_BYTES {
        return Err(format!(
            "archive size {} exceeds {MAX_ARCHIVE_BYTES}",
            out.len()
        ));
    }
    Ok(out)
}

fn write_entry(
    writer: &mut ZipWriter<&mut Cursor<Vec<u8>>>,
    name: &str,
    bytes: &[u8],
    opts: SimpleFileOptions,
) -> Result<(), String> {
    writer
        .start_file(name, opts)
        .map_err(|e| format!("zip start '{name}': {e}"))?;
    writer
        .write_all(bytes)
        .map_err(|e| format!("zip write '{name}': {e}"))
}

struct ExtractedArchive {
    manifest_raw: Vec<u8>,
    wasm_bytes: Vec<u8>,
    sig_bytes: Option<Vec<u8>>,
    assets: BTreeMap<String, Vec<u8>>,
}

fn extract_archive_entries(raw_bytes: &[u8]) -> Result<ExtractedArchive, String> {
    if raw_bytes.len() > MAX_ARCHIVE_BYTES {
        return Err(format!("archive exceeds {MAX_ARCHIVE_BYTES} bytes"));
    }
    reject_duplicate_zip_entries(raw_bytes)?;
    let mut zip = ZipArchive::new(Cursor::new(raw_bytes))
        .map_err(|e| format!("malformed zip archive: {e}"))?;
    if zip.offset() != 0 {
        return Err("zip archive must not contain prepended bytes".to_owned());
    }
    if zip.len() > MAX_ARCHIVE_ENTRIES {
        return Err(format!(
            "archive entry count {} exceeds {MAX_ARCHIVE_ENTRIES}",
            zip.len()
        ));
    }
    let mut seen = BTreeSet::new();
    let mut manifest_raw: Option<Vec<u8>> = None;
    let mut wasm_bytes: Option<Vec<u8>> = None;
    let mut sig_bytes: Option<Vec<u8>> = None;
    let mut assets = BTreeMap::new();
    let mut total = 0usize;

    for idx in 0..zip.len() {
        let entry = zip
            .by_index(idx)
            .map_err(|e| format!("zip entry {idx}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_owned();
        if !seen.insert(name.clone()) {
            return Err(format!("duplicate zip entry '{name}'"));
        }
        validate_archive_entry_name(&name)?;
        let cap = entry_cap(&name)?;
        let mut buf = Vec::new();
        entry
            .take((cap as u64).saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| format!("read zip entry '{name}': {e}"))?;
        if buf.len() > cap {
            return Err(format!("zip entry '{name}' exceeds cap {cap}"));
        }
        total = total
            .checked_add(buf.len())
            .ok_or_else(|| "extracted size overflow".to_owned())?;
        if total > MAX_TOTAL_EXTRACTED_BYTES {
            return Err("total extracted bytes exceed 16 MiB".to_owned());
        }
        if name == "manifest.toml" {
            manifest_raw = Some(buf);
        } else if name == "plugin.wasm" {
            wasm_bytes = Some(buf);
        } else if name == "SIGNATURE" {
            sig_bytes = Some(buf);
        } else if let Some(rel) = name.strip_prefix("assets/") {
            assets.insert(rel.to_owned(), buf);
        }
    }
    Ok(ExtractedArchive {
        manifest_raw: manifest_raw.ok_or_else(|| "missing manifest.toml".to_owned())?,
        wasm_bytes: wasm_bytes.unwrap_or_default(),
        sig_bytes,
        assets,
    })
}

pub(crate) fn inspect_and_verify_splugin(
    raw_bytes: &[u8],
    trusted_keys_hex: &[String],
) -> Result<VerifiedPackageInfo, String> {
    let extracted = extract_archive_entries(raw_bytes)?;
    let manifest_str = std::str::from_utf8(&extracted.manifest_raw)
        .map_err(|_| "manifest.toml is not UTF-8".to_owned())?;
    let manifest: PluginManifest =
        toml::from_str(manifest_str).map_err(|e| format!("invalid manifest.toml: {e}"))?;
    validate_manifest(&manifest)?;
    if !extracted.wasm_bytes.is_empty() && manifest.script_entry.is_some() {
        return Err("archive cannot contain both plugin.wasm and script_entry".to_owned());
    }
    if let Some(entry) = manifest.script_entry.as_deref() {
        let src = extracted
            .assets
            .get(entry)
            .ok_or_else(|| format!("missing script_entry asset '{entry}'"))?;
        if std::str::from_utf8(src).is_err() {
            return Err(format!("script_entry '{entry}' is not valid UTF-8"));
        }
    }
    if !extracted.wasm_bytes.is_empty() && !extracted.wasm_bytes.starts_with(WASM_MAGIC) {
        return Err("plugin.wasm missing \\0asm header".to_owned());
    }
    if extracted.wasm_bytes.is_empty() && manifest.script_entry.is_none() {
        return Err("archive missing plugin.wasm and script_entry".to_owned());
    }
    let digest = compute_package_digest(
        &extracted.manifest_raw,
        &extracted.wasm_bytes,
        &extracted.assets,
    );
    let (signer_key_id, signer_trusted) = match extracted.sig_bytes.as_deref() {
        Some(raw) => match verify_signature_entry(raw, &digest, trusted_keys_hex)? {
            SigStatus::Verified { key_id, trusted } => (Some(key_id), trusted),
        },
        None => (None, false),
    };
    Ok(VerifiedPackageInfo {
        manifest,
        package_digest_hex: crate::crypto::encode_hex(&digest),
        archive_sha256_hex: sha256_hex(raw_bytes),
        archive_bytes: raw_bytes.len() as u64,
        signer_key_id,
        signer_trusted,
    })
}

pub(crate) fn validate_archive_entry_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains(':')
        || name.contains('\0')
        || name.chars().any(char::is_control)
        || name
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(format!("unsafe archive path '{name}'"));
    }
    if name.starts_with("assets/") && name.chars().any(char::is_whitespace) {
        return Err(format!("asset path '{name}' must not contain whitespace"));
    }
    Ok(())
}

fn entry_cap(name: &str) -> Result<usize, String> {
    if name == "manifest.toml" {
        Ok(MAX_MANIFEST_BYTES)
    } else if name == "plugin.wasm" {
        Ok(MAX_WASM_BYTES)
    } else if name == "SIGNATURE" {
        Ok(4096)
    } else if name.starts_with("assets/") {
        Ok(MAX_ASSET_BYTES)
    } else {
        Err(format!("unexpected archive entry '{name}'"))
    }
}
