// Official Singularity Plugin: Sticky Formatter (QuickJS-in-WASM, zero network)
const TEXT_KINDS = new Set(['sticky_note', 'text', 'shape', 'mindmap']);

function cleanWhitespace(text) {
  return String(text || '')
    .split(/\r?\n/)
    .map((line) => line.replace(/[ \t]+/g, ' ').trim())
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

function toTitleCase(text) {
  return String(text || '').replace(/\b([a-zA-Z])([a-zA-Z']*)/g, (_m, first, rest) => {
    return first.toUpperCase() + rest.toLowerCase();
  });
}

function splitNonEmptyLines(text) {
  return String(text || '')
    .split(/\r?\n/)
    .map((l) => l.replace(/^[-*•]\s*(\[[ xX]\]\s*)?/, '').trim())
    .filter((l) => l.length > 0);
}

definePlugin({
  onActionTriggered(req) {
    const selected = Array.isArray(req && req.selected_elements) ? req.selected_elements : [];
    const textEls = selected.filter((el) => el && TEXT_KINDS.has(el.kind) && typeof el.text === 'string');
    if (textEls.length === 0) {
      return {
        handled: true,
        notice: 'Select a sticky note, text card, shape, or mindmap node first.',
      };
    }

    const actionId = req.action_id;
    const ops = [];

    if (actionId === 'clean_whitespace') {
      for (const el of textEls) {
        const next = cleanWhitespace(el.text);
        if (next !== el.text) {
          ops.push({ kind: 'update_element', element_id: el.element_id, content: next });
        }
      }
      return {
        handled: true,
        undo_label: 'Clean Whitespace',
        ops,
        notice: ops.length > 0 ? `Cleaned ${ops.length} element(s).` : 'Whitespace already clean.',
      };
    }

    if (actionId === 'title_case') {
      for (const el of textEls) {
        const next = toTitleCase(el.text);
        if (next !== el.text) {
          ops.push({ kind: 'update_element', element_id: el.element_id, content: next });
        }
      }
      return {
        handled: true,
        undo_label: 'Convert to Title Case',
        ops,
        notice: ops.length > 0 ? `Converted ${ops.length} element(s) to Title Case.` : 'No text changed.',
      };
    }

    if (actionId === 'to_checklist') {
      const el = textEls[0];
      const lines = splitNonEmptyLines(el.text).slice(0, 64);
      if (lines.length === 0) {
        return { handled: true, notice: 'No non-empty lines to convert into a checklist.' };
      }
      const items = lines.map((line) => ({ content: line, completed: false }));
      ops.push({
        kind: 'create_element',
        element_kind: 'checklist',
        x: 0,
        y: 0,
        w: 260,
        h: Math.max(140, 80 + items.length * 32),
        title: 'Checklist',
        items,
      });
      return {
        handled: true,
        undo_label: 'Convert Lines to Checklist',
        ops,
        notice: `Created checklist with ${items.length} item(s).`,
      };
    }

    if (actionId === 'split_lines') {
      const el = textEls[0];
      const lines = splitNonEmptyLines(el.text).slice(0, 16);
      if (lines.length <= 1) {
        return { handled: true, notice: 'Add multiple lines to split into sticky notes.' };
      }
      for (let i = 0; i < lines.length; i++) {
        const col = i % 4;
        const row = Math.floor(i / 4);
        ops.push({
          kind: 'create_sticky_note',
          text: lines[i],
          offset_x: col * 220,
          offset_y: row * 190,
        });
      }
      return {
        handled: true,
        undo_label: 'Split Lines into Sticky Notes',
        ops,
        notice: `Created ${lines.length} sticky notes.`,
      };
    }

    return { handled: false };
  },
});
