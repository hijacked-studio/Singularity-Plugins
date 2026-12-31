//! Informational AI / MCP readiness summary appended to `vault-builder pr-audit` reports.

use std::fmt::Write as _;

use crate::schema::PluginManifest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct McpReadinessRow {
    pub(crate) plugin_id: String,
    pub(crate) version: String,
    pub(crate) surface_descriptions: (usize, usize),
    pub(crate) element_state_schemas: (usize, usize),
    pub(crate) hint_coverage: (usize, usize),
    pub(crate) mcp_tool_ids: Vec<String>,
    pub(crate) has_top_description: bool,
}

pub(crate) fn summarize_manifest(
    plugin_id: &str,
    version: &str,
    manifest: &PluginManifest,
) -> McpReadinessRow {
    let surface_slices: [&[toml::Value]; 7] = [
        &manifest.elements,
        &manifest.hud_panels,
        &manifest.canvas_tools,
        &manifest.importers,
        &manifest.exporters,
        &manifest.url_unfurlers,
        &manifest.actions,
    ];
    let mut described = 0usize;
    let mut total_surfaces = 0usize;
    for slice in surface_slices {
        total_surfaces += slice.len();
        described += slice
            .iter()
            .filter(|entry| has_non_empty_str(entry, "description"))
            .count();
    }

    let with_state_schema = manifest
        .elements
        .iter()
        .filter(|entry| {
            entry
                .as_table()
                .is_some_and(|t| t.contains_key("state_schema"))
        })
        .count();

    let total_hints = manifest.importers.len() + manifest.url_unfurlers.len();
    let with_hints = manifest
        .importers
        .iter()
        .filter(|entry| has_non_empty_str(entry, "format_hint"))
        .count()
        + manifest
            .url_unfurlers
            .iter()
            .filter(|entry| has_non_empty_str(entry, "path_hint"))
            .count();

    let mcp_tool_ids = manifest
        .mcp_tools
        .iter()
        .filter_map(|entry| {
            entry
                .as_table()
                .and_then(|t| t.get("tool_id"))
                .and_then(toml::Value::as_str)
                .map(str::to_owned)
        })
        .collect();

    McpReadinessRow {
        plugin_id: plugin_id.to_owned(),
        version: version.to_owned(),
        surface_descriptions: (described, total_surfaces),
        element_state_schemas: (with_state_schema, manifest.elements.len()),
        hint_coverage: (with_hints, total_hints),
        mcp_tool_ids,
        has_top_description: !manifest.description.trim().is_empty(),
    }
}

pub(crate) fn append_mcp_readiness_section(md: &mut String, rows: &[McpReadinessRow]) {
    md.push_str("\n### AI / MCP Readiness\n\n");
    md.push_str(
        "| Plugin | Version | Surface Descriptions | Element state_schema | Importer / Unfurler Hints | [[mcp_tools]] | Status |\n",
    );
    md.push_str("| :--- | :--- | ---: | ---: | ---: | :--- | :--- |\n");
    if rows.is_empty() {
        md.push_str("| _No plugins registered yet._ | — | — | — | — | — | — |\n");
        return;
    }
    for row in rows {
        let surf = format_ratio(row.surface_descriptions);
        let schema = format_ratio(row.element_state_schemas);
        let hints = format_ratio(row.hint_coverage);
        let tools = format_tool_list(&row.mcp_tool_ids);
        let status = format_status(row);
        let _ = writeln!(
            md,
            "| `{}` | `{}` | {surf} | {schema} | {hints} | {tools} | {status} |",
            row.plugin_id, row.version,
        );
    }
}

fn has_non_empty_str(entry: &toml::Value, key: &str) -> bool {
    entry
        .as_table()
        .and_then(|t| t.get(key))
        .and_then(toml::Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

fn format_ratio((present, total): (usize, usize)) -> String {
    if total == 0 {
        "—".to_owned()
    } else {
        format!("{present}/{total}")
    }
}

fn format_tool_list(tool_ids: &[String]) -> String {
    if tool_ids.is_empty() {
        "0".to_owned()
    } else {
        let list = tool_ids
            .iter()
            .map(|id| format!("`{id}`"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} ({list})", tool_ids.len())
    }
}

fn format_status(row: &McpReadinessRow) -> String {
    let mut warnings = Vec::new();
    if !row.has_top_description {
        warnings.push("missing top-level description");
    }
    if row.surface_descriptions.0 < row.surface_descriptions.1 {
        warnings.push("missing surface description(s)");
    }
    if row.element_state_schemas.0 < row.element_state_schemas.1 {
        warnings.push("missing element state_schema");
    }
    if row.hint_coverage.0 < row.hint_coverage.1 {
        warnings.push("missing importer/unfurler hint(s)");
    }
    if warnings.is_empty() {
        if row.mcp_tool_ids.is_empty() {
            "Ready (surfaces)".to_owned()
        } else {
            "Ready (MCP tools)".to_owned()
        }
    } else {
        format!("Needs attention: {}", warnings.join(", "))
    }
}
