//! Dynamic MCP tool handlers (`generate`, `analyze_contrast`, `get_palette`).

use singularity_plugin_sdk::{
    HostRequest, JsonWriter, McpToolOutcomeBuilder, json_array_elements, json_extract_bool,
    json_extract_f32, json_extract_raw, json_extract_str, json_extract_str_unescaped,
};

use crate::board_ops::build_palette_strip_ops;
use crate::color::{CvdMode, Rgb, color_name};
use crate::harmony::{HarmonyMode, MAX_SAVED_PALETTES, Swatch};
use crate::hud::HudState;

/// Routes `on_mcp_tool_call` requests to Palette Studio's declared `[[mcp_tools]]`.
pub(crate) fn handle_mcp_tool_call(hud: &mut HudState, req_json: &[u8]) -> Vec<u8> {
    let Ok(raw) = std::str::from_utf8(req_json) else {
        return McpToolOutcomeBuilder::err("invalid UTF-8 MCP request").finish();
    };
    let tool_id = json_extract_str(raw, "tool_id").unwrap_or("");
    let args = json_extract_raw(raw, "args").unwrap_or("{}");
    match tool_id {
        "generate" => handle_generate(hud, args),
        "analyze_contrast" => handle_analyze_contrast(args),
        "get_palette" => handle_get_palette(hud),
        _ => McpToolOutcomeBuilder::err("unknown palette-studio MCP tool").finish(),
    }
}

fn handle_generate(hud: &mut HudState, args: &str) -> Vec<u8> {
    if let Some(slug) = json_extract_str(args, "mode") {
        let Some(mode) = parse_strict_mode(slug) else {
            return McpToolOutcomeBuilder::err("invalid harmony mode").finish();
        };
        hud.palette.mode = mode;
    }

    let seed = hud.next_seed();
    if let Some(colors_raw) = json_extract_raw(args, "colors") {
        let parsed = match parse_hex_array(colors_raw) {
            Ok(list) if !list.is_empty() => list,
            Ok(_) => {
                return McpToolOutcomeBuilder::err("argument 'colors' must not be empty").finish();
            }
            Err(msg) => return McpToolOutcomeBuilder::err(msg).finish(),
        };
        for s in &mut hud.palette.swatches {
            s.locked = false;
        }
        hud.palette.seed_from_colors(&parsed, seed);
    } else if let Some(seed_hex) = json_extract_str_unescaped(args, "seed_hex") {
        let Some(color) = Rgb::parse_hex(&seed_hex) else {
            return McpToolOutcomeBuilder::err("invalid hex color in 'seed_hex'").finish();
        };
        hud.palette.swatches[0] = Swatch {
            color,
            locked: false,
        };
        hud.palette.selected = 0;
        hud.palette.harmonize_from_selected(seed);
    } else {
        hud.palette.regenerate(seed);
    }

    if let Some(name) = json_extract_str_unescaped(args, "name") {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            hud.palette.name = trimmed.chars().take(64).collect();
        }
    }
    hud.sync_hex_input();
    hud.revision = hud.revision.saturating_add(1);

    let mut out = McpToolOutcomeBuilder::ok();
    apply_generate_effects(hud, args, &mut out);
    out.result_json_raw(&encode_palette_json(hud));
    out.host_request_raw(&HostRequest::request_repaint_after(Some("main"), 0));
    out.finish()
}

fn apply_generate_effects(hud: &mut HudState, args: &str, out: &mut McpToolOutcomeBuilder) {
    if json_extract_bool(args, "insert_strip") == Some(true) {
        let x = finite_or_zero(json_extract_f32(args, "x"));
        let y = finite_or_zero(json_extract_f32(args, "y"));
        out.undo_label("Insert Palette Swatch Strip");
        for op in build_palette_strip_ops(&hud.palette, [x, y]) {
            out.board_op_raw(&op);
        }
    }
    if json_extract_bool(args, "save_to_library") == Some(true) {
        hud.saved.insert(0, hud.palette.to_saved());
        hud.saved.truncate(MAX_SAVED_PALETTES);
        let mut reqs = Vec::new();
        hud.persist_saved(&mut reqs);
        for req in &reqs {
            out.host_request_raw(req);
        }
    }
    if json_extract_bool(args, "open_panel") == Some(true) {
        out.open_panel("main");
    }
}

