export type Rect = [number, number, number, number];
export type PluginIdValue = number | string;

export declare const ThemeToken: {
  readonly CanvasBg: 0;
  readonly ElementBg: 1;
  readonly ElementText: 2;
  readonly UiAccent: 3;
  readonly UiBorder: 4;
  readonly UiIcon: 5;
  readonly ElementHighlight: 6;
  readonly Connector: 7;
};
export type ThemeToken = (typeof ThemeToken)[keyof typeof ThemeToken];

export declare const BorderStyle: { readonly Solid: 0; readonly Dashed: 1; readonly Dotted: 2 };
export type BorderStyle = (typeof BorderStyle)[keyof typeof BorderStyle];

export declare const MaskKind: { readonly None: 0; readonly Rectangle: 1; readonly Circle: 2 };
export type MaskKind = (typeof MaskKind)[keyof typeof MaskKind];

export declare const TextAlign: { readonly Left: 0; readonly Center: 1; readonly Right: 2 };
export type TextAlign = (typeof TextAlign)[keyof typeof TextAlign];

export declare const CursorKind: {
  readonly Default: 0;
  readonly Pointer: 1;
  readonly Text: 2;
  readonly Grab: 3;
  readonly Crosshair: 4;
  readonly NotAllowed: 5;
};
export type CursorKind = (typeof CursorKind)[keyof typeof CursorKind];

export declare const SurfaceKind: { readonly PixelSurface: 0; readonly WgslShader: 1 };
export type SurfaceKind = (typeof SurfaceKind)[keyof typeof SurfaceKind];

export declare const HitRegionFlags: { readonly Drag: 1; readonly Wheel: 2 };
export declare const TextFlags: { readonly VAlignTop: 1; readonly VAlignBottom: 2; readonly Italic: 4 };
export declare const SurfaceFlags: { readonly ExplicitRadius: 256 };
export declare const LogLevel: { readonly Debug: 0; readonly Info: 1; readonly Warn: 2; readonly Error: 3 };
export type LogLevel = (typeof LogLevel)[keyof typeof LogLevel];

export declare function log(level: LogLevel, msg: unknown): void;

export interface ColorSpec {
  readonly tag: 0 | 1;
  readonly v: readonly [number, number, number, number];
}

export declare function rgba(r: number, g: number, b: number, a?: number): ColorSpec;
export declare function themeColor(tokenId: ThemeToken): ColorSpec;

export declare class DisplayListBuilder {
  imposter(rect: Rect, cornerRadius: number, borderWidth: number, borderStyle: BorderStyle, hasShadow: boolean, fill: ColorSpec, border: ColorSpec, lodMinPx?: number): this;
  card(rect: Rect, cornerRadius: number, borderWidth: number, fill: ColorSpec, border: ColorSpec, hasShadow?: boolean, borderStyle?: BorderStyle, lodMinPx?: number): this;
  shape(shapeId: number, rect: Rect, rotation: number, strokeWidth: number, fill: ColorSpec, stroke: ColorSpec, assetRef?: string | null, lodMinPx?: number): this;
  text(rect: Rect, fontSize: number, align: TextAlign, weight: number, color: ColorSpec, value: string, lodMinPx?: number, flags?: number): this;
  media(rect: Rect, assetRef: string, cornerRadius: number, maskKind?: MaskKind, opacity?: number, lodMinPx?: number): this;
  stroke(points: readonly (readonly [number, number])[], width: number, color: ColorSpec, lodMinPx?: number): this;
  surface(rect: Rect, kind: SurfaceKind, handle: PluginIdValue | bigint, lodMinPx?: number, radiusPx?: number): this;
  hitRegion(regionId: number, rect: Rect, cursor?: CursorKind, hoverAlpha?: number, tooltip?: string, flags?: number): this;
  finish(): Uint8Array;
}

export declare class PixelSurfaceFrame {
  constructor(width: number, height: number, dirtyX?: number, dirtyY?: number, dirtyW?: number, dirtyH?: number, fullClear?: boolean);
  setPixel(x: number, y: number, r: number, g: number, b: number, a?: number): void;
  encode(): Uint8Array;
}

