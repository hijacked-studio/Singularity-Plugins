# Singularity Plugin Authoring Guide (Source-Blind Complete Reference)

> [!IMPORTANT]
> **100% self-contained guide for humans and AI agents.**
> You need **zero access** to Singularity's host source code to design, manifest, build, package, test, and publish **`singularity:plugin@2.0.0`** plugins using this guide together with `sdk/` and `sdk/schemas/`.

- **Contract Version**: `singularity:plugin@2.0.0` *(strictly `api_version = 2.0.x`)*
- **Core WASM Guest ABI**: v1 (`3` core exports + `18` hook exports incl. `on_hud_drawlist_render` + optional/empty-safe `on_hud_surface_render`, `singularity_load_script`, `singularity_set_memory_limit`)
- **Wire Formats**: `HudScene` / `SHDL` v1 / `SHFE` v1 · `SPDL` v1 (`0x01`–`0x06`) · `SPSF` v1 (`<= 1024×1024` board / `<= 2048×2048` Hero HUD)
- **Public SDKs & Schemas**: [sdk/rust/](../sdk/rust/), [sdk/rust/egui-guest/](../sdk/rust/egui-guest/), [sdk/js/](../sdk/js/), [sdk/schemas/](../sdk/schemas/), and `https://github.com/hijacked-studio/Singularity-Plugins/` *(production binaries ship zero built-in plugins)*

---

## 1. Feature Availability & Core Mental Model

| Surface / Feature | Status | Notes |
| :--- | :--- | :--- |
| Floating HUD Panels (`hud.panel`, UI Kernel `2.0.0`) | **IMPLEMENTED** | Retained `HudScene` (6 pure layer kinds), 0-frame `scroll_sync_group_x/y`, `FloatingLayer` (`<= 8`/panel), Binary `SHDL` v1 & 1-hop `SHFE` v1, `Frameless`/`PassThrough` chrome + 8-edge resize, reverse-Z `KernelHitRegion` (incl. `CubicBezier`), multi-touch, `set_ime_state` + `raw_text_field`, `start_hud_drag`, OS file drops, Visual Kernel Inspector |
| Custom Canvas Elements (`ElementKind::Plugin`) | **IMPLEMENTED** | Inherits transform, rotation, layers, groups, frames, connectors, search, selection, Undo/Redo; binary `SPDL` v1 DisplayList + `HitRegion`s (`~1 µs` native hit-testing, zero WASM on pan/zoom/hover/idle) |
| Hero HUD `SPSF` (`2048×2048`) & 2-Input HUD WGSL Shaders | **IMPLEMENTED** | Premultiplied-sRGB `Rgba8Unorm` `KernelTextureRef` pool (`32 MiB` global), `SHFE` `inline_spsf`, QuickJS `80 MiB` dynamic heap + 1-copy slice, pure Naga AST `hud_fragment` shaders (exact 1-based user-line errors) |
| Tier-2 Element `SPSF` (`1024×1024`) & Tier-3 Element WGSL Shaders | **IMPLEMENTED** | `SPDL` `0x06 Surface`, dirty sub-rect RGBA8, `naga`-validated `plugin_fragment` WGSL (visible/focused/FPS-capped, TDR auto-disable) |
| Timing, Typography, Eyedropper & Polyphonic `audio.output` | **IMPLEMENTED** | `request_repaint_after`, `subscribe_frame_tick` (`0..=60 FPS`), bundled `SingularityMono` + custom `.ttf`/`.woff` fonts, `measure_text_batch` (w/ caret hit-index), `pick_color`, shared-mixer polyphonic audio (`8`/plugin, `16` global voices) |
| `storage.kv`, standalone `blob.storage` & chrooted `cloud.files` | **IMPLEMENTED** | Isolated local KV (`128 MiB` max), standalone binary blobs (`1..=64 MiB`, `<= 256`/plugin, persisted across restarts), offline-first Google Drive `Singularity/Plugins/<plugin_id>/` w/ CAS conflicts |
| `net.http` / `net.local` / `secrets.inject` | **IMPLEMENTED** | SSRF & redirect-safe streaming HTTP (`5` hops, `8 MiB` max, `4` streams/plugin), blind secret injection (OS-sealed native / memory-only Web) |
| `board.read` / `board.write` / Reactive Ports / Tools / Actions | **IMPLEMENTED** | 16 `PluginBoardOp`s (1-Undo), cross-board `workspace` reads, reactive port pins + magnetic snapping (`<= 16` hops), `canvas.tool`, `[[actions]]`, `[world_subscriptions]`, `on_host_event`, `on_state_migrate`, importers/exporters/URL unfurlers, dynamic `mcp.tools` |
| `clipboard` & `fs.user_picker` | **IMPLEMENTED** | `256 KiB` clipboard (`8` ops/`2 s`); `2 MiB` extension-allowlisted file picker (Desktop/Web/Android) |
| Rust & JS/TS SDKs, `singularity-egui-guest` & Draft 2020-12 Schemas | **IMPLEMENTED** | Zero-dep `singularity-plugin-sdk` v2.0.0, `singularity-egui-guest` v2.0.0 (`egui = "=0.38.0"`), `@singularity/plugin-sdk` v2.0.0 (`HudCanvas2D`, JSX `h()`, lazy 10-widget `UI` kit), 12-subcommand `singularity-plugin` CLI |
| Official Plugin Vault (`vault-index@1`) | **IMPLEMENTED** | Dual-key Ed25519 TUF-lite catalog at `https://hijacked-studio.github.io/Singularity-Plugins/` |

> **Platform Notes**:
> - `pick_color` uses the native system eyedropper on Windows and returns `{ cancelled: true }` on macOS, Linux, Web, and Android.
> - `mcp.tools` and external `.splugin` hot-reload are Desktop-only.
> - `secrets.inject` persists in OS-sealed storage on native and ephemeral memory only on Web.
> - `net.http` on Web follows browser CORS policies and `RequestRedirect::Manual`.

### Core Mental Model
1. **Single-Instance Flyweight**: Singularity loads **1 `.wasm` instance per `plugin_id`**, not 1 per element. Keep NO mutable per-element state in WASM globals; receive `state_bytes` on each call and return updated `new_state`.
2. **Retained Binary UI**: Your plugin **never executes during pan, zoom, hover, or idle**. Emit `SPDL` v1 (canvas elements) or `HudScene`/`SHDL` v1 (HUD panels) only on mount/mutation; Singularity renders natively on the GPU.
3. **Data-Only Boards**: Boards store only JSON `state`, `blob_refs`, `caps`, and `fallback` (`title`, `subtitle`, `searchable_text`) — never executable `.wasm`.
4. **Atomic Undo**: Every interactive element event returning `new_state`, and every `commit_board_ops` / action / tool / import batch, commits as **1 Undo step** labeled with `undo_label`.
5. **Userland Widgets, Zero Host Restrictions**: High-level widgets (`VirtualList`, `DataTable`, `SplitDock`, `Combobox`, `MenuBar`, `RadialPieMenu`, `CodeEditor`, `NumberScrubber`, `ColorWheel`, `Modal`) and even full GUI frameworks (`egui`) live 100% in userland SDKs on top of the closed UI Kernel.

---

## 2. `.splugin` Package Format & `manifest.toml`

A `.splugin` file is a standard Stored/Deflated **ZIP archive** containing:
- `manifest.toml` (required, UTF-8 TOML, `<= 64 KiB`)
- `plugin.wasm` (required unless `script_entry` is declared, starts with `\0asm`, `<= 8 MiB`)
- `assets/...` (optional relative paths, **kebab-case, zero spaces**, `<= 512 KiB` each; JS/TS plugins set `script_entry = "plugin.js"` referencing `assets/plugin.js`)
- `SIGNATURE` (optional Ed25519 signature TOML, `<= 4096 B`)

**Hard archive caps**: max archive `16 MiB`, max entries `128`, max extracted total `16 MiB`. Rejects `..`, `.`, leading `/`, `\`, `:`, control characters, whitespace in `assets/`, duplicate ZIP central-directory entries, ZIP64, and unexpected root files. External upgrades reject semver downgrades and stripping/switching an existing Ed25519 signing identity (uninstall first).

### Identifier Rules
Applies to `id`, `element_type`, `panel_id`, `tool_id`, `slot_id`, and port `name`:
- Non-empty ASCII lowercase `[a-z0-9._-]` only; must start and end with `[a-z0-9]`; must never contain `".."`.
- Max length: `plugin_id <= 128` bytes; all other IDs `<= 64` bytes.

### Complete `manifest.toml` Example (`api_version = 2.0.0`)

> **TOML Ordering Rule**: Always place **scalar fields** (`id`, `name`, `width`, `resizable`, `window_style`, `subscribe_keyboard`, etc.) **before** any `[table]` or `[[array_of_tables]]` header.

```toml
id = "com.example.synth-panel"
name = "Synth Panel"
version = "1.0.0"
description = "UI Kernel 2.0 panel with custom SHDL visuals and polyphonic audio."

[api_version]
major = 2
minor = 0
patch = 0

[[capabilities]]
capability = "hud_panel"
max_panels = 1

[[capabilities]]
capability = "audio_output"

# Optional extra capabilities (request only what you need):
# [[capabilities]]
# capability = "render_pixel_surface"
# max_width = 2048
# max_height = 2048
#
# [[capabilities]]
# capability = "render_wgsl_shader"
# max_fps = 60
#
# [[capabilities]]
# capability = "blob_storage"
# quota_bytes = 16777216

