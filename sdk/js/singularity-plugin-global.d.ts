// Ambient global declarations for script-mode TypeScript plugins (`script_entry = "plugin.js"`).
// Auto-embedded by `singularity-plugin new --lang ts` (zero drift with `@singularity/plugin-sdk`).
declare namespace SingularitySDK {
  const ThemeToken: {
    readonly CanvasBg: 0;
    readonly ElementBg: 1;
    readonly ElementText: 2;
    readonly UiAccent: 3;
    readonly UiBorder: 4;
    readonly UiIcon: 5;
    readonly ElementHighlight: 6;
    readonly Connector: 7;
  };
  const BorderStyle: { readonly Solid: 0; readonly Dashed: 1; readonly Dotted: 2 };
  const MaskKind: { readonly None: 0; readonly Rectangle: 1; readonly Circle: 2 };
  const TextAlign: { readonly Left: 0; readonly Center: 1; readonly Right: 2 };
  const CursorKind: {
    readonly Default: 0;
    readonly Pointer: 1;
    readonly Text: 2;
    readonly Grab: 3;
    readonly Crosshair: 4;
    readonly NotAllowed: 5;
  };
  const SurfaceKind: { readonly PixelSurface: 0; readonly WgslShader: 1 };
  const HitRegionFlags: { readonly Drag: 1; readonly Wheel: 2 };
  const TextFlags: { readonly VAlignTop: 1; readonly VAlignBottom: 2; readonly Italic: 4 };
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
    encode(): Uint8Array;
  }
  const Ui: Record<string, (...args: any[]) => Record<string, unknown>>;
  const Patch: Record<string, (...args: any[]) => Record<string, unknown>>;
  const HostReq: Record<string, (...args: any[]) => Record<string, unknown>>;
  const BoardOp: Record<string, (...args: any[]) => Record<string, unknown>>;
}

interface SingularityPluginHandlers {
  renderElement?(elementId: number | string, state: Record<string, unknown>, width: number, height: number): Uint8Array;
  onElementEvent?(elementId: number | string, state: Record<string, unknown>, event: Record<string, unknown>): Record<string, unknown>;
  onPanelEvent?(panelId: string, event: Record<string, unknown>): Record<string, unknown>;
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
