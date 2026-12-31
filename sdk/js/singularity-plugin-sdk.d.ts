export type Vec2 = [number, number];
export type Vec4 = [number, number, number, number];
export type Rect = [number, number, number, number];
export type Rgba8 = [number, number, number, number];
export type Affine2D = [number, number, number, number, number, number];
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
export type ThemeTokenName =
  | 'CanvasBg'
  | 'ElementBg'
  | 'ElementText'
  | 'UiAccent'
  | 'UiBorder'
  | 'UiIcon'
  | 'ElementHighlight'
  | 'Connector';

export type UiThemeToken =
  | 'panel_bg'
  | 'panel_surface'
  | 'panel_border'
  | 'text_primary'
  | 'text_muted'
  | 'accent'
  | 'accent_fg'
  | 'danger'
  | 'warning'
  | 'success'
  | 'canvas_bg'
  | 'input_bg'
  | 'hover_bg'
  | 'selection_bg'
  | 'divider';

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
  readonly Grabbing: 6;
  readonly Move: 7;
  readonly ResizeHorizontal: 8;
  readonly ResizeVertical: 9;
  readonly ResizeNwSe: 10;
  readonly ResizeNeSw: 11;
  readonly ZoomIn: 12;
  readonly ZoomOut: 13;
  readonly None: 14;
};
export type CursorKind = (typeof CursorKind)[keyof typeof CursorKind];
export type CursorKindName =
  | 'Default' | 'Pointer' | 'Text' | 'Grab' | 'Crosshair'
  | 'NotAllowed' | 'Grabbing' | 'Move' | 'ResizeHorizontal' | 'ResizeVertical'
  | 'ResizeNwSe' | 'ResizeNeSw' | 'ZoomIn' | 'ZoomOut' | 'None'
  | 'default' | 'pointer' | 'text' | 'grab' | 'crosshair'
  | 'not_allowed' | 'grabbing' | 'move' | 'resize_horizontal' | 'resize_vertical'
  | 'resize_nw_se' | 'resize_ne_sw' | 'zoom_in' | 'zoom_out' | 'none';

export declare const SurfaceKind: { readonly PixelSurface: 0; readonly WgslShader: 1 };
export type SurfaceKind = (typeof SurfaceKind)[keyof typeof SurfaceKind];

export declare const HitRegionFlags: { readonly Drag: 1; readonly Wheel: 2 };
export declare const TextFlags: {
  readonly VAlignTop: 1;
  readonly VAlignBottom: 2;
  readonly Italic: 4;
  readonly Monospace: 8;
  readonly NoWrap: 16;
};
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

/** Externally-tagged PascalCase `ColorSpec` used in `PluginToolPreviewShape`. */
export type ToolColorSpec = { Rgba: Rgba8 } | { ThemeToken: ThemeTokenName };

export type PluginToolPreviewShape =
  | { kind: 'rect'; rect: Rect; stroke_width: number; dashed?: boolean; stroke: ToolColorSpec; fill?: ToolColorSpec }
  | { kind: 'line'; from: Vec2; to: Vec2; stroke_width: number; dashed?: boolean; color: ToolColorSpec }
  | { kind: 'polyline'; points: Vec2[]; stroke_width: number; dashed?: boolean; color: ToolColorSpec }
  | { kind: 'circle'; center: Vec2; radius: number; stroke_width: number; stroke: ToolColorSpec; fill?: ToolColorSpec }
  | { kind: 'label'; pos: Vec2; text: string; color: ToolColorSpec };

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
  fillRect(x: number, y: number, w: number, h: number, r: number, g: number, b: number, a?: number): this;
  encode(): Uint8Array;
}
export declare class SpsfEncoder extends PixelSurfaceFrame {}
export declare class CanvasGradient {
  addColorStop(offset: number, color: string | readonly [number, number, number, number?]): this;
}

export type KernelTextureRef =
  | { kind: 'white' }
  | { kind: 'dynamic_surface'; surface_id: number }
  | { kind: 'shader_output'; shader_id: number }
  | { kind: 'package_asset'; path: string }
  | { kind: 'blob'; blob_ref: string };

export type TextureFilterMode = 'linear' | 'nearest';

export interface HudShaderRegisterSpec {
  shader_id: number;
  wgsl_source: string;
  width: number;
  height: number;
  target_fps?: number;
  params0?: Vec4;
  params1?: Vec4;
  extra_params?: Vec4[];
  input_a?: KernelTextureRef;
  input_b?: KernelTextureRef;
  filter?: TextureFilterMode;
}

export interface HudShaderUniformUpdate {
  shader_id: number;
  params0?: Vec4;
  params1?: Vec4;
  extra_params?: Vec4[];
  input_a?: KernelTextureRef;
  input_b?: KernelTextureRef;
}

export type HudAudioSource =
  | { kind: 'asset'; path: string }
  | { kind: 'blob'; blob_ref: string }
  | { kind: 'pcm_f32'; sample_rate: number; channels: 1 | 2; samples_base64: string }
  | { kind: 'pcm_i16'; sample_rate: number; channels: 1 | 2; samples_base64: string };

export interface MeasureTextItem {
  text: string;
  font_size: number;
  monospace?: boolean;
  font_asset?: string;
  max_width?: number;
  query_x?: number;
}

export type PanelDockSide = 'left' | 'right' | 'top' | 'bottom';

export type UiPanelAnchor =
  | 'top_left'
  | 'top_center'
  | 'top_right'
  | 'bottom_left'
  | 'bottom_center'
  | 'bottom_right'
  | 'center'
  | { offset: { x: number; y: number } }
  | { beside_panel: { target_panel_id: string; side: PanelDockSide; gap?: number } };

export type ResizeEdge = 'n' | 's' | 'e' | 'w' | 'nw' | 'ne' | 'sw' | 'se';
export type HudChromeMode = 'standard' | 'compact' | 'frameless';

export interface HudWindowStyle {
  chrome?: HudChromeMode;
  transparent?: boolean;
  pass_through_unhit?: boolean;
  corner_radius?: number;
  show_border?: boolean;
  show_shadow?: boolean;
}

export interface HudHeaderAction {
  id: number;
  icon: PluginUiIcon;
  icon_asset?: string;
  tooltip?: string;
  active?: boolean;
  disabled?: boolean;
}

export interface GradientStop { offset: number; rgba: Rgba8; }
export type KernelPaint =
  | { kind: 'solid'; rgba: Rgba8 }
  | { kind: 'linear_gradient'; p0: Vec2; p1: Vec2; stops: GradientStop[] }
  | { kind: 'radial_gradient'; center: Vec2; radius: number; stops: GradientStop[] }
  | { kind: 'conic_gradient'; center: Vec2; start_angle: number; stops: GradientStop[] };

export type PathCommand =
  | { op: 'move_to'; p: Vec2 }
  | { op: 'line_to'; p: Vec2 }
  | { op: 'quad_to'; ctrl: Vec2; to: Vec2 }
  | { op: 'cubic_to'; ctrl1: Vec2; ctrl2: Vec2; to: Vec2 }
  | { op: 'arc_to'; center: Vec2; radius: number; start_angle: number; end_angle: number }
  | { op: 'close' };

export type FillRule = 'non_zero' | 'even_odd';
export type StrokeCap = 'butt' | 'round' | 'square';
export type StrokeJoin = 'miter' | 'round' | 'bevel';