[[hud_panels]]
panel_id = "main"
title = "Synth"
subtitle = "v2.0 Kernel"
default_size = [480.0, 320.0]
min_size = [64.0, 32.0]
max_size = [1600.0, 1000.0]
resizable = true
default_expanded = false
window_style = "frameless"      # "standard" | "compact" | "frameless"
transparent = true              # frameless only
pass_through_unhit = true       # frameless only: unhit pixels pass through to board
corner_radius = 12.0            # 0.0..=64.0 logical pt
subscribe_keyboard = true       # opt into focused keyboard isolation
accept_os_files = true          # opt into OS drag-and-drop file events
fonts = ["assets/my-mono.woff"] # <= 4 files, .ttf/.woff/.woff2/.otf, <= 2 MiB decoded SFNT
intercept_shortcuts = ["undo", "find", "save", "clipboard"] # optional, <= 8
accept_extensions = ["png", "wav"] # optional file extension filter, <= 16
default_anchor = "top_right"
# Or parameterized externally-tagged TOML inline tables:
# default_anchor = { offset = { x = 24.0, y = -16.0 } }
# default_anchor = { beside_panel = { target_panel_id = "notes", side = "right", gap = 8.0 } }
```

Use `capabilities = []` only when requesting zero capabilities. Manifests outside `api_version = 2.0.x` are rejected (`incompatible api_version ... (host supports 2.0)`).

### All 16 `PluginCapability` Variants (Tagged TOML/JSON)
- `{ capability = "board_read", scope = "selection" | "current_board" | "workspace" }`
- `{ capability = "board_write" }`
- `{ capability = "hud_panel", max_panels = 1, default_shortcut = "Ctrl+Shift+M" }` *(`max_panels` `1..=16`; shortcut requires `Ctrl`/`Cmd` or `Alt`)*
- `{ capability = "canvas_tool", tool_ids = ["my-tool"] }`
- `{ capability = "net_http", allowed_domains = ["api.openai.com"] }` *(exact HTTPS domain, no `*`, scheme, or path)*
- `{ capability = "net_local", loopback_ports = [11434] }` *(non-zero ports only)*
- `{ capability = "secrets_inject", bindings = [{ slot_id = "openai", domain = "api.openai.com", header_name = "Authorization", header_prefix = "Bearer " }] }` *(rejects `:`/whitespace/control chars and hop headers `host`, `cookie`, `proxy-authorization`, `content-length`, `transfer-encoding`, `connection`, `te`, `trailer`, `upgrade`)*
- `{ capability = "storage_kv", quota_bytes = 16777216 }` *(max `128 MiB`)*
- `{ capability = "cloud_files", quota_bytes = 67108864, allowed_extensions = ["md"] }` *(max `512 MiB`)*
- `{ capability = "render_pixel_surface", max_width = 2048, max_height = 2048 }` *(board elements clamp to `1024×1024`; Hero HUD up to `2048×2048`; grants `128 MiB` WASM memory / `80 MiB` QuickJS heap)*
- `{ capability = "render_wgsl_shader", max_fps = 60 }` *(`1..=60`)*
- `{ capability = "blob_storage", quota_bytes = 16777216 }` *(`1..=64 MiB`, `<= 256` owned blobs/plugin; grants `128 MiB` WASM memory / `80 MiB` QuickJS heap)*
- `{ capability = "audio_output" }` *(shared-mixer polyphonic audio: `8`/plugin, `16` global voices)*
- `{ capability = "mcp_tools", tool_ids = ["summarize"] }`
- `{ capability = "clipboard", read = false, write = true }`
- `{ capability = "fs_user_picker", allowed_extensions = ["csv", "json"] }`

### Surface Declaration Tables
- `[[elements]]`: `element_type`, `label`, `description?` (`<= 512 B`), `icon_asset?`, `default_size?: [w, h]` (`64..=2048`), `min_size?: [w, h]`, `rotatable?`, `aspect_locked_by_default?`, `connectable?` (default `true`), `schema_version?` (default `1`), `ui_icon?`, `default_subtitle?`, `default_searchable_text?`, `[elements.default_state]`, `[elements.state_schema]` (strict JSON Schema `<= 16 KiB`: root `"type": "object"`, explicit `properties`, explicit array `items`, no `$ref`/`$defs`/opaque objects; validates `default_state` at load and live MCP writes), `[[elements.ports]]` (`name`, `direction: "input"|"output"|"bidirectional"`, `value_kind: "any"|"number"|"text"|"bool"|"json"|"color"`, `label`).
- `[[hud_panels]]`: `panel_id`, `title`, `subtitle?`, `description?` (`<= 512 B`), `icon_asset?`, `ui_icon?`, `default_shortcut?`, `default_size?`, `min_size?`, `max_size?`, `resizable?`, `default_expanded?`, `window_style?: "standard"|"compact"|"frameless"`, `transparent?`, `pass_through_unhit?`, `corner_radius?` (`0..=64`), `subscribe_keyboard?`, `accept_os_files?`, `fonts?`, `intercept_shortcuts?`, `accept_extensions?`, `default_anchor?`.
- `[[canvas_tools]]`: `tool_id`, `label`, `description?` (`<= 512 B`), `icon_asset?`, `ui_icon?`, `cursor?` (**PascalCase**: `"Default"|"Pointer"|"Text"|"Grab"|"Crosshair"|"NotAllowed"`), `shortcut_hint?`.
- `[[importers]]`: `importer_id`, `label`, `description?` (`<= 512 B`), `format_hint?` (`<= 512 B`, expected input syntax/structure), `extensions` (`1..=16` lowercase `[a-z0-9]`, no leading dot), `mime_types?`.
- `[[exporters]]`: `exporter_id`, `label`, `description?` (`<= 512 B`), `extension` (single lowercase `[a-z0-9]`, no leading dot), `mime_type`.
- `[[url_unfurlers]]`: `unfurler_id`, `label`, `description?` (`<= 512 B`), `path_hint?` (`<= 256 B`, e.g. `"/{owner}/{repo}/issues/{number}"`), `domains` (`1..=16` exact HTTPS hostnames).
- `[[mcp_tools]]`: `tool_id` (`plugin__<plugin_slug>__<tool_slug>`, `<= 64 B`), `description`, `input_schema` (strict JSON Schema: root `"type": "object"`, explicit `properties`, every `required` key inside `properties`, explicit array `items`, **NO** `$ref`/`$defs`/opaque objects/untyped arrays), `read_only?`, `destructive?`.
- `[[actions]]` (`<= 32`): `action_id`, `label`, `description?` (`<= 512 B`), `surfaces` (`"element_toolbar"|"context_menu"|"radial_menu"|"command_palette"`), `target?: "any"|"selection"|"own_elements"`, `element_types?`, `icon_asset?`, `ui_icon?`, `shortcut_hint?`, `destructive?`.
- `[world_subscriptions]`: `element_kinds?` (`<= 16` slugs: `"sticky_note"|"text"|"shape"|"mindmap"|"url"|"frame"|"checklist"|"kanban"|"table"|"plugin"|"element"|"*"`), `selection?`, `connectors?`, `board_switched?`, `theme_changed?`, `viewport_changed?`, `layers_changed?`, `plugin_messages?`.

---

## 3. Core WASM Guest ABI v1

A plugin exports `memory`, `singularity_abi_version`, `singularity_alloc`, and `singularity_dealloc`, plus the hook exports matching its declared surfaces.

| Export Name | Signature | Behavior |
| :--- | :--- | :--- |
| `memory` | linear memory | `32 MiB` default (`128 MiB` elevated when backing capability is granted) |
| `singularity_abi_version` | `() -> i32` | MUST return `1` |
| `singularity_alloc` | `(len: i32) -> i32` | Returns non-zero pointer or `0` on OOM |
| `singularity_dealloc` | `(ptr: i32, len: i32)` | Frees host-allocated **input** buffers only |
| `on_element_render` | `(elem_id: i64, state_ptr: i32, state_len: i32, w: f32, h: f32) -> i64` | Returns `SPDL` v1 bytes (`<= 256 KiB`) |
| `on_element_event` | `(elem_id: i64, state_ptr: i32, state_len: i32, ev_ptr: i32, ev_len: i32) -> i64` | Returns JSON `PluginElementEventResult` (`<= 128 KiB`) |
| `on_panel_event` | `(panel_ptr: i32, panel_len: i32, ev_ptr: i32, ev_len: i32) -> i64` | Returns JSON `PluginPanelOutcome` (`<= 6 MiB`) or binary `SHFE` v1 (`<= 20 MiB`) |
| `on_hud_drawlist_render` | `(panel_ptr: i32, panel_len: i32, surface_id: i32, w: f32, h: f32, scale: f32) -> i64` | Optional pull hook returning `SHDL` v1 bytes (`<= 4 MiB`) |
| `on_hud_surface_render` | `(panel_ptr: i32, panel_len: i32, surface_id: i32, max_w: i32, max_h: i32) -> i64` | Optional & empty-safe pull hook returning `SPSF` v1 bytes (`<= 16 MiB + 32 B`) |
| `on_port_input` | `(elem_id: i64, state_ptr: i32, state_len: i32, port_ptr: i32, port_len: i32) -> i64` | Returns JSON `PluginElementEventResult` (`<= 128 KiB`) |
| `on_tool_event` | `(tool_ptr: i32, tool_len: i32, ev_ptr: i32, ev_len: i32) -> i64` | Returns JSON `PluginToolOutcome` (`<= 256 KiB`) |
| `on_import_file` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginImportOutcome` (`<= 256` ops) |
| `on_export_board` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginExportOutcome` (`<= 4 MiB`) |
| `on_unfurl_url` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginUrlUnfurlOutcome` |
| `on_mcp_tool_call` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginMcpToolCallOutcome` (`<= 512 KiB`) |
| `on_pixel_surface_render` | `(elem_id: i64, handle: i64, state_ptr: i32, state_len: i32, max_w: i32, max_h: i32) -> i64` | Returns element `SPSF` v1 (`<= 4 MiB + 32 B`) |
| `on_shader_spec` | `(elem_id: i64, handle: i64, state_ptr: i32, state_len: i32) -> i64` | Returns JSON `PluginShaderSpec` (`<= 40 KiB`) |
| `on_action_triggered` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginActionOutcome` |
| `on_element_changed` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginWorldEventOutcome` (`<= 64` items) |
| `on_selection_changed` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginWorldEventOutcome` |
| `on_connector_changed` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginWorldEventOutcome` (`<= 128` items) |
| `on_host_event` | `(req_ptr: i32, req_len: i32) -> i64` | Returns JSON `PluginWorldEventOutcome` (`host_requests` supported) |
| `on_state_migrate` | `(elem_id: i64, from_ver: i32, to_ver: i32, state_ptr: i32, state_len: i32) -> i64` | Returns JSON `PluginStateMigrationResult { state, fallback? }` (`<= 128 KiB`) |
| `singularity_load_script` | `(script_ptr: i32, script_len: i32) -> i32` | Used by the shared QuickJS-in-WASM runner (`0` = ok) |
| `singularity_set_memory_limit` | `(max_bytes: i32)` | Scales QuickJS heap (`24 MiB` default, `80 MiB` elevated) |

### Packing Rule, Optional Imports & Sandbox Behavior
- **Return packing**: `((ptr as u64) | ((len as u64) << 32)) as i64`. Host copies synchronously, then frees input buffers only (never guest-owned output scratch buffers).
- **Optional host imports**:
  - `env.singularity_log(level: i32, ptr: i32, len: i32)` (`0..=1` debug, `2` warn, `3+` error; `2048 B`, `32/s`, secrets/emails redacted)
  - `env.singularity_now_ms() -> f64` (UTC ms; wired to QuickJS `Date.now()`)
  - `env.singularity_random_u64() -> i64` (CSPRNG; wired to QuickJS `Math.random()`)
- **Fuel, timeouts & Web parity**: `120_000_000` fuel per call (`Mount` gets `4×` headroom); `100 ms` interactive / `5 s` Desktop background timeout; Web runs 1 Dedicated Web Worker per plugin with Transferable `ArrayBuffer`s (`BigInt` `u64` IDs, `15 s` load / `5 s` call worker-termination timeout).
- **Clean post-trap recovery & quarantine**: If a call hits an abrupt trap (out-of-fuel, timeout, memory limit, or `unreachable`), the host discards the poisoned instance, re-instantiates a clean sandbox, cancels active ticks/audio/captures, and re-sends `Mount` to expanded panels. **3 crashes within 10 seconds** (or a failed recovery) quarantine the plugin until reloaded.

---

## 4. Floating HUD Panels — UI Kernel v2.0

### Window Geometry, Chrome & `FloatingLayer`
- **Outer vs. inner panel size contract**:
  - `manifest.toml` `default_size` / `min_size` / `max_size` and `HostRequest::resize_panel(panel_id?, width?, height?)` operate on the **outer panel window size** (pass `null`/`None` for an axis to preserve the user's current outer dimension).
  - `mount.panel_size` and `resized { width, height }` always report the **inner usable content viewport size** (exact `content_rect` available to `scene.root`, excluding `Standard`/`Compact` frame padding, native header bar, subtitle row, divider, and any error/quarantine banner; identical to outer size on `Frameless`; origin `(0, 0)` matches `panel_pos`).
- **Size bounds**: `standard`/`compact`: `120..=3840 × 56..=2160` pt. `frameless`: `64..=3840 × 32..=2160` pt. Always clamped inside `94%` of safe viewport rect minus Android soft-keyboard inset.
- **Header actions & minimized badge**: `header_actions` (`maxItems: 3`) render left-to-right in declaration order `[0, 1, 2]` next to Minimize & Close. `pill_badge` / `pill_badge_tone` render on the minimized floating pill.
- **Non-blocking `frameless`**: When `pass_through_unhit = true`, pixels outside non-`pass_through` hit regions pass straight through to Singularity's board canvas. A host-owned hover micro-pill always provides drag/minimize/close access.
- **Coexistence with Settings**: Non-modal top-right overlays (Settings, Theme Studio) coexist with plugin panels via per-layer occlusion — clicking inside a visible plugin window focuses it normally; clicking Settings raises Settings and unfocuses the plugin. Host blocking modals suppress all plugin input and `FloatingLayer`s.
- **Initial `default_anchor` & `position_panel` (`UiPanelAnchor`, externally tagged)**: On first open (when no user-saved position exists), all 9 variants place the panel inside the safe viewport and populate `mount.panel_pos` on frame 0 without consuming the geometry rate-limit budget. Saved user positions always take priority.
  - Simple string variants: `"top_left"`, `"top_center"`, `"top_right"`, `"bottom_left"`, `"bottom_center"`, `"bottom_right"`, `"center"`.
  - Parameterized JSON objects: `{"offset":{"x":24.0,"y":-16.0}}` (`x` in `±7680`, `y` in `±4320`) or `{"beside_panel":{"target_panel_id":"notes","side":"right","gap":8.0}}` (`side`: `"left"|"right"|"top"|"bottom"`, `gap`: `0..=256`, default `0.0`).
- **Close (`×`) vs. Minimize (`−`) lifecycle**: Closing (`×`) unmounts the panel's scene, clears ephemeral `SHDL`/GPU caches, and sends `visibility_changed { expanded: false }` while keeping guest WASM memory alive; reopening delivers a fresh `mount` containing current theme, size, board, viewport, and secret-slot state (so plugins should return their full `SHFE` scene on `mount` and re-register any dynamic GPU resources/shaders). Minimizing (`−`) keeps the scene resident for instant restore and sends `visibility_changed { expanded: true, minimized: true/false }`.
- **`FloatingLayer`** (`<= 8`/panel): Viewport-clamped menus/popovers/tooltips/modals escaping parent clip rects (`placement`: `"bottom_start"|"bottom"|"top"|"left"|"right"|"center_overlap"`, `focus_policy`: `"passive"|"preserve_owner_focus"|"trap_focus"`, `backdrop`: `click_outside_dismiss` etc.). `trap_focus` absorbs clicks outside the floating modal across its owner panel (or viewport for `viewport_center`), blocks background viewport gestures, and isolates keyboard input while keeping `Ctrl+Q`/`Ctrl+W`/`Ctrl+K` host-owned. `preserve_owner_focus` keeps focus on an active `raw_text_field` when interacting with the popup.

### Retained `HudScene`, 6 `KernelLayerKind`s & `HudScenePatch`
```json
{
  "hud_scene": {
    "panel_id": "main",
    "title": "Synth",
    "pill_badge": "LIVE",
    "pill_badge_tone": "accent",
    "window_style": { "chrome": "standard", "transparent": false, "pass_through_unhit": false, "corner_radius": 10.0, "show_border": true, "show_shadow": true },
    "header_actions": [{ "id": 100, "icon": "pin", "icon_asset": null, "tooltip": "Pin", "active": false, "disabled": false }],
    "floating_layers": [],
    "input": { "wants_keyboard": true, "intercept_shortcuts": ["undo", "find", "save", "clipboard"], "accept_os_files": false, "accept_extensions": [] },
    "root": {
      "id": 1,
      "kind": { "type": "flex_box", "direction": "column", "gap": [0.0, 6.0], "column_tracks": [], "justify": "start", "align": "stretch" },
      "style": { "width": { "kind": "fill" }, "height": { "kind": "fill" }, "padding": [8.0, 8.0, 8.0, 8.0], "opacity": 1.0, "clip": { "kind": "none" } },
      "children": [
        {
          "id": 2,
          "kind": { "type": "draw_surface", "surface_id": 1, "payload": { "kind": "shdl_surface", "surface_id": 1, "revision": 1 }, "hit_regions": [] }
        }
      ]
    }
  },
  "scene_patch": null,
  "host_requests": []
}
```
- **`flex_box`**: `direction` (`"row"|"column"|"wrap"|"grid"`), `gap: [gx, gy]`, `column_tracks` (`1..=32` of `px`/`fr`/`auto`), `justify`/`align` (`"start"|"center"|"end"|"stretch"|"space_between"`). `width: auto|fill` with `flex_grow > 0` uses `0.0` flex-basis.
- **`stack_box`**: overlays children with `style.position` (`left/top/right/bottom/z_index`).
- **`scroll_viewport`**: `vertical`, `horizontal`, `virtual_content_size?`, `scrollbar` (`"auto"|"hidden"|"custom"`), `scroll_offset?`, **0-frame `scroll_sync_group_x/y`** (all siblings sharing a group ID move on the exact same frame before paint). Respects occlusion, blocking modals, and `trap_focus`; supports mouse wheel, touch-drag scrolling, and interactive draggable/clickable vertical and horizontal scrollbars (`scrollbar: "auto"`).
- **`camera_viewport`**: `offset: [x, y]`, `zoom`, `min_zoom`, `max_zoom`, `lock_x`, `lock_y`, `scroll_sync_group_x/y`. Respects occlusion/modals; primary drag panning skips active pointer captures, scrollbar drags, and hits over `interactive` or window-action regions so dragging nodes never pans the camera.
- **`draw_surface`**: `surface_id`, `payload` (`{ "kind": "shdl_surface", "surface_id", "revision" }` OR `{ "kind": "inline", "commands": DrawCommand[] }`), `hit_regions`. Ancestor `clip: { kind: "rounded_rect", radius }` layers and nested `push_clip_rounded` commands intersect as convex polygons for meshes and `batch_lines`.
- **`raw_text_field`**: chromeless host-buffered input (`value <= 65,536 B`, `placeholder?`, `font_size`, `font_asset?`, `monospace`, `color`, `caret_color?`, `selection_color?`, `multiline`, `password`, `read_only`, `intercept_keys <= 32`) with custom caret/selection styling and 0-ms local echo emitting `raw_text_changed`, `raw_text_submit`, `raw_text_key_intercepted`.
- **Inline `DrawCommand` (`"op"` tag — prefer binary `SHDL` v1 for throughput & smaller frames)**:
  - `{"op":"rect","rect":[x,y,w,h],"fill"?:KernelPaint,"stroke"?:StrokeStyle}`
  - `{"op":"rounded_rect","rect":[x,y,w,h],"radius":r,"fill"?:KernelPaint,"stroke"?:StrokeStyle}`
  - `{"op":"vector_path","spec":{"content_hash":u64,"commands":PathCommand[],"fill_rule"?:"non_zero"|"even_odd","fill"?:KernelPaint,"stroke"?:StrokeStyle}}`
  - `{"op":"line","p0":[x,y],"p1":[x,y],"width":f32,"rgba":[r,g,b,a]}`
  - `{"op":"text","spec":{"pos":[x,y],"text":str,"font_size":f32,"weight"?:400,"flags"?:u8,"font_asset"?:str,"color":[r,g,b,a],"max_width"?:f32,"align"?:"left"|"center"|"right"}}` *(`flags`: `1` Italic, `2` Monospace, `4` Underline, `8` Strikethrough)*
  - Stack ops: `{"op":"push_transform","matrix":[a,b,c,d,e,f]}`, `{"op":"pop_transform"}` (`<= 16`), `{"op":"push_clip_rect","rect":[x,y,w,h]}`, `{"op":"push_clip_rounded","rect":[x,y,w,h],"radius":r}`, `{"op":"pop_clip"}` (`<= 8`).
  - **`KernelPaint`**: `{"kind":"solid","rgba":[r,g,b,a]}` | `{"kind":"linear_gradient","p0":[x,y],"p1":[x,y],"stops":GradientStop[]}` | `{"kind":"radial_gradient","center":[x,y],"radius":r,"stops":GradientStop[]}` | `{"kind":"conic_gradient","center":[x,y],"start_angle":rad,"stops":GradientStop[]}` (`2..=16` stops of `{"offset":0..1,"rgba":[r,g,b,a]}`).
  - **`StrokeStyle`**: `{"width":f32,"paint":KernelPaint,"cap"?:"butt"|"round"|"square","join"?:"miter"|"round"|"bevel","dash"?:f32[]}`.
  - **`PathCommand`** (`<= 1,024`): `{"op":"move_to","p":[x,y]}` | `{"op":"line_to","p":[x,y]}` | `{"op":"quad_to","ctrl":[x,y],"to":[x,y]}` | `{"op":"cubic_to","ctrl1":[x,y],"ctrl2":[x,y],"to":[x,y]}` | `{"op":"arc_to","center":[x,y],"radius":r,"start_angle":rad,"end_angle":rad}` | `{"op":"close"}`.
- **`HudScenePatch` (`<= 512` ops)**: `set_title`, `set_pill_badge`, `set_window_style`, `set_header_actions`, `replace_layer`, `insert_layer`, `remove_layer`, `set_layer_transform`, `set_layer_style`, `set_hit_regions`, `set_viewport_scroll`/`set_viewport_camera` (echo-protected during active gestures), `upsert_floating_layer`, `remove_floating_layer`, `invalidate_draw_surface`, `set_shader_uniforms`, `set_text_selection`, `set_raw_text_value`.
- **Scene caps**: `<= 8,192` layers, depth `<= 48`, unique `u32` IDs across `root`/`header_actions`/`floating_layers`, `<= 512` hit regions/layer, `<= 1,024` inline commands.

### Binary `SHDL` v1 & 1-Hop `SHFE` v1
- **`SHDL` v1** (`<= 4 MiB`, `<= 8,192` cmds): 12-byte LE header (`magic = 0x5348444C`, `version = 1`, `reserved = 0`, `cmd_count: u32`). `ShdlVertex` (20 B): `pos: [f32; 2]`, `uv: [f32; 2]`, `rgba: [u8; 4]` (premultiplied sRGB). Opcodes: `0x01 ClippedMesh`, `0x02 VectorPath` (cached by `(layer_id, hash)` where the host mixes `content_hash`, `fill_rule`, `fill`, and `stroke` so theme/state color changes never reuse stale meshes; `ShdlWriter::rounded_rect` also salts paint bytes), `0x03 BatchQuads`, `0x04 BatchLines`, `0x05 ShapedTextRun`, `0x06/0x07 Push/PopTransform` (`<= 16`), `0x08 PushClipRect`, `0x09 PushClipRounded` (Sutherland-Hodgman), `0x0A PopClip` (`<= 8`, balanced to `0`). Caps: `65,536` verts / `131,072` indices per mesh, `131,072` / `262,144` per frame, `8,192` items per batch.
- **`ShapedTextSpec` anchor convention**: `pos` is `[anchor_x, top_y]` (`top_y` = top edge vertically, NOT center or baseline; `anchor_x` = left, center, or right edge per `align`).
- **`SHFE` v1** (`<= 20 MiB` total, JSON `<= 6 MiB`): 16-byte LE header (`magic = 0x53484645`, `version = 1`, `surface_count: u16`, `json_len: u32`, `spsf_count: u16`, `reserved: u16 = 0`), followed by outcome JSON, `surface_count` `(surface_id, byte_len, shdl_bytes)`, and up to `8` `(surface_id, byte_len, spsf_bytes)` inline `SPSF` frames.

### Unified GPU Textures (`KernelTextureRef`) & 2-Input HUD WGSL Shaders
- **`KernelTextureRef` (`"kind"` tag)**:
  - `{"kind":"white"}`
  - `{"kind":"dynamic_surface","surface_id":u32}` *(`SPSF` v1 `<= 2048×2048`, `<= 4`/plugin, `<= 16 MiB`/plugin, `<= 32 MiB` global VRAM)*
  - `{"kind":"shader_output","shader_id":u32}` *(`<= 8`/plugin)*
  - `{"kind":"package_asset","path":"foo.png"}` *(or `"assets/foo.png"`, `<= 1024 px`)*
  - `{"kind":"blob","blob_ref":"blob://<64-hex>"}` *(`<= 1024 px`, `<= 32` global LRU)*
  - All textures are premultiplied-sRGB `Rgba8Unorm`. Asset paths in `package_asset.path`, `font_asset`, and `play_audio` `asset.path` accept either `"foo.ext"` or `"assets/foo.ext"`.
- **Dynamic `SPSF` pull (`on_hud_surface_render`)**: Optional and empty-safe (`0` bytes is a clean no-op). Returning dirty sub-rects lets the host automatically rehydrate missing textures after collapse, LRU eviction, or GPU reset. In QuickJS, return `backing.subarray(0, 32 + dirtyBytes)` for 1-copy transfers.
- **2-Input HUD WGSL (`hud_fragment`)**:
  - `register_hud_shader`: `{"op":"register_hud_shader","panel_id"?:"main","spec":{"shader_id":1,"wgsl_source":"...","width":512,"height":512,"target_fps":60,"params0":[0,0,0,0],"params1":[0,0,0,0],"extra_params":[[0,0,0,0]],"input_a":KernelTextureRef,"input_b":KernelTextureRef,"filter":"linear"|"nearest"}}` *(`shader_id >= 1`, `width/height` `1..=2048`, `target_fps` `0..=60`, `extra_params` `<= 16` `vec4<f32>`, `filter` defaults `"linear"`)*.
  - `set_shader_uniforms` (host request wraps `update`): `{"op":"set_shader_uniforms","panel_id"?:"main","update":{"shader_id":1,"params0"?:vec4,"params1"?:vec4,"extra_params"?:vec4[],"input_a"?:KernelTextureRef,"input_b"?:KernelTextureRef}}`.
  - `scene_patch` `set_shader_uniforms` (**flattened** at op root, no `update` wrapper): `{"op":"set_shader_uniforms","shader_id":1,"params0"?:vec4,"params1"?:vec4,"extra_params"?:vec4[],"input_a"?:KernelTextureRef,"input_b"?:KernelTextureRef}`.
  - `unregister_hud_shader`: `{"op":"unregister_hud_shader","panel_id"?:"main","shader_id":1}`.
  - Supply only `fn hud_fragment(in: HudFragmentInput) -> vec4<f32>` returning **straight-alpha sRGB** `[0, 1]`. Fields: `uv`, `time_sec`, `size_px`, `pointer_uv`, `pointer_down`, `dpr`, `frame`, `params0`, `params1`. Helpers: `hud_extra_param(0u..15u)`, `sample_input(uv)`, `sample_input_b(uv)`. Validated purely on Naga's AST (comments/identifiers are never keyword-blocked): `<= 64` funcs, `<= 8,192` exprs, loop depth `<= 3` / total `<= 16`, call depth `<= 12`, `<= 128` call sites/fn, `<= 16 KiB` locals/consts; forbids `override`, recursion, extra entry points, custom globals, atomics, barriers, dynamic arrays, ray queries, and subgroups. Errors report exact 1-based user line numbers in `panel.error`.

### Reverse-Z Input, Focus Isolation, IME, Drag & Services
- **`KernelHitRegion`** (`<= 512`/layer, reverse paint order, inverted affine matrix): `shape` (`rect`, `rounded_rect`, `circle`, `polygon`, `polyline`, `cubic_bezier` 24-segment tube test), `role` (`interactive`, `pass_through`, `window_drag`, `window_resize`), `cursor` (`0..=14`, PascalCase or snake_case), optional `hover_tint`, `active_tint`, `tooltip`, `semantics` (`button|checkbox|slider|text_input|cell|tab|menu_item`).
- **Coalescing & captures**: Captured pointers stream **unclamped** coords outside panel bounds. While a call is in flight, incoming events coalesce into `batch { events }` (`<= 64`); same-pointer/region `pointer_move`s fold into `motion_samples` (`<= 64`); `wheel` deltas sum.
- **Keyboard isolation**: Focused panels with `subscribe_keyboard` / `input.wants_keyboard` / `raw_text_field` / active `set_ime_state` isolate board shortcuts while preserving unconditionally host-owned escape chords (`Ctrl+Q/W/K` + panel toggle shortcut). `intercept_shortcuts` (`<= 8`) opts into `"undo"`, `"find"`, `"save"`, `"clipboard"`.
- **IME, drag & file drops**: `set_ime_state` (`cursor_rect`, `purpose`, `surrounding_text <= 4,096 B`, `selection_utf8`) drives Desktop & Android IME (`ime_preedit`, `ime_commit`, `ime_disabled`). `start_hud_drag` (`payload <= 16 KiB`, `label <= 128 B`, `ghost_floating_layer_id?`, `allow_board_drop`) renders the referenced floating layer as a non-interactive drag ghost (suppressed in place while dragging, falling back to a text pill) and emits `hud_drag_over`, `hud_dropped`, and `dropped_on_canvas`. `accept_os_files` + `accept_extensions` emit `file_drag_hovered` and `files_dropped`.
- **Timing, fonts, eyedropper & audio**:
  - `request_repaint_after` (`0..=60_000 ms` one-shot, `0` idle wakeups), `subscribe_frame_tick` (`0..=60 FPS`, pauses on collapse/minimize/blur/suspend, EMA `> 4 ms` steps `60 → 30 → 15`), bundled `SingularityMono` + custom fonts (`<= 4`, `<= 2 MiB` SFNT), `pick_color`.
  - **`measure_text_batch`** (`<= 256` runs): `{"op":"measure_text_batch","req_id":1,"items":[{"text":"hello","font_size":14.0,"monospace"?:false,"font_asset"?:"assets/mono.woff","max_width"?:240.0,"query_x"?:32.0}]}` *(`font_size`: `6..=192`, `text <= 256 KiB`, `max_width > 0`, `query_x >= 0` returns caret `byte_index_at_x` in `text_measured_batch.results[]`)*.
  - **Polyphonic `audio.output`** (`8`/plugin & `16` global voices, auto-stopped on collapse/disable/reload/quarantine/revoke/suspend/exit):
    - `play_audio`: `{"op":"play_audio","voice_id":1,"source":HudAudioSource,"gain"?:1.0,"pan"?:0.0,"pitch"?:1.0,"looped"?:false}` *(`voice_id >= 1`, `gain` `0.0..=2.0`, `pan` `-1.0..=1.0`, `pitch` `0.25..=4.0`)*.
    - `HudAudioSource` (`"kind"` tag): `{"kind":"asset","path":"sfx/click.wav"}` (`<= 4 MiB`), `{"kind":"blob","blob_ref":"blob://<64-hex>"}` (`<= 4 MiB`), `{"kind":"pcm_f32","sample_rate":48000,"channels":2,"samples_base64":"..."}`, `{"kind":"pcm_i16","sample_rate":22050,"channels":1,"samples_base64":"..."}` *(PCM raw `<= 1 MiB`, `8,000..=96,000 Hz`, `1` or `2` channels)*.
    - `set_audio_params`: `{"op":"set_audio_params","voice_id":1,"gain"?:f32,"pan"?:f32,"pitch"?:f32}`. `stop_audio`: `{"op":"stop_audio","voice_id"?:1}` *(omit `voice_id` to stop all voices)*.
- **Visual Kernel Inspector**: Toggle **Kernel Inspector** inside **Plugin Diagnostics** to overlay layer wireframes, `HitRegion` shapes, scroll-sync badges, IME cursor rects, and live vertex/texture counts.

### Complete `PluginPanelInputEvent` Reference (`"type"` snake_case tag)

| Event `type` | Fields |
| :--- | :--- |
| `mount` | `has_secret_slots`, `today_iso?`, `plugin_id?`, `theme_preset?`, `is_dark`, `board_id?`, `board_title?`, `panel_size?` *(inner content rect)*, `initial_selection?`, `host_api_version?`, `panel_pos?`, `focused`, `viewport_size?`, `safe_insets?` *(`[top, right, bottom, left]`)*, `scale_factor?`, `platform?` *(`"windows"\|"macos"\|"linux"\|"web"\|"android"\|"ios"`)*, `theme_colors?`, `font_metrics?` |
| `resized` | `width`, `height` *(inner content viewport size)* |
| `visibility_changed` | `expanded`, `minimized` |
| `panel_focus_changed` | `focused` |
| `viewport_changed` | `viewport_size`, `safe_insets`, `scale_factor` |
| `floating_dismissed` | `layer_id` |
| `theme_changed` | `preset_id`, `is_dark`, `theme_colors?` |
| `board_switched` | `board_id`, `board_title` |
| `action_invoked` | `action_id`, `target_element_id?`, `selected_elements?` |
| `secrets_updated` | `has_secret_slots` |
| `header_action_clicked` | `action_id` |
| `viewport_scrolled` | `layer_id`, `offset: [x, y]`, `viewport_size: [w, h]` |
| `camera_changed` | `layer_id`, `offset: [x, y]`, `zoom` |
| `frame_tick` | `now_ms`, `dt_ms` |
| `batch` | `events: PluginPanelInputEvent[]` (`<= 64`) |
| `pointer_down\|move\|up\|cancel\|enter\|leave` | `surface_id`, `region_id`, `pointer_id`, `pointer_kind` *(`"mouse"\|"touch"\|"pen"`)*, `button` *(`"none"\|"primary"\|"secondary"\|"middle"\|"back"\|"forward"`)*, `buttons_mask`, `click_count`, `local_pos`, `panel_pos`, `modifiers`, `pressure?`, `tilt?`, `motion_samples?` *(`[x, y, pressure][]`)* |
| `wheel` | `surface_id`, `region_id`, `local_pos`, `delta_px: [dx, dy]`, `pinch_zoom?`, `rotation_deg?`, `modifiers` |
| `key_down\|key_up` | `code`, `key`, `text?`, `repeat`, `modifiers` *(`{ shift, ctrl, alt, meta }`)* |
| `clipboard_action` | `action` *(`"copy"\|"cut"\|"paste"`)*, `text?` *(on `"paste"`)* |
| `ime_preedit` / `ime_commit` / `ime_disabled` | `text`, `cursor_utf8?: [s, e]` / `text` / *(none)* |
| `raw_text_changed` / `raw_text_submit` / `raw_text_key_intercepted` | `layer_id`, `value`, `selection_utf8: [s, e]` / `layer_id`, `value` / `layer_id`, `key` |
| `hud_drag_over` / `hud_dropped` / `dropped_on_canvas` | `surface_id`, `region_id`, `local_pos`, `payload`, `label` / `payload`, `world_x`, `world_y` |
| `file_drag_hovered` / `files_dropped` | `pos: [x, y]`, `count` / `pos: [x, y]`, `files: [{ file_name, content?, content_base64? }]` |

> **`theme_colors` Token Keys**: Delivered on `mount` and `theme_changed` as unmultiplied sRGBA `[r, g, b, a]` values: `panel_bg`, `panel_surface`, `panel_border`, `text_primary`, `text_muted`, `accent`, `accent_fg`, `danger`, `warning`, `success`, `canvas_bg`, `input_bg`, `hover_bg`, `selection_bg`, `divider`. Note that `hover_bg` is opaque (do not pass it raw as a `HitRegion` `hover_tint`), and `Standard`/`Compact` chrome already paints `panel_bg` behind `scene.root`.

---

## 5. Canvas Elements & Binary `SPDL` v1

### `CanonicalValue` & Element Events
- `CanonicalValue`: JSON limited to `null`, `bool`, finite `number`, UTF-8 `string`, `array`, sorted-key `object` (`<= 64 KiB`, depth `<= 32`).
- **`PluginElementInputEvent`** (`<= 16 KiB`, except `host_reply` `<= 6 MiB`): `click`, `pointer_down`/`move`/`up` (requires `HIT_REGION_FLAG_DRAG = 1`), `wheel` (requires `HIT_REGION_FLAG_WHEEL = 2`), `key_down`, `ime_commit`, `resized`, `connector_attached`, `connector_detached`, `host_reply`.
- **`PluginElementEventResult`** (`<= 128 KiB`): `{ handled, undo_label?, new_state?, new_fallback?, port_outputs?, new_blob_refs?, dirty_surfaces?, open_panel_id?, host_requests? }`. Omit `new_state`/`new_fallback` to avoid pushing an Undo step.

### Binary `SPDL` v1 Layout (Little-Endian, `<= 256 KiB`)
1. **Header (16 B)**: `magic = 0x5350444C`, `version = 1`, `primitive_count` (`0..=512`), `hit_region_count` (`0..=128`), `imposter_offset = 16`, `reserved = 0`.
2. **`ColorSpec` (8 B)**: RGBA `[0, r, g, b, a, 0, 0, 0]` or Theme token `[1, tok_lo, tok_hi, 0, 0, 0, 0, 0]` (`0=CanvasBg`, `1=ElementBg`, `2=ElementText`, `3=UiAccent`, `4=UiBorder`, `5=UiIcon`, `6=ElementHighlight`, `7=Connector`).
3. **`ImposterCard` (48 B)**: `rect: [f32;4]`, `corner_radius: f32`, `border_width: f32`, `border_style: u8` (`0=Solid, 1=Dashed, 2=Dotted`), `has_shadow: u8`, `reserved: u16`, `fill: ColorSpec`, `border: ColorSpec`, `lod_min_screen_px: f32` (recommend `32.0`).
4. **Primitives** (each prefixed by `tag: u8`, `lod_min_px: u8`, `flags: u16`):
   - `0x01 Card` (44 B): `rect`, `corner_radius`, `border_width`, `border_style`, `has_shadow`, `pad: u16`, `fill`, `border`.
   - `0x02 Shape` (48 B): `shape_id: u16` (`0..=45`), `has_asset: u16`, `rect`, `rotation`, `stroke_width`, `fill`, `stroke`, `asset_off: u32`, `asset_len: u32`.
   - `0x03 Text` (40 B): `rect`, `font_size`, `align: u8` (`0/1/2`), `pad: u8`, `weight: u16`, `color`, `str_off: u32`, `str_len: u32`. Flags: `1=VAlignTop`, `2=VAlignBottom`, `4=Italic`, `8=Monospace`, `16=NoWrap`.
   - `0x04 Media` (32 B): `rect`, `asset_off`, `asset_len`, `corner_radius`, `mask_kind: u8` (`0=None, 1=Rect, 2=Circle`), `pad: [u8;3]`, `opacity` (`0..=1`).
   - `0x05 Stroke` (`16 + 8*N` B): `point_count: u16` (`<= 1024`), `pad: u16`, `width`, `color`, `points: [[f32;2]]`.
   - `0x06 Surface` (28 B): `rect`, `kind: u8` (`0=PixelSurface, 1=WgslShader`), `pad: [u8;3]`, `handle: u64`. Flags: `1<<8` explicit corner radius (low byte `px`).
5. **`HitRegion` table (`count × 32` B)**: `region_id: u32`, `local_rect: [f32;4]`, `cursor: u8`, `hover_alpha: u8`, `flags: u16` (`1=DRAG, 2=WHEEL`), `tooltip_off: u32`, `tooltip_len: u32`.
6. **String table**: `len: u32` (`<= 32,768`) + exact UTF-8 bytes; zero trailing bytes permitted.

### Built-In `shape_id` Table (`0..=45`)
`0 Rectangle`, `1 RoundedRectangle`, `2 Circle`, `3 Ellipse`, `4 Triangle`, `5 RightTriangle`, `6 Diamond`, `7 Parallelogram`, `8 Pentagon`, `9 Hexagon`, `10 Octagon`, `11 Cylinder`, `12 Star`, `13 Arrow`, `14 DoubleArrow`, `15 Trapezoid`, `16 SpeechBubble`, `17 Cloud`, `18 Cross`, `19 LeftBrace`, `20 RightBrace`, `21 ChevronRight`, `22 TagRight`, `23 Heart`, `24 Lightning`, `25 Ring`, `26 Shield`, `27 Sparkle`, `28 Teardrop`, `29 FlowDecision`, `30 FlowData`, `31 FlowDatabase`, `32 FlowTerminal`, `33 FlowPredefined`, `34 FlowPreparation`, `35 FlowManualInput`, `36 FlowManualOp`, `37 FlowDelay`, `38 FlowDisplay`, `39 FlowMerge`, `40 FlowOr`, `41 UmlActor`, `42 UmlPackage`, `43 UmlComponent`, `44 UmlNode`, `45 UmlNote`.

### Element Tier-2 `SPSF` v1 & Tier-3 `plugin_fragment` WGSL
- **`SPSF` v1** (32 B LE header + `dirty_w * dirty_h * 4` RGBA8): `magic = 0x53505346`, `version = 1`, `flags: u16` (`1 = full_clear`), `surface_w`, `surface_h`, `dirty_x`, `dirty_y`, `dirty_w`, `dirty_h` (`<= 1024×1024` board, `<= 2048×2048` Hero HUD). Return `dirty_surfaces: [<handle>]` to trigger refresh.
- **Element shader (`on_shader_spec`)**: `{ "wgsl_source": "fn plugin_fragment(uv: vec2<f32>, time_sec: f32, size_px: vec2<f32>, params0: vec4<f32>, params1: vec4<f32>) -> vec4<f32> { ... }", "target_fps": 30, "params": [0..0], "cache_key": 1 }`. `<= 32 KiB`, forbids `enable`/`requires`/`diagnostic`/`@group`/`@binding`/`@vertex`/`@fragment`/`@compute`/`var<storage|workgroup|uniform|private>`/`atomic`/`texture_`/`sampler`/`override`; `<= 32` funcs, `<= 2048` exprs, loop depth `<= 2`, total loops `<= 8`.

---

## 6. Host Services, Storage, Network & Extensions

### Key `PluginHostRequest` Ops (`<= 32`/call, `"op"` tag)
- **Board & UI**: `read_selection`, `read_board`, `read_workspace` (`64` boards / `64` items / `512` total), `commit_board_ops` (`<= 128` ops, 1 Undo), `focus_element`, `open_plugin_settings`, `show_notice` (`4/2 s`, `<= 240` chars, `4 s` toast), `open_panel`, `close_panel`.
- **HUD Kernel**: `resize_panel`, `position_panel`, `start_window_drag`, `start_window_resize`, `measure_text_batch`, `pick_color`, `request_repaint_after`, `subscribe_frame_tick`, `play_audio`, `set_audio_params`, `stop_audio`, `invalidate_hud_surface`, `register_hud_shader`, `unregister_hud_shader`, `set_shader_uniforms`, `set_ime_state`, `start_hud_drag`, `cancel_hud_drag`, `set_text_selection`.
- **Storage & Messaging**: `kv_get`, `kv_set`, `kv_delete`, `kv_list`, `blob_store`, `blob_read`, `schedule_timer`/`cancel_timer` (`<= 8`/plugin, `>= 50 ms`), `send_plugin_message` (`<= 64 KiB`, depth `<= 2`).
- **Network & Device**: `http_stream_start`/`http_stream_cancel` (`GET`/`POST`/`PUT`/`PATCH`/`DELETE`/`HEAD`, `base64` supported, `4` streams/plugin, `8 MiB` response, `5` redirect hops, safe response `headers`), `clipboard_read`/`clipboard_write` (`256 KiB`, `8/2 s`), `fs_pick_read_file`/`fs_pick_save_file` (`2 MiB`, `binary`/`multiple`).
- **Chrooted `cloud.files`** (`Singularity/Plugins/<plugin_id>/`, relative POSIX paths `<= 256 B`, depth `<= 8`, `<= 4 MiB`/file, `<= 1024` entries/dir, `allowed_extensions`):
  - Requests (plural): `cloud_files_list`, `cloud_files_read`, `cloud_files_write` (`expected_etag?`), `cloud_files_mkdir`, `cloud_files_rename`, `cloud_files_trash`, `cloud_files_resolve_conflict` (`keep_local|keep_remote`), `cloud_files_sync_now`.
  - Replies: `cloud_files_listed`, `cloud_file_read`, `cloud_file_written` (w/ `conflict?`), `cloud_file_mutated`.

### 16 `PluginBoardOp` Variants (`"kind"` tag) & Optional Sub-Objects
`create_mindmap_tree`, `create_sticky_note`, `create_markdown_note_card`, `create_plugin_element`, `create_url_card`, `create_text_card`, `create_shape_card`, `create_element` (`frame|checklist|kanban|table|doc|image|video|audio|file_card|model3d|draw|color_swatch`), `update_element` (respects locks/`parent_id`), `delete_elements`, `set_selection`, `connect_created`, `connect_elements` (auto-label `"<out>-><in>"`), `update_connector`, `delete_connector`, `manage_layer`.
- **`surface` (`PluginSurfacePatch`)**: `background?`, `background_end?`, `border_color?`, `border_width?`, `border_style?: "solid"|"dashed"|"dotted"`, `corner_radius?`, `opacity?: 0..1`, `shadow?` *(hex `"#rrggbb"`, `"#rrggbbaa"`, or `"none"`)*.
- **`text_style` (`PluginTextStylePatch`)**: `font_family?`, `font_size?: 6..256`, `color?`, `bold?`, `italic?`, `underline?`, `strikethrough?`, `align?: "left"|"center"|"right"`, `line_height?: 0.8..4.0`.
- **`caps` (`PluginElementCaps`)**: `rotatable?` (false), `aspect_locked_by_default?` (false), `min_width?` (`48`), `min_height?` (`48`), `connectable?` (true), `ports?: [{ name, direction: "input"|"output"|"bidirectional", value_kind: "any"|"number"|"text"|"bool"|"json"|"color", label? }]`.
- **`fallback` (`PluginFallbackSummary`)**: `title`, `subtitle?`, `searchable_text?`, `accent_color?: { r, g, b, a }` *(normalized floats `0..=1`)*, `preview_blob_ref?`.
- **`create_element` fields**: `element_kind`, `x?`, `y?`, `world_coords?`, `w`/`h` (`16..=8192`), `title?`, `subtitle?`, `content?`, `color?`, `asset_ref?` (`blob://<64-hex>` or `gdrive://<id>`), `items?: [{ content, completed? }]` (`<= 256`), `columns?: string[]` (`<= 64`), `rows?: string[][]` (`<= 64×64`), `points?: [x,y][]` (`<= 1024`), `stroke_width?: 0.5..64`, `surface?`, `text_style?`.
- **Connector fields**: `from_side?`/`to_side?`: `"top"|"right"|"bottom"|"left"`; `color?`; `line_style?`: `"solid"|"dashed"|"dotted"`; `arrow_end?`: `"none"|"arrow"|"point_arrow"|"diamond"|"circle"`.
- **`manage_layer.op` (`"action"` tag)**: `create { name }`, `rename { layer_id, name }`, `set_visible { layer_id, visible }`, `set_locked { layer_id, locked }`, `reorder { layer_id, index }`.
- **All 46 `shape_kind` names** (`create_shape_card` / `update_element`): `rectangle`, `rounded_rectangle`, `circle`, `ellipse`, `triangle`, `right_triangle`, `diamond`, `parallelogram`, `pentagon`, `hexagon`, `octagon`, `cylinder`, `star`, `arrow`, `double_arrow`, `trapezoid`, `speech_bubble`, `cloud`, `cross`, `left_brace`, `right_brace`, `chevron_right`, `tag_right`, `heart`, `lightning`, `ring`, `shield`, `sparkle`, `teardrop`, `flow_decision`, `flow_data`, `flow_database`, `flow_terminal`, `flow_predefined`, `flow_preparation`, `flow_manual_input`, `flow_manual_op`, `flow_delay`, `flow_display`, `flow_merge`, `flow_or`, `uml_actor`, `uml_package`, `uml_component`, `uml_node`, `uml_note`.

