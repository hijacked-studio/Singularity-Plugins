// Ambient global declarations for script-mode TypeScript plugins (`script_entry = "plugin.js"`).
// Auto-embedded by `singularity-plugin new --lang ts` (zero drift with `@singularity/plugin-sdk` v2.0.0).
declare namespace SingularitySDK {
  const ThemeToken: {
    readonly CanvasBg: 0; readonly ElementBg: 1; readonly ElementText: 2; readonly UiAccent: 3;
    readonly UiBorder: 4; readonly UiIcon: 5; readonly ElementHighlight: 6; readonly Connector: 7;
  };
  const BorderStyle: { readonly Solid: 0; readonly Dashed: 1; readonly Dotted: 2 };
  const MaskKind: { readonly None: 0; readonly Rectangle: 1; readonly Circle: 2 };
  const TextAlign: { readonly Left: 0; readonly Center: 1; readonly Right: 2 };
  const CursorKind: {
    readonly Default: 0; readonly Pointer: 1; readonly Text: 2; readonly Grab: 3;
    readonly Crosshair: 4; readonly NotAllowed: 5; readonly Grabbing: 6; readonly Move: 7;
    readonly ResizeHorizontal: 8; readonly ResizeVertical: 9; readonly ResizeNwSe: 10;
    readonly ResizeNeSw: 11; readonly ZoomIn: 12; readonly ZoomOut: 13; readonly None: 14;
  };
  const SurfaceKind: { readonly PixelSurface: 0; readonly WgslShader: 1 };
  const HitRegionFlags: { readonly Drag: 1; readonly Wheel: 2 };
  const TextFlags: {
    readonly VAlignTop: 1; readonly VAlignBottom: 2; readonly Italic: 4;
    readonly Monospace: 8; readonly NoWrap: 16;
  };
  const ShdlTextFlags: {
    readonly Italic: 1; readonly Monospace: 2; readonly Underline: 4; readonly Strikethrough: 8;
  };
  const SurfaceFlags: { readonly ExplicitRadius: 256 };
  const LogLevel: { readonly Debug: 0; readonly Info: 1; readonly Warn: 2; readonly Error: 3 };
  function log(level: number, msg: unknown): void;
  interface ColorSpec { readonly tag: 0 | 1; readonly v: readonly [number, number, number, number]; }
  function rgba(r: number, g: number, b: number, a?: number): ColorSpec;
  function themeColor(tokenId: number): ColorSpec;
  class DisplayListBuilder {
    imposter(rect: readonly [number, number, number, number], cornerRadius: number, borderWidth: number, borderStyle: number, hasShadow: boolean, fill: ColorSpec, border: ColorSpec, lodMinPx?: number): this;
    card(rect: readonly [number, number, number, number], cornerRadius: number, borderWidth: number, fill: ColorSpec, border: ColorSpec, hasShadow?: boolean, borderStyle?: number, lodMinPx?: number): this;
    shape(shapeId: number, rect: readonly [number, number, number, number], rotation: number, strokeWidth: number, fill: ColorSpec, stroke: ColorSpec, assetRef?: string | null, lodMinPx?: number): this;
    text(rect: readonly [number, number, number, number], fontSize: number, align: number, weight: number, color: ColorSpec, value: string, lodMinPx?: number, flags?: number): this;
    media(rect: readonly [number, number, number, number], assetRef: string, cornerRadius: number, maskKind?: number, opacity?: number, lodMinPx?: number): this;
    stroke(points: readonly (readonly [number, number])[], width: number, color: ColorSpec, lodMinPx?: number): this;
    surface(rect: readonly [number, number, number, number], kind: number, handle: number | string | bigint, lodMinPx?: number, radiusPx?: number): this;
    hitRegion(regionId: number, rect: readonly [number, number, number, number], cursor?: number, hoverAlpha?: number, tooltip?: string, flags?: number): this;
    finish(): Uint8Array;
  }
  class PixelSurfaceFrame {
    constructor(width: number, height: number, dirtyX?: number, dirtyY?: number, dirtyW?: number, dirtyH?: number, fullClear?: boolean);
    setPixel(x: number, y: number, r: number, g: number, b: number, a?: number): void;
    fillRect(x: number, y: number, w: number, h: number, r: number, g: number, b: number, a?: number): this;
    encode(): Uint8Array;
  }
  class SpsfEncoder extends PixelSurfaceFrame {}
  class ShdlBuilder {
    clippedMesh(clipRect: readonly [number, number, number, number], texture: Record<string, unknown>, vertices: readonly Record<string, unknown>[] | { positions: Float32Array | number[]; uvs?: Float32Array | number[]; colors: Uint8Array | number[] }, indices: readonly number[] | Uint32Array): this;
    vectorPath(spec: Record<string, unknown>): this;
    batchQuads(texture: Record<string, unknown>, quads: readonly Record<string, unknown>[]): this;
    batchLines(lines: readonly Record<string, unknown>[]): this;
    shapedTextRun(spec: Record<string, unknown>): this;
    pushTransform(matrix: readonly [number, number, number, number, number, number]): this;
    popTransform(): this;
    pushClipRect(rect: readonly [number, number, number, number]): this;
    pushClipRounded(rect: readonly [number, number, number, number], radius: number): this;
    popClip(): this;
    finish(): Uint8Array;
  }
  class ShdlEncoder extends ShdlBuilder {}
  class CanvasGradient {
    addColorStop(offset: number, color: string | readonly [number, number, number, number?]): this;
  }
  class HudCanvas2D {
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
    drawImage(texRef: Record<string, unknown>, dx: number, dy: number, dw: number, dh: number, sx?: number, sy?: number, sw?: number, sh?: number): void;
    finish(): Uint8Array;
  }
  interface WidgetOutput {
    layer: Record<string, unknown>;
    floating: Array<Record<string, unknown>>;
    shdl: Array<[number, Uint8Array]>;
    host_requests: Array<Record<string, unknown>>;
  }
  interface Signal<T> {
    (): T;
    set(next: T | ((prev: T) => T)): void;
    subscribe(fn: (val: T) => void): () => void;
  }
  const Fragment: unique symbol;
  function h(tag: string | symbol | ((props: Record<string, unknown>) => unknown), props: Record<string, unknown> | null, ...children: unknown[]): Record<string, unknown> | unknown[];
  function createSignal<T>(initial: T): Signal<T>;
  const UI: {
    defaultTheme(themeColors?: Record<string, readonly number[]>): Record<string, readonly number[]>;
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
  const Kernel: {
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
  function encodeShfeFrame(outcomeJson: Record<string, unknown>, surfaces?: readonly (readonly [number, Uint8Array])[], spsfSurfaces?: readonly (readonly [number, Uint8Array])[]): Uint8Array;
  const Hud: Record<string, (...args: any[]) => Record<string, unknown>>;
  const ScenePatch: Record<string, (...args: any[]) => Record<string, unknown>>;
  const HostReq: Record<string, (...args: any[]) => Record<string, unknown>>;
  const BoardOp: Record<string, (...args: any[]) => Record<string, unknown>>;
}

interface SingularityPluginHandlers {
  renderElement?(elementId: number | string, state: Record<string, unknown>, width: number, height: number): Uint8Array;
  onElementEvent?(elementId: number | string, state: Record<string, unknown>, event: Record<string, unknown>): Record<string, unknown>;
  onPanelEvent?(panelId: string, event: Record<string, unknown>): Record<string, unknown> | Uint8Array;
  onHudDrawListRender?(panelId: string, surfaceId: number, width: number, height: number, scale: number): Uint8Array;
  onHudSurfaceRender?(panelId: string, surfaceId: number, maxW: number, maxH: number): Uint8Array;
  onPortInput?(elementId: number | string, state: Record<string, unknown>, payload: Record<string, unknown>): Record<string, unknown>;
  onToolEvent?(toolId: string, event: Record<string, unknown>): Record<string, unknown>;
  onImportFile?(request: Record<string, unknown>): Record<string, unknown>;
  onExportBoard?(request: Record<string, unknown>): Record<string, unknown>;
  onUnfurlUrl?(request: Record<string, unknown>): Record<string, unknown>;
  onMcpToolCall?(request: Record<string, unknown>): Record<string, unknown>;
  onActionTriggered?(request: Record<string, unknown>): Record<string, unknown>;
  onElementChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onSelectionChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onConnectorChanged?(event: Record<string, unknown>): Record<string, unknown>;
  onHostEvent?(event: Record<string, unknown>): Record<string, unknown>;
  onStateMigrate?(elementId: number | string, fromVersion: number, toVersion: number, state: Record<string, unknown>): Record<string, unknown>;
  renderPixelSurface?(elementId: number | string, handle: number | string, state: Record<string, unknown>, maxW: number, maxH: number): Uint8Array;
  shaderSpec?(elementId: number | string, handle: number | string, state: Record<string, unknown>): Record<string, unknown>;
}
declare function definePlugin(handlers: SingularityPluginHandlers): SingularityPluginHandlers;
