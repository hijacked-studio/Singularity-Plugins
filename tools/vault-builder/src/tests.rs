use std::collections::BTreeMap;

use ed25519_dalek::SigningKey;

use crate::crypto::{
    VAULT_SIG_DOMAIN, VAULT_SIG_PAYLOAD_BYTES, VaultSigFields, build_vault_sig_message,
    compute_key_id, encode_hex, sign_vault_index, verify_vault_index_signature,
};
use crate::splugin::{inspect_and_verify_splugin, pack_zip};
use crate::validate::{validate_lower_hex, validate_svg_icon};

#[test]
fn vault_sig_payload_is_exact_87_bytes() {
    let msg = build_vault_sig_message(&VaultSigFields {
        version: 1,
        sequence: 5,
        generated_at_unix: 1000,
        expires_at_unix: 2000,
        index_sha256: [0x11; 32],
    });
    assert_eq!(msg.len(), VAULT_SIG_PAYLOAD_BYTES);
    assert_eq!(&msg[..VAULT_SIG_DOMAIN.len()], VAULT_SIG_DOMAIN);
    assert_eq!(
        &msg[VAULT_SIG_DOMAIN.len()..VAULT_SIG_DOMAIN.len() + 4],
        &1u32.to_le_bytes()
    );
}

#[test]
fn splugin_pack_sign_verify_and_tamper_rejection() {
    let sk_bytes = [7u8; 32];
    let sk = SigningKey::from_bytes(&sk_bytes);
    let pk_hex = encode_hex(&sk.verifying_key().to_bytes());
    let manifest = br#"
id = "com.singularity.demo"
name = "Demo"
version = "1.0.0"
description = "Demo plugin."
script_entry = "plugin.js"
[api_version]
major = 2
minor = 0
patch = 0
"#;
    let mut assets = BTreeMap::new();
    assets.insert("plugin.js".to_owned(), b"definePlugin({});".to_vec());

    let archive = pack_zip(manifest, &[], &assets, Some(&sk_bytes)).expect("pack signed");
    let info =
        inspect_and_verify_splugin(&archive, std::slice::from_ref(&pk_hex)).expect("verify signed");
    assert!(info.signer_trusted);
    assert_eq!(
        info.signer_key_id.as_deref(),
        Some(compute_key_id(&sk.verifying_key().to_bytes()).as_str())
    );

    let untrusted = inspect_and_verify_splugin(&archive, &[]).expect("verify self-signed");
    assert!(!untrusted.signer_trusted);

    let env = sign_vault_index(b"{}", 2, 100, 200, &sk_bytes).expect("sign index");
    let sig_raw = serde_json::to_vec(&env).expect("encode sig");
    assert!(verify_vault_index_signature(&sig_raw, std::slice::from_ref(&pk_hex), 2).is_ok());
    assert!(verify_vault_index_signature(&sig_raw, std::slice::from_ref(&pk_hex), 3).is_err());

    let mut bad_sig_env = env;
    bad_sig_env.sequence = 9;
    let bad_raw = serde_json::to_vec(&bad_sig_env).expect("encode bad sig");
    assert!(verify_vault_index_signature(&bad_raw, &[pk_hex], 0).is_err());
}

#[test]
fn empty_registry_build_and_verify_site_roundtrip() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let dir = tmp.path();
    let reg_dir = dir.join("registry");
    let out_dir = dir.join("public");
    std::fs::create_dir_all(reg_dir.join("plugins")).expect("mkdir plugins");
    let sk_bytes = [9u8; 32];
    let sk = SigningKey::from_bytes(&sk_bytes);
    let pk_bytes = sk.verifying_key().to_bytes();
    let keys_toml = format!(
        "[[keys]]\nrole = \"primary\"\nkey_id = \"{}\"\npublic_key = \"{}\"\nstatus = \"active\"\n",
        compute_key_id(&pk_bytes),
        encode_hex(&pk_bytes)
    );
    std::fs::write(reg_dir.join("keys.toml"), keys_toml).expect("write keys");
    let seq = crate::site::build_site(&crate::site::BuildSiteArgs {
        registry_dir: reg_dir.clone(),
        out_dir: out_dir.clone(),
        prev_sequence: 0,
        existing_packages_dir: None,
        signing_key: Some(sk_bytes),
        ttl_days: 30,
        site_dir: None,
        allow_unsigned_dry_run: false,
    })
    .expect("build empty site");
    assert_eq!(seq, 1);
    let msg = crate::site::verify_site(&out_dir, &reg_dir.join("keys.toml"), 1)
        .expect("verify empty site");
    assert!(msg.contains("seq=1"));
}