export interface StrokeStyle {
  width: number;
  paint: KernelPaint;
  cap?: StrokeCap;
  join?: StrokeJoin;
  dash?: number[];
}

export interface ShapedTextSpec {
  pos: Vec2;
  text: string;
  font_size: number;
  weight?: number;
  flags?: number;
  font_asset?: string;
  color: Rgba8;
  max_width?: number;
  align?: UiTextAlign;
}

export interface VectorPathSpec {
  content_hash: number | bigint;
  commands: PathCommand[];
  fill_rule?: FillRule;
  fill?: KernelPaint;
  stroke?: StrokeStyle;
}

export type DrawCommand =
  | { op: 'rect'; rect: Rect; fill?: KernelPaint; stroke?: StrokeStyle }
  | { op: 'rounded_rect'; rect: Rect; radius: number; fill?: KernelPaint; stroke?: StrokeStyle }
  | { op: 'vector_path'; spec: VectorPathSpec }
  | { op: 'line'; p0: Vec2; p1: Vec2; width: number; rgba: Rgba8 }
  | { op: 'text'; spec: ShapedTextSpec }
  | { op: 'push_transform'; matrix: Affine2D }
  | { op: 'pop_transform' }
  | { op: 'push_clip_rect'; rect: Rect }
  | { op: 'push_clip_rounded'; rect: Rect; radius: number }
  | { op: 'pop_clip' };

export type DrawPayload =
  | { kind: 'shdl_surface'; surface_id: number; revision: number }
  | { kind: 'inline'; commands: DrawCommand[] };

export interface ShdlVertex { pos: Vec2; uv: Vec2; rgba: Rgba8; }
export interface ShdlVertexSoA { positions: Float32Array | number[]; uvs?: Float32Array | number[]; colors: Uint8Array | number[]; }
export interface ShdlBatchQuad { rect: Rect; uv_rect?: Rect; rgba?: Rgba8; radius?: number; }
export interface ShdlBatchLine { p0: Vec2; p1: Vec2; rgba?: Rgba8; width?: number; }

export type HitShape =
  | { kind: 'rect'; rect: Rect }
  | { kind: 'rounded_rect'; rect: Rect; radius: number }
  | { kind: 'circle'; center: Vec2; radius: number }
  | { kind: 'polygon'; points: Vec2[] }
  | { kind: 'polyline'; points: Vec2[]; half_width: number }
  | { kind: 'cubic_bezier'; p0: Vec2; p1: Vec2; p2: Vec2; p3: Vec2; half_width: number };

export type HitRole =
  | { kind: 'interactive' }
  | { kind: 'pass_through' }
  | { kind: 'window_drag' }
  | { kind: 'window_resize'; edge: ResizeEdge };

export type HitSemanticsRole = 'button' | 'checkbox' | 'slider' | 'text_input' | 'cell' | 'tab' | 'menu_item';
export interface HitSemantics { role: HitSemanticsRole; label: string; value?: string; checked?: boolean; }
export interface KernelHitRegion {
  region_id: number;
  shape: HitShape;
  role?: HitRole;
  cursor?: CursorKindName | CursorKind;
  hover_tint?: Rgba8;
  active_tint?: Rgba8;
  tooltip?: string;
  semantics?: HitSemantics;
}

export type UiSize = { kind: 'auto' } | { kind: 'px'; value: number } | { kind: 'percent'; value: number } | { kind: 'fill' };
export type ClipShape = { kind: 'none' } | { kind: 'rect' } | { kind: 'rounded_rect'; radius: number };
export interface StackPos { left?: number; top?: number; right?: number; bottom?: number; z_index?: number; }
export interface LayerStyle {
  width?: UiSize;
  height?: UiSize;
  min_width?: number;
  max_width?: number;
  min_height?: number;
  max_height?: number;
  flex_grow?: number;
  flex_shrink?: number;
  padding?: [number, number, number, number];
  opacity?: number;
  transform?: Affine2D;
  clip?: ClipShape;
  position?: StackPos;
}

export type FlexDirection = 'row' | 'column' | 'wrap' | 'grid';
export type FlexAlign = 'start' | 'center' | 'end' | 'stretch' | 'space_between';
export type GridTrack = { kind: 'px'; value: number } | { kind: 'fr'; value: number } | { kind: 'auto' };
export type ScrollbarPolicy = 'auto' | 'hidden' | 'custom';

export interface RawTextFieldSpec {
  value?: string;
  placeholder?: string;
  font_size?: number;
  font_asset?: string;
  monospace?: boolean;
  color?: Rgba8;
  caret_color?: Rgba8;
  selection_color?: Rgba8;
  multiline?: boolean;
  password?: boolean;
  read_only?: boolean;
  intercept_keys?: string[];
}

export type KernelLayerKind =
  | { type: 'flex_box'; direction?: FlexDirection; gap?: Vec2; column_tracks?: GridTrack[]; justify?: FlexAlign; align?: FlexAlign }
  | { type: 'stack_box' }
  | { type: 'scroll_viewport'; vertical?: boolean; horizontal?: boolean; virtual_content_size?: Vec2; scrollbar?: ScrollbarPolicy; scroll_offset?: Vec2; scroll_sync_group_x?: number; scroll_sync_group_y?: number }
  | { type: 'camera_viewport'; offset?: Vec2; zoom?: number; min_zoom?: number; max_zoom?: number; lock_x?: boolean; lock_y?: boolean; scroll_sync_group_x?: number; scroll_sync_group_y?: number }
  | { type: 'draw_surface'; surface_id: number; payload: DrawPayload; hit_regions?: KernelHitRegion[] }
  | ({ type: 'raw_text_field' } & RawTextFieldSpec);

export interface KernelLayer {
  id: number;
  kind: KernelLayerKind;
  style?: LayerStyle;
  children?: KernelLayer[];
}

export type FloatingAnchor =
  | { kind: 'panel_rect'; rect: Rect }
  | { kind: 'cursor' }
  | { kind: 'panel_modal' }
  | { kind: 'viewport_center' };
export type FloatingPlacement = 'bottom_start' | 'bottom' | 'top' | 'left' | 'right' | 'center_overlap';
export type FloatingBackdrop = { kind: 'none' } | { kind: 'click_outside_dismiss' } | { kind: 'scrim'; color: Rgba8; dismiss?: boolean };
export type FloatingFocus = 'passive' | 'preserve_owner_focus' | 'trap_focus';

export interface HudFloatingLayer {
  layer_id: number;
  anchor: FloatingAnchor;
  placement?: FloatingPlacement;
  offset?: Vec2;
  width: number;
  height: number;
  auto_flip?: boolean;
  transparent?: boolean;
  backdrop?: FloatingBackdrop;
  focus_policy?: FloatingFocus;
  root: KernelLayer;
}

