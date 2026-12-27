// @singularity/plugin-sdk v2.0.0 — Lazy-loaded Canvas2D shim (`CanvasGradient`, `HudCanvas2D`).
(function () {
  'use strict';
  const { parseCssColor, ShdlEncoder, ShdlTextFlags } = globalThis.__singularitySdkInternal;

  class CanvasGradient {
    constructor(spec) { this._spec = spec; this._stops = []; }
    addColorStop(offset, color) {
      this._stops.push({ offset: Math.max(0, Math.min(1, Number(offset))), rgba: parseCssColor(color, 1) });
      return this;
    }
    toPaint(alphaMul) {
      const stops = this._stops.length >= 2 ? this._stops : [
        { offset: 0, rgba: [0, 0, 0, 255] }, { offset: 1, rgba: [255, 255, 255, 255] },
      ];
      const scaled = stops.map((s) => ({
        offset: s.offset, rgba: [s.rgba[0], s.rgba[1], s.rgba[2], Math.round(s.rgba[3] * alphaMul)],
      }));
      return Object.assign({}, this._spec, { stops: scaled });
    }
  }

  class HudCanvas2D {
    constructor(width, height, opts) {
      this.width = width || 300; this.height = height || 150;
      this._encoder = new ShdlEncoder();
      this._path = []; this._stack = [];
      this._tfDepth = 0; this._clipDepth = 0;
      this._fontMetrics = (opts && opts.fontMetrics) || null;
      this.fillStyle = '#ffffff'; this.strokeStyle = '#ffffff';
      this.lineWidth = 1; this.lineCap = 'butt'; this.lineJoin = 'miter';
      this.globalAlpha = 1; this.font = '13px sans-serif'; this.textAlign = 'left';
      this._dash = [];
    }
    _toPaint(style) {
      if (style && typeof style.toPaint === 'function') return style.toPaint(this.globalAlpha);
      return { kind: 'solid', rgba: parseCssColor(style, this.globalAlpha) };
    }
    createLinearGradient(x0, y0, x1, y1) { return new CanvasGradient({ kind: 'linear_gradient', p0: [x0, y0], p1: [x1, y1] }); }
    createRadialGradient(x0, y0, _r0, x1, y1, r1) { return new CanvasGradient({ kind: 'radial_gradient', center: [x1, y1], radius: Math.max(0.001, r1) }); }
    createConicGradient(startAngle, x, y) { return new CanvasGradient({ kind: 'conic_gradient', center: [x, y], start_angle: startAngle || 0 }); }
    setLineDash(segments) { this._dash = Array.isArray(segments) ? segments.slice(0, 32) : []; }
    getLineDash() { return this._dash.slice(); }
    save() {
      this._stack.push({
        fillStyle: this.fillStyle, strokeStyle: this.strokeStyle, lineWidth: this.lineWidth,
        lineCap: this.lineCap, lineJoin: this.lineJoin, globalAlpha: this.globalAlpha,
        font: this.font, textAlign: this.textAlign, dash: this._dash.slice(),
        tfDepth: this._tfDepth, clipDepth: this._clipDepth,
      });
    }
    restore() {
      const s = this._stack.pop(); if (!s) return;
      while (this._tfDepth > s.tfDepth) { this._encoder.popTransform(); this._tfDepth--; }
      while (this._clipDepth > s.clipDepth) { this._encoder.popClip(); this._clipDepth--; }
      this.fillStyle = s.fillStyle; this.strokeStyle = s.strokeStyle; this.lineWidth = s.lineWidth;
      this.lineCap = s.lineCap; this.lineJoin = s.lineJoin; this.globalAlpha = s.globalAlpha;
      this.font = s.font; this.textAlign = s.textAlign; this._dash = s.dash;
    }
    translate(tx, ty) { this._encoder.pushTransform([1, 0, 0, 1, tx, ty]); this._tfDepth++; }
    rotate(rad) {
      const c = Math.cos(rad); const s = Math.sin(rad);
      this._encoder.pushTransform([c, s, -s, c, 0, 0]); this._tfDepth++;
    }
    scale(sx, sy) { this._encoder.pushTransform([sx, 0, 0, sy === undefined ? sx : sy, 0, 0]); this._tfDepth++; }
    transform(a, b, c, d, e, f) { this._encoder.pushTransform([a, b, c, d, e, f]); this._tfDepth++; }
    setTransform(a, b, c, d, e, f) {
      while (this._tfDepth > 0) { this._encoder.popTransform(); this._tfDepth--; }
      this.transform(a, b, c, d, e, f);
    }
    resetTransform() { while (this._tfDepth > 0) { this._encoder.popTransform(); this._tfDepth--; } }
    clipRect(x, y, w, h, radius) {
      if (radius && radius > 0) this._encoder.pushClipRounded([x, y, w, h], radius);
      else this._encoder.pushClipRect([x, y, w, h]);
      this._clipDepth++;
    }
    clip() {
      let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
      for (let i = 0; i < this._path.length; i++) {
        const c = this._path[i]; const p = c.p || c.to || c.center;
        if (p) {
          const rad = c.radius || 0;
          minX = Math.min(minX, p[0] - rad); minY = Math.min(minY, p[1] - rad);
          maxX = Math.max(maxX, p[0] + rad); maxY = Math.max(maxY, p[1] + rad);
        }
      }
      if (minX < maxX && minY < maxY) this.clipRect(minX, minY, maxX - minX, maxY - minY, 0);
    }
    beginPath() { this._path = []; }
    closePath() { this._path.push({ op: 'close' }); }
    moveTo(x, y) { this._path.push({ op: 'move_to', p: [x, y] }); }
    lineTo(x, y) { this._path.push({ op: 'line_to', p: [x, y] }); }
    quadraticCurveTo(cpx, cpy, x, y) { this._path.push({ op: 'quad_to', ctrl: [cpx, cpy], to: [x, y] }); }
    bezierCurveTo(cp1x, cp1y, cp2x, cp2y, x, y) { this._path.push({ op: 'cubic_to', ctrl1: [cp1x, cp1y], ctrl2: [cp2x, cp2y], to: [x, y] }); }
    arc(x, y, r, startAngle, endAngle) { this._path.push({ op: 'arc_to', center: [x, y], radius: r, start_angle: startAngle, end_angle: endAngle }); }
    rect(x, y, w, h) { this.moveTo(x, y); this.lineTo(x + w, y); this.lineTo(x + w, y + h); this.lineTo(x, y + h); this.closePath(); }
    roundRect(x, y, w, h, r) {
      const rad = Math.max(0, Math.min(Number(r) || 0, Math.min(w, h) * 0.5));
      if (rad <= 0.01) { this.rect(x, y, w, h); return; }
      const q = Math.PI * 0.5;
      this.moveTo(x + rad, y);
      this.arc(x + w - rad, y + rad, rad, -q, 0);
      this.arc(x + w - rad, y + h - rad, rad, 0, q);
      this.arc(x + rad, y + h - rad, rad, q, Math.PI);
      this.arc(x + rad, y + rad, rad, Math.PI, Math.PI + q);
      this.closePath();
    }
    fill(fillRule) {
      if (!this._path.length) return;
      this._encoder.vectorPath({
        commands: this._path, fill_rule: fillRule === 'evenodd' ? 'even_odd' : 'non_zero',
        fill: this._toPaint(this.fillStyle),
      });
    }
    stroke() {
      if (!this._path.length) return;
      this._encoder.vectorPath({
        commands: this._path,
        stroke: { width: this.lineWidth, paint: this._toPaint(this.strokeStyle), cap: this.lineCap, join: this.lineJoin, dash: this._dash },
      });
    }
    fillRect(x, y, w, h) {
      const p = this._toPaint(this.fillStyle);
      if (p.kind === 'solid') this._encoder.batchQuads({ kind: 'white' }, [{ rect: [x, y, w, h], rgba: p.rgba, radius: 0 }]);
      else this._encoder.vectorPath({
        commands: [{ op: 'move_to', p: [x, y] }, { op: 'line_to', p: [x + w, y] }, { op: 'line_to', p: [x + w, y + h] }, { op: 'line_to', p: [x, y + h] }, { op: 'close' }],
        fill: p,
      });
    }
    strokeRect(x, y, w, h) {
      this._encoder.vectorPath({
        commands: [{ op: 'move_to', p: [x, y] }, { op: 'line_to', p: [x + w, y] }, { op: 'line_to', p: [x + w, y + h] }, { op: 'line_to', p: [x, y + h] }, { op: 'close' }],
        stroke: { width: this.lineWidth, paint: this._toPaint(this.strokeStyle), cap: this.lineCap, join: this.lineJoin, dash: this._dash },
      });
    }
    clearRect(x, y, w, h) {
      this._encoder.batchQuads({ kind: 'white' }, [{ rect: [x, y, w, h], rgba: [0, 0, 0, 0], radius: 0 }]);
    }
    _parseFont() {
      const f = String(this.font || '');
      if (f === this._lastFont && this._lastParsedFont) return this._lastParsedFont;
      const lower = f.toLowerCase();
      const parts = lower.split(' ');
      let size = 13;
      let weight = 400;
      for (let i = 0; i < parts.length; i++) {
        const tok = parts[i];
        if (!tok) continue;
        if (tok.endsWith('px')) {
          const parsed = parseFloat(tok);
          if (parsed > 0) size = parsed;
        } else if (tok === 'bold') {
          weight = 700;
        } else if (tok.length === 3 && tok.endsWith('00')) {
          const w = parseInt(tok, 10);
          if (w >= 100 && w <= 900) weight = w;
        }
      }
      const mono = lower.includes('mono') || lower.includes('code') || lower.includes('courier') || lower.includes('fira');
      const italic = lower.includes('italic');
      const res = { size, weight, flags: (italic ? ShdlTextFlags.Italic : 0) | (mono ? ShdlTextFlags.Monospace : 0), mono };
      this._lastFont = f;
      this._lastParsedFont = res;
      return res;
    }
    fillText(text, x, y, maxWidth) {
      const pf = this._parseFont();
      this._encoder.shapedTextRun({
        pos: [x, y], text: String(text), font_size: pf.size, weight: pf.weight, flags: pf.flags,
        color: parseCssColor(this.fillStyle, this.globalAlpha), max_width: maxWidth || undefined, align: this.textAlign,
      });
    }
    measureText(text) {
      const pf = this._parseFont();
      const s = String(text);
      const scale = pf.size / 14;
      if (pf.mono && this._fontMetrics && this._fontMetrics.mono_advance_at_14) {
        return { width: s.length * this._fontMetrics.mono_advance_at_14 * scale };
      }
      return { width: s.length * pf.size * (pf.mono ? 0.6 : 0.54) };
    }
    drawImage(texRef, dx, dy, dw, dh, sx, sy, sw, sh) {
      const uv = (sx !== undefined && sy !== undefined && sw && sh)
        ? [sx, sy, sx + sw, sy + sh] : [0, 0, 1, 1];
      this._encoder.batchQuads(texRef || { kind: 'white' }, [{ rect: [dx, dy, dw, dh], uv_rect: uv, rgba: [255, 255, 255, Math.round(255 * this.globalAlpha)], radius: 0 }]);
    }
    finish() {
      while (this._tfDepth > 0) { this._encoder.popTransform(); this._tfDepth--; }
      while (this._clipDepth > 0) { this._encoder.popClip(); this._clipDepth--; }
      return this._encoder.finish();
    }
  }

  globalThis.__singularityCanvas2D = { CanvasGradient, HudCanvas2D };
})();