### SSRF, Redirect & Blind Secret Injection Rules
- **`net.http`**: `https://` port `443` only, public DNS hostname matching exact `allowed_domains`. Blocks private/loopback/link-local/CGNAT/reserved IPv4, IPv6 literals, and special/transition IPv6 ranges (`::a.b.c.d`, `::ffff:0:0:0/96`, NAT64, 6to4, Teredo, benchmarking, ORCHID, deprecated site-local, discard).
- **`net.local`**: Plaintext `http://` strictly to `127.0.0.1`/`localhost` on allowlisted non-zero ports. **Never injects secrets.**
- **Redirects & Secrets**: Max `5` hops; host diverging from secret binding `domain` fails closed. `301..=303` rewrites `POST -> GET` stripping body/entity headers on native; Web uses `RequestRedirect::Manual`. Secrets are stored in OS-sealed storage (native) or ephemeral memory only (Web); `mount` passes only `has_secret_slots: Record<string, boolean>`.

### Extension Hooks & Incoming Wire Schemas
- **Async `host_reply` variants** *(delivered directly to `on_panel_event` or wrapped as `{ type: "host_reply", reply }` to `on_element_event` / `on_host_event`)*:
  - Board: `selection_snapshot { req_id, items }`, `board_snapshot { req_id, board_id, board_title, items, connectors?, layers?, viewport? }`, `workspace_snapshot { req_id, active_board_id, boards, error? }`, `board_ops_result { req_id, ok, created_ids?, error? }`.
  - KV & Blobs: `kv_value { req_id, key, value?, value_base64? }`, `kv_keys { req_id, keys, error? }`, `kv_mutated { req_id, key, ok, error? }`, `blob_stored { req_id, blob_ref?, error? }`, `blob_loaded { req_id, blob_ref, bytes_base64?, error? }`.
  - HTTP: `http_stream_chunk { stream_id, data, data_base64? }`, `http_stream_done { stream_id, status, headers?, error? }`.
  - Cloud Files: `cloud_files_listed { req_id, path, entries: [{ path, is_dir, size_bytes, modified_time, etag?, sync_state }], cloud_connected, error? }`, `cloud_file_read { req_id, path, content?, content_base64?, etag?, modified_time?, sync_state: "local_only"|"synced"|"dirty"|"conflict", error? }`, `cloud_file_written { req_id, path, ok, etag?, modified_time?, conflict?: { path, local_modified_time, remote_modified_time, remote_content }, error? }`, `cloud_file_mutated { req_id, path, ok, error? }`.
  - Device, Text & Timing: `clipboard_read_result { req_id, text?, error? }`, `clipboard_write_result { req_id, ok, error? }`, `fs_file_picked { req_id, file_name?, content?, content_base64?, files?, cancelled, error? }`, `fs_file_saved { req_id, ok, cancelled, error? }`, `text_measured_batch { req_id, results: [{ width, height, line_count, byte_index_at_x? }] }`, `color_picked { req_id, rgba, cancelled }`, `timer_fired { timer_id, now_ms }`, `plugin_message { from_plugin_id, channel, payload }`.
