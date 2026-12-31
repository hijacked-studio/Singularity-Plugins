//! Validation for manifest surface metadata, `state_schema`, and strict `mcp_tools` schemas.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::validate::validate_identifier;

use super::manifest_schema::{
    validate_element_state_schema, validate_instance, validate_root_object_schema,
};
use super::registry::PluginManifest;

const MAX_DECL_DESCRIPTION_BYTES: usize = 512;
const MAX_DECL_PATH_HINT_BYTES: usize = 256;
const MAX_MCP_TOOL_NAME_BYTES: usize = 64;
const MAX_PLUGIN_TYPE_BYTES: usize = 64;

pub(super) fn validate_surfaces(m: &PluginManifest) -> Result<(), String> {
    validate_elements(&m.elements)?;
    validate_hud_panels(&m.hud_panels)?;
    validate_canvas_tools(&m.canvas_tools)?;
    validate_importers(&m.importers)?;
    validate_exporters(&m.exporters)?;
    validate_url_unfurlers(&m.url_unfurlers)?;
    validate_actions(&m.actions)?;
    validate_mcp_tools(&m.id, &m.mcp_tools)
}

fn validate_elements(elements: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in elements {
        let tbl = as_table(entry, "element")?;
        let id = req_id(tbl, "element_type", "element")?;
        req_non_empty(tbl, "label", &format!("element '{id}' label"))?;
        req_decl_text(
            tbl,
            "description",
            "element.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        let schema_toml = tbl
            .get("state_schema")
            .ok_or_else(|| format!("element '{id}' missing required state_schema"))?;
        let schema = toml_to_json(schema_toml, "element.state_schema")?;
        validate_element_state_schema(&schema)?;
        if let Some(default_toml) = tbl.get("default_state") {
            let default_val = toml_to_json(default_toml, "element.default_state")?;
            validate_instance("element state", &schema, &default_val, "$", 0)?;
        }
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate element_type '{id}'"));
        }
    }
    Ok(())
}

fn validate_hud_panels(panels: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in panels {
        let tbl = as_table(entry, "hud_panel")?;
        let id = req_id(tbl, "panel_id", "hud_panel")?;
        req_non_empty(tbl, "title", &format!("hud_panel '{id}' title"))?;
        req_decl_text(
            tbl,
            "description",
            "hud_panel.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate panel_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_canvas_tools(tools: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in tools {
        let tbl = as_table(entry, "canvas_tool")?;
        let id = req_id(tbl, "tool_id", "canvas_tool")?;
        req_non_empty(tbl, "label", &format!("canvas_tool '{id}' label"))?;
        req_decl_text(
            tbl,
            "description",
            "canvas_tool.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate canvas tool_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_importers(importers: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in importers {
        let tbl = as_table(entry, "importer")?;
        let id = req_id(tbl, "importer_id", "importer")?;
        req_non_empty(tbl, "label", &format!("importer '{id}' label"))?;
        req_decl_text(
            tbl,
            "description",
            "importer.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        req_decl_text(
            tbl,
            "format_hint",
            "importer.format_hint",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate importer_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_exporters(exporters: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in exporters {
        let tbl = as_table(entry, "exporter")?;
        let id = req_id(tbl, "exporter_id", "exporter")?;
        req_non_empty(tbl, "label", &format!("exporter '{id}' label"))?;
        req_non_empty(tbl, "mime_type", &format!("exporter '{id}' mime_type"))?;
        req_decl_text(
            tbl,
            "description",
            "exporter.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate exporter_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_url_unfurlers(unfurlers: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in unfurlers {
        let tbl = as_table(entry, "url_unfurler")?;
        let id = req_id(tbl, "unfurler_id", "url_unfurler")?;
        req_non_empty(tbl, "label", &format!("url_unfurler '{id}' label"))?;
        req_decl_text(
            tbl,
            "description",
            "url_unfurler.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        req_decl_text(
            tbl,
            "path_hint",
            "url_unfurler.path_hint",
            MAX_DECL_PATH_HINT_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate unfurler_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_actions(actions: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in actions {
        let tbl = as_table(entry, "action")?;
        let id = req_id(tbl, "action_id", "action")?;
        let label = req_non_empty(tbl, "label", &format!("action '{id}' label"))?;
        if label.len() > 64 {
            return Err(format!("action '{id}' label must be 1..=64 bytes"));
        }
        req_decl_text(
            tbl,
            "description",
            "action.description",
            MAX_DECL_DESCRIPTION_BYTES,
        )?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate action_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_mcp_tools(plugin_id: &str, tools: &[toml::Value]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for entry in tools {
        let tbl = as_table(entry, "mcp_tool")?;
        let id = req_id(tbl, "tool_id", "mcp_tool")?;
        validate_canonical_mcp_name(plugin_id, id)?;
        req_non_empty(tbl, "description", &format!("mcp_tool '{id}' description"))?;
        let schema_toml = tbl
            .get("input_schema")
            .ok_or_else(|| format!("mcp_tool '{id}' missing required input_schema"))?;
        let schema = toml_to_json(schema_toml, "mcp_tool.input_schema")?;
        validate_root_object_schema(&schema, "MCP tool input_schema")?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("duplicate tool_id '{id}'"));
        }
    }
    Ok(())
}

fn validate_canonical_mcp_name(plugin_id: &str, tool_id: &str) -> Result<(), String> {
    let sanitize = |s: &str| -> String {
        s.bytes()
            .map(|b| {
                if matches!(b, b'.' | b'-') {
                    '_'
                } else {
                    b as char
                }
            })
            .collect()
    };
    let full = format!("plugin__{}__{}", sanitize(plugin_id), sanitize(tool_id));
    if full.len() > MAX_MCP_TOOL_NAME_BYTES {
        return Err(format!(
            "canonical MCP tool name '{full}' exceeds {MAX_MCP_TOOL_NAME_BYTES} bytes"
        ));
    }
    let valid = full
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !valid {
        return Err(format!(
            "canonical MCP tool name '{full}' contains invalid characters"
        ));
    }
    Ok(())
}

fn as_table<'a>(
    v: &'a toml::Value,
    label: &str,
) -> Result<&'a toml::map::Map<String, toml::Value>, String> {
    v.as_table()
        .ok_or_else(|| format!("{label} entry must be a TOML table"))
}

fn req_id<'a>(
    tbl: &'a toml::map::Map<String, toml::Value>,
    key: &str,
    label: &str,
) -> Result<&'a str, String> {
    let id = tbl
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("{label} missing string '{key}'"))?;
    validate_identifier(id, MAX_PLUGIN_TYPE_BYTES)?;
    Ok(id)
}

fn req_non_empty<'a>(
    tbl: &'a toml::map::Map<String, toml::Value>,
    key: &str,
    label: &str,
) -> Result<&'a str, String> {
    let s = tbl
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("{label} must be a non-empty string"))?;
    if s.trim().is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    Ok(s)
}

fn req_decl_text(
    tbl: &toml::map::Map<String, toml::Value>,
    key: &str,
    field: &str,
    max_bytes: usize,
) -> Result<(), String> {
    let val = tbl.get(key).ok_or_else(|| format!("{field} is required"))?;
    let s = val
        .as_str()
        .ok_or_else(|| format!("{field} must be a string"))?;
    if s.trim().is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    if s.len() > max_bytes {
        return Err(format!(
            "{field} length {} exceeds {max_bytes} bytes",
            s.len()
        ));
    }
    Ok(())
}

fn toml_to_json(val: &toml::Value, field: &str) -> Result<Value, String> {
    serde_json::to_value(val).map_err(|e| format!("invalid {field}: {e}"))
}