fn handle_analyze_contrast(args: &str) -> Vec<u8> {
    let Some(fg_hex) = json_extract_str_unescaped(args, "foreground") else {
        return McpToolOutcomeBuilder::err("missing required string 'foreground'").finish();
    };
    let Some(bg_hex) = json_extract_str_unescaped(args, "background") else {
        return McpToolOutcomeBuilder::err("missing required string 'background'").finish();
    };
    let Some(fg) = Rgb::parse_hex(&fg_hex) else {
        return McpToolOutcomeBuilder::err("invalid hex color in 'foreground'").finish();
    };
    let Some(bg) = Rgb::parse_hex(&bg_hex) else {
        return McpToolOutcomeBuilder::err("invalid hex color in 'background'").finish();
    };

    let ratio = fg.contrast_ratio(bg);
    let mut w = JsonWriter::with_capacity(320);
    w.begin_object()
        .begin_field_object("foreground")
        .field_str("hex", &fg.to_hex())
        .field_str("name", color_name(fg))
        .field_str("oklch", &fg.to_oklch().format_css())
        .end_object()
        .begin_field_object("background")
        .field_str("hex", &bg.to_hex())
        .field_str("name", color_name(bg))
        .field_str("oklch", &bg.to_oklch().format_css())
        .end_object()
        .field_f32("contrast_ratio", round2(ratio))
        .field_str("grade", Rgb::contrast_grade(ratio))
        .field_bool("aa_normal", ratio >= 4.5)
        .field_bool("aa_large", ratio >= 3.0)
        .field_bool("aaa_normal", ratio >= 7.0)
        .field_str("best_text_on_background", bg.best_text_hex())
        .begin_field_object("cvd");
    for (key, mode) in [
        ("protan", CvdMode::Protan),
        ("deutan", CvdMode::Deutan),
        ("tritan", CvdMode::Tritan),
    ] {
        let sfg = mode.simulate(fg);
        let sbg = mode.simulate(bg);
        w.begin_field_object(key)
            .field_str("foreground", &sfg.to_hex())
            .field_str("background", &sbg.to_hex())
            .field_f32("contrast_ratio", round2(sfg.contrast_ratio(sbg)))
            .end_object();
    }
    w.end_object().end_object();

    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&w.finish_string());
    out.finish()
}

fn handle_get_palette(hud: &HudState) -> Vec<u8> {
    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(&encode_palette_json(hud));
    out.finish()
}

fn encode_palette_json(hud: &HudState) -> String {
    let (best_idx, best_ratio) = hud.palette.best_pair_contrast();
    let mut w = JsonWriter::with_capacity(512);
    w.begin_object()
        .field_str("name", &hud.palette.name)
        .field_str("mode", hud.palette.mode.slug())
        .field_u32("selected", hud.palette.selected as u32)
        .field_u32("saved_count", hud.saved.len() as u32)
        .begin_field_array("swatches");
    for (i, sw) in hud.palette.swatches.iter().enumerate() {
        w.begin_object()
            .field_u32("index", i as u32)
            .field_str("hex", &sw.color.to_hex())
            .field_str("name", color_name(sw.color))
            .field_str("oklch", &sw.color.to_oklch().format_css())
            .field_str("best_text_hex", sw.color.best_text_hex())
            .field_bool("locked", sw.locked)
            .end_object();
    }
    w.end_array().begin_field_array("tonal_ramp");
    for shade in hud.palette.tonal_ramp() {
        w.val_str(&shade.to_hex());
    }
    w.end_array()
        .begin_field_object("best_pair_contrast")
        .field_u32("swatch_index", best_idx as u32)
        .field_f32("ratio", round2(best_ratio))
        .field_str("grade", Rgb::contrast_grade(best_ratio))
        .end_object()
        .end_object();
    w.finish_string()
}

fn parse_strict_mode(slug: &str) -> Option<HarmonyMode> {
    HarmonyMode::ALL.into_iter().find(|m| m.slug() == slug)
}

fn parse_hex_array(raw_arr: &str) -> Result<Vec<Rgb>, &'static str> {
    let mut out = Vec::new();
    for item in json_array_elements(raw_arr) {
        let trimmed = item.trim();
        let unquoted = trimmed
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or("each item in 'colors' must be a hex string")?;
        let rgb = Rgb::parse_hex(unquoted).ok_or("invalid hex color in 'colors'")?;
        out.push(rgb);
    }
    if out.len() > 5 {
        return Err("argument 'colors' accepts at most 5 entries");
    }
    Ok(out)
}

fn round2(v: f32) -> f32 {
    if v.is_finite() {
        (v * 100.0).round() / 100.0
    } else {
        0.0
    }
}

fn finite_or_zero(v: Option<f32>) -> f32 {
    v.filter(|x| x.is_finite()).unwrap_or(0.0)
}