export interface PluginFallbackSummary {
  title: string;
  subtitle?: string;
  searchable_text?: string;
  accent_color?: { readonly r: number; readonly g: number; readonly b: number; readonly a: number } | null;
  preview_blob_ref?: string | null;
}

export interface PluginShaderSpec {
  wgsl_source: string;
  target_fps?: number;
  params?: [number, number, number, number, number, number, number, number];
  cache_key?: number;
}

export type PluginUiNode = { id: number; kind: Record<string, unknown>; children?: PluginUiNode[] };
export interface PluginUiTree { panel_id: string; title: string; root: PluginUiNode; }
export type UiPatchOp =
  | { op: 'replace_node'; node: PluginUiNode }
  | { op: 'insert_child'; parent: number; index: number; node: PluginUiNode }
  | { op: 'remove_node'; id: number }
  | { op: 'set_text'; id: number; text: string }
  | { op: 'append_text'; id: number; delta: string }
  | { op: 'set_checked'; id: number; checked: boolean }
  | { op: 'set_slider'; id: number; value: number }
  | { op: 'set_selected'; id: number; index: number }
  | { op: 'set_disabled'; id: number; disabled: boolean };
export interface UiPatch { panel_id: string; ops: UiPatchOp[]; }

export type UiEventKind =
  | { event: 'clicked' }
  | { event: 'text_changed'; value: string }
  | { event: 'toggled'; checked: boolean }
  | { event: 'selected'; index: number }
  | { event: 'slider_changed'; value: number }
  | { event: 'submitted'; value: string }
  | { event: 'dropped_on_canvas'; payload: string; world_x: number; world_y: number };

export type PluginBoardOp =
  | { kind: 'create_mindmap_tree'; root_title: string; branches: Array<{ title: string; children?: string[] }> }
  | { kind: 'create_sticky_note'; text: string; offset_x?: number; offset_y?: number }
  | { kind: 'create_markdown_note_card'; title: string; markdown: string; vault_path?: string; offset_x?: number; offset_y?: number; x?: number; y?: number }
  | { kind: 'create_plugin_element'; plugin_id: string; element_type: string; x?: number; y?: number; w: number; h: number; state: Record<string, unknown>; fallback: PluginFallbackSummary; caps?: Record<string, unknown> }
  | { kind: 'create_url_card'; url: string; title: string; description?: string; x?: number; y?: number; w?: number; h?: number }
  | { kind: 'create_text_card'; content: string; x?: number; y?: number; w: number; h: number; font_size?: number }
  | { kind: 'create_shape_card'; shape_kind: string; content: string; x?: number; y?: number; w: number; h: number }
  | { kind: 'create_element'; element_kind: string; x?: number; y?: number; w: number; h: number; content?: string; title?: string; subtitle?: string; color?: string; asset_ref?: string; items?: Array<{ content: string; completed?: boolean }>; columns?: string[]; rows?: string[][]; points?: Array<[number, number]>; stroke_width?: number; surface?: Record<string, unknown>; text_style?: Record<string, unknown> }
  | { kind: 'update_element'; element_id: PluginIdValue; x?: number; y?: number; w?: number; h?: number; rotation_deg?: number; content?: string; title?: string; subtitle?: string; locked?: boolean; layer_id?: PluginIdValue; parent_id?: PluginIdValue | null; surface?: Record<string, unknown>; text_style?: Record<string, unknown>; plugin_state?: Record<string, unknown>; plugin_fallback?: PluginFallbackSummary; plugin_blob_refs?: string[] }
  | { kind: 'delete_elements'; element_ids: PluginIdValue[] }
  | { kind: 'set_selection'; element_ids: PluginIdValue[] }
  | { kind: 'connect_created'; from_index: number; to_index: number; label?: string }
  | { kind: 'connect_elements'; from_element_id: PluginIdValue; to_element_id: PluginIdValue; from_side?: string; to_side?: string; from_port?: string; to_port?: string; label?: string }
  | { kind: 'update_connector'; connector_id: PluginIdValue; from_element_id?: PluginIdValue; to_element_id?: PluginIdValue; label?: string | null }
  | { kind: 'delete_connector'; connector_id: PluginIdValue }
  | { kind: 'manage_layer'; op: Record<string, unknown> };