#[test]
fn svg_sanitizer_and_commit_sha_validation() {
    assert!(validate_svg_icon(b"<svg viewBox=\"0 0 24 24\"><circle r=\"4\"/></svg>", "ok").is_ok());
    assert!(validate_svg_icon(b"<svg><script>alert(1)</script></svg>", "xss").is_err());
    assert!(validate_svg_icon(b"<svg onload=\"x()\"></svg>", "onload").is_err());
    assert!(validate_svg_icon(b"<svg><foreignObject/></svg>", "fo").is_err());
    assert!(validate_lower_hex("0123456789abcdef0123456789abcdef01234567", 40, "sha").is_ok());
    assert!(validate_lower_hex("main", 40, "sha").is_err());
}

#[test]
fn build_site_uses_surfaces_from_latest_semver_release() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let (reg_dir, existing, out_dir) = (
        tmp.path().join("registry"),
        tmp.path().join("existing"),
        tmp.path().join("public"),
    );
    let sk_bytes = [11u8; 32];
    seed_multi_release_fixture(&reg_dir, &existing, &sk_bytes);

    let seq = crate::site::build_site(&crate::site::BuildSiteArgs {
        registry_dir: reg_dir,
        out_dir: out_dir.clone(),
        prev_sequence: 0,
        existing_packages_dir: Some(existing),
        signing_key: Some(sk_bytes),
        ttl_days: 30,
        site_dir: None,
        allow_unsigned_dry_run: false,
    })
    .expect("build multi-release site");
    assert_eq!(seq, 1);

    let index: crate::schema::VaultIndex =
        serde_json::from_slice(&std::fs::read(out_dir.join("index.json")).expect("read index"))
            .expect("parse index");
    let entry = &index.plugins[0];
    assert_eq!(entry.surfaces.hud_panels, 1);
    assert_eq!(entry.surfaces.actions, 1);
    assert_eq!(
        entry.releases.last().map(|r| r.version.as_str()),
        Some("1.1.0")
    );
}

