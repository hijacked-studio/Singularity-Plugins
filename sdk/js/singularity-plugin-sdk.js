// @singularity/plugin-sdk v2.0.0 — Zero-dependency UI Kernel & Userland SDK for Singularity's
// shared QuickJS-in-WASM runner (`singularity:plugin@2.0.0`).
(function () {
  'use strict';

  const ThemeToken = Object.freeze({
    CanvasBg: 0, ElementBg: 1, ElementText: 2, UiAccent: 3,
    UiBorder: 4, UiIcon: 5, ElementHighlight: 6, Connector: 7,
  });
  const BorderStyle = Object.freeze({ Solid: 0, Dashed: 1, Dotted: 2 });
  const MaskKind = Object.freeze({ None: 0, Rectangle: 1, Circle: 2 });
  const TextAlign = Object.freeze({ Left: 0, Center: 1, Right: 2 });
  const CursorKind = Object.freeze({
    Default: 0, Pointer: 1, Text: 2, Grab: 3, Crosshair: 4, NotAllowed: 5,
    Grabbing: 6, Move: 7, ResizeHorizontal: 8, ResizeVertical: 9,
    ResizeNwSe: 10, ResizeNeSw: 11, ZoomIn: 12, ZoomOut: 13, None: 14,
  });
  const CURSOR_NAMES = [
    'default', 'pointer', 'text', 'grab', 'crosshair', 'not_allowed',
    'grabbing', 'move', 'resize_horizontal', 'resize_vertical',
    'resize_nw_se', 'resize_ne_sw', 'zoom_in', 'zoom_out', 'none',
  ];
  const cursorWire = (c) => (typeof c === 'string' ? c : (CURSOR_NAMES[c | 0] || 'default'));
  const SurfaceKind = Object.freeze({ PixelSurface: 0, WgslShader: 1 });
  const HitRegionFlags = Object.freeze({ Drag: 1, Wheel: 2 });
  const TextFlags = Object.freeze({
    VAlignTop: 1, VAlignBottom: 2, Italic: 4, Monospace: 8, NoWrap: 16,
  });
  const ShdlTextFlags = Object.freeze({
    Italic: 1, Monospace: 2, Underline: 4, Strikethrough: 8,
  });
  const SurfaceFlags = Object.freeze({ ExplicitRadius: 256 });
  const LogLevel = Object.freeze({ Debug: 0, Info: 1, Warn: 2, Error: 3 });

  function log(level, msg) {
    const s = String(msg);
    if (typeof globalThis.__singularityHostLog === 'function') {
      globalThis.__singularityHostLog(level | 0, s);
      return;
    }
    if (typeof console !== 'undefined') {
      if (level >= LogLevel.Error && typeof console.error === 'function') console.error('\x1eERR:' + s);
      else if (level === LogLevel.Warn && typeof console.warn === 'function') console.warn('\x1eWARN:' + s);
      else if (typeof console.log === 'function') console.log(s);
      return;
    }
    if (typeof print === 'function') print(s);
  }

  function rgba(r, g, b, a) {
    return { tag: 0, v: [r & 255, g & 255, b & 255, (a === undefined ? 255 : a) & 255] };
  }
  function themeColor(tokenId) {
    return { tag: 1, v: [tokenId & 255, (tokenId >> 8) & 255, 0, 0] };
  }

  function encodeUtf8(str) {
    const s = String(str);
    if (typeof globalThis.__singularityEncodeUtf8 === 'function') return globalThis.__singularityEncodeUtf8(s);
    if (typeof TextEncoder !== 'undefined') return new TextEncoder().encode(s);
    const enc = unescape(encodeURIComponent(s));
    const out = new Uint8Array(enc.length);
    for (let i = 0; i < enc.length; i++) out[i] = enc.charCodeAt(i);
    return out;
  }

  function fnv1a64Pair(bytes) {
    let h1 = 0x811c9dc5;
    let h2 = 0x9e3779b9;
    for (let i = 0; i < bytes.length; i++) {
      const b = bytes[i];
      h1 = Math.imul(h1 ^ b, 0x01000193);
      h2 = Math.imul(h2 ^ ((b + i) & 255), 0x01000193);
    }
    return [h1 >>> 0, h2 >>> 0];
  }

  function parseCssColor(input, alphaMul) {
    const aScale = alphaMul === undefined ? 1 : Math.max(0, Math.min(1, Number(alphaMul)));
    let out = [255, 255, 255, 255];
    if (Array.isArray(input)) {
      out = [input[0] & 255, input[1] & 255, input[2] & 255, input.length > 3 ? input[3] & 255 : 255];
    } else if (typeof input === 'string') {
      const s = input.trim().toLowerCase();
      if (s === 'transparent') out = [0, 0, 0, 0];
      else if (s === 'white') out = [255, 255, 255, 255];
      else if (s === 'black') out = [0, 0, 0, 255];
      else if (s[0] === '#') {
        const hex = s.slice(1);
        if (hex.length === 3 || hex.length === 4) {
          out = [
            parseInt(hex[0] + hex[0], 16) || 0, parseInt(hex[1] + hex[1], 16) || 0,
            parseInt(hex[2] + hex[2], 16) || 0, hex.length === 4 ? (parseInt(hex[3] + hex[3], 16) || 0) : 255,
          ];
        } else if (hex.length === 6 || hex.length === 8) {
          out = [
            parseInt(hex.slice(0, 2), 16) || 0, parseInt(hex.slice(2, 4), 16) || 0,
            parseInt(hex.slice(4, 6), 16) || 0, hex.length === 8 ? (parseInt(hex.slice(6, 8), 16) || 0) : 255,
          ];
        }
      } else if ((s.startsWith('rgb(') || s.startsWith('rgba(')) && s.endsWith(')')) {
        const inner = s.slice(s.indexOf('(') + 1, -1);
        const p = inner.split(',').map((v) => parseFloat(v.trim()));
        out = [
          Math.max(0, Math.min(255, Math.round(p[0] || 0))),
          Math.max(0, Math.min(255, Math.round(p[1] || 0))),
          Math.max(0, Math.min(255, Math.round(p[2] || 0))),
          p.length > 3 ? Math.max(0, Math.min(255, Math.round(p[3] * 255))) : 255,
        ];
      }
    }
    return [out[0], out[1], out[2], Math.round(out[3] * aScale)];
  }

  const EMPTY_U8 = new Uint8Array(0);
  const _core = {};
  function _ensureCore(chunk, key) {
    if (!_core[key] && typeof globalThis.__singularityLoadExtra === 'function') {
      globalThis.__singularityLoadExtra(chunk);
    }
    return _core[key];
  }
  function _lazyNs(chunk, key) {
    let cached = null;
    return new Proxy({}, {
      get(_t, prop) { return (cached || (cached = _ensureCore(chunk, key)))[prop]; },
    });
  }
  function DisplayListBuilder() { return new (_ensureCore('spdl', 'DisplayListBuilder'))(); }
  function PixelSurfaceFrame(w, h, dx, dy, dw, dh, fc) {
    return new (_ensureCore('spsf', 'PixelSurfaceFrame'))(w, h, dx, dy, dw, dh, fc);
  }
  const SpsfEncoder = PixelSurfaceFrame;
  function h() { return _ensureCore('hud_ext', 'h').apply(null, arguments); }
  function createSignal(initial) { return _ensureCore('hud_ext', 'createSignal')(initial); }
  const ScenePatch = _lazyNs('hud_ext', 'ScenePatch');
  const HostReq = _lazyNs('host_req', 'HostReq');
  const BoardOp = _lazyNs('board_op', 'BoardOp');
  const Fragment = Symbol('Fragment');
  const FILL_STYLE = { width: { kind: 'fill' }, height: { kind: 'fill' } };
  function defaultTheme(tc) {
    return {
      panelBg: (tc && tc.panel_bg) || [26, 26, 30, 255],
      surfaceBg: (tc && tc.panel_surface) || [36, 36, 42, 255],
      surfaceAltBg: [31, 31, 36, 255],
      hoverTint: (tc && tc.hover_bg) || [255, 255, 255, 22],
      border: (tc && tc.panel_border) || [62, 62, 72, 255],
      textPrimary: (tc && tc.text_primary) || [240, 240, 246, 255],
      textMuted: (tc && tc.text_muted) || [152, 152, 166, 255],
      accent: (tc && tc.accent) || [127, 86, 217, 255],
      selectionBg: (tc && tc.selection_bg) || [127, 86, 217, 80],
    };
  }

  class ByteWriter {
    constructor(initialCap) {
      this.cap = initialCap || 256;
      this.buf = new ArrayBuffer(this.cap);
      this.u8a = new Uint8Array(this.buf);
      this.dv = new DataView(this.buf);
      this.len = 0;
    }
    get total() { return this.len; }
    ensure(extra) { if (this.len + extra > this.cap) this._grow(extra); }
    _grow(extra) {
      const need = this.len + extra;
      let nextCap = this.cap;
      while (nextCap < need) nextCap *= 2;
      const nextBuf = new ArrayBuffer(nextCap);
      const nextU8a = new Uint8Array(nextBuf);
      nextU8a.set(this.u8a.subarray(0, this.len), 0);
      this.cap = nextCap;
      this.buf = nextBuf;
      this.u8a = nextU8a;
      this.dv = new DataView(nextBuf);
    }
    push(bytes) { const n = bytes.length; if (this.len + n > this.cap) this._grow(n); this.u8a.set(bytes, this.len); this.len += n; }
    u8(v) { if (this.len + 1 > this.cap) this._grow(1); this.u8a[this.len++] = v & 255; }
    u16(v) { if (this.len + 2 > this.cap) this._grow(2); this.dv.setUint16(this.len, v & 0xffff, true); this.len += 2; }
    u32(v) { if (this.len + 4 > this.cap) this._grow(4); this.dv.setUint32(this.len, v >>> 0, true); this.len += 4; }
    u64(v) {
      const n = BigInt(v);
      this.u32(Number(n & 0xffffffffn));
      this.u32(Number((n >> 32n) & 0xffffffffn));
    }
    f32(v) {
      if (this.len + 4 > this.cap) this._grow(4);
      const n = +v;
      this.dv.setFloat32(this.len, n - n === 0 ? n : 0, true);
      this.len += 4;
    }
    rect(r) {
      if (this.len + 16 > this.cap) this._grow(16);
      const dv = this.dv; let o = this.len;
      let n = +r[0]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
      n = +r[1]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
      n = +r[2]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
      n = +r[3]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
      this.len = o;
    }
    color(c) {
      if (this.len + 8 > this.cap) this._grow(8);
      const u = this.u8a; const v = c.v; let o = this.len;
      u[o] = c.tag; u[o + 1] = v[0]; u[o + 2] = v[1]; u[o + 3] = v[2];
      u[o + 4] = v[3]; u[o + 5] = 0; u[o + 6] = 0; u[o + 7] = 0;
      this.len = o + 8;
    }
    toUint8Array() { return this.u8a.slice(0, this.len); }
    toSubarray() { return this.u8a.subarray(0, this.len); }
  }

  globalThis.__singularitySdkInternal = {
    _core, ByteWriter, EMPTY_U8, log, encodeUtf8, fnv1a64Pair, parseCssColor, cursorWire,
    BorderStyle, MaskKind, CursorKind, SurfaceFlags, ShdlTextFlags,
    FILL_STYLE, defaultTheme, Fragment, HostReq,
  };

  // @lazy-start spdl
  {
  class DisplayListBuilder {
    constructor() {
      this._imp = null; this._prims = new ByteWriter(); this._hits = new ByteWriter();
      this._str = new ByteWriter(); this._primCount = 0; this._hitCount = 0;
    }
    imposter(rect, cornerRadius, borderWidth, borderStyle, hasShadow, fill, border, lodMinPx) {
      const w = new ByteWriter();
      w.rect(rect); w.f32(cornerRadius); w.f32(borderWidth);
      w.u8(borderStyle); w.u8(hasShadow ? 1 : 0); w.u16(0);
      w.color(fill); w.color(border); w.f32(lodMinPx === undefined ? 32 : lodMinPx);
      this._imp = w.toUint8Array(); return this;
    }
    card(rect, cornerRadius, borderWidth, fill, border, hasShadow, borderStyle, lodMinPx) {
      this._primCount++;
      this._prims.u8(0x01); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(0);
      this._prims.rect(rect); this._prims.f32(cornerRadius); this._prims.f32(borderWidth);
      this._prims.u8(borderStyle === undefined ? BorderStyle.Solid : borderStyle);
      this._prims.u8(hasShadow ? 1 : 0); this._prims.u16(0);
      this._prims.color(fill); this._prims.color(border); return this;
    }
    shape(shapeId, rect, rotation, strokeWidth, fill, stroke, assetRef, lodMinPx) {
      const hasAsset = assetRef ? 1 : 0;
      const pair = hasAsset ? this._intern(assetRef) : [0, 0];
      this._primCount++;
      this._prims.u8(0x02); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(0);
      this._prims.u16(shapeId); this._prims.u16(hasAsset);
      this._prims.rect(rect); this._prims.f32(rotation ?? 0); this._prims.f32(strokeWidth ?? 0);
      this._prims.color(fill); this._prims.color(stroke);
      this._prims.u32(pair[0]); this._prims.u32(pair[1]); return this;
    }
    text(rect, fontSize, align, weight, color, value, lodMinPx, flags) {
      const pair = this._intern(value);
      this._primCount++;
      this._prims.u8(0x03); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(flags ?? 0);
      this._prims.rect(rect); this._prims.f32(fontSize);
      this._prims.u8(align); this._prims.u8(0); this._prims.u16(weight);
      this._prims.color(color); this._prims.u32(pair[0]); this._prims.u32(pair[1]); return this;
    }
    media(rect, assetRef, cornerRadius, maskKind, opacity, lodMinPx) {
      const pair = this._intern(assetRef || '');
      this._primCount++;
      this._prims.u8(0x04); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(0);
      this._prims.rect(rect); this._prims.u32(pair[0]); this._prims.u32(pair[1]);
      this._prims.f32(cornerRadius ?? 0); this._prims.u8(maskKind === undefined ? MaskKind.None : maskKind);
      this._prims.u8(0); this._prims.u8(0); this._prims.u8(0);
      this._prims.f32(opacity === undefined ? 1 : Math.max(0, Math.min(1, opacity))); return this;
    }
    stroke(points, width, color, lodMinPx) {
      const pts = Array.isArray(points) ? points.slice(0, 1024) : [];
      this._primCount++;
      this._prims.u8(0x05); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(0);
      this._prims.u16(pts.length); this._prims.u16(0);
      this._prims.f32(width ?? 1); this._prims.color(color);
      for (let i = 0; i < pts.length; i++) { this._prims.f32(pts[i][0]); this._prims.f32(pts[i][1]); }
      return this;
    }
    surface(rect, kind, handle, lodMinPx, radiusPx) {
      const flags = radiusPx === undefined ? 0 : (SurfaceFlags.ExplicitRadius | (radiusPx & 0xff));
      this._primCount++;
      this._prims.u8(0x06); this._prims.u8(lodMinPx === undefined ? 0 : lodMinPx); this._prims.u16(flags);
      this._prims.rect(rect); this._prims.u8(kind);
      this._prims.u8(0); this._prims.u8(0); this._prims.u8(0); this._prims.u64(handle); return this;
    }
    hitRegion(regionId, rect, cursor, hoverAlpha, tooltip, flags) {
      const pair = tooltip ? this._intern(tooltip) : [0, 0];
      this._hitCount++;
      this._hits.u32(regionId); this._hits.rect(rect);
      this._hits.u8(cursor === undefined ? CursorKind.Pointer : cursor);
      this._hits.u8(hoverAlpha === undefined ? 24 : hoverAlpha);
      this._hits.u16(flags ?? 0); this._hits.u32(pair[0]); this._hits.u32(pair[1]); return this;
    }
    _intern(str) {
      const bytes = encodeUtf8(str);
      const off = this._str.total; this._str.push(bytes); return [off, bytes.length];
    }
    finish() {
      const out = new ByteWriter();
      out.u32(0x5350444c); out.u16(1); out.u16(this._primCount); out.u16(this._hitCount);
      out.u16(16); out.u32(0); out.push(this._imp || new Uint8Array(48));
      out.push(this._prims.toSubarray()); out.push(this._hits.toSubarray());
      const sb = this._str.toSubarray(); out.u32(sb.length); out.push(sb);
      return out.toUint8Array();
    }
  }
  _core.DisplayListBuilder = DisplayListBuilder;
  }
  // @lazy-end spdl

  // @lazy-start spsf
  {
  class PixelSurfaceFrame {
    constructor(width, height, dirtyX, dirtyY, dirtyW, dirtyH, fullClear) {
      const MAX_DIM = 2048;
      this.width = Math.min(MAX_DIM, width >>> 0);
      this.height = Math.min(MAX_DIM, height >>> 0);
      this.dirtyX = Math.min(this.width, (dirtyX === undefined ? 0 : dirtyX) >>> 0);
      this.dirtyY = Math.min(this.height, (dirtyY === undefined ? 0 : dirtyY) >>> 0);
      this.dirtyW = Math.min(this.width - this.dirtyX, (dirtyW === undefined ? this.width : dirtyW) >>> 0);
      this.dirtyH = Math.min(this.height - this.dirtyY, (dirtyH === undefined ? this.height : dirtyH) >>> 0);
      const defaultFull = this.dirtyX === 0 && this.dirtyY === 0 && this.dirtyW === this.width && this.dirtyH === this.height;
      this.fullClear = fullClear === undefined ? defaultFull : Boolean(fullClear);
      this.rgba = new Uint8Array(this.dirtyW * this.dirtyH * 4);
    }
    setPixel(x, y, r, g, b, a) {
      if (x < 0 || y < 0 || x >= this.dirtyW || y >= this.dirtyH) return;
      const o = (y * this.dirtyW + x) * 4;
      this.rgba[o] = r; this.rgba[o + 1] = g; this.rgba[o + 2] = b; this.rgba[o + 3] = a === undefined ? 255 : a;
    }
    fillRect(x, y, w, h, r, g, b, a) {
      const x0 = Math.max(0, x | 0); const y0 = Math.max(0, y | 0);
      const x1 = Math.min(this.dirtyW, (x + w) | 0); const y1 = Math.min(this.dirtyH, (y + h) | 0);
      const al = a === undefined ? 255 : a & 255;
      for (let py = y0; py < y1; py++) {
        for (let px = x0; px < x1; px++) {
          const o = (py * this.dirtyW + px) * 4;
          this.rgba[o] = r & 255; this.rgba[o + 1] = g & 255; this.rgba[o + 2] = b & 255; this.rgba[o + 3] = al;
        }
      }
      return this;
    }
    encode() {
      const w = new ByteWriter(32 + this.rgba.length);
      w.u32(0x53505346); w.u16(1); w.u16(this.fullClear ? 1 : 0);
      w.u32(this.width); w.u32(this.height); w.u32(this.dirtyX); w.u32(this.dirtyY);
      w.u32(this.dirtyW); w.u32(this.dirtyH); w.push(this.rgba);
      return w.toSubarray();
    }
  }
  _core.PixelSurfaceFrame = PixelSurfaceFrame;
  }
  // @lazy-end spsf

  class ShdlBuilder {
    constructor() { this._cmds = new ByteWriter(2048); this._cmds.len = 12; this._count = 0; }
    _pushStr(s) { const b = encodeUtf8(s || ''); this._cmds.u32(b.length); this._cmds.push(b); }
    _pushTex(tex) {
      if (!tex || tex.kind === 'white') { this._cmds.u8(0); return; }
      if (tex.kind === 'dynamic_surface') { this._cmds.u8(1); this._cmds.u32(tex.surface_id >>> 0); return; }
      if (tex.kind === 'shader_output') { this._cmds.u8(2); this._cmds.u32(tex.shader_id >>> 0); return; }
      if (tex.kind === 'package_asset') { this._cmds.u8(3); this._pushStr(tex.path); return; }
      if (tex.kind === 'blob') { this._cmds.u8(4); this._pushStr(tex.blob_ref); return; }
      this._cmds.u8(0);
    }
    _pushStops(stops) {
      const list = Array.isArray(stops) ? stops.slice(0, 16) : [];
      this._cmds.u8(list.length);
      for (let i = 0; i < list.length; i++) {
        const s = list[i]; const c = s.rgba || [255, 255, 255, 255];
        this._cmds.f32(s.offset || 0);
        this._cmds.u8(c[0]); this._cmds.u8(c[1]); this._cmds.u8(c[2]); this._cmds.u8(c[3]);
      }
    }
    _pushPaint(paint) {
      if (!paint || paint.kind === 'solid') {
        const c = (paint && paint.rgba) || [255, 255, 255, 255];
        this._cmds.u8(0); this._cmds.u8(c[0]); this._cmds.u8(c[1]); this._cmds.u8(c[2]); this._cmds.u8(c[3]);
      } else if (paint.kind === 'linear_gradient') {
        this._cmds.u8(1); this._cmds.f32(paint.p0[0]); this._cmds.f32(paint.p0[1]);
        this._cmds.f32(paint.p1[0]); this._cmds.f32(paint.p1[1]); this._pushStops(paint.stops);
      } else if (paint.kind === 'radial_gradient') {
        this._cmds.u8(2); this._cmds.f32(paint.center[0]); this._cmds.f32(paint.center[1]);
        this._cmds.f32(Math.max(0.001, paint.radius || 1)); this._pushStops(paint.stops);
      } else if (paint.kind === 'conic_gradient') {
        this._cmds.u8(3); this._cmds.f32(paint.center[0]); this._cmds.f32(paint.center[1]);
        this._cmds.f32(paint.start_angle || 0); this._pushStops(paint.stops);
      } else {
        this._cmds.u8(0); this._cmds.u8(255); this._cmds.u8(255); this._cmds.u8(255); this._cmds.u8(255);
      }
    }
    _pushOptStroke(st) {
      if (!st) { this._cmds.u8(0); return; }
      this._cmds.u8(1); this._cmds.f32(st.width === undefined ? 1 : st.width);
      this._pushPaint(st.paint);
      const cap = st.cap === 'round' ? 1 : st.cap === 'square' ? 2 : 0;
      const join = st.join === 'round' ? 1 : st.join === 'bevel' ? 2 : 0;
      this._cmds.u8(cap); this._cmds.u8(join);
      const dash = Array.isArray(st.dash) ? st.dash.slice(0, 32) : [];
      this._cmds.u8(dash.length);
      for (let i = 0; i < dash.length; i++) this._cmds.f32(dash[i]);
    }
    pushTransform(m) {
      this._cmds.u8(0x06); for (let i = 0; i < 6; i++) this._cmds.f32(m[i] || 0);
      this._count++; return this;
    }
    popTransform() { this._cmds.u8(0x07); this._count++; return this; }
    pushClipRect(rect) { this._cmds.u8(0x08); this._cmds.rect(rect); this._count++; return this; }
    pushClipRounded(rect, radius) {
      this._cmds.u8(0x09); this._cmds.rect(rect); this._cmds.f32(Math.max(0, radius || 0));
      this._count++; return this;
    }
    popClip() { this._cmds.u8(0x0A); this._count++; return this; }
    clippedMesh(clipRect, texture, vertices, indices) {
      this._cmds.u8(0x01); this._cmds.rect(clipRect); this._pushTex(texture);
      if (vertices && vertices.positions && vertices.colors) {
        const count = (vertices.positions.length / 2) | 0;
        this._cmds.u32(count); this._cmds.u32(indices.length);
        const uvs = vertices.uvs || [];
        for (let i = 0; i < count; i++) {
          this._cmds.f32(vertices.positions[i * 2]); this._cmds.f32(vertices.positions[i * 2 + 1]);
          this._cmds.f32(uvs[i * 2] || 0); this._cmds.f32(uvs[i * 2 + 1] || 0);
          this._cmds.u8(vertices.colors[i * 4] || 0); this._cmds.u8(vertices.colors[i * 4 + 1] || 0);
          this._cmds.u8(vertices.colors[i * 4 + 2] || 0); this._cmds.u8(vertices.colors[i * 4 + 3] || 0);
        }
      } else {
        this._cmds.u32(vertices.length); this._cmds.u32(indices.length);
        for (let i = 0; i < vertices.length; i++) {
          const v = vertices[i];
          this._cmds.f32(v.pos[0]); this._cmds.f32(v.pos[1]);
          this._cmds.f32(v.uv[0]); this._cmds.f32(v.uv[1]);
          this._cmds.u8(v.rgba[0]); this._cmds.u8(v.rgba[1]); this._cmds.u8(v.rgba[2]); this._cmds.u8(v.rgba[3]);
        }
      }
      for (let i = 0; i < indices.length; i++) this._cmds.u32(indices[i] >>> 0);
      this._count++; return this;
    }
    vectorPath(spec) {
      const cmds = Array.isArray(spec.commands) ? spec.commands : [];
      const w = this._cmds;
      w.u8(0x02);
      if (spec.content_hash !== undefined) {
        const ch = spec.content_hash;
        if (typeof ch === 'number') {
          w.u32(ch >>> 0);
          w.u32(Math.floor(ch / 4294967296) >>> 0);
        } else {
          w.u64(ch);
        }
      } else if (typeof globalThis.__singularityHashStr === 'function') {
        w.push(globalThis.__singularityHashStr(JSON.stringify(cmds)));
      } else {
        const pair = fnv1a64Pair(encodeUtf8(JSON.stringify(cmds)));
        w.u32(pair[0]); w.u32(pair[1]);
      }
      w.u8(spec.fill_rule === 'even_odd' ? 1 : 0);
      if (spec.fill) { w.u8(1); this._pushPaint(spec.fill); } else w.u8(0);
      this._pushOptStroke(spec.stroke || null);
      const count = Math.min(cmds.length, 1024);
      w.ensure(2 + count * 25);
      const dv = w.dv; const u = w.u8a; let o = w.len;
      dv.setUint16(o, count, true); o += 2;
      for (let i = 0; i < count; i++) {
        const c = cmds[i]; const op = c.op;
        if (op === 'move_to') {
          u[o++] = 0;
          dv.setFloat32(o, c.p[0], true); o += 4;
          dv.setFloat32(o, c.p[1], true); o += 4;
        } else if (op === 'line_to') {
          u[o++] = 1;
          dv.setFloat32(o, c.p[0], true); o += 4;
          dv.setFloat32(o, c.p[1], true); o += 4;
        } else if (op === 'quad_to') {
          u[o++] = 2;
          dv.setFloat32(o, c.ctrl[0], true); o += 4;
          dv.setFloat32(o, c.ctrl[1], true); o += 4;
          dv.setFloat32(o, c.to[0], true); o += 4;
          dv.setFloat32(o, c.to[1], true); o += 4;
        } else if (op === 'cubic_to') {
          u[o++] = 3;
          dv.setFloat32(o, c.ctrl1[0], true); o += 4;
          dv.setFloat32(o, c.ctrl1[1], true); o += 4;
          dv.setFloat32(o, c.ctrl2[0], true); o += 4;
          dv.setFloat32(o, c.ctrl2[1], true); o += 4;
          dv.setFloat32(o, c.to[0], true); o += 4;
          dv.setFloat32(o, c.to[1], true); o += 4;
        } else if (op === 'arc_to') {
          u[o++] = 4;
          const rad = +c.radius;
          dv.setFloat32(o, c.center[0], true); o += 4;
          dv.setFloat32(o, c.center[1], true); o += 4;
          dv.setFloat32(o, rad > 0.001 ? rad : 0.001, true); o += 4;
          dv.setFloat32(o, +c.start_angle || 0, true); o += 4;
          dv.setFloat32(o, +c.end_angle || 0, true); o += 4;
        } else { u[o++] = 5; }
      }
      w.len = o;
      this._count++; return this;
    }
    batchQuads(texture, quads) {
      const w = this._cmds; const qlen = quads.length;
      w.u8(0x03); this._pushTex(texture);
      w.ensure(4 + qlen * 40);
      const dv = w.dv; const u = w.u8a; let o = w.len;
      dv.setUint32(o, qlen, true); o += 4;
      for (let i = 0; i < qlen; i++) {
        const q = quads[i]; const r = q.rect; const uv = q.uv_rect; const c = q.rgba;
        let n = +r[0]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
        n = +r[1]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
        n = +r[2]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
        n = +r[3]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
        if (uv) {
          n = +uv[0]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
          n = +uv[1]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
          n = +uv[2]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
          n = +uv[3]; dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
        } else {
          dv.setFloat32(o, 0, true); o += 4; dv.setFloat32(o, 0, true); o += 4;
          dv.setFloat32(o, 1, true); o += 4; dv.setFloat32(o, 1, true); o += 4;
        }
        if (c) { u[o] = c[0]; u[o + 1] = c[1]; u[o + 2] = c[2]; u[o + 3] = c[3]; }
        else { u[o] = 255; u[o + 1] = 255; u[o + 2] = 255; u[o + 3] = 255; }
        o += 4;
        n = +(q.radius || 0); dv.setFloat32(o, n - n === 0 ? n : 0, true); o += 4;
      }
      w.len = o;
      this._count++; return this;
    }
    batchLines(lines) {
      const w = this._cmds; const llen = lines.length;
      w.ensure(5 + llen * 24);
      const dv = w.dv; const u = w.u8a; let o = w.len;
      u[o++] = 0x04; dv.setUint32(o, llen, true); o += 4;
      for (let i = 0; i < llen; i++) {
        const l = lines[i]; const c = l.rgba;
        dv.setFloat32(o, +l.p0[0], true); o += 4; dv.setFloat32(o, +l.p0[1], true); o += 4;
        dv.setFloat32(o, +l.p1[0], true); o += 4; dv.setFloat32(o, +l.p1[1], true); o += 4;
        if (c) { u[o] = c[0]; u[o + 1] = c[1]; u[o + 2] = c[2]; u[o + 3] = c[3]; }
        else { u[o] = 255; u[o + 1] = 255; u[o + 2] = 255; u[o + 3] = 255; }
        o += 4;
        dv.setFloat32(o, +(l.width || 1), true); o += 4;
      }
      w.len = o;
      this._count++; return this;
    }
    shapedTextRun(spec) {
      const w = this._cmds;
      const tb = spec.text ? encodeUtf8(spec.text) : EMPTY_U8;
      const fb = spec.font_asset ? encodeUtf8(spec.font_asset) : EMPTY_U8;
      const pos = spec.pos;
      const rawSz = spec.font_size || 13;
      const size = rawSz < 6 ? 6 : (rawSz > 192 ? 192 : rawSz);
      const align = spec.align === 'center' || spec.align === 1 ? 1 : (spec.align === 'right' || spec.align === 2 ? 2 : 0);
      const color = spec.color;
      w.ensure(33 + tb.length + fb.length);
      const dv = w.dv; const u = w.u8a; let o = w.len;
      u[o++] = 0x05;
      dv.setFloat32(o, pos ? +pos[0] : 0, true); o += 4;
      dv.setFloat32(o, pos ? +pos[1] : 0, true); o += 4;
      dv.setFloat32(o, size, true); o += 4;
      dv.setUint16(o, spec.weight || 400, true); o += 2;
      u[o++] = spec.flags || 0; u[o++] = align;
      if (color) { u[o] = color[0]; u[o + 1] = color[1]; u[o + 2] = color[2]; u[o + 3] = color[3]; }
      else { u[o] = 240; u[o + 1] = 240; u[o + 2] = 245; u[o + 3] = 255; }
      o += 4;
      dv.setFloat32(o, spec.max_width && spec.max_width > 0 ? +spec.max_width : 0, true); o += 4;
      dv.setUint32(o, tb.length, true); o += 4;
      if (tb.length) { u.set(tb, o); o += tb.length; }
      dv.setUint32(o, fb.length, true); o += 4;
      if (fb.length) { u.set(fb, o); o += fb.length; }
      w.len = o;
      this._count++; return this;
    }
    finish() {
      const dv = this._cmds.dv;
      dv.setUint32(0, 0x5348444c, true);
      dv.setUint16(4, 1, true);
      dv.setUint16(6, 0, true);
      dv.setUint32(8, this._count, true);
      return this._cmds.u8a.subarray(0, this._cmds.len);
    }
  }

  function encodeShfeFrame(outcomeObj, surfaces, spsfSurfaces) {
    const jsonBytes = encodeUtf8(JSON.stringify(outcomeObj || {}));
    const list = surfaces || []; const spsfList = spsfSurfaces || [];
    const out = new ByteWriter(16 + jsonBytes.length + 64);
    out.u32(0x53484645); out.u16(1); out.u16(list.length); out.u32(jsonBytes.length);
    out.u16(spsfList.length); out.u16(0); out.push(jsonBytes);
    for (let i = 0; i < list.length; i++) {
      out.u32(list[i][0] >>> 0); out.u32(list[i][1].length); out.push(list[i][1]);
    }
    for (let i = 0; i < spsfList.length; i++) {
      out.u32(spsfList[i][0] >>> 0); out.u32(spsfList[i][1].length); out.push(spsfList[i][1]);
    }
    return out.toSubarray();
  }
  const ShdlEncoder = ShdlBuilder;
  globalThis.__singularitySdkInternal.ShdlEncoder = ShdlEncoder;

  function _ensureCanvas() {
    if (!globalThis.__singularityCanvas2D) {
      if (typeof globalThis.__singularityLoadExtra === 'function') globalThis.__singularityLoadExtra('canvas2d');
      else if (typeof require === 'function') require('./singularity-plugin-canvas2d.js');
    }
    return globalThis.__singularityCanvas2D;
  }
  function CanvasGradient(spec) { return new (_ensureCanvas().CanvasGradient)(spec); }
  function HudCanvas2D(w, h, opts) { return new (_ensureCanvas().HudCanvas2D)(w, h, opts); }

  const Hud = Object.freeze({
    scene: (panelId, title, root, opts) => Object.assign({ panel_id: panelId, title, root }, opts || {}),
    layer: (id, kind, children, style) =>
      Object.assign({ id, kind }, style ? { style } : {}, children && children.length ? { children } : {}),
    flexBox: (id, opts, children, style) => Hud.layer(id, Object.assign({ type: 'flex_box' }, opts || {}), children, style),
    stackBox: (id, children, style) => Hud.layer(id, { type: 'stack_box' }, children, style),
    scrollViewport: (id, opts, children, style) => Hud.layer(id, Object.assign({ type: 'scroll_viewport' }, opts || {}), children, style),
    cameraViewport: (id, opts, children, style) => Hud.layer(id, Object.assign({ type: 'camera_viewport' }, opts || {}), children, style),
    drawSurface: (id, surfaceId, payload, hitRegions, style) =>
      Hud.layer(id, { type: 'draw_surface', surface_id: surfaceId, payload, hit_regions: hitRegions || [] }, [], style),
    rawTextField: (id, spec, style) => Hud.layer(id, Object.assign({ type: 'raw_text_field' }, spec || {}), [], style),
    floatingLayer: (layerId, anchor, width, height, root, opts) =>
      Object.assign({ layer_id: layerId, anchor, width, height, placement: 'bottom_start', offset: [0, 0], auto_flip: true, transparent: false, backdrop: { kind: 'click_outside_dismiss' }, focus_policy: 'passive', root }, opts || {}),
    hitRegion: (regionId, shape, opts) =>
      Object.assign({ region_id: regionId, shape, role: { kind: 'interactive' }, cursor: cursorWire((opts && opts.cursor) || 0) }, opts || {}, opts && opts.cursor !== undefined ? { cursor: cursorWire(opts.cursor) } : {}),
  });
  globalThis.__singularitySdkInternal.Hud = Hud;

  // @lazy-start hud_ext
  {
  const ScenePatch = Object.freeze({
    patch: (panelId, ops) => ({ panel_id: panelId, ops }),
    setTitle: (title) => ({ op: 'set_title', title }),
    setPillBadge: (pillBadge, pillBadgeTone) =>
      Object.assign({ op: 'set_pill_badge', pill_badge: pillBadge }, pillBadgeTone ? { pill_badge_tone: pillBadgeTone } : {}),
    setWindowStyle: (windowStyle) => ({ op: 'set_window_style', window_style: windowStyle }),
    setHeaderActions: (headerActions) => ({ op: 'set_header_actions', header_actions: headerActions }),
    replaceLayer: (layer) => ({ op: 'replace_layer', layer }),
    insertLayer: (parentId, index, layer) => ({ op: 'insert_layer', parent_id: parentId, index, layer }),
    removeLayer: (layerId) => ({ op: 'remove_layer', layer_id: layerId }),
    setLayerTransform: (layerId, transform) => ({ op: 'set_layer_transform', layer_id: layerId, transform }),
    setLayerStyle: (layerId, style) => ({ op: 'set_layer_style', layer_id: layerId, style }),
    setHitRegions: (layerId, hitRegions) => ({ op: 'set_hit_regions', layer_id: layerId, hit_regions: hitRegions }),
    setViewportScroll: (layerId, offset) => ({ op: 'set_viewport_scroll', layer_id: layerId, offset }),
    setViewportCamera: (layerId, offset, zoom) => ({ op: 'set_viewport_camera', layer_id: layerId, offset, zoom }),
    upsertFloatingLayer: (layer) => ({ op: 'upsert_floating_layer', layer }),
    removeFloatingLayer: (layerId) => ({ op: 'remove_floating_layer', layer_id: layerId }),
    invalidateDrawSurface: (surfaceId, revision) => ({ op: 'invalidate_draw_surface', surface_id: surfaceId, revision }),
    setShaderUniforms: (update) => Object.assign({ op: 'set_shader_uniforms' }, update || {}),
    setTextSelection: (layerId, start, end) => ({ op: 'set_text_selection', layer_id: layerId >>> 0, start: start >>> 0, end: end >>> 0 }),
    setRawTextValue: (layerId, value) => ({ op: 'set_raw_text_value', layer_id: layerId >>> 0, value: String(value) }),
  });

  function h(tag, props) {
    const flat = [];
    for (let i = 2; i < arguments.length; i++) {
      const ch = arguments[i];
      if (Array.isArray(ch)) flat.push.apply(flat, ch);
      else if (ch !== null && ch !== undefined && ch !== false) flat.push(ch);
    }
    if (tag === Fragment) return flat;
    if (typeof tag === 'function') return tag(Object.assign({}, props || {}, { children: flat }));
    const p = props || {};
    const style = p.style;
    const id = p.id || 1;
    if (tag === 'flex' || tag === 'row' || tag === 'column') {
      return Hud.flexBox(id, Object.assign({ direction: tag === 'row' ? 'row' : (p.direction || 'column') }, p.opts || {}), flat, style);
    }
    if (tag === 'stack') return Hud.stackBox(id, flat, style);
    if (tag === 'scroll') return Hud.scrollViewport(id, p.opts || {}, flat, style);
    if (tag === 'camera') return Hud.cameraViewport(id, p.opts || {}, flat, style);
    if (tag === 'surface') return Hud.drawSurface(id, p.surface_id || 1, p.payload, p.hit_regions, style);
    if (tag === 'input') return Hud.rawTextField(id, p.spec || p, style);
    return Hud.layer(id, Object.assign({ type: tag }, p), flat, style);
  }

  function createSignal(initial) {
    let val = initial;
    const subs = [];
    const get = () => val;
    get.set = (next) => { val = typeof next === 'function' ? next(val) : next; for (let i = 0; i < subs.length; i++) subs[i](val); };
    get.subscribe = (fn) => { subs.push(fn); return () => { const idx = subs.indexOf(fn); if (idx >= 0) subs.splice(idx, 1); }; };
    return get;
  }

  _core.ScenePatch = ScenePatch;
  _core.h = h;
  _core.createSignal = createSignal;
  }
  // @lazy-end hud_ext

  // @lazy-start host_req
  {
  const HostReq = Object.freeze({
    readSelection: (reqId) => ({ op: 'read_selection', req_id: reqId }),
    readBoard: (reqId) => ({ op: 'read_board', req_id: reqId }),
    readWorkspace: (reqId, query, boardId) => Object.assign({ op: 'read_workspace', req_id: reqId }, query ? { query } : {}, boardId ? { board_id: boardId } : {}),
    commitBoardOps: (reqId, undoLabel, ops) => ({ op: 'commit_board_ops', req_id: reqId, undo_label: undoLabel, ops }),
    kvGet: (reqId, key) => ({ op: 'kv_get', req_id: reqId, key }),
    kvSet: (key, value, reqId, valueBase64) => Object.assign({ op: 'kv_set', key, value }, reqId !== undefined ? { req_id: reqId } : {}, valueBase64 ? { value_base64: valueBase64 } : {}),
    kvDelete: (key, reqId) => Object.assign({ op: 'kv_delete', key }, reqId !== undefined ? { req_id: reqId } : {}),
    kvList: (reqId, prefix) => Object.assign({ op: 'kv_list', req_id: reqId }, prefix ? { prefix } : {}),
    httpStreamStart: (streamId, method, url, opts) => Object.assign({ op: 'http_stream_start', stream_id: streamId, method, url, headers: [], body: '' }, opts || {}),
    httpStreamCancel: (streamId) => ({ op: 'http_stream_cancel', stream_id: streamId }),
    blobStore: (reqId, bytesBase64, mimeType) => ({ op: 'blob_store', req_id: reqId, bytes_base64: bytesBase64, mime_type: mimeType }),
    blobRead: (reqId, blobRef) => ({ op: 'blob_read', req_id: reqId, blob_ref: blobRef }),
    scheduleTimer: (timerId, delayMs, repeat) => ({ op: 'schedule_timer', timer_id: timerId, delay_ms: delayMs, repeat: Boolean(repeat) }),
    cancelTimer: (timerId) => ({ op: 'cancel_timer', timer_id: timerId }),
    sendPluginMessage: (targetPluginId, channel, payload) => ({ op: 'send_plugin_message', target_plugin_id: targetPluginId, channel, payload }),
    openPluginSettings: (section) => ({ op: 'open_plugin_settings', section: section || 'general' }),
    focusElement: (elementId) => ({ op: 'focus_element', element_id: elementId }),
    clipboardRead: (reqId) => ({ op: 'clipboard_read', req_id: reqId }),
    clipboardWrite: (reqId, text) => ({ op: 'clipboard_write', req_id: reqId, text }),
    fsPickReadFile: (reqId, opts) => Object.assign({ op: 'fs_pick_read_file', req_id: reqId }, opts || {}),
    fsPickSaveFile: (reqId, content, opts) => Object.assign({ op: 'fs_pick_save_file', req_id: reqId, content }, opts || {}),
    cloudFilesList: (reqId, path) => ({ op: 'cloud_files_list', req_id: reqId, path: path || '' }),
    cloudFilesRead: (reqId, path) => ({ op: 'cloud_files_read', req_id: reqId, path }),
    cloudFilesWrite: (reqId, path, content, expectedEtag, contentBase64) => Object.assign({ op: 'cloud_files_write', req_id: reqId, path, content }, expectedEtag ? { expected_etag: expectedEtag } : {}, contentBase64 ? { content_base64: contentBase64 } : {}),
    cloudFilesMkdir: (reqId, path) => ({ op: 'cloud_files_mkdir', req_id: reqId, path }),
    cloudFilesRename: (reqId, fromPath, toPath) => ({ op: 'cloud_files_rename', req_id: reqId, from_path: fromPath, to_path: toPath }),
    cloudFilesTrash: (reqId, path) => ({ op: 'cloud_files_trash', req_id: reqId, path }),
    cloudFilesResolveConflict: (reqId, path, choice) => ({ op: 'cloud_files_resolve_conflict', req_id: reqId, path, choice }),
    cloudFilesSyncNow: (reqId) => ({ op: 'cloud_files_sync_now', req_id: reqId }),
    showNotice: (message, tone) => ({ op: 'show_notice', message, tone: tone || 'info' }),
    openPanel: (panelId) => ({ op: 'open_panel', panel_id: panelId }),
    closePanel: (panelId) => (panelId ? { op: 'close_panel', panel_id: panelId } : { op: 'close_panel' }),
    resizePanel: (width, height, panelId) => Object.assign({ op: 'resize_panel' }, panelId ? { panel_id: panelId } : {}, width !== undefined ? { width } : {}, height !== undefined ? { height } : {}),
    positionPanel: (anchor, panelId) => Object.assign({ op: 'position_panel', anchor }, panelId ? { panel_id: panelId } : {}),
    startWindowDrag: (panelId) => Object.assign({ op: 'start_window_drag' }, panelId ? { panel_id: panelId } : {}),
    startWindowResize: (edge, panelId) => Object.assign({ op: 'start_window_resize', edge }, panelId ? { panel_id: panelId } : {}),
    measureTextBatch: (reqId, items) => ({ op: 'measure_text_batch', req_id: reqId, items }),
    pickColor: (reqId) => ({ op: 'pick_color', req_id: reqId }),
    requestRepaintAfter: (delayMs, panelId) => Object.assign({ op: 'request_repaint_after', delay_ms: delayMs }, panelId ? { panel_id: panelId } : {}),
    subscribeFrameTick: (maxFps, panelId) => Object.assign({ op: 'subscribe_frame_tick', max_fps: maxFps }, panelId ? { panel_id: panelId } : {}),
    playAudio: (voiceId, source, opts) => Object.assign({ op: 'play_audio', voice_id: voiceId, source }, opts || {}),
    setAudioParams: (voiceId, opts) => Object.assign({ op: 'set_audio_params', voice_id: voiceId }, opts || {}),
    stopAudio: (voiceId) => (voiceId !== undefined ? { op: 'stop_audio', voice_id: voiceId } : { op: 'stop_audio' }),
    invalidateHudSurface: (surfaceId, filter, panelId) => Object.assign({ op: 'invalidate_hud_surface', surface_id: surfaceId >>> 0, filter: filter || 'linear' }, panelId ? { panel_id: panelId } : {}),
    registerHudShader: (spec, panelId) => Object.assign({ op: 'register_hud_shader', spec }, panelId ? { panel_id: panelId } : {}),
    unregisterHudShader: (shaderId, panelId) => Object.assign({ op: 'unregister_hud_shader', shader_id: shaderId >>> 0 }, panelId ? { panel_id: panelId } : {}),
    setShaderUniforms: (update, panelId) => Object.assign({ op: 'set_shader_uniforms', update }, panelId ? { panel_id: panelId } : {}),
    setImeState: (state, panelId) => Object.assign({ op: 'set_ime_state' }, state || {}, panelId ? { panel_id: panelId } : {}),
    startHudDrag: (spec, panelId) => Object.assign({ op: 'start_hud_drag' }, spec || {}, panelId ? { panel_id: panelId } : {}),
    cancelHudDrag: () => ({ op: 'cancel_hud_drag' }),
    setTextSelection: (layerId, start, end, panelId) => Object.assign({ op: 'set_text_selection', layer_id: layerId >>> 0, start: start >>> 0, end: end >>> 0 }, panelId ? { panel_id: panelId } : {}),
  });
  _core.HostReq = HostReq;
  }
  // @lazy-end host_req

  // @lazy-start board_op
  {
  const BoardOp = Object.freeze({
    createMindmapTree: (rootTitle, branches) => ({ kind: 'create_mindmap_tree', root_title: rootTitle, branches }),
    createStickyNote: (text, offsetX, offsetY, opts) => Object.assign({ kind: 'create_sticky_note', text, offset_x: offsetX ?? 0, offset_y: offsetY ?? 0 }, opts || {}),
    createMarkdownNoteCard: (title, markdown, opts) => Object.assign({ kind: 'create_markdown_note_card', title, markdown }, opts || {}),
    createPluginElement: (spec) => Object.assign({ kind: 'create_plugin_element' }, spec),
    createUrlCard: (spec) => Object.assign({ kind: 'create_url_card' }, spec),
    createTextCard: (spec) => Object.assign({ kind: 'create_text_card' }, spec),
    createShapeCard: (spec) => Object.assign({ kind: 'create_shape_card' }, spec),
    createElement: (spec) => Object.assign({ kind: 'create_element' }, spec),
    updateElement: (elementId, patch) => Object.assign({ kind: 'update_element', element_id: elementId }, patch || {}),
    deleteElements: (elementIds) => ({ kind: 'delete_elements', element_ids: elementIds }),
    setSelection: (elementIds) => ({ kind: 'set_selection', element_ids: elementIds }),
    connectCreated: (fromIndex, toIndex, label, opts) => Object.assign({ kind: 'connect_created', from_index: fromIndex, to_index: toIndex }, label ? { label } : {}, opts || {}),
    connectElements: (spec) => Object.assign({ kind: 'connect_elements' }, spec),
    updateConnector: (connectorId, patch) => Object.assign({ kind: 'update_connector', connector_id: connectorId }, patch || {}),
    deleteConnector: (connectorId) => ({ kind: 'delete_connector', connector_id: connectorId }),
    manageLayer: (op) => ({ kind: 'manage_layer', op }),
  });
  _core.BoardOp = BoardOp;
  }
  // @lazy-end board_op

  function _ensureUiChunk(chunk, fn) {
    if (!globalThis.__singularityUiKit || !globalThis.__singularityUiKit[fn]) {
      if (typeof globalThis.__singularityLoadExtra === 'function') globalThis.__singularityLoadExtra(chunk);
      else if (typeof require === 'function') require('./singularity-plugin-ui.js');
    }
    return globalThis.__singularityUiKit[fn];
  }
  const UI = Object.freeze({
    defaultTheme,
    VirtualList: (c) => _ensureUiChunk('ui_list', 'VirtualList')(c),
    DataTable: (c) => _ensureUiChunk('ui_table', 'DataTable')(c),
    SplitDock: (c) => _ensureUiChunk('ui_inputs', 'SplitDock')(c),
    Combobox: (c) => _ensureUiChunk('ui_menus', 'Combobox')(c),
    ContextMenu: (c) => _ensureUiChunk('ui_menus', 'ContextMenu')(c),
    MenuBar: (c) => _ensureUiChunk('ui_menus', 'MenuBar')(c),
    RadialPieMenu: (c) => _ensureUiChunk('ui_menus', 'RadialPieMenu')(c),
    CodeEditor: (c) => _ensureUiChunk('ui_inputs', 'CodeEditor')(c),
    NumberScrubber: (c) => _ensureUiChunk('ui_inputs', 'NumberScrubber')(c),
    ColorWheel: (c) => _ensureUiChunk('ui_inputs', 'ColorWheel')(c),
    Modal: (c) => _ensureUiChunk('ui_menus', 'Modal')(c),
  });

  const Kernel = Object.freeze({
    Hud, ScenePatch, ShdlBuilder, ShdlEncoder, SpsfEncoder, ShdlTextFlags, CursorKind, encodeShfeFrame, HostReq,
  });

  function definePlugin(handlers) {
    globalThis.__singularityPlugin = handlers || {};
    return globalThis.__singularityPlugin;
  }

  globalThis.SingularitySDK = {
    ThemeToken, BorderStyle, MaskKind, TextAlign, CursorKind, SurfaceKind,
    HitRegionFlags, TextFlags, ShdlTextFlags, SurfaceFlags, LogLevel,
    log, rgba, themeColor, DisplayListBuilder, PixelSurfaceFrame, SpsfEncoder,
    ShdlBuilder, ShdlEncoder, HudCanvas2D, CanvasGradient, encodeShfeFrame,
    Kernel, Hud, ScenePatch, HostReq, BoardOp, h, Fragment, createSignal, UI, definePlugin,
  };
  globalThis.definePlugin = definePlugin;

  globalThis.__singularityDispatch = function (kind, a, b, c, d, e) {
    const p = globalThis.__singularityPlugin || {};
    if (kind === 'render_element') return p.renderElement ? p.renderElement(a, JSON.parse(b || '{}'), c, d) : new Uint8Array(0);
    if (kind === 'element_event') return JSON.stringify(p.onElementEvent ? p.onElementEvent(a, JSON.parse(b || '{}'), JSON.parse(c || '{}')) : { handled: false });
    if (kind === 'panel_event') {
      const res = p.onPanelEvent ? p.onPanelEvent(a, JSON.parse(b || '{}')) : {};
      return res instanceof Uint8Array ? res : JSON.stringify(res);
    }
    if (kind === 'hud_drawlist') return p.onHudDrawListRender ? p.onHudDrawListRender(a, b, c, d, e) : new Uint8Array(0);
    if (kind === 'hud_surface') return p.onHudSurfaceRender ? p.onHudSurfaceRender(a, b, c, d) : new Uint8Array(0);
    if (kind === 'pixel_surface') return p.renderPixelSurface ? p.renderPixelSurface(a, b, JSON.parse(c || '{}'), d, e) : new Uint8Array(0);
    if (kind === 'shader_spec') {
      if (!p.shaderSpec) { log(LogLevel.Warn, 'shader_spec called without shaderSpec handler'); return ''; }
      return JSON.stringify(p.shaderSpec(a, b, JSON.parse(c || '{}')));
    }
    if (kind === 'port_input') return JSON.stringify(p.onPortInput ? p.onPortInput(a, JSON.parse(b || '{}'), JSON.parse(c || '{}')) : { handled: false });
    if (kind === 'tool_event') return JSON.stringify(p.onToolEvent ? p.onToolEvent(a, JSON.parse(b || '{}')) : { handled: false });
    if (kind === 'import_file') return JSON.stringify(p.onImportFile ? p.onImportFile(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'export_board') return JSON.stringify(p.onExportBoard ? p.onExportBoard(JSON.parse(a || '{}')) : { ok: false, error: 'not_implemented' });
    if (kind === 'unfurl_url') return JSON.stringify(p.onUnfurlUrl ? p.onUnfurlUrl(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'mcp_tool') return JSON.stringify(p.onMcpToolCall ? p.onMcpToolCall(JSON.parse(a || '{}')) : { ok: false, error: 'not_implemented' });
    if (kind === 'action_triggered') return JSON.stringify(p.onActionTriggered ? p.onActionTriggered(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'element_changed') return JSON.stringify(p.onElementChanged ? p.onElementChanged(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'selection_changed') return JSON.stringify(p.onSelectionChanged ? p.onSelectionChanged(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'connector_changed') return JSON.stringify(p.onConnectorChanged ? p.onConnectorChanged(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'host_event') return JSON.stringify(p.onHostEvent ? p.onHostEvent(JSON.parse(a || '{}')) : { handled: false, ops: [] });
    if (kind === 'state_migrate') { const st = JSON.parse(d || '{}'); return JSON.stringify(p.onStateMigrate ? p.onStateMigrate(a, b, c, st) : { state: st }); }
    return '';
  };
})();