- **Reactive ports (`on_port_input`)**: input `{ port, source_element_id, source_port, value }`; returns `PluginElementEventResult`. `MAX_PORT_PROPAGATION_DEPTH = 16`, `MAX_WAVE_FANOUT = 128`, cycle-guarded; emits coalesce into the originating Undo step.
- **Custom canvas tools (`on_tool_event`)**:
  - Input: `{ type: "activated"|"deactivated"|"cancel" }` | `{ type: "pointer_down"|"pointer_up", world_x, world_y, shift?, alt? }` | `{ type: "pointer_move", world_x, world_y, dragging?, shift?, alt? }` | `{ type: "key_down", key, shift?, ctrl?, alt? }`.
  - Outcome (`PluginToolOutcome`): `{ handled, clear_preview?, preview?: PluginToolPreviewShape[], cursor?, deactivate_tool?, commit?: { undo_label, ops }, notice?, host_requests? }`.
  - **`PluginToolPreviewShape`** (`<= 128` shapes, `"kind"` tag; colors use externally-tagged PascalCase `{"Rgba":[r,g,b,a]}` or `{"ThemeToken":"CanvasBg"|"ElementBg"|"ElementText"|"UiAccent"|"UiBorder"|"UiIcon"|"ElementHighlight"|"Connector"}`):
    - `{"kind":"rect","rect":[x,y,w,h],"stroke_width":f32,"dashed"?:bool,"stroke":ColorSpec,"fill"?:ColorSpec}`
    - `{"kind":"line","from":[x,y],"to":[x,y],"stroke_width":f32,"dashed"?:bool,"color":ColorSpec}`
    - `{"kind":"polyline","points":[x,y][],"stroke_width":f32,"dashed"?:bool,"color":ColorSpec}` *(`<= 512` points)*
    - `{"kind":"circle","center":[x,y],"radius":f32,"stroke_width":f32,"stroke":ColorSpec,"fill"?:ColorSpec}`
    - `{"kind":"label","pos":[x,y],"text":str,"color":ColorSpec}` *(`<= 256 B`)*
  - **`CursorKind`** (PascalCase primary or snake_case alias): `Default|Pointer|Text|Grab|Crosshair|NotAllowed|Grabbing|Move|ResizeHorizontal|ResizeVertical|ResizeNwSe|ResizeNeSw|ZoomIn|ZoomOut|None`.