export type PluginHostRequest =
  | { op: 'read_selection'; req_id: number }
  | { op: 'read_board'; req_id: number }
  | { op: 'read_workspace'; req_id: number; query?: string; board_id?: string }
  | { op: 'commit_board_ops'; req_id: number; undo_label: string; ops: PluginBoardOp[] }
  | { op: 'kv_get'; req_id: number; key: string }
  | { op: 'kv_set'; req_id?: number; key: string; value: string; value_base64?: string }
  | { op: 'kv_delete'; req_id?: number; key: string }
  | { op: 'kv_list'; req_id: number; prefix?: string }
  | { op: 'http_stream_start'; stream_id: number; method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'HEAD'; url: string; headers: Array<[string, string]>; secret_slot?: string | null; body: string; body_base64?: string; binary_response?: boolean }
  | { op: 'http_stream_cancel'; stream_id: number }
  | { op: 'blob_store'; req_id: number; bytes_base64: string; mime_type: string }
  | { op: 'blob_read'; req_id: number; blob_ref: string }
  | { op: 'schedule_timer'; timer_id: number; delay_ms: number; repeat?: boolean }
  | { op: 'cancel_timer'; timer_id: number }
  | { op: 'send_plugin_message'; target_plugin_id: string; channel: string; payload: unknown }
  | { op: 'open_plugin_settings'; section: 'general' | 'permissions' | 'secrets' }
  | { op: 'focus_element'; element_id: PluginIdValue }
  | { op: 'clipboard_read'; req_id: number }
  | { op: 'clipboard_write'; req_id: number; text: string }
  | { op: 'fs_pick_read_file'; req_id: number; title?: string; extensions?: string[]; binary?: boolean; multiple?: boolean }
  | { op: 'fs_pick_save_file'; req_id: number; suggested_name?: string; content: string; content_base64?: string }
  | { op: 'rich_text_load'; doc_id: string; text: string; decorations: Array<Record<string, unknown>> }
  | { op: 'rich_text_set_decorations'; doc_id: string; revision: number; decorations: Array<Record<string, unknown>>; autocomplete?: Array<Record<string, unknown>> }
  | { op: 'rich_text_apply_delta'; doc_id: string; delta: { offset: number; delete_len: number; insert_text: string } }
  | { op: 'cloud_files_list'; req_id: number; path: string }
  | { op: 'cloud_files_read'; req_id: number; path: string }
  | { op: 'cloud_files_write'; req_id: number; path: string; content: string; content_base64?: string; expected_etag?: string }
  | { op: 'cloud_files_mkdir'; req_id: number; path: string }
  | { op: 'cloud_files_rename'; req_id: number; from_path: string; to_path: string }
  | { op: 'cloud_files_trash'; req_id: number; path: string }
  | { op: 'cloud_files_resolve_conflict'; req_id: number; path: string; choice: 'keep_local' | 'keep_remote' }
  | { op: 'cloud_files_sync_now'; req_id: number };

export type PluginElementInputEvent =
  | { type: 'click'; region_id: number; local_x: number; local_y: number; click_count: number }
  | { type: 'pointer_down'; region_id: number; local_x: number; local_y: number; button: number }
  | { type: 'pointer_move'; region_id: number; local_x: number; local_y: number }
  | { type: 'pointer_up'; region_id: number; local_x: number; local_y: number; button: number }
  | { type: 'wheel'; region_id: number; local_x: number; local_y: number; delta_x: number; delta_y: number }
  | { type: 'key_down'; key: string; shift: boolean; ctrl: boolean; alt: boolean }
  | { type: 'ime_commit'; text: string }
  | { type: 'resized'; width: number; height: number }
  | { type: 'connector_attached'; connector_id: PluginIdValue; peer_element_id: PluginIdValue }
  | { type: 'connector_detached'; connector_id: PluginIdValue; peer_element_id: PluginIdValue }
  | { type: 'host_reply'; reply: PluginPanelInputEvent };

export type PluginPanelInputEvent =
  | { type: 'mount'; has_secret_slots: Record<string, boolean>; today_iso?: string }
  | { type: 'secrets_updated'; has_secret_slots: Record<string, boolean> }
  | { type: 'ui'; panel_id: string; node_id: number; kind: UiEventKind }
  | { type: 'rich_text_flush'; doc_id: string }
  | { type: 'timer_fired'; timer_id: number; now_ms: number }
  | Record<string, unknown>;

