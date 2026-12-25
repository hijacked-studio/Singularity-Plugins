//! Importers (`.series`/`.chart`, `.mmd`/`.mermaid`), CSV exporter, and GitHub URL unfurler.

use crate::json::{
    extract_f64, extract_str, extract_u64, push_f64, push_json_escaped, split_top_level_objects,
};
use crate::state::{ChartMode, ChartState, MAX_POINTS};

pub(crate) fn handle_import_file(req: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let imp = extract_str(req, b"\"importer_id\"").unwrap_or_default();
    let content = extract_str(req, b"\"content_utf8\"").unwrap_or_default();
    let wx = extract_f64(req, b"\"world_x\"").unwrap_or(0.0);
    let wy = extract_f64(req, b"\"world_y\"").unwrap_or(0.0);
    match imp.as_str() {
        "series_importer" => import_series(&content, wx, wy, out),
        "mermaid_importer" => import_mermaid(&content, wx, wy, out),
        _ => out.extend_from_slice(b"{\"handled\":false}"),
    }
}

fn import_series(content: &str, wx: f64, wy: f64, out: &mut Vec<u8>) {
    let mut title = "Imported Chart".to_owned();
    let mut values = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('#') {
            let t = rest.trim();
            if !t.is_empty() {
                title = t.to_owned();
            }
            continue;
        }
        for tok in line.split(|c: char| c == ',' || c.is_whitespace()) {
            if let Ok(v) = tok.parse::<f64>()
                && v.is_finite()
                && values.len() < MAX_POINTS
            {
                values.push(v);
            }
        }
    }
    if values.is_empty() {
        out.extend_from_slice(b"{\"handled\":false,\"error\":\"no numeric values found\"}");
        return;
    }
    let st = ChartState {
        title: title.clone(),
        mode: ChartMode::Bars,
        values,
    };
    out.extend_from_slice(b"{\"handled\":true,\"undo_label\":\"Import Chart Series\",\"ops\":[{\"kind\":\"create_plugin_element\",\"plugin_id\":\"com.singularity.live-chart\",\"element_type\":\"chart\",\"x\":");
    push_f64(out, wx - 160.0);
    out.extend_from_slice(b",\"y\":");
    push_f64(out, wy - 110.0);
    out.extend_from_slice(b",\"w\":320,\"h\":220,\"state\":");
    st.write_json(out);
    out.extend_from_slice(b",\"fallback\":{\"title\":");
    push_json_escaped(out, &title);
    out.extend_from_slice(b",\"subtitle\":");
    push_json_escaped(out, &st.fallback_subtitle());
    out.extend_from_slice(b",\"searchable_text\":");
    push_json_escaped(out, &title);
    out.extend_from_slice(b"}}]}");
}

fn import_mermaid(content: &str, wx: f64, wy: f64, out: &mut Vec<u8>) {
    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        let Some((lhs, rhs)) = line.split_once("-->") else {
            continue;
        };
        let (a_id, a_lbl) = parse_node_token(lhs);
        let (b_id, b_lbl) = parse_node_token(rhs);
        if a_id.is_empty() || b_id.is_empty() {
            continue;
        }
        let Some(ai) = upsert_node(&mut nodes, a_id, a_lbl) else {
            continue;
        };
        let Some(bi) = upsert_node(&mut nodes, b_id, b_lbl) else {
            continue;
        };
        if ai != bi && nodes.len() + edges.len() < 64 {
            edges.push((ai, bi));
        }
    }
    let edge_cap = 64usize.saturating_sub(nodes.len());
    edges.truncate(edge_cap);
    if nodes.is_empty() {
        out.extend_from_slice(b"{\"handled\":false,\"error\":\"no Mermaid edges found\"}");
        return;
    }
    out.extend_from_slice(b"{\"handled\":true,\"undo_label\":\"Import Mermaid Diagram\",\"ops\":[");
    let mut first = true;
    for (i, (_, lbl)) in nodes.iter().enumerate() {
        if !first {
            out.push(b',');
        }
        first = false;
        let col = (i % 3) as f64;
        let row = (i / 3) as f64;
        out.extend_from_slice(
            b"{\"kind\":\"create_shape_card\",\"shape_kind\":\"RoundedRectangle\",\"content\":",
        );
        push_json_escaped(out, lbl);
        out.extend_from_slice(b",\"x\":");
        push_f64(out, wx + col * 240.0);
        out.extend_from_slice(b",\"y\":");
        push_f64(out, wy + row * 130.0);
        out.extend_from_slice(b",\"w\":180,\"h\":80}");
    }
    for (from, to) in edges {
        out.push(b',');
        out.extend_from_slice(b"{\"kind\":\"connect_created\",\"from_index\":");
        out.extend_from_slice(from.to_string().as_bytes());
        out.extend_from_slice(b",\"to_index\":");
        out.extend_from_slice(to.to_string().as_bytes());
        out.push(b'}');
    }
    out.extend_from_slice(b"]}");
}

