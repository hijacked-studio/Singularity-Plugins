use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::schema::{PluginRegistryFile, RegistryRelease};
use crate::splugin::{build_and_pack_plugin, inspect_and_verify_splugin};

pub(super) struct ReleaseBuildCtx<'a> {
    pub(super) repo_root: &'a Path,
    pub(super) work_dir: &'a Path,
    pub(super) out_dir: &'a Path,
    pub(super) existing_packages_dir: Option<&'a Path>,
    pub(super) signing_key: Option<&'a [u8; 32]>,
    pub(super) trusted_keys: &'a [String],
}

pub(super) fn remove_dir_if_exists(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|e| format!("remove '{}': {e}", dir.display()))?;
    }
    Ok(())
}

pub(super) fn resolve_or_build_release(
    ctx: &ReleaseBuildCtx<'_>,
    entry: &PluginRegistryFile,
    rel: &RegistryRelease,
) -> Result<Vec<u8>, String> {
    if let Some(base) = ctx.existing_packages_dir {
        let candidate = base
            .join("packages")
            .join(&entry.id)
            .join(format!("{}.splugin", rel.version));
        if candidate.is_file()
            && let Ok(bytes) = fs::read(&candidate)
            && let Ok(info) = inspect_and_verify_splugin(&bytes, ctx.trusted_keys)
            && info.signer_trusted
            && info.manifest.id == entry.id
            && info.manifest.version == rel.version
        {
            return Ok(bytes);
        }
    }
    let src = checkout_source(ctx.repo_root, rel, ctx.work_dir)?;
    let (_, bytes) = build_and_pack_plugin(
        &src,
        rel.build_kind,
        ctx.signing_key,
        &crate::dev_mode::DevMode::Off,
    )?;
    Ok(bytes)
}

pub(super) fn checkout_source(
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
            .args([
                "cat-file",
                "-e",
                &format!("{}^{{commit}}", rel.source_commit),
            ])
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
        return Err(format!(
            "source_subdir missing at commit {}: '{}'",
            rel.source_commit, rel.source_subdir
        ));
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
    if tar_path.exists() {
        fs::remove_file(&tar_path).map_err(|e| format!("remove temp tar: {e}"))?;
    }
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
            .map_err(|e| format!("git {args:?}: {e}"))?;
        if !s.success() {
            return Err(format!("git {args:?} failed for {repo_url}@{commit}"));
        }
        Ok(())
    };
    run(&["init", "-q"])?;
    run(&["remote", "add", "origin", repo_url])?;
    run(&["fetch", "-q", "--depth", "1", "origin", commit])?;
    run(&["checkout", "-q", "FETCH_HEAD"])
}