export interface PluginLayerSummary {
  layer_id: PluginIdValue;
  name: string;
  visible: boolean;
  locked: boolean;
  active: boolean;
}

export type PluginHostLifecycleEvent =
  | { type: 'board_switched'; board_id: string; board_title: string }
  | { type: 'theme_changed'; preset_id: string; is_dark: boolean }
  | { type: 'viewport_changed'; x: number; y: number; zoom: number; width: number; height: number }
  | { type: 'layers_changed'; layers: PluginLayerSummary[] }
  | { type: 'plugin_message'; from_plugin_id: string; channel: string; payload: unknown }
  | { type: 'host_reply'; reply: PluginPanelInputEvent };

export interface PluginStateMigrationResult {
  state: Record<string, unknown>;
  fallback?: PluginFallbackSummary;
}

export interface PluginElementEventResult {
  handled: boolean;
  undo_label?: string;
  new_state?: Record<string, unknown>;
  new_fallback?: PluginFallbackSummary;
  port_outputs?: Array<{ port: string; value: unknown }>;
  dirty_surfaces?: PluginIdValue[];
  new_blob_refs?: string[];
  open_panel_id?: string;
  host_requests?: PluginHostRequest[];
}

export interface PluginPanelOutcome {
  ui_tree?: PluginUiTree;
  ui_patch?: UiPatch;
  host_requests?: PluginHostRequest[];
}

export interface PluginActionOutcome {
  handled: boolean;
  undo_label?: string;
  ops?: PluginBoardOp[];
  open_panel_id?: string;
  focus_element_id?: PluginIdValue;
  notice?: string;
}

export interface PluginWorldEventOutcome {
  handled: boolean;
  undo_label?: string;
  ops?: PluginBoardOp[];
  host_requests?: PluginHostRequest[];
}

export declare const Ui: Record<string, (...args: any[]) => PluginUiNode | PluginUiTree>;
export declare const Patch: Record<string, (...args: any[]) => UiPatch | UiPatchOp>;
export declare const HostReq: Record<string, (...args: any[]) => PluginHostRequest>;
export declare const BoardOp: Record<string, (...args: any[]) => PluginBoardOp>;

export interface SingularityPluginHandlers {
  renderElement?(elementId: PluginIdValue, state: Record<string, unknown>, width: number, height: number): Uint8Array;
  onElementEvent?(elementId: PluginIdValue, state: Record<string, unknown>, event: PluginElementInputEvent): PluginElementEventResult;
  onPanelEvent?(panelId: string, event: PluginPanelInputEvent): PluginPanelOutcome;
  onPortInput?(elementId: PluginIdValue, state: Record<string, unknown>, payload: Record<string, unknown>): PluginElementEventResult;
  onToolEvent?(toolId: string, event: Record<string, unknown>): Record<string, unknown>;
  onImportFile?(request: Record<string, unknown>): Record<string, unknown>;
  onExportBoard?(request: Record<string, unknown>): Record<string, unknown>;
  onUnfurlUrl?(request: Record<string, unknown>): Record<string, unknown>;
  onMcpToolCall?(request: Record<string, unknown>): Record<string, unknown>;
  onActionTriggered?(request: Record<string, unknown>): PluginActionOutcome;
  onElementChanged?(event: Record<string, unknown>): PluginWorldEventOutcome;
  onSelectionChanged?(event: Record<string, unknown>): PluginWorldEventOutcome;
  onConnectorChanged?(event: Record<string, unknown>): PluginWorldEventOutcome;
  onHostEvent?(event: PluginHostLifecycleEvent): PluginWorldEventOutcome;
  onStateMigrate?(elementId: PluginIdValue, fromVersion: number, toVersion: number, state: Record<string, unknown>): PluginStateMigrationResult;
  renderPixelSurface?(elementId: PluginIdValue, handle: PluginIdValue, state: Record<string, unknown>, maxW: number, maxH: number): Uint8Array;
  shaderSpec?(elementId: PluginIdValue, handle: PluginIdValue, state: Record<string, unknown>): PluginShaderSpec;
}

export declare function definePlugin(handlers: SingularityPluginHandlers): SingularityPluginHandlers;