fn seed_multi_release_fixture(
    reg_dir: &std::path::Path,
    existing: &std::path::Path,
    sk_bytes: &[u8; 32],
) {
    let pkg_dir = existing.join("packages/com.example.multi");
    std::fs::create_dir_all(reg_dir.join("plugins")).expect("mkdir plugins");
    std::fs::create_dir_all(&pkg_dir).expect("mkdir pkg_dir");
    let pk_bytes = SigningKey::from_bytes(sk_bytes).verifying_key().to_bytes();
    let keys_toml = format!(
        "[[keys]]\nrole = \"primary\"\nkey_id = \"{}\"\npublic_key = \"{}\"\nstatus = \"active\"\n",
        compute_key_id(&pk_bytes),
        encode_hex(&pk_bytes)
    );
    std::fs::write(reg_dir.join("keys.toml"), keys_toml).expect("write keys");

    let mut assets = BTreeMap::new();
    assets.insert("plugin.js".to_owned(), b"definePlugin({});".to_vec());
    let m100 = b"id = \"com.example.multi\"\nname = \"Multi\"\nversion = \"1.0.0\"\ndescription = \"Multi release fixture.\"\nscript_entry = \"plugin.js\"\n[api_version]\nmajor = 2\nminor = 0\npatch = 0\n[[actions]]\naction_id = \"act\"\nlabel = \"Act\"\ndescription = \"Runs demo action.\"\nsurfaces = [\"command_palette\"]\n";
    let m110 = b"id = \"com.example.multi\"\nname = \"Multi\"\nversion = \"1.1.0\"\ndescription = \"Multi release fixture.\"\nscript_entry = \"plugin.js\"\n[api_version]\nmajor = 2\nminor = 0\npatch = 0\n[[hud_panels]]\npanel_id = \"panel\"\ntitle = \"Panel\"\ndescription = \"Demo HUD panel.\"\n[[actions]]\naction_id = \"act\"\nlabel = \"Act\"\ndescription = \"Runs demo action.\"\nsurfaces = [\"command_palette\"]\n";
    std::fs::write(
        pkg_dir.join("1.0.0.splugin"),
        pack_zip(m100, &[], &assets, Some(sk_bytes)).expect("pack 1.0.0"),
    )
    .expect("write 1.0.0");
    std::fs::write(
        pkg_dir.join("1.1.0.splugin"),
        pack_zip(m110, &[], &assets, Some(sk_bytes)).expect("pack 1.1.0"),
    )
    .expect("write 1.1.0");
    let plugin_toml = "id = \"com.example.multi\"\nname = \"Multi\"\ntagline = \"Tests latest semver surfaces.\"\ndescription = \"Verifies build-site reads surfaces from the highest semver release.\"\nlicense = \"MIT\"\ntrust_tier = \"verified_community\"\nfeatured = false\ncategories = [\"utilities\"]\ntags = [\"test\"]\n[author]\nname = \"Tester\"\n[[releases]]\nversion = \"1.0.0\"\npublished_at_unix = 1798128000\nchangelog = \"Initial.\"\nsource_repo = \"https://github.com/hijacked-studio/Singularity-Plugins\"\nsource_commit = \"0123456789abcdef0123456789abcdef01234567\"\nsource_subdir = \"plugins/multi\"\nbuild_kind = \"js_script\"\nplatforms = [\"desktop\", \"web\", \"android\"]\n[[releases]]\nversion = \"1.1.0\"\npublished_at_unix = 1798214400\nchangelog = \"Adds panel.\"\nsource_repo = \"https://github.com/hijacked-studio/Singularity-Plugins\"\nsource_commit = \"89abcdef0123456789abcdef0123456789abcdef\"\nsource_subdir = \"plugins/multi\"\nbuild_kind = \"js_script\"\nplatforms = [\"desktop\", \"web\", \"android\"]\n";
    std::fs::write(reg_dir.join("plugins/com.example.multi.toml"), plugin_toml)
        .expect("write plugin toml");
}

#[test]
fn semver_range_validation_and_matching() {
    use crate::semver_range::{is_valid_semver_range, matches_semver_range};

    for ok in ["*", "1.2.3", ">=1.0.0,<1.2.0", "^1.0.0", "~0.2.1"] {
        assert!(is_valid_semver_range(ok), "expected valid range: {ok}");
    }
    assert!(matches_semver_range("*", "0.0.1"));
    assert!(matches_semver_range("1.2.3", "1.2.3"));
    assert!(!matches_semver_range("1.2.3", "1.2.4"));
    assert!(matches_semver_range(">=1.0.0,<1.2.0", "1.1.9"));
    assert!(!matches_semver_range(">=1.0.0,<1.2.0", "1.2.0"));
    assert!(matches_semver_range("^1.0.0", "1.9.9"));
    assert!(!matches_semver_range("^1.0.0", "2.0.0"));
    assert!(matches_semver_range("~0.2.1", "0.2.9"));
    assert!(!matches_semver_range("~0.2.1", "0.3.0"));

    for bad in [
        "",
        "1.0.0,",
        "1,2,3,4,5,6,7,8,9",
        "1.0",
        "^18446744073709551615.0.0",
        "~0.18446744073709551615.0",
        "not-a-ver",
    ] {
        assert!(!is_valid_semver_range(bad), "expected invalid range: {bad}");
    }
}