fn parse_node_token(raw: &str) -> (String, String) {
    let t = raw.trim();
    if let Some((id, rest)) = t.split_once('[')
        && let Some(lbl) = rest.strip_suffix(']')
    {
        return (id.trim().to_owned(), lbl.trim().to_owned());
    }
    let clean = t.split_whitespace().next().unwrap_or(t);
    (clean.to_owned(), clean.to_owned())
}

fn upsert_node(nodes: &mut Vec<(String, String)>, id: String, lbl: String) -> Option<usize> {
    if let Some(idx) = nodes.iter().position(|(k, _)| k == &id) {
        return Some(idx);
    }
    if nodes.len() >= 24 {
        return None;
    }
    let idx = nodes.len();
    nodes.push((id, lbl));
    Some(idx)
}

pub(crate) fn handle_export_board(req: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let title = extract_str(req, b"\"board_title\"").unwrap_or_else(|| "board".to_owned());
    let mut csv = String::from("id,kind,title,text,x,y,w,h\n");
    if let Some(elems_slice) = crate::json::find_key_value(req, b"\"elements\"")
        && elems_slice.first() == Some(&b'[')
    {
        for obj in split_top_level_objects(elems_slice) {
            let id = extract_u64(obj, b"\"element_id\"").unwrap_or(0);
            let kind = extract_str(obj, b"\"kind\"").unwrap_or_default();
            let et = extract_str(obj, b"\"title\"").unwrap_or_default();
            let tx = extract_str(obj, b"\"text\"").unwrap_or_default();
            let x = extract_f64(obj, b"\"x\"").unwrap_or(0.0);
            let y = extract_f64(obj, b"\"y\"").unwrap_or(0.0);
            let w = extract_f64(obj, b"\"w\"").unwrap_or(0.0);
            let h = extract_f64(obj, b"\"h\"").unwrap_or(0.0);
            csv.push_str(&format!(
                "{id},{},{},{},{x:.1},{y:.1},{w:.1},{h:.1}\n",
                csv_escape(&kind),
                csv_escape(&et),
                csv_escape(&tx)
            ));
        }
    }
    let stem: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .take(40)
        .collect();
    let filename = format!(
        "{}.csv",
        if stem.trim_matches('-').is_empty() {
            "board"
        } else {
            stem.trim_matches('-')
        }
    );
    out.extend_from_slice(b"{\"ok\":true,\"filename\":");
    push_json_escaped(out, &filename);
    out.extend_from_slice(b",\"mime_type\":\"text/csv\",\"content_utf8\":");
    push_json_escaped(out, &csv);
    out.push(b'}');
}

fn csv_escape(raw: &str) -> String {
    if raw.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_owned()
    }
}

pub(crate) fn handle_unfurl_url(req: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let url = extract_str(req, b"\"url\"").unwrap_or_default();
    let wx = extract_f64(req, b"\"world_x\"").unwrap_or(0.0);
    let wy = extract_f64(req, b"\"world_y\"").unwrap_or(0.0);
    let Some(rest) = url.strip_prefix("https://github.com/") else {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    };
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        out.extend_from_slice(b"{\"handled\":false}");
        return;
    }
    let (owner, repo) = (parts[0], parts[1]);
    let (title, desc) = if parts.len() >= 4 && parts[2] == "issues" {
        (
            format!("{owner}/{repo} #{}", parts[3]),
            "GitHub Issue".to_owned(),
        )
    } else if parts.len() >= 4 && parts[2] == "pull" {
        (
            format!("{owner}/{repo} PR #{}", parts[3]),
            "GitHub Pull Request".to_owned(),
        )
    } else {
        (format!("{owner}/{repo}"), "GitHub Repository".to_owned())
    };
    out.extend_from_slice(b"{\"handled\":true,\"undo_label\":\"Unfurl GitHub Link\",\"ops\":[{\"kind\":\"create_url_card\",\"url\":");
    push_json_escaped(out, &url);
    out.extend_from_slice(b",\"title\":");
    push_json_escaped(out, &title);
    out.extend_from_slice(b",\"description\":");
    push_json_escaped(out, &desc);
    out.extend_from_slice(b",\"x\":");
    push_f64(out, wx - 160.0);
    out.extend_from_slice(b",\"y\":");
    push_f64(out, wy - 56.0);
    out.extend_from_slice(b",\"w\":320,\"h\":112}]}");
}