- **Importers (`on_import_file`)**: input `{ importer_id, file_name, extension, mime_type?, content_utf8?, content_base64?, world_x, world_y }`. Ops use **absolute world coordinates**; returning `handled: false` or error falls back natively.
- **URL unfurlers (`on_unfurl_url`)**: input `{ unfurler_id, url, domain, world_x, world_y }`; returns `{ handled, undo_label?, ops?, error? }`. Ops use **absolute world coordinates**; returning `handled: false` or error falls back natively.
- **Exporters (`on_export_board`)**: input `{ exporter_id, board_title, elements: [{ element_id, kind, title, text, x, y, w, h }], connectors?, workspace_boards? }` (`workspace_boards` only with `BoardReadScope::Workspace`); returns `{ ok, filename?, mime_type?, content_utf8?, content_base64?, error? }`.
- **Dynamic MCP tools (`on_mcp_tool_call`)**: input `{ tool_id, args, board_title?, selected_elements? }`. Exposed as `plugin__<plugin_slug>__<tool_slug>` while desktop Singularity is running. Output (`PluginMcpToolCallOutcome`) supports `{ ok, result_json?, error?, undo_label?, board_ops?, open_panel_id?, focus_element_id?, notice?, host_requests? }` (note **`result_json`** and **`board_ops`**, not `result` / `ops`). `host_requests` (`<= 32`) execute under the plugin's granted capabilities; replies route to `open_panel_id` when a valid HUD panel is opened, or to `on_host_event` otherwise. Non-null `result_json` is returned verbatim; when `result_json` is omitted/null, the host returns `{ ok: true, opened_panel_id?, focused_element_id?, notice?, host_requests_dispatched? }`.
- **Automatic MCP feature discovery & reuse (`list_plugins` / `use_plugin`)**: Even without declaring `[[mcp_tools]]`, once a plugin is enabled (and its capabilities granted), live desktop MCP agents automatically discover all of its declared `elements` (`description`, `default_size`, `min_size`, `default_state`, `state_schema`, `schema_version`, `ports`, `rotatable`, `connectable`), `actions`, `exporters`, `importers` (`format_hint`), `url_unfurlers` (`path_hint`), `hud_panels`, `canvas_tools`, and validated `mcp_tools` via `list_plugins` (`singularity://plugins`) and `get_capabilities` (`active_plugins`). Creating `kind: "plugin"` elements live auto-hydrates manifest defaults (merging top-level keys of `plugin_state_json` into `default_state`), enforces declared `state_schema` on `create_elements`, `apply_board_plan`, and `update_elements`, and auto-syncs reactive connector ports; `use_plugin` invokes `trigger_action`, `run_exporter`, `import_file`, `unfurl_url`, `open_panel`/`close_panel`, and `activate_tool`/`deactivate_tool` under the plugin's granted capabilities and the default-closed `SINGULARITY_AGENT_ALLOWED_DIR` sandbox.
- **Declarative actions (`on_action_triggered`)**: input `{ action_id, surface, world_x, world_y, target_element_id?, selected_elements? }`. Surface on Element Toolbar, Context Menu, Radial Menu, and Command Palette (`Ctrl+K`).
- **Subscriptions (`on_element_changed`, `on_selection_changed`, `on_connector_changed`, `on_host_event`)**: inputs `{ board_id, changes: [{ element_id, change: "upserted"|"moved"|"removed", kind, text?, x, y, w, h }] }`, `{ board_id, selected }`, `{ board_id, connectors }`, and `PluginHostLifecycleEvent` (`board_switched`, `theme_changed`, `viewport_changed`, `layers_changed`, `plugin_message`, `host_reply`). Re-entrancy depth `<= 2`; `viewport_changed` debounced `200 ms`.
- **Migrations (`on_state_migrate`)**: fires lazily when persisted `schema_version < decl.schema_version`.