#[test]
fn splugin_rejects_dual_entrypoint_missing_and_invalid_utf8_script() {
    let manifest_js = br#"
id = "com.example.js"
name = "JS"
version = "1.0.0"
description = "JS validation fixture."
script_entry = "plugin.js"
[api_version]
major = 2
minor = 0
patch = 0
"#;
    let mut assets = BTreeMap::new();
    assets.insert("plugin.js".to_owned(), b"definePlugin({});".to_vec());

    let dual = pack_zip(manifest_js, b"\0asm\x01\x00\x00\x00", &assets, None).expect("pack dual");
    assert!(inspect_and_verify_splugin(&dual, &[]).is_err());

    let missing = pack_zip(manifest_js, &[], &BTreeMap::new(), None).expect("pack missing");
    assert!(inspect_and_verify_splugin(&missing, &[]).is_err());

    let mut bad_utf8 = BTreeMap::new();
    bad_utf8.insert("plugin.js".to_owned(), vec![0xff, 0xfe]);
    let bad_zip = pack_zip(manifest_js, &[], &bad_utf8, None).expect("pack bad utf8");
    assert!(inspect_and_verify_splugin(&bad_zip, &[]).is_err());
}

#[test]
fn zip_dedup_rejects_duplicate_central_directory_entries() {
    let mut raw = Vec::new();
    let cd_start = raw.len() as u32;
    for _ in 0..2 {
        raw.extend_from_slice(b"PK\x01\x02");
        raw.extend_from_slice(&[0u8; 24]);
        raw.extend_from_slice(&13u16.to_le_bytes());
        raw.extend_from_slice(&0u16.to_le_bytes());
        raw.extend_from_slice(&0u16.to_le_bytes());
        raw.extend_from_slice(&[0u8; 12]);
        raw.extend_from_slice(b"manifest.toml");
    }
    let cd_size = (raw.len() as u32) - cd_start;
    raw.extend_from_slice(b"PK\x05\x06");
    raw.extend_from_slice(&[0u8; 6]);
    raw.extend_from_slice(&2u16.to_le_bytes());
    raw.extend_from_slice(&cd_size.to_le_bytes());
    raw.extend_from_slice(&cd_start.to_le_bytes());
    raw.extend_from_slice(&0u16.to_le_bytes());
    assert!(crate::zip_dedup::reject_duplicate_zip_entries(&raw).is_err());
    assert!(inspect_and_verify_splugin(&raw, &[]).is_err());
}

#[test]
fn manifest_validation_rejects_bad_api_caps_and_forbidden_headers() {
    use crate::schema::{PluginManifest, validate_manifest};

    let base = |major: u16, minor: u16, cap: &str| -> String {
        format!(
            "id = \"com.example.cap\"\nname = \"Cap\"\nversion = \"1.0.0\"\ndescription = \"Cap test.\"\n[api_version]\nmajor = {major}\nminor = {minor}\npatch = 0\n{cap}"
        )
    };
    for (maj, min) in [(0, 3), (0, 4), (1, 0)] {
        let bad_api: PluginManifest = toml::from_str(&base(maj, min, "")).expect("parse api");
        assert!(validate_manifest(&bad_api).is_err(), "{maj}.{min} rejected");
    }

    for hdr in ["Connection", "TE", "Trailer", "Upgrade"] {
        let raw = base(
            2,
            0,
            &format!(
                "[[capabilities]]\ncapability = \"secrets_inject\"\n[[capabilities.bindings]]\nslot_id = \"k\"\ndomain = \"api.example.com\"\nheader_name = \"{hdr}\"\nheader_prefix = \"\"\n"
            ),
        );
        let m: PluginManifest = toml::from_str(&raw).expect("parse hdr");
        assert!(
            validate_manifest(&m).is_err(),
            "header {hdr} should be rejected"
        );
    }

    let cases = [
        "[[capabilities]]\ncapability = \"render_wgsl_shader\"\nmax_fps = 61\n",
        "[[capabilities]]\ncapability = \"render_pixel_surface\"\nmax_width = 2049\nmax_height = 64\n",
        "[[capabilities]]\ncapability = \"storage_kv\"\nquota_bytes = 134217729\n",
        "[[capabilities]]\ncapability = \"net_local\"\nloopback_ports = [0]\n",
        "[[capabilities]]\ncapability = \"net_http\"\nallowed_domains = [\"*.example.com\"]\n",
    ];
    for cap in cases {
        let m: PluginManifest = toml::from_str(&base(2, 0, cap)).expect("parse cap");
        assert!(validate_manifest(&m).is_err(), "cap should fail: {cap}");
    }
}

