// @singularity/plugin-sdk v2.0.0 — Lazy-loaded forkable userland `UI` widget kit (4 chunks).
(function () {
  'use strict';
  const { ShdlEncoder, ShdlTextFlags, Hud, HostReq, FILL_STYLE, defaultTheme } = globalThis.__singularitySdkInternal;
  const kit = globalThis.__singularityUiKit || (globalThis.__singularityUiKit = {});
  kit.defaultTheme = defaultTheme;

  // @chunk-start ui_list
  kit.VirtualList = function VirtualList(cfg) {
    const th = cfg.theme || defaultTheme();
    const rowH = Math.max(12, cfg.rowHeight || 24);
    const count = cfg.rowCount | 0;
    const scrollY = Math.max(0, cfg.scrollY || 0);
    const vpH = Math.max(1, (cfg.viewportSize && cfg.viewportSize[1]) || 240);
    const vpW = Math.max(1, (cfg.viewportSize && cfg.viewportSize[0]) || 320);
    const os = cfg.overscan === undefined ? 2 : cfg.overscan;
    const start = Math.max(0, Math.floor(scrollY / rowH) - os);
    const end = Math.min(count, Math.ceil((scrollY + vpH) / rowH) + os);
    const totalH = count * rowH;
    const enc = new ShdlEncoder(); const hits = []; const quads = []; const rows = [];
    for (let i = start; i < end; i++) {
      const y = i * rowH;
      const row = cfg.renderRow(i);
      quads.push({ rect: [0, y, vpW, rowH], rgba: row.selected ? th.selectionBg : (i % 2 === 0 ? th.surfaceBg : th.surfaceAltBg) });
      rows.push({ y, row });
    }
    if (quads.length) enc.batchQuads({ kind: 'white' }, quads);
    for (let j = 0; j < rows.length; j++) {
      const y = rows[j].y; const label = rows[j].row.label;
      enc.shapedTextRun({ pos: [10, y + 5], text: label, font_size: 13, color: th.textPrimary });
      hits.push(Hud.hitRegion((cfg.regionBase || 100) + j, { kind: 'rect', rect: [0, y, vpW, rowH] }, { cursor: 'pointer', hover_tint: th.hoverTint, semantics: { role: 'cell', label } }));
    }
    const surf = Hud.drawSurface(cfg.surfaceLayerId || 2, cfg.surfaceId || 1, { kind: 'shdl_surface', surface_id: cfg.surfaceId || 1, revision: cfg.revision || 1 }, hits, { width: { kind: 'px', value: vpW }, height: { kind: 'px', value: totalH } });
    const layer = Hud.scrollViewport(cfg.viewportLayerId || 1, { vertical: true, horizontal: false, virtual_content_size: [vpW, totalH], scroll_offset: [0, scrollY], scroll_sync_group_y: cfg.syncGroupY }, [surf], FILL_STYLE);
    return { layer, floating: [], shdl: [[cfg.surfaceId || 1, enc.finish()]], host_requests: [] };
  };
  // @chunk-end ui_list

  // @chunk-start ui_table
  kit.DataTable = function DataTable(cfg) {
    const th = cfg.theme || defaultTheme();
    const cols = cfg.columns || []; const frozen = Math.min(cfg.frozenCols || 0, cols.length);
    const rowH = cfg.rowHeight || 28; const hdrH = cfg.headerHeight || 30;
    const count = cfg.rowCount | 0; const sx = (cfg.scrollOffset && cfg.scrollOffset[0]) || 0; const sy = (cfg.scrollOffset && cfg.scrollOffset[1]) || 0;
    const totalH = count * rowH;
    const fw = cols.slice(0, frozen).reduce((a, c) => a + c.width, 0);
    const bw = Math.max(1, cols.slice(frozen).reduce((a, c) => a + c.width, 0));
    const b = cfg.baseLayerId || 10; const s = cfg.baseSurfaceId || 10; const rev = cfg.revision || 1;
    const gx = cfg.syncGroupX || 1; const gy = cfg.syncGroupY || 2;
    const hf = new ShdlEncoder(); hf.batchQuads({ kind: 'white' }, [{ rect: [0, 0, Math.max(1, fw), hdrH], rgba: th.panelBg }]);
    const hb = new ShdlEncoder(); hb.batchQuads({ kind: 'white' }, [{ rect: [0, 0, bw, hdrH], rgba: th.panelBg }]);
    const fb = new ShdlEncoder(); const bb = new ShdlEncoder();
    const vis0 = Math.max(0, Math.floor(sy / rowH));
    const vis1 = Math.min(count, vis0 + Math.ceil(((cfg.viewportSize && cfg.viewportSize[1]) || 240) / rowH) + 2);
    const fQuads = []; const bQuads = []; const rows = [];
    for (let r = vis0; r < vis1; r++) {
      const y = r * rowH; const bg = r % 2 === 0 ? th.surfaceBg : th.surfaceAltBg;
      rows.push({ y, row: cfg.renderRow(r) });
      if (fw > 0) fQuads.push({ rect: [0, y, fw, rowH], rgba: bg });
      bQuads.push({ rect: [0, y, bw, rowH], rgba: bg });
    }
    if (fQuads.length) fb.batchQuads({ kind: 'white' }, fQuads);
    if (bQuads.length) bb.batchQuads({ kind: 'white' }, bQuads);
    for (let j = 0; j < rows.length; j++) {
      const y = rows[j].y; const cells = rows[j].row.cells;
      let x = 0;
      for (let c = 0; c < frozen; c++) { fb.shapedTextRun({ pos: [x + 8, y + 6], text: cells[c] || '', font_size: 12, color: th.textPrimary }); x += cols[c].width; }
      x = 0;
      for (let c = frozen; c < cols.length; c++) { bb.shapedTextRun({ pos: [x + 8, y + 6], text: cells[c] || '', font_size: 12, color: th.textPrimary }); x += cols[c].width; }
    }
    const hdrRow = Hud.flexBox(b + 1, { direction: 'row' }, [
      Hud.drawSurface(b + 2, s, { kind: 'shdl_surface', surface_id: s, revision: rev }, [], { width: { kind: 'px', value: Math.max(1, fw) }, height: { kind: 'fill' } }),
      Hud.scrollViewport(b + 3, { vertical: false, horizontal: true, virtual_content_size: [bw, hdrH], scrollbar: 'hidden', scroll_offset: [sx, 0], scroll_sync_group_x: gx }, [
        Hud.drawSurface(b + 4, s + 1, { kind: 'shdl_surface', surface_id: s + 1, revision: rev }, [], { width: { kind: 'px', value: bw }, height: { kind: 'fill' } }),
      ], { width: { kind: 'fill' }, height: { kind: 'fill' }, flex_grow: 1 }),
    ], { width: { kind: 'fill' }, height: { kind: 'px', value: hdrH } });
    const bodyRow = Hud.flexBox(b + 5, { direction: 'row' }, [
      Hud.scrollViewport(b + 6, { vertical: true, horizontal: false, virtual_content_size: [Math.max(1, fw), totalH], scrollbar: 'hidden', scroll_offset: [0, sy], scroll_sync_group_y: gy }, [
        Hud.drawSurface(b + 7, s + 2, { kind: 'shdl_surface', surface_id: s + 2, revision: rev }, [], { width: { kind: 'px', value: Math.max(1, fw) }, height: { kind: 'px', value: totalH } }),
      ], { width: { kind: 'px', value: Math.max(1, fw) }, height: { kind: 'fill' } }),
      Hud.scrollViewport(b + 8, { vertical: true, horizontal: true, virtual_content_size: [bw, totalH], scroll_offset: [sx, sy], scroll_sync_group_x: gx, scroll_sync_group_y: gy }, [
        Hud.drawSurface(b + 9, s + 3, { kind: 'shdl_surface', surface_id: s + 3, revision: rev }, [], { width: { kind: 'px', value: bw }, height: { kind: 'px', value: totalH } }),
      ], { width: { kind: 'fill' }, height: { kind: 'fill' }, flex_grow: 1 }),
    ], { width: { kind: 'fill' }, height: { kind: 'fill' }, flex_grow: 1 });
    return {
      layer: Hud.flexBox(b, { direction: 'column', align: 'stretch' }, [hdrRow, bodyRow], FILL_STYLE),
      floating: [], shdl: [[s, hf.finish()], [s + 1, hb.finish()], [s + 2, fb.finish()], [s + 3, bb.finish()]], host_requests: [],
    };
  };
  // @chunk-end ui_table

  // @chunk-start ui_menus
  kit.Combobox = function Combobox(cfg) {
    const th = cfg.theme || defaultTheme();
    const ar = cfg.anchorRect || [0, 0, 180, 28];
    const trig = Hud.rawTextField(cfg.triggerLayerId || 1, { value: cfg.query || '', placeholder: 'Search...', color: th.textPrimary, intercept_keys: ['ArrowDown', 'ArrowUp', 'Enter', 'Escape'] }, { width: { kind: 'px', value: ar[2] }, height: { kind: 'px', value: ar[3] } });
    const floating = []; const shdl = [];
    if (cfg.open) {
      const opts = (cfg.options || []).filter((o) => !cfg.query || o.label.toLowerCase().includes(cfg.query.toLowerCase()));
      const h = Math.max(1, opts.length) * 26 + 8;
      const enc = new ShdlEncoder(); enc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, ar[2], h], rgba: th.surfaceBg }]);
      const hits = opts.map((o, i) => {
        enc.shapedTextRun({ pos: [10, 4 + i * 26 + 6], text: o.label, font_size: 13, color: th.textPrimary });
        return Hud.hitRegion(100 + i, { kind: 'rect', rect: [4, 4 + i * 26, ar[2] - 8, 26] }, { cursor: 'pointer', semantics: { role: 'menu_item', label: o.label } });
      });
      const sid = cfg.surfaceId || 1;
      shdl.push([sid, enc.finish()]);
      floating.push(Hud.floatingLayer(cfg.floatingLayerId || 50, { kind: 'panel_rect', rect: ar }, ar[2], h, Hud.drawSurface(cfg.popupLayerId || 51, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, hits, FILL_STYLE), { focus_policy: 'preserve_owner_focus' }));
    }
    return { layer: trig, floating, shdl, host_requests: [] };
  };
  kit.ContextMenu = function ContextMenu(cfg) {
    const th = cfg.theme || defaultTheme();
    const items = cfg.items || []; const w = cfg.width || 160; const h = Math.max(1, items.length) * 26 + 8;
    const enc = new ShdlEncoder(); enc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, w, h], rgba: th.surfaceBg }]);
    const hits = items.map((it, i) => {
      enc.shapedTextRun({ pos: [10, 4 + i * 26 + 6], text: it.label, font_size: 13, color: th.textPrimary });
      return Hud.hitRegion(it.id, { kind: 'rect', rect: [4, 4 + i * 26, w - 8, 26] }, { cursor: 'pointer', semantics: { role: 'menu_item', label: it.label } });
    });
    const sid = cfg.surfaceId || 1;
    const fl = Hud.floatingLayer(cfg.floatingLayerId || 60, cfg.anchor || { kind: 'cursor' }, w, h, Hud.drawSurface(cfg.rootLayerId || 61, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, hits, FILL_STYLE));
    return { layer: Hud.stackBox((cfg.rootLayerId || 61) + 100, []), floating: [fl], shdl: [[sid, enc.finish()]], host_requests: [] };
  };
  kit.MenuBar = function MenuBar(cfg) {
    const th = cfg.theme || defaultTheme();
    const menus = cfg.menus || []; const w = cfg.width || 320;
    const enc = new ShdlEncoder(); enc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, w, 26], rgba: th.panelBg }]);
    let x = 6;
    const hits = menus.map((m) => {
      const iw = Math.max(48, m.label.length * 8 + 18);
      enc.shapedTextRun({ pos: [x + 9, 6], text: m.label, font_size: 13, weight: 500, color: th.textPrimary });
      const hr = Hud.hitRegion(m.id, { kind: 'rect', rect: [x, 2, iw, 22] }, { cursor: 'pointer', semantics: { role: 'menu_item', label: m.label } });
      x += iw + 4; return hr;
    });
    const sid = cfg.surfaceId || 1;
    return { layer: Hud.drawSurface(cfg.layerId || 1, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, hits, { width: { kind: 'px', value: w }, height: { kind: 'px', value: 26 } }), floating: [], shdl: [[sid, enc.finish()]], host_requests: [] };
  };
  kit.RadialPieMenu = function RadialPieMenu(cfg) {
    const th = cfg.theme || defaultTheme();
    const slices = cfg.slices || []; const outer = Math.max(36, cfg.outerRadius || 84); const inner = Math.max(8, cfg.innerRadius || 28);
    const sz = outer * 2 + 16; const cx = sz * 0.5; const cy = sz * 0.5;
    const step = (Math.PI * 2) / Math.max(1, slices.length);
    const enc = new ShdlEncoder(); const hits = [];
    for (let i = 0; i < slices.length; i++) {
      const s = slices[i]; const a0 = -Math.PI * 0.5 + i * step; const a1 = a0 + step - 0.04; const am = (a0 + a1) * 0.5;
      enc.vectorPath({
        commands: [
          { op: 'move_to', p: [cx + inner * Math.cos(a0), cy + inner * Math.sin(a0)] },
          { op: 'line_to', p: [cx + outer * Math.cos(a0), cy + outer * Math.sin(a0)] },
          { op: 'arc_to', center: [cx, cy], radius: outer, start_angle: a0, end_angle: a1 },
          { op: 'line_to', p: [cx + inner * Math.cos(a1), cy + inner * Math.sin(a1)] },
          { op: 'arc_to', center: [cx, cy], radius: inner, start_angle: a1, end_angle: a0 },
          { op: 'close' },
        ],
        fill: { kind: 'solid', rgba: s.color || th.surfaceBg },
      });
      const rm = (inner + outer) * 0.5;
      enc.shapedTextRun({ pos: [cx + rm * Math.cos(am), cy + rm * Math.sin(am) - 6], text: s.label, font_size: 11, weight: 600, color: th.textPrimary, align: 'center' });
      hits.push(Hud.hitRegion(s.id, { kind: 'polygon', points: [[cx + inner * Math.cos(a0), cy + inner * Math.sin(a0)], [cx + outer * Math.cos(a0), cy + outer * Math.sin(a0)], [cx + outer * Math.cos(am), cy + outer * Math.sin(am)], [cx + outer * Math.cos(a1), cy + outer * Math.sin(a1)], [cx + inner * Math.cos(a1), cy + inner * Math.sin(a1)]] }, { cursor: 'pointer', semantics: { role: 'menu_item', label: s.label } }));
    }
    const sid = cfg.surfaceId || 1;
    const fl = Hud.floatingLayer(cfg.floatingLayerId || 70, { kind: 'cursor' }, sz, sz, Hud.drawSurface(cfg.rootLayerId || 71, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, hits, FILL_STYLE), { placement: 'center_overlap', transparent: true });
    return { layer: Hud.stackBox((cfg.rootLayerId || 71) + 100, []), floating: [fl], shdl: [[sid, enc.finish()]], host_requests: [] };
  };
  kit.Modal = function Modal(cfg) {
    const fl = Hud.floatingLayer(cfg.floatingLayerId || 90, { kind: 'panel_modal' }, cfg.width || 280, cfg.height || 180, cfg.content, { placement: 'center_overlap', backdrop: { kind: 'scrim', color: cfg.scrimColor || [0, 0, 0, 140], dismiss: cfg.dismiss !== false }, focus_policy: 'trap_focus' });
    return { layer: Hud.stackBox(cfg.hostLayerId || 91, []), floating: [fl], shdl: [], host_requests: [] };
  };
  // @chunk-end ui_menus

  // @chunk-start ui_inputs
  kit.SplitDock = function SplitDock(cfg) {
    const th = cfg.theme || defaultTheme();
    const ratio = Math.max(0.1, Math.min(0.9, cfg.ratio || 0.5));
    const horiz = cfg.axis !== 'vertical';
    const sashRect = horiz ? [0, 0, 6, 4096] : [0, 0, 4096, 6];
    const hitRect = horiz ? [0, 0, 12, 4096] : [0, 0, 4096, 12];
    const sashEnc = new ShdlEncoder(); sashEnc.batchQuads({ kind: 'white' }, [{ rect: sashRect, rgba: th.border }]);
    const sash = Hud.drawSurface(cfg.sashLayerId || 3, cfg.sashSurfaceId || 3, { kind: 'shdl_surface', surface_id: cfg.sashSurfaceId || 3, revision: cfg.revision || 1 }, [
      Hud.hitRegion(cfg.sashId || 900, { kind: 'rect', rect: hitRect }, { cursor: horiz ? 'resize_horizontal' : 'resize_vertical' }),
    ], horiz ? { width: { kind: 'px', value: 6 }, height: { kind: 'fill' } } : { width: { kind: 'fill' }, height: { kind: 'px', value: 6 } });
    const first = Object.assign({}, cfg.first, { style: Object.assign({}, cfg.first.style || FILL_STYLE, { flex_grow: ratio }) });
    const second = Object.assign({}, cfg.second, { style: Object.assign({}, cfg.second.style || FILL_STYLE, { flex_grow: 1 - ratio }) });
    return { layer: Hud.flexBox(cfg.layerId || 1, { direction: horiz ? 'row' : 'column' }, [first, sash, second], FILL_STYLE), floating: [], shdl: [[cfg.sashSurfaceId || 3, sashEnc.finish()]], host_requests: [] };
  };
  kit.CodeEditor = function CodeEditor(cfg) {
    const th = cfg.theme || defaultTheme();
    const lines = cfg.lines || ['']; const lineH = cfg.lineHeight || 20; const gw = cfg.gutterWidth || 44;
    const caret = cfg.caret || [0, 0]; const adv = cfg.charAdvance || 7.8;
    const totalH = Math.max(1, lines.length) * lineH + 16; const bodyW = Math.max(320, (cfg.viewportSize && cfg.viewportSize[0]) || 320);
    const gEnc = new ShdlEncoder(); gEnc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, gw, totalH], rgba: th.surfaceAltBg }]);
    const bEnc = new ShdlEncoder(); bEnc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, bodyW, totalH], rgba: th.panelBg }]);
    for (let i = 0; i < lines.length; i++) {
      gEnc.shapedTextRun({ pos: [gw - 8, i * lineH + 3], text: String(i + 1), font_size: 12, flags: ShdlTextFlags.Monospace, color: th.textMuted, align: 'right' });
      bEnc.shapedTextRun({ pos: [6, i * lineH + 3], text: lines[i], font_size: 13, flags: ShdlTextFlags.Monospace, color: th.textPrimary });
    }
    const cx = 6 + caret[1] * adv; const cy = caret[0] * lineH;
    bEnc.batchQuads({ kind: 'white' }, [{ rect: [cx, cy + 2, 2, lineH - 4], rgba: th.accent }]);
    const b = cfg.baseLayerId || 20; const s = cfg.baseSurfaceId || 20; const rev = cfg.revision || 1; const gy = cfg.syncGroupY || 3;
    const root = Hud.flexBox(b, { direction: 'row' }, [
      Hud.scrollViewport(b + 1, { vertical: true, horizontal: false, virtual_content_size: [gw, totalH], scrollbar: 'hidden', scroll_sync_group_y: gy }, [
        Hud.drawSurface(b + 2, s, { kind: 'shdl_surface', surface_id: s, revision: rev }, [], { width: { kind: 'px', value: gw }, height: { kind: 'px', value: totalH } }),
      ], { width: { kind: 'px', value: gw }, height: { kind: 'fill' } }),
      Hud.scrollViewport(b + 3, { vertical: true, horizontal: true, virtual_content_size: [bodyW, totalH], scroll_sync_group_y: gy }, [
        Hud.drawSurface(b + 4, s + 1, { kind: 'shdl_surface', surface_id: s + 1, revision: rev }, [Hud.hitRegion(9001, { kind: 'rect', rect: [0, 0, bodyW, totalH] }, { cursor: 'text' })], { width: { kind: 'px', value: bodyW }, height: { kind: 'px', value: totalH } }),
      ], { width: { kind: 'fill' }, height: { kind: 'fill' }, flex_grow: 1 }),
    ], FILL_STYLE);
    const ime = HostReq.setImeState({ active: true, cursor_rect: [gw + cx, cy, 2, lineH], purpose: 'code', surrounding_text: lines[caret[0]] || '', selection_utf8: [caret[1], caret[1]] }, cfg.panelId);
    return { layer: root, floating: [], shdl: [[s, gEnc.finish()], [s + 1, bEnc.finish()]], host_requests: [ime] };
  };
  kit.NumberScrubber = function NumberScrubber(cfg) {
    const th = cfg.theme || defaultTheme();
    const w = cfg.width || 96; const h = cfg.height || 24;
    const min = cfg.min || 0; const max = cfg.max === undefined ? 100 : cfg.max;
    const val = Math.max(min, Math.min(max, cfg.value || 0));
    const frac = (val - min) / Math.max(0.001, max - min);
    const enc = new ShdlEncoder();
    enc.batchQuads({ kind: 'white' }, [{ rect: [0, 0, w, h], rgba: th.surfaceBg }, { rect: [0, 0, w * frac, h], rgba: th.selectionBg }]);
    enc.shapedTextRun({ pos: [w * 0.5, 5], text: val.toFixed(2) + (cfg.unit || ''), font_size: 12, weight: 600, color: th.textPrimary, align: 'center' });
    const sid = cfg.surfaceId || 1;
    const layer = Hud.drawSurface(cfg.layerId || 1, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, [Hud.hitRegion(cfg.regionId || 1, { kind: 'rect', rect: [0, 0, w, h] }, { cursor: 'resize_horizontal', semantics: { role: 'slider', label: 'Value', value: String(val) } })], { width: { kind: 'px', value: w }, height: { kind: 'px', value: h } });
    return { layer, floating: [], shdl: [[sid, enc.finish()]], host_requests: [] };
  };
  kit.ColorWheel = function ColorWheel(cfg) {
    const d = Math.max(80, cfg.diameter || 160); const c = [d * 0.5, d * 0.5]; const outer = d * 0.46; const inner = outer - 14;
    const enc = new ShdlEncoder();
    enc.vectorPath({
      commands: [
        { op: 'arc_to', center: c, radius: outer, start_angle: 0, end_angle: Math.PI * 2 }, { op: 'close' },
        { op: 'arc_to', center: c, radius: inner, start_angle: 0, end_angle: Math.PI * 2 }, { op: 'close' },
      ],
      fill_rule: 'even_odd',
      fill: { kind: 'conic_gradient', center: c, start_angle: 0, stops: [{ offset: 0, rgba: [255, 0, 0, 255] }, { offset: 0.33, rgba: [0, 255, 0, 255] }, { offset: 0.66, rgba: [0, 0, 255, 255] }, { offset: 1, rgba: [255, 0, 0, 255] }] },
    });
    const sid = cfg.surfaceId || 1;
    const layer = Hud.drawSurface(cfg.layerId || 1, sid, { kind: 'shdl_surface', surface_id: sid, revision: cfg.revision || 1 }, [Hud.hitRegion(cfg.regionBase || 1, { kind: 'circle', center: c, radius: outer }, { cursor: 'crosshair' })], { width: { kind: 'px', value: d }, height: { kind: 'px', value: d } });
    return { layer, floating: [], shdl: [[sid, enc.finish()]], host_requests: cfg.pickReqId ? [HostReq.pickColor(cfg.pickReqId)] : [] };
  };
  // @chunk-end ui_inputs
})();
