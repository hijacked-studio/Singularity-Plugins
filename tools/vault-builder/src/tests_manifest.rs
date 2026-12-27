//! Unit tests for `singularity:plugin@2.0.0` manifest and capability validation.

use crate::schema::{PluginManifest, validate_manifest};

#[test]
fn manifest_validation_accepts_v2_hero_surface_blob_and_audio() {
    let raw = r#"
id = "com.example.kernel"
name = "Kernel"
version = "1.0.0"
[api_version]
major = 2
minor = 0
patch = 0
[[capabilities]]
capability = "hud_panel"
max_panels = 1
default_shortcut = "Ctrl+Shift+K"
[[capabilities]]
capability = "render_pixel_surface"
max_width = 2048
max_height = 2048
[[capabilities]]
capability = "blob_storage"
quota_bytes = 67108864
[[capabilities]]
capability = "audio_output"
"#;
    let m: PluginManifest = toml::from_str(raw).expect("parse v2 manifest");
    assert!(validate_manifest(&m).is_ok());

    let keys: Vec<&str> = m
        .capabilities
        .iter()
        .map(super::schema::PluginCapability::canonical_key)
        .collect();
    assert_eq!(
        keys,
        vec![
            "hud.panel",
            "render.pixel_surface",
            "blob.storage",
            "audio.output"
        ]
    );
}

#[test]
fn manifest_validation_rejects_bad_api_versions_and_caps() {
    let mk = |major: u16, minor: u16, cap: &str| {
        format!(
            "id = \"com.example.v2\"\nname = \"V2\"\nversion = \"1.0.0\"\n[api_version]\nmajor = {major}\nminor = {minor}\npatch = 0\n{cap}"
        )
    };
    for (maj, min) in [(0, 3), (0, 4), (0, 5), (1, 0), (2, 1), (3, 0)] {
        let m: PluginManifest = toml::from_str(&mk(maj, min, "")).expect("parse ver");
        assert!(validate_manifest(&m).is_err(), "{maj}.{min} should fail");
    }

    for cap in [
        "[[capabilities]]\ncapability = \"hud_panel\"\nmax_panels = 0\n",
        "[[capabilities]]\ncapability = \"hud_panel\"\nmax_panels = 17\n",
        "[[capabilities]]\ncapability = \"net_http\"\nallowed_domains = [\"127.0.0.1\"]\n",
        "[[capabilities]]\ncapability = \"audio_output\"\n[[capabilities]]\ncapability = \"audio_output\"\n",
        "[[capabilities]]\ncapability = \"render_pixel_surface\"\nmax_width = 2049\nmax_height = 64\n",
        "[[capabilities]]\ncapability = \"blob_storage\"\nquota_bytes = 0\n",
        "[[capabilities]]\ncapability = \"blob_storage\"\nquota_bytes = 67108865\n",
    ] {
        let m: PluginManifest = toml::from_str(&mk(2, 0, cap)).expect("parse bad v2 cap");
        assert!(validate_manifest(&m).is_err(), "expected err for {cap}");
    }
}
