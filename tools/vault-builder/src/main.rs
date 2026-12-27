#![forbid(unsafe_code)]

mod crypto;
mod dev_mode;
mod schema;
mod semver_range;
mod site;
mod splugin;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_manifest;
mod validate;
mod zip_dedup;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use crypto::load_signing_key;
use dev_mode::DevMode;
use schema::BuildKind;
use site::{BuildSiteArgs, build_site, pr_audit, verify_site};
use splugin::build_and_pack_plugin;
use validate::load_and_validate_registry;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(usage().to_owned());
    };
    match cmd.as_str() {
        "validate" => cmd_validate(rest),
        "build-plugin" => cmd_build_plugin(rest),
        "build-site" => cmd_build_site(rest),
        "verify-site" => cmd_verify_site(rest),
        "pr-audit" => cmd_pr_audit(rest),
        _ => Err(format!("unknown subcommand '{cmd}'\n{}", usage())),
    }
}

fn usage() -> &'static str {
    "usage: vault-builder <validate|build-plugin|build-site|verify-site|pr-audit> [flags]"
}

fn cmd_validate(args: &[String]) -> Result<String, String> {
    let mut registry = PathBuf::from("registry");
    let mut i = 0;
    // BOUNDED: i increments by at least 1 each iteration up to args.len()
    while i < args.len() {
        if args[i] == "--registry" {
            registry = PathBuf::from(take(args, &mut i, "--registry")?);
        } else {
            return Err(format!("unknown flag '{}'", args[i]));
        }
        i += 1;
    }
    let reg = load_and_validate_registry(&registry)?;
    Ok(format!(
        "Registry valid: {} keys, {} plugins, {} revocations",
        reg.keys.keys.len(),
        reg.plugins.len(),
        reg.revocations.revoked.len()
    ))
}

fn cmd_build_plugin(args: &[String]) -> Result<String, String> {
    let (mut src, mut out, mut kind_s) = (None, None, None);
    let (mut key_env, mut key_file) = (None, None);
    let mut dev_mode = DevMode::Off;
    let mut i = 0;
    // BOUNDED: i increments by at least 1 each iteration up to args.len()
    while i < args.len() {
        match args[i].as_str() {
            "--source-dir" => src = Some(PathBuf::from(take(args, &mut i, "--source-dir")?)),
            "--out" => out = Some(PathBuf::from(take(args, &mut i, "--out")?)),
            "--build-kind" => kind_s = Some(take(args, &mut i, "--build-kind")?),
            "--sign-key-env" => key_env = Some(take(args, &mut i, "--sign-key-env")?),
            "--sign-key-file" => {
                key_file = Some(PathBuf::from(take(args, &mut i, "--sign-key-file")?));
            }
            "--dev" => {
                if dev_mode == DevMode::Off {
                    dev_mode = DevMode::Auto;
                }
            }
            "--dev-id" => dev_mode = DevMode::CustomId(take(args, &mut i, "--dev-id")?),
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    let src = src.ok_or_else(|| "missing --source-dir".to_owned())?;
    let out = out.ok_or_else(|| "missing --out".to_owned())?;
    let kind = match kind_s.as_deref() {
        Some("rust_wasm") => BuildKind::RustWasm,
        Some("js_script") => BuildKind::JsScript,
        _ => return Err("--build-kind must be rust_wasm or js_script".to_owned()),
    };
    let sk = load_signing_key(key_env.as_deref(), key_file.as_deref())?;
    let (manifest, bytes) = build_and_pack_plugin(&src, kind, sk.as_ref(), &dev_mode)?;
    if let Some(p) = out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| format!("create out parent: {e}"))?;
    }
    fs::write(&out, &bytes).map_err(|e| format!("write '{}': {e}", out.display()))?;
    Ok(format!(
        "Built {}@{} -> {} ({} B)",
        manifest.id,
        manifest.version,
        out.display(),
        bytes.len()
    ))
}

fn cmd_build_site(args: &[String]) -> Result<String, String> {
    let mut registry = PathBuf::from("registry");
    let mut out = PathBuf::from("public");
    let mut prev_sequence = 0u64;
    let mut existing = None;
    let mut key_env = None;
    let mut key_file = None;
    let mut ttl_days = 30u64;
    let mut site_dir = None;
    let mut allow_unsigned = false;
    let mut i = 0;
    // BOUNDED: i increments by at least 1 each iteration up to args.len()
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => registry = PathBuf::from(take(args, &mut i, "--registry")?),
            "--out" => out = PathBuf::from(take(args, &mut i, "--out")?),
            "--prev-sequence" => {
                prev_sequence = take(args, &mut i, "--prev-sequence")?
                    .parse::<u64>()
                    .map_err(|_| "invalid --prev-sequence".to_owned())?;
            }
            "--existing-packages-dir" => {
                existing = Some(PathBuf::from(take(
                    args,
                    &mut i,
                    "--existing-packages-dir",
                )?));
            }
            "--sign-key-env" => key_env = Some(take(args, &mut i, "--sign-key-env")?),
            "--sign-key-file" => {
                key_file = Some(PathBuf::from(take(args, &mut i, "--sign-key-file")?));
            }
            "--ttl-days" => {
                ttl_days = take(args, &mut i, "--ttl-days")?
                    .parse::<u64>()
                    .map_err(|_| "invalid --ttl-days".to_owned())?;
            }
            "--site-dir" => site_dir = Some(PathBuf::from(take(args, &mut i, "--site-dir")?)),
            "--allow-unsigned-dry-run" => allow_unsigned = true,
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    let sk = load_signing_key(key_env.as_deref(), key_file.as_deref())?;
    let seq = build_site(&BuildSiteArgs {
        registry_dir: registry,
        out_dir: out.clone(),
        prev_sequence,
        existing_packages_dir: existing,
        signing_key: sk,
        ttl_days,
        site_dir,
        allow_unsigned_dry_run: allow_unsigned,
    })?;
    Ok(format!(
        "Built Vault site sequence={seq} in {}",
        out.display()
    ))
}

fn cmd_verify_site(args: &[String]) -> Result<String, String> {
    let mut site = PathBuf::from("public");
    let mut keys = PathBuf::from("registry/keys.toml");
    let mut min_seq = 0u64;
    let mut i = 0;
    // BOUNDED: i increments by at least 1 each iteration up to args.len()
    while i < args.len() {
        match args[i].as_str() {
            "--site" => site = PathBuf::from(take(args, &mut i, "--site")?),
            "--keys" => keys = PathBuf::from(take(args, &mut i, "--keys")?),
            "--min-sequence" => {
                min_seq = take(args, &mut i, "--min-sequence")?
                    .parse::<u64>()
                    .map_err(|_| "invalid --min-sequence".to_owned())?;
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    verify_site(&site, &keys, min_seq)
}

fn cmd_pr_audit(args: &[String]) -> Result<String, String> {
    let mut registry = PathBuf::from("registry");
    let mut out_md = PathBuf::from("audit.md");
    let mut work_dir = PathBuf::from(".vault-work/pr-audit");
    let mut i = 0;
    // BOUNDED: i increments by at least 1 each iteration up to args.len()
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => registry = PathBuf::from(take(args, &mut i, "--registry")?),
            "--out-markdown" => out_md = PathBuf::from(take(args, &mut i, "--out-markdown")?),
            "--work-dir" => work_dir = PathBuf::from(take(args, &mut i, "--work-dir")?),
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    pr_audit(&registry, &out_md, &work_dir)
}

fn take(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("{flag} requires a value"))
}
