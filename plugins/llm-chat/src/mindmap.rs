//! Synthesizes native Singularity Mindmap tree payloads from Markdown replies or selection text.

use crate::json::push_json_str;

const MAX_BRANCHES: usize = 24;
const MAX_LEAVES: usize = 16;

#[derive(Debug, Default)]
struct Branch {
    title: String,
    children: Vec<String>,
}

/// Builds a JSON `PluginBoardOp::CreateMindmapTree` payload from assistant Markdown and/or
/// selected element lines.
pub(crate) fn build_mindmap_op_json(
    root_fallback: &str,
    markdown: &str,
    selection: &[String],
) -> String {
    let (mut root_title, mut branches) = parse_markdown_branches(markdown);
    if branches.is_empty() {
        for item in selection.iter().take(MAX_BRANCHES) {
            let label = trim_label(item);
            if !label.is_empty() {
                branches.push(Branch {
                    title: label,
                    children: Vec::new(),
                });
            }
        }
    }
    if root_title.is_empty() {
        root_title = trim_label(root_fallback);
    }
    if root_title.is_empty() {
        root_title = "Ideas".to_owned();
    }
    serialize_mindmap_tree(&root_title, &branches)
}

fn parse_markdown_branches(markdown: &str) -> (String, Vec<Branch>) {
    let mut root_title = String::new();
    let mut branches: Vec<Branch> = Vec::new();
    for raw in markdown.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(h) = line.strip_prefix("# ") {
            if root_title.is_empty() {
                root_title = trim_label(h);
            } else {
                push_branch(&mut branches, trim_label(h));
            }
        } else if let Some(h2) = line
            .strip_prefix("## ")
            .or_else(|| line.strip_prefix("### "))
        {
            push_branch(&mut branches, trim_label(h2));
        } else if let Some(item) = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("• "))
        {
            push_bullet(&mut branches, trim_label(item));
        }
    }
    (root_title, branches)
}

fn push_branch(branches: &mut Vec<Branch>, title: String) {
    if branches.len() < MAX_BRANCHES {
        branches.push(Branch {
            title,
            children: Vec::new(),
        });
    }
}

fn push_bullet(branches: &mut Vec<Branch>, label: String) {
    if label.is_empty() {
        return;
    }
    if let Some(last) = branches.last_mut() {
        if last.children.len() < MAX_LEAVES {
            last.children.push(label);
        }
    } else {
        push_branch(branches, label);
    }
}

fn serialize_mindmap_tree(root_title: &str, branches: &[Branch]) -> String {
    let mut out = String::from("{\"kind\":\"create_mindmap_tree\",\"root_title\":");
    push_json_str(&mut out, root_title);
    out.push_str(",\"branches\":[");
    for (idx, b) in branches.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str("{\"title\":");
        push_json_str(&mut out, &b.title);
        out.push_str(",\"children\":[");
        for (ci, child) in b.children.iter().enumerate() {
            if ci > 0 {
                out.push(',');
            }
            push_json_str(&mut out, child);
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

fn trim_label(s: &str) -> String {
    let clean = s.trim().trim_matches('*').trim_matches('`').trim();
    clean.chars().take(96).collect()
}