---

## 7. Making Your Plugin AI-Agent & MCP-Ready

Live MCP agents **never** install, enable, disable, or change plugin permissions/secrets — they strictly discover and **use** already-enabled plugins through `list_plugins` (`singularity://plugins`), `create_elements`/`apply_board_plan`/`update_elements`, `use_plugin`, and dynamic `plugin__<plugin_slug>__<tool_slug>` tools.

### Checklist for AI-Friendly Plugins
> **Official Vault requirement**: `vault-builder validate` / `pr-audit` **requires** top-level `description`, `description` on every declared surface, `[elements.state_schema]` on every element, `format_hint` on every importer, and `path_hint` on every URL unfurler (zero legacy exemptions).

- **Describe every surface** (`description` `<= 512 B`): Always fill top-level `description` plus `description` on every `[[elements]]`, `[[actions]]`, `[[importers]]`, `[[exporters]]`, `[[url_unfurlers]]`, `[[hud_panels]]`, and `[[canvas_tools]]` entry so agents never guess from short UI labels alone.
- **Pair `[elements.default_state]` with `[elements.state_schema]`**: Provide a valid sample `default_state` and a strict JSON Schema `state_schema` (`<= 16 KiB`, `additionalProperties = false`, explicit enums/ranges/`items`). The host validates `default_state` at load and rejects invalid `plugin_state_json` on live `create_elements`, `apply_board_plan`, and `update_elements`.
- **Tolerate direct state writes in `on_element_render`**: MCP writes `plugin_state_json` directly without firing `on_element_event`, so render deterministically from `state` (with safe defaults for optional keys) and keep `fallback` (`title`, `subtitle`, `searchable_text`) accurate whenever your plugin mutates state so `get_outline`, `query_elements`, and `audit_layout` stay informative.
- **Document importer syntax & unfurler paths**: Set `format_hint` (`<= 512 B`) on `[[importers]]` (e.g., expected header/columns or syntax for `content_utf8`) and `path_hint` (`<= 256 B`) on `[[url_unfurlers]]` (e.g., `"/{owner}/{repo}/issues/{number}"`).
- **Make `[[actions]]` headless-friendly**: Set `target` (`"any"|"selection"|"own_elements"`), `element_types`, and `destructive` accurately, and return a clear `notice` summarizing what changed when invoked via `use_plugin`.
- **When to add `[[mcp_tools]]`**: Add explicit `[[mcp_tools]]` whenever a feature takes custom arguments, lives primarily inside a `[[hud_panels]]` overlay, uses `storage.kv`/`cloud.files`/`net.http`, or wraps a pointer-driven `[[canvas_tools]]` workflow. Keep canonical names `plugin__<plugin_slug>__<tool_slug>` within **64 bytes**. Return `open_panel_id`, `focus_element_id`, `notice`, and capability-gated `host_requests` directly from `on_mcp_tool_call` (remember `host_requests` execute under granted capabilities only, and replies go to `open_panel_id` or `on_host_event`).