export declare class HudCanvas2D {
  width: number;
  height: number;
  fillStyle: string | readonly number[] | CanvasGradient;
  strokeStyle: string | readonly number[] | CanvasGradient;
  lineWidth: number;
  lineCap: 'butt' | 'round' | 'square';
  lineJoin: 'miter' | 'round' | 'bevel';
  globalAlpha: number;
  font: string;
  textAlign: 'left' | 'center' | 'right';
  constructor(width?: number, height?: number, opts?: { fontMetrics?: { mono_advance_at_14?: number } });
  createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient;
  createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient;
  createConicGradient(startAngle: number, x: number, y: number): CanvasGradient;
  setLineDash(segments: readonly number[]): void;
  getLineDash(): number[];
  save(): void;
  restore(): void;
  translate(tx: number, ty: number): void;
  rotate(rad: number): void;
  scale(sx: number, sy?: number): void;
  transform(a: number, b: number, c: number, d: number, e: number, f: number): void;
  setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void;
  resetTransform(): void;
  clipRect(x: number, y: number, w: number, h: number, radius?: number): void;
  clip(): void;
  beginPath(): void;
  closePath(): void;
  moveTo(x: number, y: number): void;
  lineTo(x: number, y: number): void;
  quadraticCurveTo(cpx: number, cpy: number, x: number, y: number): void;
  bezierCurveTo(cp1x: number, cp1y: number, cp2x: number, cp2y: number, x: number, y: number): void;
  arc(x: number, y: number, r: number, startAngle: number, endAngle: number): void;
  rect(x: number, y: number, w: number, h: number): void;
  roundRect(x: number, y: number, w: number, h: number, r: number): void;
  fill(fillRule?: 'nonzero' | 'evenodd'): void;
  stroke(): void;
  fillRect(x: number, y: number, w: number, h: number): void;
  strokeRect(x: number, y: number, w: number, h: number): void;
  clearRect(x: number, y: number, w: number, h: number): void;
  fillText(text: string, x: number, y: number, maxWidth?: number): void;
  measureText(text: string): { width: number };
  drawImage(texRef: KernelTextureRef, dx: number, dy: number, dw: number, dh: number, sx?: number, sy?: number, sw?: number, sh?: number): void;
  finish(): Uint8Array;
}

export interface WidgetOutput {
  layer: KernelLayer;
  floating: HudFloatingLayer[];
  shdl: Array<[number, Uint8Array]>;
  host_requests: PluginHostRequest[];
}
export interface Signal<T> {
  (): T;
  set(next: T | ((prev: T) => T)): void;
  subscribe(fn: (val: T) => void): () => void;
}
export declare const Fragment: unique symbol;
export declare function h(tag: string | symbol | ((props: Record<string, unknown>) => unknown), props: Record<string, unknown> | null, ...children: unknown[]): KernelLayer | unknown[];
export declare function createSignal<T>(initial: T): Signal<T>;
export declare const UI: {
  defaultTheme(themeColors?: Partial<Record<UiThemeToken, Rgba8>>): Record<string, readonly number[]>;
  VirtualList(cfg: Record<string, unknown>): WidgetOutput;
  DataTable(cfg: Record<string, unknown>): WidgetOutput;
  SplitDock(cfg: Record<string, unknown>): WidgetOutput;
  Combobox(cfg: Record<string, unknown>): WidgetOutput;
  ContextMenu(cfg: Record<string, unknown>): WidgetOutput;
  MenuBar(cfg: Record<string, unknown>): WidgetOutput;
  RadialPieMenu(cfg: Record<string, unknown>): WidgetOutput;
  CodeEditor(cfg: Record<string, unknown>): WidgetOutput;
  NumberScrubber(cfg: Record<string, unknown>): WidgetOutput;
  ColorWheel(cfg: Record<string, unknown>): WidgetOutput;
  Modal(cfg: Record<string, unknown>): WidgetOutput;
};
export declare class ShdlEncoder extends ShdlBuilder {}
export declare const Kernel: {
  readonly Hud: typeof Hud;
  readonly ScenePatch: typeof ScenePatch;
  readonly ShdlBuilder: typeof ShdlBuilder;
  readonly ShdlEncoder: typeof ShdlEncoder;
  readonly SpsfEncoder: typeof SpsfEncoder;
  readonly ShdlTextFlags: typeof ShdlTextFlags;
  readonly CursorKind: typeof CursorKind;
  readonly encodeShfeFrame: typeof encodeShfeFrame;
  readonly HostReq: typeof HostReq;
};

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

export type PluginUiIcon =
  | 'sparkles' | 'chat' | 'notes' | 'calculator' | 'plus' | 'folder' | 'folder_open'
  | 'file_text' | 'search' | 'refresh' | 'sync' | 'cloud_off' | 'settings' | 'key'
  | 'send' | 'stop' | 'copy' | 'trash' | 'edit' | 'pin' | 'mind_map' | 'calendar'
  | 'sidebar' | 'chevron_right' | 'chevron_down' | 'alert' | 'check' | 'link' | 'close'
  | 'chart' | 'tool' | 'reset' | 'reverse' | 'sort' | 'filter' | 'eye' | 'eye_off'
  | 'unlock' | 'save' | 'upload' | 'download' | 'external_link' | 'palette' | 'eye_drop'
  | 'image' | 'video' | 'audio' | 'volume' | 'shapes' | 'frame' | 'checklist' | 'table'
  | 'kanban' | 'grid' | 'layers' | 'group' | 'text' | 'cut' | 'paste' | 'arrow_left'
  | 'arrow_up' | 'model3d' | 'user' | 'home' | 'plugins' | 'vault';

export type BadgeTone = 'neutral' | 'accent' | 'success' | 'warning' | 'danger';
export type BannerTone = 'info' | 'success' | 'warning' | 'danger';
export type UiTextAlign = 'left' | 'center' | 'right';

export interface PluginViewportSummary { x: number; y: number; zoom: number; width: number; height: number; }
export interface PluginExportConnector {
  connector_id: PluginIdValue;
  from_element_id: PluginIdValue | null;
  to_element_id: PluginIdValue | null;
  label: string;
}

export type PluginPortDirection = 'input' | 'output' | 'bidirectional';
export type PluginPortValueKind = 'any' | 'number' | 'text' | 'bool' | 'json' | 'color';
export interface PluginPortSpec {
  name: string;
  direction: PluginPortDirection;
  value_kind: PluginPortValueKind;
  label?: string;
}

export interface PluginElementCaps {
  rotatable?: boolean;
  aspect_locked_by_default?: boolean;
  min_width?: number;
  min_height?: number;
  connectable?: boolean;
  ports?: PluginPortSpec[];
}

export interface PluginSurfacePatch {
  background?: string;
  background_end?: string;
  border_color?: string;
  border_width?: number;
  border_style?: 'solid' | 'dashed' | 'dotted';
  corner_radius?: number;
  opacity?: number;
  shadow?: boolean;
}

export interface PluginTextStylePatch {
  font_family?: string;
  font_size?: number;
  color?: string;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  strikethrough?: boolean;
  align?: 'left' | 'center' | 'right';
  line_height?: number;
}

export type PluginCreateKind =
  | 'frame' | 'checklist' | 'kanban' | 'table' | 'doc' | 'image'
  | 'video' | 'audio' | 'file_card' | 'model3d' | 'draw' | 'color_swatch';

export type ShapeKindName =
  | 'rectangle' | 'rounded_rectangle' | 'circle' | 'ellipse' | 'triangle' | 'right_triangle'
  | 'diamond' | 'parallelogram' | 'pentagon' | 'hexagon' | 'octagon' | 'cylinder'
  | 'star' | 'arrow' | 'double_arrow' | 'trapezoid' | 'speech_bubble' | 'cloud'
  | 'cross' | 'left_brace' | 'right_brace' | 'chevron_right' | 'tag_right' | 'heart'
  | 'lightning' | 'ring' | 'shield' | 'sparkle' | 'teardrop'
  | 'flow_decision' | 'flow_data' | 'flow_database' | 'flow_terminal' | 'flow_predefined'
  | 'flow_preparation' | 'flow_manual_input' | 'flow_manual_op' | 'flow_delay' | 'flow_display'
  | 'flow_merge' | 'flow_or' | 'uml_actor' | 'uml_package' | 'uml_component' | 'uml_node' | 'uml_note';

