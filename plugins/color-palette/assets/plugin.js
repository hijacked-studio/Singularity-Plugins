// Official Singularity Plugin: Color Palette Generator (QuickJS-in-WASM, zero network)
const { Ui, HostReq } = globalThis.SingularitySDK;

const PRESETS = [
  { name: 'Ocean', base: '#0ea5e9' },
  { name: 'Sunset', base: '#f97316' },
  { name: 'Forest', base: '#22c55e' },
  { name: 'Nord', base: '#5e81ac' },
  { name: 'Berry', base: '#d946ef' },
  { name: 'Slate', base: '#64748b' },
];

const HARMONIES = ['Analogous', 'Complementary', 'Triadic', 'Tints & Shades'];

const state = {
  baseHex: '#0ea5e9',
  harmonyIdx: 0,
  reqSeq: 1,
  status: '',
};

function clamp(v, lo, hi) {
  return Math.max(lo, Math.min(hi, v));
}

function normalizeHex(raw) {
  const s = String(raw || '').trim().replace(/^#/, '');
  if (/^[0-9a-fA-F]{6}$/.test(s)) return '#' + s.toLowerCase();
  if (/^[0-9a-fA-F]{3}$/.test(s)) {
    return '#' + (s[0] + s[0] + s[1] + s[1] + s[2] + s[2]).toLowerCase();
  }
  return null;
}

function hexToHsl(hex) {
  const h = hex.replace('#', '');
  const r = parseInt(h.slice(0, 2), 16) / 255;
  const g = parseInt(h.slice(2, 4), 16) / 255;
  const b = parseInt(h.slice(4, 6), 16) / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  let hue = 0;
  let sat = 0;
  if (max !== min) {
    const d = max - min;
    sat = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    if (max === r) hue = (g - b) / d + (g < b ? 6 : 0);
    else if (max === g) hue = (b - r) / d + 2;
    else hue = (r - g) / d + 4;
    hue *= 60;
  }
  return { h: hue, s: sat, l };
}

function hslToHex(h, s, l) {
  const hn = ((h % 360) + 360) % 360;
  const sn = clamp(s, 0, 1);
  const ln = clamp(l, 0, 1);
  const c = (1 - Math.abs(2 * ln - 1)) * sn;
  const x = c * (1 - Math.abs(((hn / 60) % 2) - 1));
  const m = ln - c / 2;
  let r = 0, g = 0, b = 0;
  if (hn < 60) { r = c; g = x; }
  else if (hn < 120) { r = x; g = c; }
  else if (hn < 180) { g = c; b = x; }
  else if (hn < 240) { g = x; b = c; }
  else if (hn < 300) { r = x; b = c; }
  else { r = c; b = x; }
  const to2 = (v) => Math.round(clamp(v + m, 0, 1) * 255).toString(16).padStart(2, '0');
  return '#' + to2(r) + to2(g) + to2(b);
}

function generatePalette(baseHex, harmonyIdx) {
  const { h, s, l } = hexToHsl(baseHex);
  if (harmonyIdx === 0) {
    return [
      { label: 'Shift -40', hex: hslToHex(h - 40, s, l) },
      { label: 'Shift -20', hex: hslToHex(h - 20, s, l) },
      { label: 'Base', hex: baseHex },
      { label: 'Shift +20', hex: hslToHex(h + 20, s, l) },
      { label: 'Shift +40', hex: hslToHex(h + 40, s, l) },
    ];
  }
  if (harmonyIdx === 1) {
    return [
      { label: 'Base Light', hex: hslToHex(h, s, clamp(l + 0.18, 0.1, 0.92)) },
      { label: 'Base', hex: baseHex },
      { label: 'Base Dark', hex: hslToHex(h, s, clamp(l - 0.18, 0.08, 0.9)) },
      { label: 'Complement', hex: hslToHex(h + 180, s, l) },
      { label: 'Comp Light', hex: hslToHex(h + 180, s, clamp(l + 0.16, 0.1, 0.92)) },
    ];
  }
  if (harmonyIdx === 2) {
    return [
      { label: 'Base', hex: baseHex },
      { label: 'Base Tint', hex: hslToHex(h, s, clamp(l + 0.18, 0.1, 0.92)) },
      { label: 'Triad +120', hex: hslToHex(h + 120, s, l) },
      { label: 'Triad +240', hex: hslToHex(h + 240, s, l) },
      { label: 'Triad Deep', hex: hslToHex(h + 240, s, clamp(l - 0.16, 0.08, 0.9)) },
    ];
  }
  return [
    { label: 'Tint 1', hex: hslToHex(h, s, 0.86) },
    { label: 'Tint 2', hex: hslToHex(h, s, 0.68) },
    { label: 'Base', hex: baseHex },
    { label: 'Shade 1', hex: hslToHex(h, s, 0.34) },
    { label: 'Shade 2', hex: hslToHex(h, s, 0.18) },
  ];
}

function renderTree() {
  const swatches = generatePalette(state.baseHex, state.harmonyIdx);
  const presetBtns = PRESETS.map((p, i) =>
    Ui.button(100 + i, p.name, p.base === state.baseHex ? 'primary' : 'secondary')
  );
  const swatchRows = swatches.map((sw, i) =>
    Ui.card(200 + i * 10, 'well', [
      Ui.row(201 + i * 10, 8, [
        Ui.badge(202 + i * 10, sw.hex.toUpperCase(), i === 2 ? 'accent' : 'neutral'),
        Ui.label(203 + i * 10, sw.label, 'body'),
        Ui.flexSpacer(204 + i * 10),
        Ui.button(205 + i * 10, 'Copy', 'ghost', { copy_text: sw.hex }),
      ], false),
    ], { padding: 6 })
  );
  const children = [
    Ui.label(2, 'Presets', 'section'),
    Ui.row(3, 6, presetBtns, true),
    Ui.label(4, 'Base Color (Hex)', 'section'),
    Ui.textInput(5, state.baseHex, '#0ea5e9'),
    Ui.label(6, 'Harmony Mode', 'section'),
    Ui.dropdown(7, HARMONIES, state.harmonyIdx, 220),
    Ui.divider(8),
    Ui.label(9, 'Generated Swatches', 'section'),
    ...swatchRows,
    Ui.button(50, 'Place 5 Swatches on Canvas', 'primary'),
  ];
  if (state.status) {
    children.push(Ui.label(51, state.status, 'caption', true));
  }
  return Ui.tree('palette', 'Color Palette Generator', Ui.column(1, 8, children));
}

definePlugin({
  onPanelEvent(_panelId, ev) {
    const hostRequests = [];
    if (ev && ev.type === 'ui' && ev.kind) {
      const k = ev.kind;
      if (k.event === 'clicked') {
        if (ev.node_id >= 100 && ev.node_id < 100 + PRESETS.length) {
          state.baseHex = PRESETS[ev.node_id - 100].base;
          state.status = '';
        } else if (ev.node_id === 50) {
          const swatches = generatePalette(state.baseHex, state.harmonyIdx);
          const ops = swatches.map((sw, i) => ({
            kind: 'create_element',
            element_kind: 'color_swatch',
            x: i * 140,
            y: 0,
            w: 120,
            h: 120,
            title: sw.label,
            color: sw.hex,
          }));
          hostRequests.push(HostReq.commitBoardOps(state.reqSeq++, 'Place Color Palette Swatches', ops));
          state.status = `Placed ${ops.length} swatches on canvas.`;
        }
      } else if (k.event === 'text_changed' && ev.node_id === 5) {
        const parsed = normalizeHex(k.value);
        if (parsed) {
          state.baseHex = parsed;
          state.status = '';
        } else {
          state.status = 'Enter a valid #rrggbb hex color.';
        }
      } else if (k.event === 'selected' && ev.node_id === 7) {
        state.harmonyIdx = clamp(Number(k.index || 0), 0, HARMONIES.length - 1);
        state.status = '';
      }
    }
    return { ui_tree: renderTree(), host_requests: hostRequests };
  },
  onActionTriggered() {
    return { handled: true, open_panel_id: 'palette' };
  },
});
