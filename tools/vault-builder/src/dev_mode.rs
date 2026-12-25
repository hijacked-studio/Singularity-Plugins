//! In-memory `--dev` / `--dev-id` manifest identity rewrite for local testing of official plugins.

use crate::schema::{MAX_MANIFEST_BYTES, PluginManifest, validate_manifest};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum DevMode {
    #[default]
    Off,
    Auto,
    CustomId(String),
}

pub(crate) fn rewrite_manifest_for_dev(
    manifest_str: &str,
    manifest: PluginManifest,
    dev_mode: &DevMode,
) -> Result<(PluginManifest, Vec<u8>), String> {
    let rewritten_id = match dev_mode {
        DevMode::Off => return Ok((manifest, manifest_str.as_bytes().to_vec())),
        DevMode::Auto => {
            if let Some(rest) = manifest.id.strip_prefix("com.singularity.") {
                format!("dev.singularity.{rest}")
            } else if manifest.id.starts_with("dev.") {
                manifest.id.clone()
            } else {
                format!("dev.{}", manifest.id)
            }
        }
        DevMode::CustomId(custom) => {
            if custom.starts_with("com.singularity.") {
                return Err(format!(
                    "--dev-id '{custom}' cannot use reserved 'com.singularity.*' namespace"
                ));
            }
            custom.clone()
        }
    };
    let rewritten_name = if manifest.name.ends_with(" (Dev)") {
        manifest.name.clone()
    } else {
        format!("{} (Dev)", manifest.name)
    };
    let mut table: toml::Table =
        toml::from_str(manifest_str).map_err(|e| format!("parse manifest table: {e}"))?;
    table.insert("id".to_owned(), toml::Value::String(rewritten_id));
    table.insert("name".to_owned(), toml::Value::String(rewritten_name));
    let serialized = toml::to_string(&table).map_err(|e| format!("serialize dev manifest: {e}"))?;
    if serialized.len() > MAX_MANIFEST_BYTES {
        return Err("rewritten dev manifest exceeds 64 KiB cap".to_owned());
    }
    let rewritten: PluginManifest =
        toml::from_str(&serialized).map_err(|e| format!("re-parse dev manifest: {e}"))?;
    validate_manifest(&rewritten).map_err(|e| format!("dev manifest invalid: {e}"))?;
    Ok((rewritten, serialized.into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: &str) -> PluginManifest {
        toml::from_str(raw).expect("parse manifest")
    }

    const CALC_MANIFEST: &str = r#"id = "com.singularity.calculator"
name = "Calculator"
version = "2.0.0"
capabilities = []

[api_version]
major = 0
minor = 3
patch = 0

[[hud_panels]]
panel_id = "calculator"
title = "Calculator"

[[actions]]
action_id = "open_calculator"
label = "Open Calculator"
surfaces = ["command_palette"]
"#;

    #[test]
    fn off_mode_preserves_manifest_bytes_verbatim() {
        let parsed = parse(CALC_MANIFEST);
        let (out, bytes) =
            rewrite_manifest_for_dev(CALC_MANIFEST, parsed.clone(), &DevMode::Off).expect("off");
        assert_eq!(out.id, parsed.id);
        assert_eq!(out.name, parsed.name);
        assert_eq!(out.version, parsed.version);
        assert_eq!(bytes, CALC_MANIFEST.as_bytes());
    }

    #[test]
    fn auto_mode_rewrites_reserved_example_and_dev_ids_and_preserves_tables() {
        let (calc, calc_bytes) =
            rewrite_manifest_for_dev(CALC_MANIFEST, parse(CALC_MANIFEST), &DevMode::Auto)
                .expect("calc auto");
        assert_eq!(calc.id, "dev.singularity.calculator");
        assert_eq!(calc.name, "Calculator (Dev)");
        let calc_toml = std::str::from_utf8(&calc_bytes).expect("utf8");
        let table: toml::Table = toml::from_str(calc_toml).expect("table");
        assert_eq!(
            table
                .get("hud_panels")
                .and_then(toml::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        assert_eq!(
            table
                .get("actions")
                .and_then(toml::Value::as_array)
                .map(Vec::len),
            Some(1)
        );

        let ex_raw = CALC_MANIFEST.replace("com.singularity.calculator", "com.example.foo");
        let (ex, _) =
            rewrite_manifest_for_dev(&ex_raw, parse(&ex_raw), &DevMode::Auto).expect("ex auto");
        assert_eq!(ex.id, "dev.com.example.foo");
        assert_eq!(ex.name, "Calculator (Dev)");

        let dev_raw = CALC_MANIFEST
            .replace("com.singularity.calculator", "dev.example.foo")
            .replace("name = \"Calculator\"", "name = \"Calculator (Dev)\"");
        let (dev, _) =
            rewrite_manifest_for_dev(&dev_raw, parse(&dev_raw), &DevMode::Auto).expect("dev auto");
        assert_eq!(dev.id, "dev.example.foo");
        assert_eq!(dev.name, "Calculator (Dev)");
    }

    #[test]
    fn custom_id_validates_and_rejects_reserved_or_invalid_ids() {
        let (custom, _) = rewrite_manifest_for_dev(
            CALC_MANIFEST,
            parse(CALC_MANIFEST),
            &DevMode::CustomId("dev.me.calc".to_owned()),
        )
        .expect("custom ok");
        assert_eq!(custom.id, "dev.me.calc");
        assert_eq!(custom.name, "Calculator (Dev)");

        let reserved = rewrite_manifest_for_dev(
            CALC_MANIFEST,
            parse(CALC_MANIFEST),
            &DevMode::CustomId("com.singularity.spoof".to_owned()),
        )
        .expect_err("reject reserved");
        assert!(reserved.contains("reserved 'com.singularity.*'"));

        let invalid = rewrite_manifest_for_dev(
            CALC_MANIFEST,
            parse(CALC_MANIFEST),
            &DevMode::CustomId("Bad ID!".to_owned()),
        )
        .expect_err("reject invalid");
        assert!(invalid.contains("dev manifest invalid"));
    }
}