export type AnchorSide = 'top' | 'right' | 'bottom' | 'left';
export type ConnectorLineStyle = 'solid' | 'dashed' | 'dotted';
export type ConnectorArrowEnd = 'none' | 'arrow' | 'point_arrow' | 'diamond' | 'circle';
export interface PluginChecklistItem { content: string; completed?: boolean; }

export type PluginLayerOp =
  | { action: 'create'; name: string }
  | { action: 'rename'; layer_id: PluginIdValue; name: string }
  | { action: 'set_visible'; layer_id: PluginIdValue; visible: boolean }
  | { action: 'set_locked'; layer_id: PluginIdValue; locked: boolean }
  | { action: 'reorder'; layer_id: PluginIdValue; index: number };

export interface BoardSelectionSummary {
  element_id: PluginIdValue;
  kind: string;
  text: string;
  x: number;
  y: number;
  w: number;
  h: number;
  rotation_deg?: number;
  layer_id?: PluginIdValue;
  parent_id?: PluginIdValue;
  is_locked?: boolean;
  is_own_element?: boolean;
  title?: string;
  color?: string;
  url?: string;
  shape_kind?: string;
  font_size?: number;
  plugin_id?: string;
  element_type?: string;
  ports?: PluginPortSpec[];
  plugin_state?: Record<string, unknown>;
}

export interface WorkspaceBoardSummary {
  project_id: string;
  project_name: string;
  board_id: string;
  board_title: string;
  is_active: boolean;
  element_count: number;
  items?: BoardSelectionSummary[];
}

export interface HudSceneInputConfig {
  wants_keyboard?: boolean;
  intercept_shortcuts?: Array<'undo' | 'find' | 'save' | 'clipboard'>;
  accept_os_files?: boolean;
  accept_extensions?: string[];
}
export interface UiModifiers { shift?: boolean; ctrl?: boolean; alt?: boolean; meta?: boolean; }
export type PointerKind = 'mouse' | 'touch' | 'pen';
export type PointerButton = 'none' | 'primary' | 'secondary' | 'middle' | 'back' | 'forward';
export interface HudPointerEvent {
  surface_id: number;
  region_id: number;
  pointer_id: number;
  pointer_kind?: PointerKind;
  button?: PointerButton;
  buttons_mask?: number;
  click_count?: number;
  local_pos: Vec2;
  panel_pos: Vec2;
  modifiers?: UiModifiers;
  pressure?: number;
  tilt?: Vec2;
  motion_samples?: Array<[number, number, number]>;
}
export interface HudWheelEvent {
  surface_id: number;
  region_id: number;
  local_pos: Vec2;
  delta_px: Vec2;
  pinch_zoom?: number;
  rotation_deg?: number;
  modifiers?: UiModifiers;
}
export interface HudKeyEvent {
  code: string;
  key: string;
  text?: string;
  repeat?: boolean;
  modifiers?: UiModifiers;
}
export type ClipboardAction =
  | { action: 'copy' }
  | { action: 'cut' }
  | { action: 'paste'; text: string };
export interface HudImeState {
  active: boolean;
  cursor_rect?: Rect;
  purpose?: 'normal' | 'code' | 'number' | 'password' | 'search';
  surrounding_text?: string;
  selection_utf8?: [number, number];
}
export interface HudScene {
  panel_id: string;
  title: string;
  pill_badge?: string;
  pill_badge_tone?: BadgeTone;
  window_style?: HudWindowStyle;
  header_actions?: HudHeaderAction[];
  floating_layers?: HudFloatingLayer[];
  input?: HudSceneInputConfig;
  root: KernelLayer;
}

export type ScenePatchOp =
  | { op: 'set_title'; title: string }
  | { op: 'set_pill_badge'; pill_badge: string | null; pill_badge_tone?: BadgeTone | null }
  | { op: 'set_window_style'; window_style: HudWindowStyle | null }
  | { op: 'set_header_actions'; header_actions: HudHeaderAction[] }
  | { op: 'replace_layer'; layer: KernelLayer }
  | { op: 'insert_layer'; parent_id: number; index: number; layer: KernelLayer }
  | { op: 'remove_layer'; layer_id: number }
  | { op: 'set_layer_transform'; layer_id: number; transform: Affine2D | null }
  | { op: 'set_layer_style'; layer_id: number; style: LayerStyle }
  | { op: 'set_hit_regions'; layer_id: number; hit_regions: KernelHitRegion[] }
  | { op: 'set_viewport_scroll'; layer_id: number; offset: Vec2 }
  | { op: 'set_viewport_camera'; layer_id: number; offset: Vec2; zoom: number }
  | { op: 'upsert_floating_layer'; layer: HudFloatingLayer }
  | { op: 'remove_floating_layer'; layer_id: number }
  | { op: 'invalidate_draw_surface'; surface_id: number; revision: number }
  | ({ op: 'set_shader_uniforms' } & HudShaderUniformUpdate)
  | { op: 'set_text_selection'; layer_id: number; start: number; end: number }
  | { op: 'set_raw_text_value'; layer_id: number; value: string };

export interface HudScenePatch { panel_id: string; ops: ScenePatchOp[]; }