### Complete AI-Ready Manifest + Rust & JS Example

`manifest.toml` *(scalars always precede tables/arrays-of-tables)*:
```toml
id = "com.example.chart"
name = "Series Chart"
version = "1.0.0"
description = "Bar/line chart elements with CSV import and MCP plotting tool."

[api_version]
major = 2
minor = 0
patch = 0

[[capabilities]]
capability = "board_read"
scope = "selection"

[[capabilities]]
capability = "board_write"

[[capabilities]]
capability = "hud_panel"
max_panels = 1

[[capabilities]]
capability = "storage_kv"
quota_bytes = 1048576

[[capabilities]]
capability = "mcp_tools"
tool_ids = ["plot"]

[[elements]]
element_type = "chart"
label = "Chart"
description = "Plots numeric series as bars or a line."
default_size = [320.0, 200.0]

[elements.default_state]
mode = "bars"
values = [10.0, 25.0, 18.0]

[elements.state_schema]
type = "object"
additionalProperties = false
required = ["mode", "values"]

[elements.state_schema.properties.mode]
type = "string"
enum = ["bars", "line"]

[elements.state_schema.properties.values]
type = "array"
maxItems = 64
[elements.state_schema.properties.values.items]
type = "number"

[[importers]]
importer_id = "series"
label = "Series CSV"
description = "Creates a chart element from CSV rows."
format_hint = "Comma-separated numeric values, optionally prefixed with a header row."
extensions = ["csv"]
mime_types = ["text/csv"]

[[hud_panels]]
panel_id = "inspector"
title = "Chart Inspector"
description = "Configures chart mode and saved presets."
default_size = [320.0, 360.0]

[[mcp_tools]]
tool_id = "plot"
description = "Creates a chart element, saves the mode to KV, and opens the inspector."
read_only = false
destructive = false

[mcp_tools.input_schema]
type = "object"
additionalProperties = false
required = ["mode", "values"]

[mcp_tools.input_schema.properties.mode]
type = "string"
enum = ["bars", "line"]

[mcp_tools.input_schema.properties.values]
type = "array"
items = { type = "number" }
```

Rust (`singularity-plugin-sdk` v2.0.0 — `McpToolOutcomeBuilder` / `ActionOutcomeBuilder`):
```rust
use singularity_plugin_sdk::{ActionOutcomeBuilder, HostRequest, McpToolOutcomeBuilder};

fn handle_mcp(_req_json: &[u8]) -> Vec<u8> {
    let mut out = McpToolOutcomeBuilder::ok();
    out.result_json_raw(r#"{"plotted":true}"#)
        .undo_label("Plot Series")
        .open_panel("inspector")
        .notice("Plotted series and opened inspector")
        .host_request_raw(&HostRequest::kv_set(Some(1), "last_mode", "bars"));
    out.finish()
}

fn handle_action() -> Vec<u8> {
    let mut out = ActionOutcomeBuilder::handled(true);
    out.open_panel("inspector").notice("Inspector opened");
    out.finish()
}
```

QuickJS / JS (`@singularity/plugin-sdk` v2.0.0):
```js
const { HostReq } = SingularitySDK;
definePlugin({
  onMcpToolCall(req) {
    const mode = req.args.mode === "line" ? "line" : "bars";
    return {
      ok: true,
      result_json: { plotted: true, mode },
      open_panel_id: "inspector",
      notice: `Plotted ${mode} chart`,
      host_requests: [HostReq.kvSet("last_mode", mode, 1)],
    };
  },
});
```

---

## 8. Userland SDKs, CLI & Draft 2020-12 JSON Schemas

- **Rust SDK (`sdk/rust` — `singularity-plugin-sdk` v2.0.0)**: zero external deps, `export_plugin!` / `export_plugin_stateful!`, `kernel::*` builders (`SceneBuilder`, `HudHeaderAction`, `KernelLayerBuilder`, `FloatingLayerBuilder`, `HitRegionBuilder`, `ScenePatchBuilder`, `ShdlWriter`, `encode_shfe`), typed protocol specs (`UiPanelAnchor`, `HudAudioSource`, `MeasureTextItem`, `HudShaderRegisterSpec`, `HudShaderUniformUpdate`, `SurfacePatch`, `TextStylePatch`, `ElementCaps`, `FallbackSummary`, `CreateElementKind`, `Connector*`, `SHAPE_KINDS`, `ToolOutcomeBuilder`, `ToolPreviewShape`, `ActionOutcomeBuilder`, `McpToolOutcomeBuilder`), `SpsfWriter` (`2048×2048`), and forkable userland `ui::*` kit (`VirtualList`, `DataTable`, `SplitDock`, `Combobox`, `ContextMenu`, `MenuBar`, `RadialPieMenu`, `CodeEditor`, `NumberScrubber`, `ColorWheel`, `Modal`).
- **Rust `egui` Guest (`sdk/rust/egui-guest` — `singularity-egui-guest` v2.0.0)**: runs upstream `egui = "=0.38.0"` inside guest WASM (`EguiGuest::new()`, `handle_panel_event`, `render_drawlist`, `render_surface`). Declare `render_pixel_surface` `2048×2048`.
- **JS / TS SDK (`sdk/js` — `@singularity/plugin-sdk` v2.0.0)**: global `SingularitySDK` & ESM `@singularity/plugin-sdk` (`+ /ui`), complete typed `.d.ts` declarations (`singularity-plugin-sdk.d.ts` and standalone `singularity-plugin-global.d.ts` incl. typed `onActionTriggered` / `onMcpToolCall` / `onImportFile` / `onExportBoard` / `onUnfurlUrl`), `HudCanvas2D`, JSX `h()`, `createSignal`, lazy `spdl`/`spsf`/`hud_ext`/`host_req`/`board_op`/`canvas2d`/4-chunk `UI` kit (`Hud`, `ShdlBuilder`, `encodeShfeFrame` eager). Runs on the shared QuickJS-in-WASM sidecar.
- **Draft 2020-12 JSON Schemas**: `sdk/schemas/manifest.schema.json` and `sdk/schemas/hud-scene.schema.json` cover every manifest section (incl. `description`, `state_schema`, `format_hint`, `path_hint`), capability, `UiPanelAnchor`, layer kind, inline `DrawCommand`, `KernelTextureRef`, `HudShaderRegisterSpec`/`Update`, `HudAudioSource`, `MeasureTextItem`, `PluginBoardOp` sub-objects, `ScenePatchOp` (18), `HostRequest` (51), `#/$defs/PluginToolOutcome`, `#/$defs/PluginActionOutcome`, and `#/$defs/PluginMcpToolCallOutcome`.
- **Local vs. Host Verification Boundary**:
  - *In Vault / standalone repos (zero host source)*: `wasm32-unknown-unknown` build, `cargo clippy` / `cargo fmt` / `cargo test` (unit-testing state machines and generated `SPDL`/`SHDL`/`SHFE`/JSON), JS syntax (`node --check`), JSON Schema validation against `sdk/schemas/*.schema.json`, and `.splugin` packaging + capability/manifest validation via `vault-builder`.
  - *With Singularity desktop binary / `singularity-plugin` CLI*: `singularity-plugin` (12 subcommands: `new`, `schema`, `build`, `pack`, `validate`, `inspect`, `test` for `Wasmtime` & `Wasmi`, `keygen`, `sign`, `verify`, `install`, `hot-reload`) is shipped separately from the Vault repo; final visual/runtime verification happens by installing the `.splugin` in Singularity and inspecting **Plugin Diagnostics** / **Kernel Inspector**.

---

## 9. Source-Free Quickstarts (`api_version = 2.0.0`)

### Path A — QuickJS / JS Plugin (Zero Rust Toolchain Needed)

`my-plugin/manifest.toml`:
```toml
id = "com.example.hello-js"
name = "Hello JS"
version = "1.0.0"
description = "Minimal UI Kernel 2.0 HUD + element plugin."
script_entry = "plugin.js"

[api_version]
major = 2
minor = 0
patch = 0

[[capabilities]]
capability = "hud_panel"
max_panels = 1

[[elements]]
element_type = "card"
label = "Hello Card"
default_size = [240.0, 140.0]
[elements.default_state]
count = 0

[[hud_panels]]
panel_id = "main"
title = "Hello Panel"
default_size = [320.0, 220.0]
```

