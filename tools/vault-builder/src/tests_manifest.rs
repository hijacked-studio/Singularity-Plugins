//! Unit tests for `singularity:plugin@2.0.0` manifest and capability validation.

use crate::schema::{PluginManifest, validate_manifest};

#[test]
fn manifest_validation_accepts_v2_hero_surface_blob_and_audio() {
    let raw = r#"
id = "com.example.kernel"
name = "Kernel"
version = "1.0.0"
description = "UI Kernel test plugin."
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
            "id = \"com.example.v2\"\nname = \"V2\"\nversion = \"1.0.0\"\ndescription = \"Version test.\"\n[api_version]\nmajor = {major}\nminor = {minor}\npatch = 0\n{cap}"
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

#[test]
fn manifest_validation_accepts_surface_hints_state_schema_and_mcp_tools() {
    let raw = r#"
id = "com.example.ai"
name = "AI Ready"
version = "1.0.0"
description = "Self-describing AI-ready plugin."
[api_version]
major = 2
minor = 0
patch = 0
[[capabilities]]
capability = "mcp_tools"
tool_ids = ["ping"]
[[elements]]
element_type = "card"
label = "Card"
description = "Interactive summary card."
[elements.default_state]
title = "Hello"
[elements.state_schema]
type = "object"
additionalProperties = false
[elements.state_schema.properties.title]
type = "string"
maxLength = 64
[[hud_panels]]
panel_id = "main"
title = "Main"
description = "Primary panel."
[[importers]]
importer_id = "csv"
label = "CSV"
description = "Imports tabular CSV."
format_hint = "Comma-separated with header row."
[[exporters]]
exporter_id = "md"
label = "Markdown"
mime_type = "text/markdown"
description = "Exports Markdown notes."
[[url_unfurlers]]
unfurler_id = "issue"
label = "Issue"
description = "Unfurls issue links."
path_hint = "/org/repo/issues/<id>"
[[actions]]
action_id = "sync"
label = "Sync"
description = "Syncs selected card."
[[mcp_tools]]
tool_id = "ping"
description = "Checks plugin readiness."
read_only = true
[mcp_tools.input_schema]
type = "object"
additionalProperties = false
[mcp_tools.input_schema.properties.msg]
type = "string"
maxLength = 128
"#;
    let m: PluginManifest = toml::from_str(raw).expect("parse self-describing manifest");
    assert!(validate_manifest(&m).is_ok());
}

#[test]
fn manifest_validation_rejects_bad_surface_hints_and_mcp_schemas() {
    let base = "id = \"com.example.bad\"\nname = \"Bad\"\nversion = \"1.0.0\"\ndescription = \"Invalid metadata test.\"\n[api_version]\nmajor = 2\nminor = 0\npatch = 0\n";
    let no_desc_base = "id = \"com.example.bad\"\nname = \"Bad\"\nversion = \"1.0.0\"\n[api_version]\nmajor = 2\nminor = 0\npatch = 0\n";
    let long_desc = "a".repeat(513);
    let long_hint = "p".repeat(257);
    let cases = [
        no_desc_base.to_owned(),
        format!("{base}[[hud_panels]]\npanel_id = \"main\"\ntitle = \"Main\"\n"),
        format!(
            "{base}[[hud_panels]]\npanel_id = \"main\"\ntitle = \"Main\"\ndescription = \"   \"\n"
        ),
        format!(
            "{base}[[hud_panels]]\npanel_id = \"main\"\ntitle = \"Main\"\ndescription = \"{long_desc}\"\n"
        ),
        format!("{base}[[elements]]\nelement_type = \"c\"\nlabel = \"C\"\n"),
        format!(
            "{base}[[elements]]\nelement_type = \"c\"\nlabel = \"C\"\ndescription = \"Missing schema.\"\n"
        ),
        format!(
            "{base}[[importers]]\nimporter_id = \"csv\"\nlabel = \"CSV\"\ndescription = \"CSV.\"\n"
        ),
        format!(
            "{base}[[url_unfurlers]]\nunfurler_id = \"u\"\nlabel = \"U\"\ndescription = \"U.\"\n"
        ),
        format!(
            "{base}[[url_unfurlers]]\nunfurler_id = \"u\"\nlabel = \"U\"\ndescription = \"U.\"\npath_hint = \"{long_hint}\"\n"
        ),
        format!("{base}[[actions]]\naction_id = \"a\"\nlabel = \"A\"\n"),
        format!(
            "{base}[[exporters]]\nexporter_id = \"e\"\nlabel = \"E\"\nmime_type = \"text/plain\"\n"
        ),
        format!("{base}[[canvas_tools]]\ntool_id = \"t\"\nlabel = \"T\"\n"),
        format!(
            "{base}[[elements]]\nelement_type = \"c\"\nlabel = \"C\"\ndescription = \"Bad schema.\"\n[elements.state_schema]\ntype = \"object\"\nadditionalProperties = true\n[elements.state_schema.properties.x]\ntype = \"string\"\n"
        ),
        format!(
            "{base}[[elements]]\nelement_type = \"c\"\nlabel = \"C\"\ndescription = \"Bad default.\"\n[elements.default_state]\ncount = \"oops\"\n[elements.state_schema]\ntype = \"object\"\nadditionalProperties = false\n[elements.state_schema.properties.count]\ntype = \"integer\"\n"
        ),
        format!(
            "{base}[[elements]]\nelement_type = \"c\"\nlabel = \"C\"\ndescription = \"Ref schema.\"\n[elements.state_schema]\ntype = \"object\"\n\"$ref\" = \"#/$defs/x\"\n[elements.state_schema.properties]\n"
        ),
        format!(
            "{base}[[mcp_tools]]\ntool_id = \"this_tool_name_is_definitely_far_too_long_for_canonical_budget\"\ndescription = \"Too long\"\n[mcp_tools.input_schema]\ntype = \"object\"\n[mcp_tools.input_schema.properties]\n"
        ),
        format!(
            "{base}[[mcp_tools]]\ntool_id = \"opaque\"\ndescription = \"Missing props\"\n[mcp_tools.input_schema]\ntype = \"object\"\n"
        ),
        format!(
            "{base}[[mcp_tools]]\ntool_id = \"untyped\"\ndescription = \"Untyped arr\"\n[mcp_tools.input_schema]\ntype = \"object\"\n[mcp_tools.input_schema.properties.items]\ntype = \"array\"\n"
        ),
        format!(
            "{base}[[mcp_tools]]\ntool_id = \"empty\"\ndescription = \"  \"\n[mcp_tools.input_schema]\ntype = \"object\"\n[mcp_tools.input_schema.properties]\n"
        ),
    ];
    for case in cases {
        let m: PluginManifest = toml::from_str(&case).expect("parse invalid surface manifest");
        assert!(validate_manifest(&m).is_err(), "expected err for:\n{case}");
    }
}

const MCP_AUDIT_FULL_TOML: &str = r#"
id = "com.example.full"
name = "Full"
version = "2.1.0"
description = "Complete AI-ready plugin."
[api_version]
major = 2
minor = 0
patch = 0
[[elements]]
element_type = "card"
label = "Card"
description = "Card description."
[elements.state_schema]
type = "object"
[elements.state_schema.properties]
[[importers]]
importer_id = "csv"
label = "CSV"
description = "CSV importer."
format_hint = "Header row + columns."
[[url_unfurlers]]
unfurler_id = "link"
label = "Link"
description = "URL unfurler."
path_hint = "/items/<id>"
[[mcp_tools]]
tool_id = "run"
description = "Runs the tool."
[mcp_tools.input_schema]
type = "object"
[mcp_tools.input_schema.properties]
"#;

const MCP_AUDIT_SURFACES_TOML: &str = r#"
id = "com.example.surf"
name = "Surf"
version = "2.1.0"
description = "Panel-only self-describing plugin."
[api_version]
major = 2
minor = 0
patch = 0
[[hud_panels]]
panel_id = "main"
title = "Main"
description = "Main floating panel."
"#;

#[test]
fn mcp_readiness_audit_reports_mcp_tools_and_surfaces_only() {
    use crate::site::{append_mcp_readiness_section, summarize_manifest};

    let full: PluginManifest = toml::from_str(MCP_AUDIT_FULL_TOML).expect("parse full");
    let surf: PluginManifest = toml::from_str(MCP_AUDIT_SURFACES_TOML).expect("parse surf");

    let rows = vec![
        summarize_manifest(&full.id, &full.version, &full),
        summarize_manifest(&surf.id, &surf.version, &surf),
    ];
    assert_eq!(rows[0].surface_descriptions, (3, 3));
    assert_eq!(rows[0].element_state_schemas, (1, 1));
    assert_eq!(rows[0].hint_coverage, (2, 2));
    assert_eq!(rows[0].mcp_tool_ids, vec!["run".to_owned()]);
    assert!(rows[0].has_top_description);

    assert_eq!(rows[1].surface_descriptions, (1, 1));
    assert_eq!(rows[1].element_state_schemas, (0, 0));
    assert_eq!(rows[1].hint_coverage, (0, 0));

    let mut md = String::new();
    append_mcp_readiness_section(&mut md, &rows);
    assert!(md.contains("### AI / MCP Readiness"));
    assert!(md.contains(
        "| `com.example.full` | `2.1.0` | 3/3 | 1/1 | 2/2 | 1 (`run`) | Ready (MCP tools) |"
    ));
    assert!(md.contains("| `com.example.surf` | `2.1.0` | 1/1 | — | — | 0 | Ready (surfaces) |"));
}