export type PluginBoardOp =
  | { kind: 'create_mindmap_tree'; root_title: string; branches: Array<{ title: string; children?: string[] }> }
  | { kind: 'create_sticky_note'; text: string; offset_x?: number; offset_y?: number; world_coords?: boolean; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
  | { kind: 'create_markdown_note_card'; title: string; markdown: string; vault_path?: string | null; offset_x?: number; offset_y?: number; x?: number; y?: number }
  | { kind: 'create_plugin_element'; plugin_id: string; element_type: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; state: Record<string, unknown>; fallback: PluginFallbackSummary; caps?: PluginElementCaps }
  | { kind: 'create_url_card'; url: string; title: string; description?: string; x?: number; y?: number; world_coords?: boolean; w?: number; h?: number }
  | { kind: 'create_text_card'; content: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; font_size?: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
  | { kind: 'create_shape_card'; shape_kind: ShapeKindName | string; content: string; x?: number; y?: number; world_coords?: boolean; w: number; h: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
  | { kind: 'create_element'; element_kind: PluginCreateKind; x?: number; y?: number; world_coords?: boolean; w: number; h: number; content?: string; title?: string; subtitle?: string; color?: string; asset_ref?: string; items?: PluginChecklistItem[]; columns?: string[]; rows?: string[][]; points?: Vec2[]; stroke_width?: number; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }
  | { kind: 'update_element'; element_id: PluginIdValue; x?: number; y?: number; w?: number; h?: number; rotation_deg?: number; content?: string; title?: string; subtitle?: string; color?: string; url?: string; shape_kind?: ShapeKindName | string; items?: PluginChecklistItem[]; columns?: string[]; rows?: string[][]; locked?: boolean; layer_id?: PluginIdValue; parent_id?: PluginIdValue | null; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch; plugin_state?: Record<string, unknown>; plugin_fallback?: PluginFallbackSummary; plugin_blob_refs?: string[] }
  | { kind: 'delete_elements'; element_ids: PluginIdValue[] }
  | { kind: 'set_selection'; element_ids: PluginIdValue[] }
  | { kind: 'connect_created'; from_index: number; to_index: number; label?: string; color?: string; line_style?: ConnectorLineStyle; arrow_end?: ConnectorArrowEnd }
  | { kind: 'connect_elements'; from_element_id: PluginIdValue; to_element_id: PluginIdValue; from_side?: AnchorSide; to_side?: AnchorSide; from_port?: string; to_port?: string; label?: string; color?: string; line_style?: ConnectorLineStyle; arrow_end?: ConnectorArrowEnd }
  | { kind: 'update_connector'; connector_id: PluginIdValue; from_element_id?: PluginIdValue; to_element_id?: PluginIdValue; label?: string | null }
  | { kind: 'delete_connector'; connector_id: PluginIdValue }
  | { kind: 'manage_layer'; op: PluginLayerOp };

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
  | { op: 'focus_element'; element_id: PluginIdValue }
  | { op: 'open_plugin_settings'; section?: 'general' | 'permissions' | 'secrets' }
  | { op: 'cloud_files_list'; req_id: number; path?: string }
  | { op: 'cloud_files_read'; req_id: number; path: string }
  | { op: 'cloud_files_write'; req_id: number; path: string; content: string; content_base64?: string; expected_etag?: string | null }
  | { op: 'cloud_files_mkdir'; req_id: number; path: string }
  | { op: 'cloud_files_rename'; req_id: number; from_path: string; to_path: string }
  | { op: 'cloud_files_trash'; req_id: number; path: string }
  | { op: 'cloud_files_resolve_conflict'; req_id: number; path: string; choice: 'keep_local' | 'keep_remote' }
  | { op: 'cloud_files_sync_now'; req_id: number }
  | { op: 'clipboard_read'; req_id: number }
  | { op: 'clipboard_write'; req_id: number; text: string }
  | { op: 'fs_pick_read_file'; req_id: number; title?: string; extensions?: string[]; binary?: boolean; multiple?: boolean }
  | { op: 'fs_pick_save_file'; req_id: number; suggested_name?: string; content: string; content_base64?: string }
  | { op: 'blob_store'; req_id: number; bytes_base64: string; mime_type: string }
  | { op: 'blob_read'; req_id: number; blob_ref: string }
  | { op: 'schedule_timer'; timer_id: number; delay_ms: number; repeat?: boolean }
  | { op: 'cancel_timer'; timer_id: number }
  | { op: 'send_plugin_message'; target_plugin_id: string; channel: string; payload: unknown }
  | { op: 'show_notice'; message: string; tone?: BannerTone }
  | { op: 'open_panel'; panel_id: string }
  | { op: 'close_panel'; panel_id?: string }
  | { op: 'resize_panel'; panel_id?: string; width?: number; height?: number }
  | { op: 'position_panel'; panel_id?: string; anchor: UiPanelAnchor }
  | { op: 'start_window_drag'; panel_id?: string }
  | { op: 'start_window_resize'; panel_id?: string; edge: ResizeEdge }
  | { op: 'measure_text_batch'; req_id: number; items: MeasureTextItem[] }
  | { op: 'pick_color'; req_id: number }
  | { op: 'request_repaint_after'; panel_id?: string; delay_ms: number }
  | { op: 'subscribe_frame_tick'; panel_id?: string; max_fps: number }
  | { op: 'play_audio'; voice_id: number; source: HudAudioSource; gain?: number; pan?: number; pitch?: number; looped?: boolean }
  | { op: 'set_audio_params'; voice_id: number; gain?: number; pan?: number; pitch?: number }
  | { op: 'stop_audio'; voice_id?: number }
  | { op: 'invalidate_hud_surface'; panel_id?: string; surface_id: number; filter?: TextureFilterMode }
  | { op: 'register_hud_shader'; panel_id?: string; spec: HudShaderRegisterSpec }
  | { op: 'unregister_hud_shader'; panel_id?: string; shader_id: number }
  | { op: 'set_shader_uniforms'; panel_id?: string; update: HudShaderUniformUpdate }
  | ({ op: 'set_ime_state'; panel_id?: string } & HudImeState)
  | { op: 'start_hud_drag'; panel_id?: string; payload: string; label: string; ghost_floating_layer_id?: number; allow_board_drop?: boolean }
  | { op: 'cancel_hud_drag' }
  | { op: 'set_text_selection'; panel_id?: string; layer_id: number; start: number; end: number };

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

export interface PluginPortInputPayload { port: string; source_element_id: PluginIdValue; source_port: string; value: unknown; }
export interface PluginActionRequest {
  action_id: string;
  surface: 'element_toolbar' | 'context_menu' | 'radial_menu' | 'command_palette';
  world_x: number;
  world_y: number;
  target_element_id?: PluginIdValue;
  selected_elements?: BoardSelectionSummary[];
}

export type PluginToolInputEvent =
  | { type: 'activated' | 'deactivated' | 'cancel' }
  | { type: 'pointer_down' | 'pointer_up'; world_x: number; world_y: number; shift?: boolean; alt?: boolean }
  | { type: 'pointer_move'; world_x: number; world_y: number; dragging?: boolean; shift?: boolean; alt?: boolean }
  | { type: 'key_down'; key: string; shift?: boolean; ctrl?: boolean; alt?: boolean };

export interface PluginImportRequest {
  importer_id: string;
  file_name: string;
  extension: string;
  mime_type?: string;
  content_utf8?: string;
  content_base64?: string;
  world_x: number;
  world_y: number;
}

export interface PluginExportElement { element_id: PluginIdValue; kind: string; title: string; text: string; x: number; y: number; w: number; h: number; }
export interface PluginExportRequest { exporter_id: string; board_title: string; elements: PluginExportElement[]; connectors?: PluginExportConnector[]; workspace_boards?: WorkspaceBoardSummary[]; }
export interface PluginExportOutcome { ok: boolean; filename?: string; mime_type?: string; content_utf8?: string; content_base64?: string; error?: string; }
export interface PluginUrlUnfurlRequest { unfurler_id: string; url: string; domain: string; world_x: number; world_y: number; }
export interface PluginUrlUnfurlOutcome { handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; error?: string; }
export interface PluginMcpToolCallRequest { tool_id: string; args: Record<string, unknown>; board_title?: string; selected_elements?: BoardSelectionSummary[]; }
export interface PluginMcpToolCallOutcome {
  ok: boolean;
  result_json?: unknown;
  error?: string;
  undo_label?: string;
  board_ops?: PluginBoardOp[];
  open_panel_id?: string;
  focus_element_id?: PluginIdValue;
  notice?: string;
  host_requests?: PluginHostRequest[];
}

export interface WorldElementChangeItem { element_id: PluginIdValue; change: 'upserted' | 'moved' | 'removed'; kind: string; text?: string; x: number; y: number; w: number; h: number; }
export interface PluginElementChangedEvent { board_id: string; changes: WorldElementChangeItem[]; }
export interface PluginSelectionChangedEvent { board_id: string; selected: BoardSelectionSummary[]; }
export interface PluginConnectorChangedEvent { board_id: string; connectors: PluginExportConnector[]; }

export interface MeasureTextResult { width: number; height: number; line_count: number; byte_index_at_x?: number; }
export interface HudFontMetrics { mono_advance_at_14: number; line_height_at_14: number; ascii_advances_at_14: number[]; }

export type CloudFileSyncState = 'local_only' | 'synced' | 'dirty' | 'conflict';
export interface CloudFileEntry {
  path: string;
  is_dir: boolean;
  size_bytes: number;
  modified_time: string;
  etag?: string;
  sync_state: CloudFileSyncState;
}
export interface CloudFileConflictInfo {
  path: string;
  local_modified_time: string;
  remote_modified_time: string;
  remote_content: string;
}
export interface PickedFileEntry { file_name: string; content?: string; content_base64?: string; }

export type PluginPanelInputEvent =
  | {
      type: 'mount';
      has_secret_slots: Record<string, boolean>;
      today_iso?: string;
      plugin_id?: string;
      theme_preset?: string;
      is_dark?: boolean;
      board_id?: string;
      board_title?: string;
      panel_size?: Vec2;
      initial_selection?: BoardSelectionSummary[];
      host_api_version?: string;
      panel_pos?: Vec2;
      focused?: boolean;
      viewport_size?: Vec2;
      safe_insets?: [number, number, number, number];
      scale_factor?: number;
      platform?: 'windows' | 'macos' | 'linux' | 'web' | 'android' | 'ios';
      theme_colors?: Partial<Record<UiThemeToken, Rgba8>>;
      font_metrics?: HudFontMetrics;
    }
  | { type: 'resized'; width: number; height: number }
  | { type: 'visibility_changed'; expanded: boolean; minimized: boolean }
  | { type: 'panel_focus_changed'; focused: boolean }
  | { type: 'viewport_changed'; viewport_size: Vec2; safe_insets: [number, number, number, number]; scale_factor: number }
  | { type: 'floating_dismissed'; layer_id: number }
  | { type: 'text_measured_batch'; req_id: number; results: MeasureTextResult[] }
  | { type: 'color_picked'; req_id: number; rgba: Rgba8; cancelled: boolean }
  | { type: 'theme_changed'; preset_id: string; is_dark: boolean; theme_colors?: Partial<Record<UiThemeToken, Rgba8>> }
  | { type: 'board_switched'; board_id: string; board_title: string }
  | { type: 'action_invoked'; action_id: string; target_element_id?: PluginIdValue; selected_elements?: BoardSelectionSummary[] }
  | { type: 'secrets_updated'; has_secret_slots: Record<string, boolean> }
  | { type: 'header_action_clicked'; action_id: number }
  | { type: 'viewport_scrolled'; layer_id: number; offset: Vec2; viewport_size: Vec2 }
  | { type: 'camera_changed'; layer_id: number; offset: Vec2; zoom: number }
  | { type: 'frame_tick'; now_ms: number; dt_ms: number }
  | { type: 'selection_snapshot'; req_id: number; items: BoardSelectionSummary[] }
  | { type: 'board_snapshot'; req_id: number; board_id: string; board_title: string; items: BoardSelectionSummary[]; connectors?: PluginExportConnector[]; layers?: PluginLayerSummary[]; viewport?: PluginViewportSummary }
  | { type: 'workspace_snapshot'; req_id: number; active_board_id: string; boards: WorkspaceBoardSummary[]; error?: string | null }
  | { type: 'kv_value'; req_id: number; key: string; value?: string | null; value_base64?: string }
  | { type: 'kv_keys'; req_id: number; keys: string[]; error?: string | null }
  | { type: 'kv_mutated'; req_id: number; key: string; ok: boolean; error?: string | null }
  | { type: 'http_stream_chunk'; stream_id: number; data: string; data_base64?: string }
  | { type: 'http_stream_done'; stream_id: number; status: number; headers?: Array<[string, string]>; error?: string | null }
  | { type: 'board_ops_result'; req_id: number; ok: boolean; created_ids?: PluginIdValue[]; error?: string | null }
  | { type: 'cloud_files_listed'; req_id: number; path: string; entries: CloudFileEntry[]; cloud_connected: boolean; error?: string | null }
  | { type: 'cloud_file_read'; req_id: number; path: string; content?: string | null; content_base64?: string; etag?: string | null; modified_time?: string | null; sync_state: CloudFileSyncState; error?: string | null }
  | { type: 'cloud_file_written'; req_id: number; path: string; ok: boolean; etag?: string | null; modified_time?: string | null; conflict?: CloudFileConflictInfo | null; error?: string | null }
  | { type: 'cloud_file_mutated'; req_id: number; path: string; ok: boolean; error?: string | null }
  | { type: 'clipboard_read_result'; req_id: number; text?: string | null; error?: string | null }
  | { type: 'clipboard_write_result'; req_id: number; ok: boolean; error?: string | null }
  | { type: 'fs_file_picked'; req_id: number; file_name?: string | null; content?: string | null; content_base64?: string; files?: PickedFileEntry[]; cancelled: boolean; error?: string | null }
  | { type: 'fs_file_saved'; req_id: number; ok: boolean; cancelled: boolean; error?: string | null }
  | { type: 'blob_stored'; req_id: number; blob_ref?: string | null; error?: string | null }
  | { type: 'blob_loaded'; req_id: number; blob_ref: string; bytes_base64?: string; error?: string | null }
  | { type: 'timer_fired'; timer_id: number; now_ms: number }
  | { type: 'plugin_message'; from_plugin_id: string; channel: string; payload: unknown }
  | { type: 'batch'; events: PluginPanelInputEvent[] }
  | ({ type: 'pointer_down' | 'pointer_move' | 'pointer_up' | 'pointer_cancel' | 'pointer_enter' | 'pointer_leave' } & HudPointerEvent)
  | ({ type: 'wheel' } & HudWheelEvent)
  | ({ type: 'key_down' | 'key_up' } & HudKeyEvent)
  | ({ type: 'clipboard_action' } & ClipboardAction)
  | { type: 'ime_preedit'; text: string; cursor_utf8?: [number, number] }
  | { type: 'ime_commit'; text: string }
  | { type: 'ime_disabled' }
  | { type: 'raw_text_changed'; layer_id: number; value: string; selection_utf8: [number, number] }
  | { type: 'raw_text_submit'; layer_id: number; value: string }
  | { type: 'raw_text_key_intercepted'; layer_id: number; key: HudKeyEvent }
  | { type: 'hud_drag_over' | 'hud_dropped'; surface_id: number; region_id: number; local_pos: Vec2; payload: string; label: string }
  | { type: 'dropped_on_canvas'; payload: string; world_x: number; world_y: number }
  | { type: 'file_drag_hovered'; pos: Vec2; count: number }
  | { type: 'files_dropped'; pos: Vec2; files: PickedFileEntry[] }
  | Record<string, unknown>;

export interface PluginLayerSummary { layer_id: PluginIdValue; name: string; visible: boolean; locked: boolean; active: boolean; }
export type PluginHostLifecycleEvent =
  | { type: 'board_switched'; board_id: string; board_title: string }
  | { type: 'theme_changed'; preset_id: string; is_dark: boolean }
  | { type: 'viewport_changed'; x: number; y: number; zoom: number; width: number; height: number }
  | { type: 'layers_changed'; layers: PluginLayerSummary[] }
  | { type: 'plugin_message'; from_plugin_id: string; channel: string; payload: unknown }
  | { type: 'host_reply'; reply: PluginPanelInputEvent };

export interface PluginStateMigrationResult { state: Record<string, unknown>; fallback?: PluginFallbackSummary; }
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
export interface PluginPanelOutcome { hud_scene?: HudScene; scene_patch?: HudScenePatch; host_requests?: PluginHostRequest[]; }
export interface PluginActionOutcome {
  handled: boolean;
  undo_label?: string;
  ops?: PluginBoardOp[];
  open_panel_id?: string;
  focus_element_id?: PluginIdValue;
  notice?: string;
  host_requests?: PluginHostRequest[];
}
export interface PluginToolOutcome {
  handled: boolean;
  clear_preview?: boolean;
  preview?: PluginToolPreviewShape[];
  cursor?: CursorKindName;
  deactivate_tool?: boolean;
  commit?: { undo_label: string; ops: PluginBoardOp[] };
  notice?: string;
  host_requests?: PluginHostRequest[];
}
export interface PluginImportOutcome { handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; error?: string; notice?: string; }
export interface PluginWorldEventOutcome { handled: boolean; undo_label?: string; ops?: PluginBoardOp[]; host_requests?: PluginHostRequest[]; }

export declare const ShdlTextFlags: {
  readonly Italic: 1;
  readonly Monospace: 2;
  readonly Underline: 4;
  readonly Strikethrough: 8;
};

export declare const Hud: {
  scene(panelId: string, title: string, root: KernelLayer, opts?: Partial<Omit<HudScene, 'panel_id' | 'title' | 'root'>>): HudScene;
  layer(id: number, kind: KernelLayerKind, children?: KernelLayer[], style?: LayerStyle): KernelLayer;
  flexBox(id: number, opts?: Omit<Extract<KernelLayerKind, { type: 'flex_box' }>, 'type'>, children?: KernelLayer[], style?: LayerStyle): KernelLayer;
  stackBox(id: number, children?: KernelLayer[], style?: LayerStyle): KernelLayer;
  scrollViewport(id: number, opts?: Omit<Extract<KernelLayerKind, { type: 'scroll_viewport' }>, 'type'>, children?: KernelLayer[], style?: LayerStyle): KernelLayer;
  cameraViewport(id: number, opts?: Omit<Extract<KernelLayerKind, { type: 'camera_viewport' }>, 'type'>, children?: KernelLayer[], style?: LayerStyle): KernelLayer;
  drawSurface(id: number, surfaceId: number, payload: DrawPayload, hitRegions?: KernelHitRegion[], style?: LayerStyle): KernelLayer;
  rawTextField(id: number, spec?: RawTextFieldSpec, style?: LayerStyle): KernelLayer;
  floatingLayer(layerId: number, anchor: FloatingAnchor, width: number, height: number, root: KernelLayer, opts?: Partial<Omit<HudFloatingLayer, 'layer_id' | 'anchor' | 'width' | 'height' | 'root'>>): HudFloatingLayer;
  hitRegion(regionId: number, shape: HitShape, opts?: Partial<Omit<KernelHitRegion, 'region_id' | 'shape'>>): KernelHitRegion;
};

export declare const ScenePatch: {
  patch(panelId: string, ops: ScenePatchOp[]): HudScenePatch;
  setTitle(title: string): ScenePatchOp;
  setPillBadge(pillBadge: string | null, pillBadgeTone?: BadgeTone | null): ScenePatchOp;
  setWindowStyle(windowStyle: HudWindowStyle | null): ScenePatchOp;
  setHeaderActions(headerActions: HudHeaderAction[]): ScenePatchOp;
  replaceLayer(layer: KernelLayer): ScenePatchOp;
  insertLayer(parentId: number, index: number, layer: KernelLayer): ScenePatchOp;
  removeLayer(layerId: number): ScenePatchOp;
  setLayerTransform(layerId: number, transform: Affine2D | null): ScenePatchOp;
  setLayerStyle(layerId: number, style: LayerStyle): ScenePatchOp;
  setHitRegions(layerId: number, hitRegions: KernelHitRegion[]): ScenePatchOp;
  setViewportScroll(layerId: number, offset: Vec2): ScenePatchOp;
  setViewportCamera(layerId: number, offset: Vec2, zoom: number): ScenePatchOp;
  upsertFloatingLayer(layer: HudFloatingLayer): ScenePatchOp;
  removeFloatingLayer(layerId: number): ScenePatchOp;
  invalidateDrawSurface(surfaceId: number, revision: number): ScenePatchOp;
  setShaderUniforms(update: HudShaderUniformUpdate): ScenePatchOp;
  setTextSelection(layerId: number, start: number, end: number): ScenePatchOp;
  setRawTextValue(layerId: number, value: string): ScenePatchOp;
};

export declare class ShdlBuilder {
  clippedMesh(clipRect: Rect, texture: KernelTextureRef, vertices: readonly ShdlVertex[] | ShdlVertexSoA, indices: readonly number[] | Uint32Array): this;
  vectorPath(spec: VectorPathSpec): this;
  batchQuads(texture: KernelTextureRef, quads: readonly ShdlBatchQuad[]): this;
  batchLines(lines: readonly ShdlBatchLine[]): this;
  shapedTextRun(spec: ShapedTextSpec): this;
  pushTransform(matrix: Affine2D): this;
  popTransform(): this;
  pushClipRect(rect: Rect): this;
  pushClipRounded(rect: Rect, radius: number): this;
  popClip(): this;
  finish(): Uint8Array;
}
export declare function encodeShfeFrame(outcomeJson: PluginPanelOutcome, surfaces?: readonly (readonly [number, Uint8Array])[], spsfSurfaces?: readonly (readonly [number, Uint8Array])[]): Uint8Array;

export declare const HostReq: {
  readSelection(reqId: number): PluginHostRequest;
  readBoard(reqId: number): PluginHostRequest;
  readWorkspace(reqId: number, query?: string, boardId?: string): PluginHostRequest;
  commitBoardOps(reqId: number, undoLabel: string, ops: PluginBoardOp[]): PluginHostRequest;
  kvGet(reqId: number, key: string): PluginHostRequest;
  kvSet(key: string, value: string, reqId?: number, valueBase64?: string): PluginHostRequest;
  kvDelete(key: string, reqId?: number): PluginHostRequest;
  kvList(reqId: number, prefix?: string): PluginHostRequest;
  httpStreamStart(streamId: number, method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'HEAD', url: string, opts?: { headers?: Array<[string, string]>; secret_slot?: string | null; body?: string; body_base64?: string; binary_response?: boolean }): PluginHostRequest;
  httpStreamCancel(streamId: number): PluginHostRequest;
  blobStore(reqId: number, bytesBase64: string, mimeType: string): PluginHostRequest;
  blobRead(reqId: number, blobRef: string): PluginHostRequest;
  scheduleTimer(timerId: number, delayMs: number, repeat?: boolean): PluginHostRequest;
  cancelTimer(timerId: number): PluginHostRequest;
  sendPluginMessage(targetPluginId: string, channel: string, payload: unknown): PluginHostRequest;
  openPluginSettings(section?: 'general' | 'permissions' | 'secrets'): PluginHostRequest;
  focusElement(elementId: PluginIdValue): PluginHostRequest;
  clipboardRead(reqId: number): PluginHostRequest;
  clipboardWrite(reqId: number, text: string): PluginHostRequest;
  fsPickReadFile(reqId: number, opts?: { title?: string; extensions?: string[]; binary?: boolean; multiple?: boolean }): PluginHostRequest;
  fsPickSaveFile(reqId: number, content: string, opts?: { suggested_name?: string; content_base64?: string }): PluginHostRequest;
  cloudFilesList(reqId: number, path?: string): PluginHostRequest;
  cloudFilesRead(reqId: number, path: string): PluginHostRequest;
  cloudFilesWrite(reqId: number, path: string, content: string, expectedEtag?: string | null, contentBase64?: string): PluginHostRequest;
  cloudFilesMkdir(reqId: number, path: string): PluginHostRequest;
  cloudFilesRename(reqId: number, fromPath: string, toPath: string): PluginHostRequest;
  cloudFilesTrash(reqId: number, path: string): PluginHostRequest;
  cloudFilesResolveConflict(reqId: number, path: string, choice: 'keep_local' | 'keep_remote'): PluginHostRequest;
  cloudFilesSyncNow(reqId: number): PluginHostRequest;
  showNotice(message: string, tone?: BannerTone): PluginHostRequest;
  openPanel(panelId: string): PluginHostRequest;
  closePanel(panelId?: string): PluginHostRequest;
  resizePanel(width?: number, height?: number, panelId?: string): PluginHostRequest;
  positionPanel(anchor: UiPanelAnchor, panelId?: string): PluginHostRequest;
  startWindowDrag(panelId?: string): PluginHostRequest;
  startWindowResize(edge: ResizeEdge, panelId?: string): PluginHostRequest;
  measureTextBatch(reqId: number, items: MeasureTextItem[]): PluginHostRequest;
  pickColor(reqId: number): PluginHostRequest;
  requestRepaintAfter(delayMs: number, panelId?: string): PluginHostRequest;
  subscribeFrameTick(maxFps: number, panelId?: string): PluginHostRequest;
  playAudio(voiceId: number, source: HudAudioSource, opts?: { gain?: number; pan?: number; pitch?: number; looped?: boolean }): PluginHostRequest;
  setAudioParams(voiceId: number, opts?: { gain?: number; pan?: number; pitch?: number }): PluginHostRequest;
  stopAudio(voiceId?: number): PluginHostRequest;
  invalidateHudSurface(surfaceId: number, filter?: TextureFilterMode, panelId?: string): PluginHostRequest;
  registerHudShader(spec: HudShaderRegisterSpec, panelId?: string): PluginHostRequest;
  unregisterHudShader(shaderId: number, panelId?: string): PluginHostRequest;
  setShaderUniforms(update: HudShaderUniformUpdate, panelId?: string): PluginHostRequest;
  setImeState(state: HudImeState, panelId?: string): PluginHostRequest;
  startHudDrag(spec: { payload: string; label: string; ghost_floating_layer_id?: number; allow_board_drop?: boolean }, panelId?: string): PluginHostRequest;
  cancelHudDrag(): PluginHostRequest;
  setTextSelection(layerId: number, start: number, end: number, panelId?: string): PluginHostRequest;
};

export declare const BoardOp: {
  createMindmapTree(rootTitle: string, branches: Array<{ title: string; children?: string[] }>): PluginBoardOp;
  createStickyNote(text: string, offsetX?: number, offsetY?: number, opts?: { world_coords?: boolean; surface?: PluginSurfacePatch; text_style?: PluginTextStylePatch }): PluginBoardOp;
  createMarkdownNoteCard(title: string, markdown: string, opts?: { vault_path?: string | null; offset_x?: number; offset_y?: number; x?: number; y?: number }): PluginBoardOp;
  createPluginElement(spec: Omit<Extract<PluginBoardOp, { kind: 'create_plugin_element' }>, 'kind'>): PluginBoardOp;
  createUrlCard(spec: Omit<Extract<PluginBoardOp, { kind: 'create_url_card' }>, 'kind'>): PluginBoardOp;
  createTextCard(spec: Omit<Extract<PluginBoardOp, { kind: 'create_text_card' }>, 'kind'>): PluginBoardOp;
  createShapeCard(spec: Omit<Extract<PluginBoardOp, { kind: 'create_shape_card' }>, 'kind'>): PluginBoardOp;
  createElement(spec: Omit<Extract<PluginBoardOp, { kind: 'create_element' }>, 'kind'>): PluginBoardOp;
  updateElement(elementId: PluginIdValue, patch?: Omit<Extract<PluginBoardOp, { kind: 'update_element' }>, 'kind' | 'element_id'>): PluginBoardOp;
  deleteElements(elementIds: PluginIdValue[]): PluginBoardOp;
  setSelection(elementIds: PluginIdValue[]): PluginBoardOp;
  connectCreated(fromIndex: number, toIndex: number, label?: string, opts?: { color?: string; line_style?: ConnectorLineStyle; arrow_end?: ConnectorArrowEnd }): PluginBoardOp;
  connectElements(spec: Omit<Extract<PluginBoardOp, { kind: 'connect_elements' }>, 'kind'>): PluginBoardOp;
  updateConnector(connectorId: PluginIdValue, patch?: Omit<Extract<PluginBoardOp, { kind: 'update_connector' }>, 'kind' | 'connector_id'>): PluginBoardOp;
  deleteConnector(connectorId: PluginIdValue): PluginBoardOp;
  manageLayer(op: PluginLayerOp): PluginBoardOp;
};

export interface SingularityPluginHandlers {
  renderElement?(elementId: PluginIdValue, state: Record<string, unknown>, width: number, height: number): Uint8Array;
  onElementEvent?(elementId: PluginIdValue, state: Record<string, unknown>, event: PluginElementInputEvent): PluginElementEventResult;
  onPanelEvent?(panelId: string, event: PluginPanelInputEvent): PluginPanelOutcome | Uint8Array;
  onHudDrawListRender?(panelId: string, surfaceId: number, width: number, height: number, scale: number): Uint8Array;
  onHudSurfaceRender?(panelId: string, surfaceId: number, maxW: number, maxH: number): Uint8Array;
  onPortInput?(elementId: PluginIdValue, state: Record<string, unknown>, payload: PluginPortInputPayload): PluginElementEventResult;
  onToolEvent?(toolId: string, event: PluginToolInputEvent): PluginToolOutcome;
  onImportFile?(request: PluginImportRequest): PluginImportOutcome;
  onExportBoard?(request: PluginExportRequest): PluginExportOutcome;
  onUnfurlUrl?(request: PluginUrlUnfurlRequest): PluginUrlUnfurlOutcome;
  onMcpToolCall?(request: PluginMcpToolCallRequest): PluginMcpToolCallOutcome;
  onActionTriggered?(request: PluginActionRequest): PluginActionOutcome;
  onElementChanged?(event: PluginElementChangedEvent): PluginWorldEventOutcome;
  onSelectionChanged?(event: PluginSelectionChangedEvent): PluginWorldEventOutcome;
  onConnectorChanged?(event: PluginConnectorChangedEvent): PluginWorldEventOutcome;
  onHostEvent?(event: PluginHostLifecycleEvent): PluginWorldEventOutcome;
  onStateMigrate?(elementId: PluginIdValue, fromVersion: number, toVersion: number, state: Record<string, unknown>): PluginStateMigrationResult;
  renderPixelSurface?(elementId: PluginIdValue, handle: PluginIdValue, state: Record<string, unknown>, maxW: number, maxH: number): Uint8Array;
  shaderSpec?(elementId: PluginIdValue, handle: PluginIdValue, state: Record<string, unknown>): PluginShaderSpec;
}

export declare function definePlugin(handlers: SingularityPluginHandlers): SingularityPluginHandlers;