#[test]
fn capability_previews_truncate_safely_within_256_bytes() {
    use crate::schema::{
        MAX_VAULT_CAPABILITY_SUMMARY_BYTES, PluginManifest, extract_capability_previews,
    };

    let domains: Vec<String> = (0..30).map(|i| format!("\"d{i}.example.com\"")).collect();
    let raw = format!(
        "id = \"com.example.many\"\nname = \"Many\"\nversion = \"1.0.0\"\ndescription = \"Many domains fixture.\"\n[api_version]\nmajor = 2\nminor = 0\npatch = 0\n[[capabilities]]\ncapability = \"net_http\"\nallowed_domains = [{}]\n",
        domains.join(", ")
    );
    let m: PluginManifest = toml::from_str(&raw).expect("parse manifest");
    let previews = extract_capability_previews(&m);
    assert_eq!(previews.len(), 1);
    assert!(previews[0].summary.len() <= MAX_VAULT_CAPABILITY_SUMMARY_BYTES);
    assert!(previews[0].summary.ends_with("..."));

    let multibyte = "é".repeat(200);
    let mut m_utf8 = m;
    m_utf8.capabilities = vec![
        toml::from_str(&format!(
            "capability = \"net_http\"\nallowed_domains = [\"{multibyte}.com\"]"
        ))
        .expect("parse utf8 cap"),
    ];
    let p_utf8 = extract_capability_previews(&m_utf8);
    assert!(p_utf8[0].summary.len() <= MAX_VAULT_CAPABILITY_SUMMARY_BYTES);
    assert!(p_utf8[0].summary.ends_with("..."));
}

#[test]
fn verify_site_rejects_invalid_revocation_range_and_long_capability_summary() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let (reg_dir, existing, out_dir) = (
        tmp.path().join("registry"),
        tmp.path().join("existing"),
        tmp.path().join("public"),
    );
    let sk_bytes = [13u8; 32];
    seed_multi_release_fixture(&reg_dir, &existing, &sk_bytes);
    crate::site::build_site(&crate::site::BuildSiteArgs {
        registry_dir: reg_dir.clone(),
        out_dir: out_dir.clone(),
        prev_sequence: 0,
        existing_packages_dir: Some(existing),
        signing_key: Some(sk_bytes),
        ttl_days: 30,
        site_dir: None,
        allow_unsigned_dry_run: false,
    })
    .expect("build base site");

    let resign = |index: &crate::schema::VaultIndex| {
        let raw = serde_json::to_vec_pretty(index).expect("encode index");
        let sig = sign_vault_index(&raw, index.sequence, 100, 200, &sk_bytes).expect("sign index");
        std::fs::write(out_dir.join("index.json"), &raw).expect("write index");
        std::fs::write(
            out_dir.join("index.sig.json"),
            serde_json::to_vec_pretty(&sig).expect("encode sig"),
        )
        .expect("write sig");
    };

    let base: crate::schema::VaultIndex =
        serde_json::from_slice(&std::fs::read(out_dir.join("index.json")).expect("read index"))
            .expect("parse index");
    let mut bad_rev = base.clone();
    bad_rev.revoked.push(crate::schema::VaultRevocation {
        plugin_id: "com.example.multi".to_owned(),
        version: "bad-range".to_owned(),
        severity: crate::schema::VaultRevocationSeverity::Block,
        reason: "test".to_owned(),
        revoked_at_unix: 100,
    });
    resign(&bad_rev);
    assert!(crate::site::verify_site(&out_dir, &reg_dir.join("keys.toml"), 1).is_err());

    let mut bad_cap = base;
    bad_cap.plugins[0].releases[0]
        .capabilities
        .push(crate::schema::VaultCapabilityPreview {
            key: "net.http".to_owned(),
            risk: "High".to_owned(),
            summary: "x".repeat(257),
        });
    resign(&bad_cap);
    assert!(crate::site::verify_site(&out_dir, &reg_dir.join("keys.toml"), 1).is_err());
}
