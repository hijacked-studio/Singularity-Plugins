//! System prompt builder and flat cross-provider JSON schemas for the 12 board & media tools.

use singularity_plugin_sdk::JsonWriter;

use crate::model::{BoardContext, SelectionItemSummary};

/// Metadata descriptor for a single LLM-callable Singularity board tool.
pub(crate) struct ToolSchemaDef {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) parameters_json: &'static str,
}

/// Builds the system prompt grounding the LLM on the active Singularity board and viewport.
#[must_use]
pub(crate) fn build_system_prompt(
    board: &BoardContext,
    selection: &[SelectionItemSummary],
    board_tools_enabled: bool,
    custom_prompt: &str,
) -> String {
    let mut out = String::with_capacity(640);
    out.push_str(
        "You are AI Chat inside Singularity, an infinite visual canvas. \
Be concise, clear, and helpful.",
    );
    if board_tools_enabled {
        out.push_str(
            "\n\nYou have tools to read and manage the live board:\n\
- Place new creations near the viewport center unless the user gives coordinates.\n\
- Leave clean 24-40 pt gaps and avoid overlapping existing items.\n\
- Batch related elements and `connections` in one `create_elements` call so the user gets 1 Undo step.\n\
- For shapes use snake_case kinds like `rectangle`, `rounded_rectangle`, `circle`, `diamond`, \
`hexagon`, `cylinder`, `flow_decision`, `flow_terminal`, `flow_data`, `flow_database`, `uml_actor`.\n\
- Read the board (`get_board`) before editing or deleting IDs you have not seen.\n\
- Use `generate_image` or `generate_audio` to create media assets; set `add_to_board: true` when asked to place generated media on the board, or reuse the returned `blob_ref` in `create_elements` (`kind: \"image\"` / `\"audio\"`, `asset_ref`).\n\
- Briefly summarize what you created or changed.",
        );
    }
    if !board.board_title.is_empty() || board.item_count > 0 {
        let [cx, cy] = board.viewport_center();
        out.push_str(&format!(
            "\n\nBoard: \"{}\" | Elements: {} | Viewport center: ({:.0}, {:.0})",
            if board.board_title.is_empty() {
                "Untitled"
            } else {
                &board.board_title
            },
            board.item_count,
            cx,
            cy
        ));
    }
    if !selection.is_empty() {
        out.push_str("\n\nSelected elements:\n");
        for item in selection.iter().take(16) {
            out.push_str(&format!(
                "- id={} {} \"{}\" at ({:.0},{:.0} {:.0}x{:.0})\n",
                item.id,
                item.kind,
                item.label,
                item.rect[0],
                item.rect[1],
                item.rect[2],
                item.rect[3]
            ));
        }
    }
    if board.item_count > 0 && board.item_count <= 30 && !board.compact_lines.is_empty() {
        out.push_str("\nBoard overview:\n");
        for line in &board.compact_lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    let extra = custom_prompt.trim();
    if !extra.is_empty() {
        out.push_str("\nUser instructions:\n");
        out.push_str(extra);
    }
    out
}

/// All 12 flat JSON-Schema tool definitions compatible with OpenAI, Anthropic, and Gemini.
pub(crate) const BOARD_TOOLS: [ToolSchemaDef; 12] = [
    ToolSchemaDef {
        name: "get_board",
        description: "Read elements, connectors, layers, and viewport on the current Singularity board.",
        parameters_json: r#"{"type":"object","properties":{"include_connectors":{"type":"boolean","description":"Include connectors (default true)."},"include_layers":{"type":"boolean","description":"Include layers (default true)."}}}"#,
    },
    ToolSchemaDef {
        name: "get_selection",
        description: "Read the currently selected elements on the board.",
        parameters_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSchemaDef {
        name: "search_workspace",
        description: "Search boards and elements across the workspace.",
        parameters_json: r#"{"type":"object","properties":{"query":{"type":"string","description":"Optional search text."},"board_id":{"type":"string","description":"Optional board ID."}}}"#,
    },
    ToolSchemaDef {
        name: "create_elements",
        description: "Create one or more elements and optional connectors between them in one Undo step. Kinds: sticky_note, text_card, shape_card, markdown_note, url_card, frame, checklist, kanban, table, doc, color_swatch, image, audio (image/audio accept asset_ref like \"blob://...\").",
        parameters_json: r#"{"type":"object","required":["elements"],"properties":{"undo_label":{"type":"string","description":"Short Undo history label."},"select_created":{"type":"boolean","description":"Select the created elements."},"elements":{"type":"array","items":{"type":"object","required":["kind"],"properties":{"kind":{"type":"string"},"x":{"type":"number"},"y":{"type":"number"},"w":{"type":"number"},"h":{"type":"number"},"title":{"type":"string"},"subtitle":{"type":"string"},"content":{"type":"string"},"text":{"type":"string"},"url":{"type":"string"},"asset_ref":{"type":"string"},"color":{"type":"string"},"shape_kind":{"type":"string"},"font_size":{"type":"number"},"background":{"type":"string"},"border_color":{"type":"string"},"corner_radius":{"type":"number"},"opacity":{"type":"number"},"items":{"type":"array","items":{"type":"object","required":["content"],"properties":{"content":{"type":"string"},"completed":{"type":"boolean"}}}},"columns":{"type":"array","items":{"type":"string"}},"rows":{"type":"array","items":{"type":"array","items":{"type":"string"}}}}}},"connections":{"type":"array","items":{"type":"object","required":["from_index","to_index"],"properties":{"from_index":{"type":"integer"},"to_index":{"type":"integer"},"label":{"type":"string"},"color":{"type":"string"},"line_style":{"type":"string"},"arrow_end":{"type":"string"}}}}}}"#,
    },
    ToolSchemaDef {
        name: "create_mindmap",
        description: "Create a structured mind map tree on the board.",
        parameters_json: r#"{"type":"object","required":["root_title","branches"],"properties":{"root_title":{"type":"string"},"branches":{"type":"array","items":{"type":"object","required":["title"],"properties":{"title":{"type":"string"},"children":{"type":"array","items":{"type":"string"}}}}}}}"#,
    },
    ToolSchemaDef {
        name: "update_elements",
        description: "Update position, size, content, colors, lock state, layer, or parent frame on existing elements.",
        parameters_json: r#"{"type":"object","required":["updates"],"properties":{"undo_label":{"type":"string"},"updates":{"type":"array","items":{"type":"object","required":["element_id"],"properties":{"element_id":{"type":"integer"},"x":{"type":"number"},"y":{"type":"number"},"w":{"type":"number"},"h":{"type":"number"},"rotation_deg":{"type":"number"},"title":{"type":"string"},"subtitle":{"type":"string"},"content":{"type":"string"},"color":{"type":"string"},"url":{"type":"string"},"shape_kind":{"type":"string"},"locked":{"type":"boolean"},"layer_id":{"type":"integer"},"background":{"type":"string"},"border_color":{"type":"string"},"corner_radius":{"type":"number"},"opacity":{"type":"number"},"font_size":{"type":"number"},"items":{"type":"array","items":{"type":"object","required":["content"],"properties":{"content":{"type":"string"},"completed":{"type":"boolean"}}}},"columns":{"type":"array","items":{"type":"string"}},"rows":{"type":"array","items":{"type":"array","items":{"type":"string"}}}}}}}}"#,
    },
    ToolSchemaDef {
        name: "delete_elements",
        description: "Delete one or more elements by element_id.",
        parameters_json: r#"{"type":"object","required":["element_ids"],"properties":{"element_ids":{"type":"array","items":{"type":"integer"}},"undo_label":{"type":"string"}}}"#,
    },
    ToolSchemaDef {
        name: "manage_connectors",
        description: "Create, update, or delete connectors between existing elements.",
        parameters_json: r#"{"type":"object","required":["ops"],"properties":{"undo_label":{"type":"string"},"ops":{"type":"array","items":{"type":"object","required":["action"],"properties":{"action":{"type":"string","description":"create, update, or delete"},"connector_id":{"type":"integer"},"from_element_id":{"type":"integer"},"to_element_id":{"type":"integer"},"from_side":{"type":"string"},"to_side":{"type":"string"},"label":{"type":"string"},"color":{"type":"string"},"line_style":{"type":"string"},"arrow_end":{"type":"string"}}}}}}"#,
    },
    ToolSchemaDef {
        name: "manage_layers",
        description: "Create, rename, toggle visibility/lock, or reorder canvas layers.",
        parameters_json: r#"{"type":"object","required":["ops"],"properties":{"undo_label":{"type":"string"},"ops":{"type":"array","items":{"type":"object","required":["action"],"properties":{"action":{"type":"string","description":"create, rename, set_visible, set_locked, or reorder"},"layer_id":{"type":"integer"},"name":{"type":"string"},"visible":{"type":"boolean"},"locked":{"type":"boolean"},"index":{"type":"integer"}}}}}}"#,
    },
    ToolSchemaDef {
        name: "select_and_focus",
        description: "Select a list of elements and optionally focus the viewport on one element.",
        parameters_json: r#"{"type":"object","properties":{"element_ids":{"type":"array","items":{"type":"integer"}},"focus_element_id":{"type":"integer"}}}"#,
    },
    ToolSchemaDef {
        name: "generate_image",
        description: "Generate an AI image, store it in chat, and optionally place it on the board as a native image element.",
        parameters_json: r#"{"type":"object","required":["prompt"],"properties":{"prompt":{"type":"string","description":"Detailed image generation prompt."},"title":{"type":"string","description":"Short display title."},"size":{"type":"string","description":"Optional size such as 1024x1024."},"model":{"type":"string","description":"Optional image model override."},"add_to_board":{"type":"boolean","description":"Set true to place the image directly on the board."},"x":{"type":"number"},"y":{"type":"number"},"w":{"type":"number"},"h":{"type":"number"}}}"#,
    },
    ToolSchemaDef {
        name: "generate_audio",
        description: "Generate AI speech or audio, store it as a playable card in chat, and optionally place it on the board as a native audio element.",
        parameters_json: r#"{"type":"object","required":["text"],"properties":{"text":{"type":"string","description":"Text to synthesize as audio/speech."},"title":{"type":"string","description":"Short display title."},"voice":{"type":"string","description":"Optional voice name (e.g. alloy, Kore)."},"model":{"type":"string","description":"Optional audio/TTS model override."},"add_to_board":{"type":"boolean","description":"Set true to place the audio directly on the board."},"x":{"type":"number"},"y":{"type":"number"},"w":{"type":"number"},"h":{"type":"number"}}}"#,
    },
];

pub(crate) fn write_openai_tools(w: &mut JsonWriter) {
    w.begin_field_array("tools");
    for tool in &BOARD_TOOLS {
        w.begin_object()
            .field_str("type", "function")
            .begin_field_object("function")
            .field_str("name", tool.name)
            .field_str("description", tool.description)
            .field_raw("parameters", tool.parameters_json)
            .end_object()
            .end_object();
    }
    w.end_array();
}

pub(crate) fn write_anthropic_tools(w: &mut JsonWriter) {
    w.begin_field_array("tools");
    for tool in &BOARD_TOOLS {
        w.begin_object()
            .field_str("name", tool.name)
            .field_str("description", tool.description)
            .field_raw("input_schema", tool.parameters_json)
            .end_object();
    }
    w.end_array();
}

pub(crate) fn write_gemini_tools(w: &mut JsonWriter) {
    w.begin_field_array("tools")
        .begin_object()
        .begin_field_array("functionDeclarations");
    for tool in &BOARD_TOOLS {
        w.begin_object()
            .field_str("name", tool.name)
            .field_str("description", tool.description)
            .field_raw("parameters", tool.parameters_json)
            .end_object();
    }
    w.end_array().end_object().end_array();
}