`my-plugin/assets/plugin.js`:
```js
const {
  ThemeToken, BorderStyle, TextAlign, CursorKind, themeColor,
  DisplayListBuilder, Hud, ShdlBuilder, encodeShfeFrame,
} = SingularitySDK;

definePlugin({
  renderElement(_id, state, w, h) {
    const count = Number(state.count || 0);
    const dl = new DisplayListBuilder();
    dl.imposter([0, 0, w, h], 12, 1, BorderStyle.Solid, true,
      themeColor(ThemeToken.ElementBg), themeColor(ThemeToken.UiBorder), 32);
    dl.card([0, 0, w, h], 12, 1,
      themeColor(ThemeToken.ElementBg), themeColor(ThemeToken.UiBorder), true);
    dl.text([12, 16, w - 24, 48], 18, TextAlign.Center, 600,
      themeColor(ThemeToken.ElementText), `Clicks: ${count}`);
    dl.hitRegion(1, [0, 0, w, h], CursorKind.Pointer, 18, "Increment");
    return dl.finish();
  },
  onElementEvent(_id, state, ev) {
    if (ev.type === "click" && ev.region_id === 1) {
      const next = Number(state.count || 0) + 1;
      return {
        handled: true,
        undo_label: "Increment Hello Card",
        new_state: { count: next },
        new_fallback: { title: "Hello Card", subtitle: `${next}`, searchable_text: `Hello ${next}` },
      };
    }
    return { handled: false };
  },
  onPanelEvent(panelId, ev) {
    if (ev.type === "mount") {
      const shdl = new ShdlBuilder()
        .batchLines([{ p0: [12, 36], p1: [220, 36], rgba: [80, 160, 255, 255], width: 2 }])
        .shapedTextRun({ pos: [12, 12], text: "UI Kernel 2.0 Ready!", font_size: 14, color: [240, 240, 245, 255] })
        .finish();
      const scene = Hud.scene(
        panelId,
        "Hello Panel",
        Hud.drawSurface(1, 1, { kind: "shdl_surface", surface_id: 1, revision: 1 })
      );
      return encodeShfeFrame({ hud_scene: scene }, [[1, shdl]]);
    }
    return {};
  },
});
```

Package & install:
```sh
python3 -c "import zipfile; z=zipfile.ZipFile('hello-js.splugin','w',zipfile.ZIP_DEFLATED); z.write('my-plugin/manifest.toml','manifest.toml'); z.write('my-plugin/assets/plugin.js','assets/plugin.js'); z.close()"
# Or: singularity-plugin pack my-plugin --out hello-js.splugin
# Install via Settings -> Plugins -> Install from File (.splugin)
```

### Path B — Rust WASM Plugin (`singularity-plugin-sdk` v2.0.0)

`Cargo.toml`:
```toml
[package]
name = "hello-wasm-plugin"
version = "1.0.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
singularity-plugin-sdk = { git = "https://github.com/hijacked-studio/Singularity-Plugins" }
```

`manifest.toml`:
```toml
id = "com.example.hello-wasm"
name = "Hello WASM"
version = "1.0.0"
description = "Minimal Rust WASM plugin."
capabilities = []

[api_version]
major = 2
minor = 0
patch = 0

[[elements]]
element_type = "counter"
label = "Counter"
default_size = [220.0, 140.0]
[elements.default_state]
count = 0
```

`src/lib.rs`:
```rust
use singularity_plugin_sdk::{
    BorderStyle, CardPrim, ColorSpec, CursorKind, DisplayListBuilder, HitRegionPrim, ImposterPrim,
    SingularityStatefulPlugin, TextAlign, TextPrim, TextVAlign, ThemeToken, export_plugin_stateful,
    json_extract_i64,
};

#[derive(Default)]
struct HelloPlugin;

impl SingularityStatefulPlugin for HelloPlugin {
    fn render_element(&mut self, _id: u64, state: &[u8], w: f32, h: f32) -> Vec<u8> {
        let state_str = std::str::from_utf8(state).unwrap_or("{}");
        let count = json_extract_i64(state_str, "count").unwrap_or(0);
        let label = format!("Count: {count}");
        let bg = ColorSpec::Theme(ThemeToken::ElementBg);
        let border = ColorSpec::Theme(ThemeToken::UiBorder);
        let fg = ColorSpec::Theme(ThemeToken::ElementText);
        let mut dl = DisplayListBuilder::new();
        dl.imposter_prim(&ImposterPrim {
            rect: [0.0, 0.0, w, h],
            corner_radius: 12.0,
            border_width: 1.0,
            border_style: BorderStyle::Solid,
            has_shadow: true,
            fill: bg,
            border,
            lod_min_screen_px: 32.0,
        })
        .card_prim(&CardPrim {
            rect: [0.0, 0.0, w, h],
            corner_radius: 12.0,
            border_width: 1.0,
            border_style: BorderStyle::Solid,
            has_shadow: true,
            fill: bg,
            border,
            lod_min_px: 0,
        })
        .text_prim(&TextPrim {
            rect: [12.0, 16.0, (w - 24.0).max(8.0), (h - 32.0).max(16.0)],
            font_size: 18.0,
            align: TextAlign::Center,
            valign: TextVAlign::Center,
            weight: 600,
            italic: false,
            color: fg,
            value: &label,
            lod_min_px: 0,
        })
        .hit_region_prim(&HitRegionPrim {
            region_id: 1,
            rect: [0.0, 0.0, w, h],
            cursor: CursorKind::Pointer,
            hover_alpha: 20,
            flags: 0,
            tooltip: Some("Increment"),
        });
        dl.finish()
    }

    fn on_element_event(&mut self, _id: u64, state: &[u8], event: &[u8]) -> Vec<u8> {
        let event_str = std::str::from_utf8(event).unwrap_or("{}");
        if json_extract_i64(event_str, "region_id") != Some(1) {
            return br#"{"handled":false}"#.to_vec();
        }
        let state_str = std::str::from_utf8(state).unwrap_or("{}");
        let next = json_extract_i64(state_str, "count").unwrap_or(0) + 1;
        format!(
            r#"{{"handled":true,"undo_label":"Increment","new_state":{{"count":{next}}},"new_fallback":{{"title":"Counter","subtitle":"{next}","searchable_text":"Counter {next}"}}}}"#
        )
        .into_bytes()
    }
}

export_plugin_stateful!(HelloPlugin);
```

Build & package:
```sh
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
python3 -c "import zipfile; z=zipfile.ZipFile('hello-wasm.splugin','w',zipfile.ZIP_DEFLATED); z.write('manifest.toml','manifest.toml'); z.write('target/wasm32-unknown-unknown/release/hello_wasm_plugin.wasm','plugin.wasm'); z.close()"
```

> **Rust Authoring Notes**:
> - `export_plugin!` / `export_plugin_stateful!` expand `#[unsafe(no_mangle)]` FFI shims inside `src/lib.rs`, so apply `#[forbid(unsafe_code)]` to submodules from `lib.rs` instead of `#![forbid(unsafe_code)]` at crate root.
> - When emitting `BoardOp::create_plugin_element`, capture and pass `mount.plugin_id` (rather than hardcoding your manifest ID) so both `--dev` (`dev.singularity.<slug>`) and signed production (`com.singularity.<slug>`) resolve cleanly.

---

## 10. Publishing to the Official Plugin Vault

- **Repository**: `https://github.com/hijacked-studio/Singularity-Plugins`
- **Live CDN**: `https://hijacked-studio.github.io/Singularity-Plugins/` *(case-sensitive)*
- **Registry file**: `registry/plugins/<plugin_id>.toml` (stem == `id`, no `.splugin` binaries or private keys in Git):
  - Top-level fields: `id`, `name`, `tagline`, `description`, `license`, `trust_tier`, `featured`, `categories` (`<= 3`), `tags` (`<= 8`), `icon = "registry/icons/<plugin_id>.svg"`, `repository?`, `homepage?`.
  - `[author]`: `name`, `github?`.
  - `[[releases]]`: `version`, `published_at_unix`, `changelog?`, `source_repo`, `source_commit` *(immutable 40-char lowercase hex SHA)*, `source_subdir?`, `build_kind`, `platforms`.
  - **Enum values**:
    - `trust_tier`: `"official"` | `"verified_community"`
    - `categories`: `"productivity"` | `"canvas_elements"` | `"hud_panels"` | `"ai"` | `"notes"` | `"charts"` | `"shaders"` | `"tools"` | `"import_export"` | `"mcp"` | `"utilities"`
    - `build_kind`: `"rust_wasm"` | `"js_script"`
    - `platforms`: `"desktop"` | `"web"` | `"android"`
- **SVG icon rules**: `1..=32 KiB`, valid UTF-8 `<svg>`, no `<script`, `<foreignObject`, `javascript:`, `<!ENTITY`, or inline `on*=` attributes.
- **Reserved namespace (`com.singularity.*`)**: Requires Singularity's official Ed25519 signature. For local testing before merge, pass `--dev` (rewrites to `dev.singularity.<slug>` + ` (Dev)` in memory) or `--dev-id <id>` to `singularity-plugin pack|install|hot-reload`.
- **Revocations (`registry/revocations.toml`)**: `"warning"` shows an advisory banner; `"block"` blocks downloads and auto-quarantines installed matching versions.

---

## 11. Performance, Diagnostics & Common Validation Errors

- Keep `on_element_render` pure and fast (`< 0.5 ms`), set `lod_min_screen_px >= 32.0`, and prefer `ThemeTokenId` (`0..=7`).
- Open **Settings → Plugins → Diagnostics** (or right-click element → **Plugin Diagnostics**) for backend, memory vs limit, calls, crash count, scrubbed logs (last **64**), and the **Kernel Inspector**.

| Error | Cause | Fix |
| :--- | :--- | :--- |
| `incompatible api_version ... (host supports 2.0)` | Manifest targets unsupported `api_version` | Set `[api_version] major = 2, minor = 0, patch = 0` |
| `UnsupportedAbiVersion` | `singularity_abi_version()` != `1` | Return `1` |
| `bad panel JSON: invalid type: map, expected variant identifier` | Passed array to `Hud.drawSurface` | Pass `{ kind: "inline", commands: [...] }` or `{ kind: "shdl_surface", surface_id, revision }` |
| `host_requests[0]: ...` / `ops[0]: ...` / `root.children[0].hit_regions[0]: ...` | Invalid payload at reported JSON path | Fix finite floats, non-negative dims, or byte caps |
| `unbalanced transform or clip stack` | Missing `popTransform` / `popClip` in `SHDL` | Pair every `push*` with matching `pop*` |
| `mesh index ... out of bounds` | Index `>= vertices.len()` | Check indices before `.finish()` |
| `PlayAudio rejected: missing audio.output` | Missing capability | Declare `capability = "audio_output"` |
| `raw PCM base64 exceeds 1 MiB cap` | Inline PCM exceeds `1 MiB` raw | Use bundled `asset`/`blob` (`<= 4 MiB`) or shorten clip |
| `NonFiniteFloat` | `NaN` or `Inf` in geometry/state | Guard divisions and check `Number.isFinite` |
| `FuelExhausted` | Unbounded loop or heavy per-frame JS work | Bound loops and cache work / use dirty sub-rects |
| `PluginQuarantined` | 3 traps in 10 s or failed recovery | Open **Plugin Diagnostics**, inspect logs, fix & **Reload** |
