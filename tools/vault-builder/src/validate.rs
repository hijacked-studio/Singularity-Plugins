use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::crypto::{compute_key_id, decode_hex_fixed};
use crate::schema::{
    KeysFile, MAX_PLUGIN_ID_BYTES, MAX_VAULT_CATEGORIES, MAX_VAULT_CHANGELOG_BYTES,
    MAX_VAULT_ICON_BYTES, MAX_VAULT_PLUGINS, MAX_VAULT_RELEASES_PER_PLUGIN, MAX_VAULT_REVOCATIONS,
    MAX_VAULT_TAGS, MAX_VAULT_TEXT_FIELD_BYTES, PluginRegistryFile, RevocationsFile,
};

#[derive(Debug, Clone)]
pub(crate) struct LoadedRegistry {
    pub(crate) keys: KeysFile,
    pub(crate) revocations: RevocationsFile,
    pub(crate) plugins: Vec<PluginRegistryFile>,
}

impl LoadedRegistry {
    pub(crate) fn trusted_public_keys_hex(&self) -> Vec<String> {
        self.keys
            .keys
            .iter()
            .filter(|k| matches!(k.status.as_str(), "active" | "standby"))
            .map(|k| k.public_key.to_ascii_lowercase())
            .collect()
    }
}

pub(crate) fn load_and_validate_registry(registry_dir: &Path) -> Result<LoadedRegistry, String> {
    let keys_path = registry_dir.join("keys.toml");
    let keys_raw = fs::read_to_string(&keys_path).map_err(|e| format!("read keys.toml: {e}"))?;
    let keys: KeysFile = toml::from_str(&keys_raw).map_err(|e| format!("parse keys.toml: {e}"))?;
    validate_keys(&keys)?;

    let rev_path = registry_dir.join("revocations.toml");
    let revocations = if rev_path.is_file() {
        let rev_raw =
            fs::read_to_string(&rev_path).map_err(|e| format!("read revocations.toml: {e}"))?;
        let parsed: RevocationsFile =
            toml::from_str(&rev_raw).map_err(|e| format!("parse revocations.toml: {e}"))?;
        validate_revocations(&parsed)?;
        parsed
    } else {
        RevocationsFile::default()
    };

    let plugins_dir = registry_dir.join("plugins");
    let mut plugins = Vec::new();
    let mut seen_ids = BTreeSet::new();
    if plugins_dir.is_dir() {
        let mut files: Vec<PathBuf> = fs::read_dir(&plugins_dir)
            .map_err(|e| format!("read registry/plugins: {e}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("toml"))
            .collect();
        files.sort();
        for path in files {
            let raw =
                fs::read_to_string(&path).map_err(|e| format!("read '{}': {e}", path.display()))?;
            let entry: PluginRegistryFile =
                toml::from_str(&raw).map_err(|e| format!("parse '{}': {e}", path.display()))?;
            let expected_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if expected_stem != entry.id {
                return Err(format!(
                    "plugin file '{}' stem must match id '{}'",
                    path.display(),
                    entry.id
                ));
            }
            validate_plugin_entry(&entry, registry_dir)?;
            if !seen_ids.insert(entry.id.clone()) {
                return Err(format!("duplicate plugin id '{}'", entry.id));
            }
            plugins.push(entry);
        }
    }
    if plugins.len() > MAX_VAULT_PLUGINS {
        return Err(format!(
            "plugin count {} exceeds {MAX_VAULT_PLUGINS}",
            plugins.len()
        ));
    }
    plugins.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(LoadedRegistry {
        keys,
        revocations,
        plugins,
    })
}

fn validate_keys(keys: &KeysFile) -> Result<(), String> {
    if keys.keys.is_empty() {
        return Err("registry/keys.toml must declare at least one key".to_owned());
    }
    let mut active_count = 0usize;
    let mut seen_ids = BTreeSet::new();
    for k in &keys.keys {
        if !matches!(k.role.as_str(), "primary" | "standby" | "rotation") {
            return Err(format!("invalid key role '{}'", k.role));
        }
        if !matches!(k.status.as_str(), "active" | "standby" | "retired") {
            return Err(format!("invalid key status '{}'", k.status));
        }
        let pk: [u8; 32] = decode_hex_fixed(&k.public_key, "keys.public_key")?;
        validate_lower_hex(&k.public_key, 64, "keys.public_key")?;
        let computed = compute_key_id(&pk);
        if k.key_id != computed {
            return Err(format!(
                "key_id '{}' does not match computed fingerprint '{computed}'",
                k.key_id
            ));
        }
        if !seen_ids.insert(k.key_id.as_str()) {
            return Err(format!("duplicate key_id '{}'", k.key_id));
        }
        if k.status == "active" {
            active_count += 1;
        }
    }
    if active_count == 0 {
        return Err("registry/keys.toml must contain at least one active key".to_owned());
    }
    Ok(())
}

fn validate_revocations(rev: &RevocationsFile) -> Result<(), String> {
    if rev.revoked.len() > MAX_VAULT_REVOCATIONS {
        return Err(format!("revocation count exceeds {MAX_VAULT_REVOCATIONS}"));
    }
    for r in &rev.revoked {
        validate_identifier(&r.plugin_id, MAX_PLUGIN_ID_BYTES)?;
        if r.version != "*" && !is_valid_semver(&r.version) {
            return Err(format!("invalid revocation version '{}'", r.version));
        }
        validate_non_empty_bounded(&r.reason, 512, "revocation.reason")?;
    }
    Ok(())
}

fn validate_plugin_entry(entry: &PluginRegistryFile, registry_dir: &Path) -> Result<(), String> {
    validate_identifier(&entry.id, MAX_PLUGIN_ID_BYTES)?;
    validate_non_empty_bounded(&entry.name, 128, "plugin.name")?;
    validate_non_empty_bounded(&entry.tagline, 200, "plugin.tagline")?;
    validate_non_empty_bounded(
        &entry.description,
        MAX_VAULT_TEXT_FIELD_BYTES,
        "plugin.description",
    )?;
    validate_non_empty_bounded(&entry.license, 64, "plugin.license")?;
    validate_non_empty_bounded(&entry.author.name, 128, "author.name")?;
    if entry.categories.len() > MAX_VAULT_CATEGORIES {
        return Err(format!(
            "plugin '{}' exceeds {MAX_VAULT_CATEGORIES} categories",
            entry.id
        ));
    }
    if entry.tags.len() > MAX_VAULT_TAGS {
        return Err(format!(
            "plugin '{}' exceeds {MAX_VAULT_TAGS} tags",
            entry.id
        ));
    }
    for tag in &entry.tags {
        validate_non_empty_bounded(tag, 40, "plugin.tag")?;
    }
    if let Some(url) = entry.repository.as_deref() {
        validate_https_url(url)?;
    }
    if let Some(url) = entry.homepage.as_deref() {
        validate_https_url(url)?;
    }
    if let Some(icon_ref) = entry.icon.as_deref() {
        let expected = format!("registry/icons/{}.svg", entry.id);
        if icon_ref != expected {
            return Err(format!(
                "plugin '{}' icon must equal '{expected}'",
                entry.id
            ));
        }
        let full = registry_dir.join("icons").join(format!("{}.svg", entry.id));
        let bytes = fs::read(&full).map_err(|e| format!("read icon '{}': {e}", full.display()))?;
        validate_svg_icon(&bytes, &expected)?;
    }
    validate_release_entries(entry)
}

fn validate_release_entries(entry: &PluginRegistryFile) -> Result<(), String> {
    if entry.releases.is_empty() || entry.releases.len() > MAX_VAULT_RELEASES_PER_PLUGIN {
        return Err(format!(
            "plugin '{}' release count must be 1..={MAX_VAULT_RELEASES_PER_PLUGIN}",
            entry.id
        ));
    }
    let mut seen_vers = BTreeSet::new();
    for rel in &entry.releases {
        if !is_valid_semver(&rel.version) {
            return Err(format!(
                "invalid semver '{}' for '{}'",
                rel.version, entry.id
            ));
        }
        if !seen_vers.insert(rel.version.as_str()) {
            return Err(format!(
                "duplicate version '{}' for '{}'",
                rel.version, entry.id
            ));
        }
        if rel.changelog.len() > MAX_VAULT_CHANGELOG_BYTES {
            return Err(format!(
                "changelog exceeds {MAX_VAULT_CHANGELOG_BYTES} bytes"
            ));
        }
        validate_https_url(&rel.source_repo)?;
        validate_lower_hex(&rel.source_commit, 40, "release.source_commit")?;
        validate_safe_subdir(&rel.source_subdir)?;
        if rel.platforms.is_empty() {
            return Err(format!(
                "release '{}@{}' must list platforms",
                entry.id, rel.version
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_svg_icon(bytes: &[u8], label: &str) -> Result<(), String> {
    if bytes.is_empty() || bytes.len() > MAX_VAULT_ICON_BYTES {
        return Err(format!(
            "SVG icon '{label}' size must be 1..={MAX_VAULT_ICON_BYTES} bytes"
        ));
    }
    let text =
        std::str::from_utf8(bytes).map_err(|_| format!("SVG icon '{label}' is not valid UTF-8"))?;
    let lower = text.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(format!("SVG icon '{label}' missing <svg root"));
    }
    for banned in ["<script", "<foreignobject", "javascript:", "<!entity"] {
        if lower.contains(banned) {
            return Err(format!(
                "SVG icon '{label}' contains banned token '{banned}'"
            ));
        }
    }
    let bytes_l = lower.as_bytes();
    for i in 0..bytes_l.len().saturating_sub(3) {
        let prev = if i == 0 { b' ' } else { bytes_l[i - 1] };
        if matches!(prev, b' ' | b'\t' | b'\n' | b'\r')
            && bytes_l[i] == b'o'
            && bytes_l[i + 1] == b'n'
            && bytes_l[i + 2].is_ascii_alphabetic()
        {
            let mut j = i + 2;
            // BOUNDED: j increments by 1 up to bytes_l.len()
            while j < bytes_l.len() && bytes_l[j].is_ascii_alphabetic() {
                j += 1;
            }
            // BOUNDED: j increments by 1 up to bytes_l.len()
            while j < bytes_l.len() && matches!(bytes_l[j], b' ' | b'\t') {
                j += 1;
            }
            if bytes_l.get(j) == Some(&b'=') {
                return Err(format!(
                    "SVG icon '{label}' contains inline event handler attribute"
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_identifier(raw: &str, max_bytes: usize) -> Result<(), String> {
    if raw.is_empty() || raw.len() > max_bytes || raw.contains("..") {
        return Err(format!("invalid identifier '{raw}'"));
    }
    let b = raw.as_bytes();
    let ok_edge = |x: &u8| x.is_ascii_lowercase() || x.is_ascii_digit();
    let ok_body = |x: &u8| ok_edge(x) || matches!(x, b'.' | b'_' | b'-');
    if !b.first().is_some_and(ok_edge) || !b.last().is_some_and(ok_edge) || !b.iter().all(ok_body) {
        return Err(format!("invalid identifier '{raw}'"));
    }
    Ok(())
}

pub(crate) fn validate_https_url(url: &str) -> Result<(), String> {
    if url.is_empty() || url.len() > 512 || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(format!("invalid URL '{url}'"));
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| format!("URL must start with https://: '{url}'"))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    if host.is_empty() || host.contains('@') || !host.contains('.') {
        return Err(format!("invalid URL host: '{url}'"));
    }
    Ok(())
}

pub(crate) fn validate_safe_subdir(sub: &str) -> Result<(), String> {
    if sub.is_empty() {
        return Ok(());
    }
    if sub.starts_with('/')
        || sub.contains('\\')
        || sub.contains(':')
        || sub
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err(format!("invalid source_subdir '{sub}'"));
    }
    Ok(())
}

pub(crate) fn validate_lower_hex(
    value: &str,
    expected_len: usize,
    label: &str,
) -> Result<(), String> {
    let ok = value.len() == expected_len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !ok {
        return Err(format!(
            "{label} must be {expected_len} lowercase hex chars"
        ));
    }
    Ok(())
}

fn validate_non_empty_bounded(value: &str, max_bytes: usize, label: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > max_bytes {
        return Err(format!("{label} must be 1..={max_bytes} bytes"));
    }
    Ok(())
}

pub(crate) fn is_valid_semver(raw: &str) -> bool {
    parse_semver(raw).is_some()
}

pub(crate) fn compare_semver(a: &str, b: &str) -> Option<Ordering> {
    let pa = parse_semver(a)?;
    let pb = parse_semver(b)?;
    let ord = (pa.major, pa.minor, pa.patch).cmp(&(pb.major, pb.minor, pb.patch));
    if ord != Ordering::Equal {
        return Some(ord);
    }
    Some(match (pa.pre, pb.pre) {
        (None, None) => Ordering::Equal,
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (Some(x), Some(y)) => x.cmp(y),
    })
}

struct ParsedSemver<'a> {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<&'a str>,
}

fn parse_semver(raw: &str) -> Option<ParsedSemver<'_>> {
    let t = raw.trim().strip_prefix('v').unwrap_or_else(|| raw.trim());
    let no_build = t.split('+').next().unwrap_or(t);
    let (core, pre) = match no_build.split_once('-') {
        Some((c, p)) if !p.is_empty() => (c, Some(p)),
        Some(_) => return None,
        None => (no_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    if let Some(p) = pre
        && !p
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return None;
    }
    Some(ParsedSemver {
        major,
        minor,
        patch,
        pre,
    })
}
