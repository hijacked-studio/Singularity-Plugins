// @singularity/plugin-sdk — Zero-dependency script-mode runtime for Singularity's shared QuickJS-in-WASM runner.
(function () {
  'use strict';

  const ThemeToken = Object.freeze({
    CanvasBg: 0,
    ElementBg: 1,
    ElementText: 2,
    UiAccent: 3,
    UiBorder: 4,
    UiIcon: 5,
    ElementHighlight: 6,
    Connector: 7,
  });

  const BorderStyle = Object.freeze({ Solid: 0, Dashed: 1, Dotted: 2 });
  const MaskKind = Object.freeze({ None: 0, Rectangle: 1, Circle: 2 });
  const TextAlign = Object.freeze({ Left: 0, Center: 1, Right: 2 });
  const CursorKind = Object.freeze({
    Default: 0,
    Pointer: 1,
    Text: 2,
    Grab: 3,
    Crosshair: 4,
    NotAllowed: 5,
  });
  const SurfaceKind = Object.freeze({ PixelSurface: 0, WgslShader: 1 });
  const HitRegionFlags = Object.freeze({ Drag: 1, Wheel: 2 });
  const TextFlags = Object.freeze({ VAlignTop: 1, VAlignBottom: 2, Italic: 4 });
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
      else if (level === LogLevel.Info && typeof console.log === 'function') console.log('\x1eINFO:' + s);
      else if (typeof console.log === 'function') console.log(s);
      return;
    }
    if (typeof print === 'function') {
      const pfx = level >= LogLevel.Error ? '\x1eERR:' : level === LogLevel.Warn ? '\x1eWARN:' : level === LogLevel.Info ? '\x1eINFO:' : '';
      print(pfx + s);
    }
  }

  function rgba(r, g, b, a) {
    const alpha = a === undefined ? 255 : a;
    return { tag: 0, v: [r & 255, g & 255, b & 255, alpha & 255] };
  }

  function themeColor(tokenId) {
    return { tag: 1, v: [tokenId & 255, (tokenId >> 8) & 255, 0, 0] };
  }

  class ByteWriter {
    constructor() {
      this.cap = 256;
      this.buf = new ArrayBuffer(this.cap);
      this.u8a = new Uint8Array(this.buf);
      this.dv = new DataView(this.buf);
      this.len = 0;
    }
    get total() {
      return this.len;
    }
    _grow(extra) {
      const need = this.len + extra;
      if (need <= this.cap) return;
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
    push(bytes) {
      this._grow(bytes.length);
      this.u8a.set(bytes, this.len);
      this.len += bytes.length;
    }
    u8(v) {
      this._grow(1);
      this.u8a[this.len++] = v & 255;
    }
    u16(v) {
      this._grow(2);
      this.dv.setUint16(this.len, v & 0xffff, true);
      this.len += 2;
    }
    u32(v) {
      this._grow(4);
      this.dv.setUint32(this.len, v >>> 0, true);
      this.len += 4;
    }
    u64(v) {
      const n = BigInt(v);
      this.u32(Number(n & 0xffffffffn));
      this.u32(Number((n >> 32n) & 0xffffffffn));
    }
    f32(v) {
      this._grow(4);
      this.dv.setFloat32(this.len, Number(v), true);
      this.len += 4;
    }
    rect(r) { this.f32(r[0]); this.f32(r[1]); this.f32(r[2]); this.f32(r[3]); }
    color(c) {
      this.u8(c.tag);
      this.u8(c.v[0]); this.u8(c.v[1]); this.u8(c.v[2]); this.u8(c.v[3]);
      this.u8(0); this.u8(0); this.u8(0);
    }
    toUint8Array() {
      return this.u8a.slice(0, this.len);
    }
  }

  function encodeUtf8(str) {
    if (typeof TextEncoder !== 'undefined') return new TextEncoder().encode(String(str));
    const s = unescape(encodeURIComponent(String(str)));
    const out = new Uint8Array(s.length);
    for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i);
    return out;
  }

  class DisplayListBuilder {
    constructor() {
      this._imp = null;
      this._prims = new ByteWriter();
      this._hits = new ByteWriter();
      this._str = new ByteWriter();
      this._primCount = 0;
      this._hitCount = 0;
    }
    imposter(rect, cornerRadius, borderWidth, borderStyle, hasShadow, fill, border, lodMinPx) {
      const w = new ByteWriter();
      w.rect(rect); w.f32(cornerRadius); w.f32(borderWidth);
      w.u8(borderStyle); w.u8(hasShadow ? 1 : 0); w.u16(0);
      w.color(fill); w.color(border); w.f32(lodMinPx === undefined ? 32 : lodMinPx);
      this._imp = w.toUint8Array();
      return this;
    }
    card(rect, cornerRadius, borderWidth, fill, border, hasShadow, borderStyle, lodMinPx) {
      const style = borderStyle === undefined ? BorderStyle.Solid : borderStyle;
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      this._primCount++;
      this._prims.u8(0x01); this._prims.u8(lod); this._prims.u16(0);
      this._prims.rect(rect); this._prims.f32(cornerRadius); this._prims.f32(borderWidth);
      this._prims.u8(style); this._prims.u8(hasShadow ? 1 : 0); this._prims.u16(0);
      this._prims.color(fill); this._prims.color(border);
      return this;
    }
    shape(shapeId, rect, rotation, strokeWidth, fill, stroke, assetRef, lodMinPx) {
      const hasAsset = assetRef ? 1 : 0;
      const pair = hasAsset ? this._intern(assetRef) : [0, 0];
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      this._primCount++;
      this._prims.u8(0x02); this._prims.u8(lod); this._prims.u16(0);
      this._prims.u16(shapeId); this._prims.u16(hasAsset);
      this._prims.rect(rect); this._prims.f32(rotation ?? 0); this._prims.f32(strokeWidth ?? 0);
      this._prims.color(fill); this._prims.color(stroke);
      this._prims.u32(pair[0]); this._prims.u32(pair[1]);
      return this;
    }
    text(rect, fontSize, align, weight, color, value, lodMinPx, flags) {
      const pair = this._intern(value);
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      this._primCount++;
      this._prims.u8(0x03); this._prims.u8(lod); this._prims.u16(flags ?? 0);
      this._prims.rect(rect); this._prims.f32(fontSize);
      this._prims.u8(align); this._prims.u8(0); this._prims.u16(weight);
      this._prims.color(color); this._prims.u32(pair[0]); this._prims.u32(pair[1]);
      return this;
    }
    media(rect, assetRef, cornerRadius, maskKind, opacity, lodMinPx) {
      const pair = this._intern(assetRef || '');
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      const mask = maskKind === undefined ? MaskKind.None : maskKind;
      const alpha = opacity === undefined ? 1 : Math.max(0, Math.min(1, opacity));
      this._primCount++;
      this._prims.u8(0x04); this._prims.u8(lod); this._prims.u16(0);
      this._prims.rect(rect); this._prims.u32(pair[0]); this._prims.u32(pair[1]);
      this._prims.f32(cornerRadius ?? 0); this._prims.u8(mask);
      this._prims.u8(0); this._prims.u8(0); this._prims.u8(0);
      this._prims.f32(alpha);
      return this;
    }
    stroke(points, width, color, lodMinPx) {
      const pts = Array.isArray(points) ? points.slice(0, 1024) : [];
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      this._primCount++;
      this._prims.u8(0x05); this._prims.u8(lod); this._prims.u16(0);
      this._prims.u16(pts.length); this._prims.u16(0);
      this._prims.f32(width ?? 1); this._prims.color(color);
      for (let i = 0; i < pts.length; i++) {
        this._prims.f32(pts[i][0]);
        this._prims.f32(pts[i][1]);
      }
      return this;
    }
    surface(rect, kind, handle, lodMinPx, radiusPx) {
      const lod = lodMinPx === undefined ? 0 : lodMinPx;
      const flags = radiusPx === undefined ? 0 : (SurfaceFlags.ExplicitRadius | (radiusPx & 0xff));
      this._primCount++;
      this._prims.u8(0x06); this._prims.u8(lod); this._prims.u16(flags);
      this._prims.rect(rect); this._prims.u8(kind);
      this._prims.u8(0); this._prims.u8(0); this._prims.u8(0);
      this._prims.u64(handle);
      return this;
    }
    hitRegion(regionId, rect, cursor, hoverAlpha, tooltip, flags) {
      const pair = tooltip ? this._intern(tooltip) : [0, 0];
      this._hitCount++;
      this._hits.u32(regionId); this._hits.rect(rect);
      this._hits.u8(cursor === undefined ? CursorKind.Pointer : cursor);
      this._hits.u8(hoverAlpha === undefined ? 24 : hoverAlpha);
      this._hits.u16(flags ?? 0);
      this._hits.u32(pair[0]); this._hits.u32(pair[1]);
      return this;
    }
    _intern(str) {
      const bytes = encodeUtf8(str);
      const off = this._str.total;
      this._str.push(bytes);
      return [off, bytes.length];
    }
    finish() {
      const out = new ByteWriter();
      out.u32(0x5350444c);
      out.u16(1);
      out.u16(this._primCount);
      out.u16(this._hitCount);
      out.u16(16);
      out.u32(0);
      out.push(this._imp || new Uint8Array(48));
      out.push(this._prims.toUint8Array());
      out.push(this._hits.toUint8Array());
      const sb = this._str.toUint8Array();
      out.u32(sb.length);
      out.push(sb);
      return out.toUint8Array();
    }
  }

  class PixelSurfaceFrame {
    constructor(width, height, dirtyX, dirtyY, dirtyW, dirtyH, fullClear) {
      const MAX_DIM = 1024;
      this.width = Math.min(MAX_DIM, width >>> 0);
      this.height = Math.min(MAX_DIM, height >>> 0);
      this.dirtyX = Math.min(this.width, (dirtyX === undefined ? 0 : dirtyX) >>> 0);
      this.dirtyY = Math.min(this.height, (dirtyY === undefined ? 0 : dirtyY) >>> 0);
      const rawW = (dirtyW === undefined ? this.width : dirtyW) >>> 0;
      const rawH = (dirtyH === undefined ? this.height : dirtyH) >>> 0;
      this.dirtyW = Math.min(this.width - this.dirtyX, rawW);
      this.dirtyH = Math.min(this.height - this.dirtyY, rawH);
      const defaultFull =
        this.dirtyX === 0 &&
        this.dirtyY === 0 &&
        this.dirtyW === this.width &&
        this.dirtyH === this.height;
      this.fullClear = fullClear === undefined ? defaultFull : Boolean(fullClear);
      this.rgba = new Uint8Array(this.dirtyW * this.dirtyH * 4);
    }
    setPixel(x, y, r, g, b, a) {
      if (x < 0 || y < 0 || x >= this.dirtyW || y >= this.dirtyH) return;
      const o = (y * this.dirtyW + x) * 4;
      this.rgba[o] = r; this.rgba[o + 1] = g; this.rgba[o + 2] = b;
      this.rgba[o + 3] = a === undefined ? 255 : a;
    }
    encode() {
      const w = new ByteWriter();
      w.u32(0x53505346);
      w.u16(1);
      w.u16(this.fullClear ? 1 : 0);
      w.u32(this.width); w.u32(this.height);
      w.u32(this.dirtyX); w.u32(this.dirtyY);
      w.u32(this.dirtyW); w.u32(this.dirtyH);
      w.push(this.rgba);
      return w.toUint8Array();
    }
  }

  const Ui = Object.freeze({
    tree: (panelId, title, root) => ({ panel_id: panelId, title, root }),
    node: (id, kind, children) => (children && children.length ? { id, kind, children } : { id, kind }),
    column: (id, spacing, children) => Ui.node(id, { type: 'column', spacing }, children),
    row: (id, spacing, children, wrap, opts) => Ui.node(id, Object.assign({ type: 'row', spacing, wrap: wrap !== false }, opts || {}), children),
    toolbar: (id, spacing, children) => Ui.node(id, { type: 'toolbar', spacing: spacing ?? 4 }, children),
    flexSpacer: (id) => Ui.node(id, { type: 'flex_spacer' }),
    splitPane: (id, leftWidth, left, right, opts) => Ui.node(id, Object.assign({ type: 'split_pane', left_width: leftWidth }, opts || {}), [left, right]),
    card: (id, variant, children, opts) => Ui.node(id, Object.assign({ type: 'card', variant: variant || 'surface' }, opts || {}), children),
    collapsible: (id, title, expanded, children, badge) => Ui.node(id, badge ? { type: 'collapsible', title, expanded, badge } : { type: 'collapsible', title, expanded }, children),
    scrollArea: (id, children, opts) => Ui.node(id, Object.assign({ type: 'scroll_area' }, opts || {}), children),
    label: (id, text, role, muted, opts) => Ui.node(id, Object.assign({ type: 'label', text, role: role || 'body', muted: Boolean(muted) }, opts || {})),
    button: (id, label, variant, opts) => Ui.node(id, Object.assign({ type: 'button', label, primary: variant === 'primary', variant: variant || 'secondary' }, opts || {})),
    iconButton: (id, icon, tooltip, opts) => Ui.node(id, Object.assign({ type: 'icon_button', icon, tooltip }, opts || {})),
    textInput: (id, value, placeholder, opts) => Ui.node(id, Object.assign({ type: 'text_input', value, placeholder }, opts || {})),
    searchInput: (id, value, placeholder) => Ui.node(id, { type: 'search_input', value, placeholder }),
    checkbox: (id, label, checked) => Ui.node(id, { type: 'checkbox', label, checked: Boolean(checked) }),
    dropdown: (id, options, selectedIndex, minWidth) => Ui.node(id, minWidth ? { type: 'dropdown', options, selected_index: selectedIndex ?? 0, min_width: minWidth } : { type: 'dropdown', options, selected_index: selectedIndex ?? 0 }),
    tabs: (id, items, selectedIndex) => Ui.node(id, { type: 'tabs', items, selected_index: selectedIndex ?? 0 }),
    slider: (id, value, min, max) => Ui.node(id, { type: 'slider', value, min, max }),
    divider: (id) => Ui.node(id, { type: 'divider' }),
    spacer: (id, size) => Ui.node(id, { type: 'spacer', size }),
    badge: (id, text, tone) => Ui.node(id, { type: 'badge', text, tone: tone || 'neutral' }),
    banner: (id, title, body, tone, children) => Ui.node(id, { type: 'banner', title, body: body || '', tone: tone || 'info' }, children),
    emptyState: (id, title, body, icon, children) => Ui.node(id, icon ? { type: 'empty_state', icon, title, body: body || '' } : { type: 'empty_state', title, body: body || '' }, children),
    markdownPreview: (id, markdown) => Ui.node(id, { type: 'markdown_preview', markdown }),
    richTextEditor: (id, docId) => Ui.node(id, { type: 'rich_text_editor', doc_id: docId }),
    treeItem: (id, label, expanded, selected, dragPayload, opts) => Ui.node(id, Object.assign({ type: 'tree_item', label, expanded: Boolean(expanded), selected: Boolean(selected) }, dragPayload ? { drag_payload: dragPayload } : {}, opts || {})),
  });

  const Patch = Object.freeze({
    patch: (panelId, ops) => ({ panel_id: panelId, ops }),
    replaceNode: (node) => ({ op: 'replace_node', node }),
    insertChild: (parent, index, node) => ({ op: 'insert_child', parent, index, node }),
    removeNode: (id) => ({ op: 'remove_node', id }),
    setText: (id, text) => ({ op: 'set_text', id, text }),
    appendText: (id, delta) => ({ op: 'append_text', id, delta }),
    setChecked: (id, checked) => ({ op: 'set_checked', id, checked }),
    setSlider: (id, value) => ({ op: 'set_slider', id, value }),
    setSelected: (id, index) => ({ op: 'set_selected', id, index }),
    setDisabled: (id, disabled) => ({ op: 'set_disabled', id, disabled }),
  });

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
    richTextLoad: (docId, text, decorations) => ({ op: 'rich_text_load', doc_id: docId, text, decorations: decorations || [] }),
    richTextSetDecorations: (docId, revision, decorations, autocomplete) => ({ op: 'rich_text_set_decorations', doc_id: docId, revision, decorations: decorations || [], autocomplete: autocomplete || [] }),
    richTextApplyDelta: (docId, delta) => ({ op: 'rich_text_apply_delta', doc_id: docId, delta }),
    cloudFilesList: (reqId, path) => ({ op: 'cloud_files_list', req_id: reqId, path: path || '' }),
    cloudFilesRead: (reqId, path) => ({ op: 'cloud_files_read', req_id: reqId, path }),
    cloudFilesWrite: (reqId, path, content, expectedEtag, contentBase64) => Object.assign({ op: 'cloud_files_write', req_id: reqId, path, content }, expectedEtag ? { expected_etag: expectedEtag } : {}, contentBase64 ? { content_base64: contentBase64 } : {}),
    cloudFilesMkdir: (reqId, path) => ({ op: 'cloud_files_mkdir', req_id: reqId, path }),
    cloudFilesRename: (reqId, fromPath, toPath) => ({ op: 'cloud_files_rename', req_id: reqId, from_path: fromPath, to_path: toPath }),
    cloudFilesTrash: (reqId, path) => ({ op: 'cloud_files_trash', req_id: reqId, path }),
    cloudFilesResolveConflict: (reqId, path, choice) => ({ op: 'cloud_files_resolve_conflict', req_id: reqId, path, choice }),
    cloudFilesSyncNow: (reqId) => ({ op: 'cloud_files_sync_now', req_id: reqId }),
  });

  const BoardOp = Object.freeze({
    createMindmapTree: (rootTitle, branches) => ({ kind: 'create_mindmap_tree', root_title: rootTitle, branches }),
    createStickyNote: (text, offsetX, offsetY) => ({ kind: 'create_sticky_note', text, offset_x: offsetX ?? 0, offset_y: offsetY ?? 0 }),
    createMarkdownNoteCard: (title, markdown, opts) => Object.assign({ kind: 'create_markdown_note_card', title, markdown }, opts || {}),
    createPluginElement: (spec) => Object.assign({ kind: 'create_plugin_element' }, spec),
    createUrlCard: (spec) => Object.assign({ kind: 'create_url_card' }, spec),
    createTextCard: (spec) => Object.assign({ kind: 'create_text_card' }, spec),
    createShapeCard: (spec) => Object.assign({ kind: 'create_shape_card' }, spec),
    createElement: (spec) => Object.assign({ kind: 'create_element' }, spec),
    updateElement: (elementId, patch) => Object.assign({ kind: 'update_element', element_id: elementId }, patch || {}),
    deleteElements: (elementIds) => ({ kind: 'delete_elements', element_ids: elementIds }),
    setSelection: (elementIds) => ({ kind: 'set_selection', element_ids: elementIds }),
    connectCreated: (fromIndex, toIndex, label) => Object.assign({ kind: 'connect_created', from_index: fromIndex, to_index: toIndex }, label ? { label } : {}),
    connectElements: (spec) => Object.assign({ kind: 'connect_elements' }, spec),
    updateConnector: (connectorId, patch) => Object.assign({ kind: 'update_connector', connector_id: connectorId }, patch || {}),
    deleteConnector: (connectorId) => ({ kind: 'delete_connector', connector_id: connectorId }),
    manageLayer: (op) => ({ kind: 'manage_layer', op }),
  });

  function definePlugin(handlers) {
    globalThis.__singularityPlugin = handlers || {};
    return globalThis.__singularityPlugin;
  }

  globalThis.SingularitySDK = {
    ThemeToken,
    BorderStyle,
    MaskKind,
    TextAlign,
    CursorKind,
    SurfaceKind,
    HitRegionFlags,
    TextFlags,
    SurfaceFlags,
    LogLevel,
    log,
    rgba,
    themeColor,
    DisplayListBuilder,
    PixelSurfaceFrame,
    Ui,
    Patch,
    HostReq,
    BoardOp,
    definePlugin,
  };
  globalThis.definePlugin = definePlugin;

  globalThis.__singularityDispatch = function (kind, a, b, c, d, e) {
    const p = globalThis.__singularityPlugin || {};
    if (kind === 'render_element') {
      const state = JSON.parse(b || '{}');
      return p.renderElement ? p.renderElement(a, state, c, d) : new Uint8Array(0);
    }
    if (kind === 'element_event') {
      const state = JSON.parse(b || '{}');
      const ev = JSON.parse(c || '{}');
      return JSON.stringify(p.onElementEvent ? p.onElementEvent(a, state, ev) : { handled: false });
    }
    if (kind === 'panel_event') {
      const ev = JSON.parse(b || '{}');
      return JSON.stringify(p.onPanelEvent ? p.onPanelEvent(a, ev) : {});
    }
    if (kind === 'pixel_surface') {
      const state = JSON.parse(c || '{}');
      return p.renderPixelSurface ? p.renderPixelSurface(a, b, state, d, e) : new Uint8Array(0);
    }
    if (kind === 'shader_spec') {
      const state = JSON.parse(c || '{}');
      if (!p.shaderSpec) {
        log(LogLevel.Warn, 'shader_spec called without shaderSpec handler');
        return '';
      }
      return JSON.stringify(p.shaderSpec(a, b, state));
    }
    if (kind === 'port_input') {
      const state = JSON.parse(b || '{}');
      const payload = JSON.parse(c || '{}');
      return JSON.stringify(p.onPortInput ? p.onPortInput(a, state, payload) : { handled: false });
    }
    if (kind === 'tool_event') {
      const ev = JSON.parse(b || '{}');
      return JSON.stringify(p.onToolEvent ? p.onToolEvent(a, ev) : { handled: false });
    }
    if (kind === 'import_file') {
      const req = JSON.parse(a || '{}');
      return JSON.stringify(p.onImportFile ? p.onImportFile(req) : { handled: false, ops: [] });
    }
    if (kind === 'export_board') {
      const req = JSON.parse(a || '{}');
      return JSON.stringify(p.onExportBoard ? p.onExportBoard(req) : { ok: false, error: 'not_implemented' });
    }
    if (kind === 'unfurl_url') {
      const req = JSON.parse(a || '{}');
      return JSON.stringify(p.onUnfurlUrl ? p.onUnfurlUrl(req) : { handled: false, ops: [] });
    }
    if (kind === 'mcp_tool') {
      const req = JSON.parse(a || '{}');
      return JSON.stringify(p.onMcpToolCall ? p.onMcpToolCall(req) : { ok: false, error: 'not_implemented' });
    }
    if (kind === 'action_triggered') {
      const req = JSON.parse(a || '{}');
      return JSON.stringify(p.onActionTriggered ? p.onActionTriggered(req) : { handled: false, ops: [] });
    }
    if (kind === 'element_changed') {
      const ev = JSON.parse(a || '{}');
      return JSON.stringify(p.onElementChanged ? p.onElementChanged(ev) : { handled: false, ops: [] });
    }
    if (kind === 'selection_changed') {
      const ev = JSON.parse(a || '{}');
      return JSON.stringify(p.onSelectionChanged ? p.onSelectionChanged(ev) : { handled: false, ops: [] });
    }
    if (kind === 'connector_changed') {
      const ev = JSON.parse(a || '{}');
      return JSON.stringify(p.onConnectorChanged ? p.onConnectorChanged(ev) : { handled: false, ops: [] });
    }
    if (kind === 'host_event') {
      const ev = JSON.parse(a || '{}');
      return JSON.stringify(p.onHostEvent ? p.onHostEvent(ev) : { handled: false, ops: [] });
    }
    if (kind === 'state_migrate') {
      const state = JSON.parse(d || '{}');
      return JSON.stringify(p.onStateMigrate ? p.onStateMigrate(a, b, c, state) : { state });
    }
    return '';
  };
})();
