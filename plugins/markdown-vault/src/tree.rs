//! Hierarchical folder/file tree projection and live search filter for Markdown Vault.

use std::collections::BTreeSet;

pub(crate) const MAX_SIDEBAR_ROWS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SidebarRow {
    Folder {
        path: String,
        name: String,
        depth: u8,
        expanded: bool,
    },
    File {
        path: String,
        name: String,
        depth: u8,
    },
}

/// Builds a sorted hierarchical sidebar row list filtered by `query`, honoring `expanded_folders`.
pub(crate) fn build_sidebar_rows(
    files: &[String],
    folders: &[String],
    expanded_folders: &[String],
    query: &str,
) -> Vec<SidebarRow> {
    let q = query.trim().to_ascii_lowercase();
    let filtering = !q.is_empty();
    let mut folder_set: BTreeSet<String> = BTreeSet::new();
    let mut file_set: BTreeSet<String> = BTreeSet::new();

    for f in folders {
        let clean = f.trim_matches('/');
        if !clean.is_empty() {
            add_parent_folders(clean, &mut folder_set);
            folder_set.insert(clean.to_owned());
        }
    }
    for path in files {
        let clean = path.trim_matches('/');
        if clean.is_empty() {
            continue;
        }
        if filtering && !clean.to_ascii_lowercase().contains(&q) {
            continue;
        }
        add_parent_folders(clean, &mut folder_set);
        file_set.insert(clean.to_owned());
    }

    let mut out = Vec::new();
    let ctx = TreeWalkCtx {
        folder_set: &folder_set,
        file_set: &file_set,
        expanded_folders,
        filtering,
    };
    emit_dir(&ctx, "", 0, &mut out);
    out
}

fn add_parent_folders(rel_path: &str, folders: &mut BTreeSet<String>) {
    let mut cursor = 0usize;
    while let Some(rel) = rel_path.get(cursor..).and_then(|s| s.find('/')) {
        let slash = cursor + rel;
        if let Some(dir) = rel_path.get(..slash)
            && !dir.is_empty()
        {
            folders.insert(dir.to_owned());
        }
        cursor = slash + 1;
    }
}

struct TreeWalkCtx<'a> {
    folder_set: &'a BTreeSet<String>,
    file_set: &'a BTreeSet<String>,
    expanded_folders: &'a [String],
    filtering: bool,
}

fn emit_dir(ctx: &TreeWalkCtx<'_>, dir_prefix: &str, depth: u8, out: &mut Vec<SidebarRow>) {
    if out.len() >= MAX_SIDEBAR_ROWS || depth > 8 {
        return;
    }
    let child_dirs: Vec<(&str, &str)> = ctx
        .folder_set
        .iter()
        .filter_map(|p| direct_child(p, dir_prefix).map(|name| (p.as_str(), name)))
        .collect();
    for (full, name) in child_dirs {
        if out.len() >= MAX_SIDEBAR_ROWS {
            return;
        }
        let expanded = ctx.filtering || ctx.expanded_folders.iter().any(|e| e == full);
        out.push(SidebarRow::Folder {
            path: full.to_owned(),
            name: name.to_owned(),
            depth,
            expanded,
        });
        if expanded {
            emit_dir(ctx, full, depth.saturating_add(1), out);
        }
    }
    for path in ctx.file_set {
        if out.len() >= MAX_SIDEBAR_ROWS {
            return;
        }
        if let Some(name) = direct_child(path, dir_prefix) {
            let label = name.strip_suffix(".md").unwrap_or(name);
            out.push(SidebarRow::File {
                path: path.clone(),
                name: label.to_owned(),
                depth,
            });
        }
    }
}

fn direct_child<'a>(path: &'a str, dir_prefix: &str) -> Option<&'a str> {
    let rest = if dir_prefix.is_empty() {
        path
    } else {
        path.strip_prefix(dir_prefix)?.strip_prefix('/')?
    };
    if rest.is_empty() || rest.contains('/') {
        None
    } else {
        Some(rest)
    }
}
