# Singularity Custom Plugin Authoring Guide (AI-Ready Complete Reference)

> [!IMPORTANT]
> **Self-contained guide for humans and AI agents.** Reading this single file gives you everything required to design, build, encode, package, test, and optimize custom Singularity plugins without guessing APIs or violating host invariants.
> Companion Vault docs: [README.md](../README.md) · [CONTRIBUTING.md](../CONTRIBUTING.md) (main-repo architecture & live status: `docs/PLUGIN_SYSTEM_LIVE.md`).

- **Contract**: `singularity:plugin@0.3.0` (`0.1.0`/`0.2.0` compatible) | **Core WASM Guest ABI**: v1 (`3` core exports + `17` hook exports + optional `singularity_load_script` = `21` total) | **DisplayList Format**: `SPDL` v1 (`0x01–0x06`, v0.3 opt-in flags) | **Pixel Surface**: `SPSF` v1 | **Tier-4 UI**: `PluginUiTree` / `UiPatch`
- **Runtime Status**: Track 4 Runtime Parity, CLI Install & Dogfooding (`ADR-026`) and Official Plugin Vault (`V0`–`V5`, **Live** at `https://hijacked-studio.github.io/Singularity-Plugins/`) **VERIFIED** across Windows Native (`wasmtime`), Web (`wasm32` per-plugin Dedicated Workers, `1,805,046` B lazy `js-runner`), Android `aarch64` & `armv7` (`wasmi`)
- **Companion Docs**: [README.md](../README.md) · [CONTRIBUTING.md](../CONTRIBUTING.md) · [SECURITY.md](../SECURITY.md) (main-repo specs: `docs/PLUGIN_SYSTEM_SPEC.md`, `docs/PLUGIN_SYSTEM_LIVE.md`, `docs/PLUGIN_VAULT_SPEC.md`, `docs/PLUGIN_VAULT_LIVE.md`)
- **Reference Plugin Templates & SDKs** *(production binaries ship **zero built-in plugins**; all 8 official plugins install on demand from the Official Plugin Vault at `https://hijacked-studio.github.io/Singularity-Plugins/`)*:
  - Floating HUD Overlay (Tier-4 `PluginUiTree`, `Alt+C`, Standard & Scientific modes, expression input, memory registers, persistent `storage_kv` history tape, 1-click Copy & Pin to Canvas): [plugins/calculator/](../plugins/calculator/)
  - Floating HUD Panel (Tier-4 `PluginUiTree`/`UiPatch`, streaming HTTP, blind secrets, `storage.kv`, 1-Undo Mindmap): [plugins/llm-chat/](../plugins/llm-chat/)
  - Obsidian-Style Markdown Vault HUD (Tier-4 `RichTextEditor`, chrooted `cloud.files`, `storage.kv`, 1-Undo `CreateMarkdownNoteCard`, `[[@id]]` `FocusElement`): [plugins/markdown-vault/](../plugins/markdown-vault/)
  - Phase 4 Extension Showcase (Reactive Chart ports, `draw_chart` custom tool, `.series`/`.mmd` importers, CSV exporter, `github.com` URL unfurler, `plot_series` dynamic MCP tool): [plugins/live-chart/](../plugins/live-chart/)
  - Phase 5 Graphics Showcase (Tier-2 procedural dirty-rect RGBA pixel canvas & Tier-3 animated `naga`-validated WGSL shader): [plugins/shader-canvas/](../plugins/shader-canvas/)
  - SDKs & Tooling: [sdk/rust/](../sdk/rust/), [sdk/js/](../sdk/js/), [tools/vault-builder/](../tools/vault-builder/) (main-repo runner & CLI: `plugins/js-runner/`, `crates/plugin-cli/`)

---

## 1. Feature Availability Matrix (Implemented vs Planned)

Never target `[PLANNED]` APIs when building a plugin for the current runtime.

| Surface / Feature | Status | Notes |
| :--- | :--- | :--- |
| Custom Canvas Elements (`ElementKind::Plugin`) | **[IMPLEMENTED — Phase 0/1]** | Inherits transform, rotation, layers, groups, frames, connectors, search, selection, Undo/Redo |
| Binary Tier-1 `SPDL` v1 DisplayList (`Card`, `Shape`, `Text`, `Media`, `Stroke`) | **[IMPLEMENTED — Phase 0/1]** | Zero-WASM pan/zoom/hover, spatial chunking, mandatory `ImposterCard` LOD |
| Declarative `HitRegion`s (`CursorKind`, `hover_alpha`, `tooltip`) | **[IMPLEMENTED — Phase 1]** | Native `~1 µs` hit-testing with zero WASM wakeups |
| Core WASM Guest ABI v1 (`singularity_abi_version`, `alloc`, `dealloc`, `on_element_render`, `on_element_event`) | **[IMPLEMENTED — Phase 1]** | Identical on `wasmtime` (Desktop), `wasmi` (Android/iOS), Web Worker (`wasm32`) |
| `.splugin` ZIP packaging + cross-platform install + Ed25519 signing | **[IMPLEMENTED — Phase 1/5+]** | Desktop (`rfd`), Web (`<input type="file">`), Android SAF; persists in `<data_root>/plugins/<id>.splugin` & IndexedDB v7 `"plugin_archives"` |
| Host log import `env.singularity_log(level, ptr, len)` | **[IMPLEMENTED — Phase 1]** | Rate-limited (32/sec) + automatic PII/secret redaction |
| `crates/agent` MCP parity for `ElementKind::Plugin` | **[IMPLEMENTED — Phase 0]** | Create, inspect, patch, outline, search, audit |
| Floating HUD Panel (`hud.panel`, `PluginUiTree` / `UiPatch`) | **[IMPLEMENTED — Phase 2/3.5]** | N-panel `floating_hud` registry (`MAX_FLOATING_PANELS = 16`, max body `960 × 840`), **25** native `UiNodeKind`s, `PluginUiIcon` (31 semantic icons), 5 styling/tone enums, 9 `UiPatchOp`s, zero-work collapsed fast-path, Left Sidebar `"Plugins"` drawer, `Settings -> Plugins` manager |
| `net.http` / `net.local` / `secrets.inject` (blind API keys) | **[IMPLEMENTED — Phase 2]** | SSRF + redirect-safe streaming HTTP (`5` hops, `8 MiB` max, `4` concurrent streams/plugin); OS-sealed native secrets, ephemeral memory-only Web secrets |
| `storage.kv` (isolated per-plugin local KV store) | **[IMPLEMENTED — Phase 2]** | `redb` single-txn atomic quota (`PLUGIN_KV_TABLE`) + IndexedDB v5 (`"plugin_kv"`); `256 B` key, `1 MiB` value |
| `board.read` (selection) & `board.write` (1-Undo StickyNote/Mindmap ops) | **[IMPLEMENTED — Phase 2]** | Via `on_panel_event` `ReadSelection` / `CommitBoardOps` (`<= 32` ops/commit, 1 Undo step) |
| Virtualized Tier-4 `RichTextEditor` (`RichTextEditDelta`/`Decoration`) | **[IMPLEMENTED — Phase 3]** | 120 FPS `ScrollArea::show_viewport` virtualization, UAX #29 graphemes, HarfRust/UAX #9 BiDi, OS IME, `HIDE_WHEN_INACTIVE`, clickable `[[wikilink]]`/checkbox spans, floating autocomplete |
| `cloud.files` (chrooted Google Drive `Singularity/Plugins/<plugin_id>/`) | **[IMPLEMENTED — Phase 3]** | Offline-first `PLUGIN_FILES_TABLE`/IDB v6 cache, in-place media `PATCH`, CAS conflict detection & resolution, zero extra OAuth scopes |
| Custom Canvas Tools (`canvas.tool`) & Reactive Connector Ports | **[IMPLEMENTED — Phase 4]** | `on_tool_event`, world-space dashed preview + status pill, `on_port_input`, `ConnectorAttached`, ancestor-ID cycle guard, `<= 16` hops, 1-Undo coalescing |
| Dynamic MCP Tools (`mcp.tools`) & Importers/Exporters/URL Unfurlers | **[IMPLEMENTED — Phase 4]** | `on_mcp_tool_call` (async live bridge `plugin__*`), `on_import_file`, `on_export_board`, `on_unfurl_url` w/ native fallback |
| Tier-2 Pixel Surfaces (`render.pixel_surface`) & Tier-3 WGSL Shaders (`render.wgsl_shader`) | **[IMPLEMENTED — Phase 5]** | `SPDL` opcode `0x06 Surface`, `SPSF` v1 dirty sub-rect RGBA8 (`<= 1024×1024` / `4 MiB`, `VramGovernor` LRU), `naga`-validated `plugin_fragment` WGSL (visible/focused/FPS-capped, TDR auto-disable) |
| `singularity-plugin` CLI & Ed25519 `.splugin` Signing | **[IMPLEMENTED — Phase 5]** | `new`/`build`/`pack`/`keygen`/`sign`/`verify`/`hot-reload`; fail-closed Ed25519 `SIGNATURE` verification & Plugin Manager badges |
| `clipboard` & `fs.user_picker` host ops | **[IMPLEMENTED — Phase 5+]** | `clipboard_read`/`clipboard_write` (`256 KiB`, `8` ops/`2 s` rate limit); `fs_pick_read_file`/`fs_pick_save_file` (`2 MiB`, strict extension allowlist, UTF-8, Desktop/Web/Android) |
| Rust SDK (`sdk/rust`) & JS/TS SDK (`sdk/js` + QuickJS-in-WASM) | **[IMPLEMENTED — Phase 5+/v0.2/Track 2–4]** | `singularity-plugin-sdk` Rust helpers; `@singularity/plugin-sdk` w/ all **17** Core ABI v1 hooks via lazy external `singularity_js_runner.wasm` (`1,805,046` B, `script_entry = "plugin.js"`, hosted at `/runtime/singularity_js_runner.wasm` on Web) |
| Declarative Actions (Extension Point #3) | **[IMPLEMENTED — v0.2]** | `[[actions]]` -> `on_action_triggered` on Element Toolbar (max 4), Context Menu, Radial Menu `more_bar` (max 6), and Command Palette (`Ctrl+K` / `>` in `Ctrl+F`), 1-Undo + `board.read`/`board.write` gated |
| Push World-Mutation Subscriptions | **[IMPLEMENTED — v0.2]** | `[world_subscriptions]` -> `on_element_changed`, `on_selection_changed`, `on_connector_changed`; zero-alloc idle fast-path, `moved_only` dedup, `MAX_WORLD_SUB_REENTRANCY = 2` |
| Bundled `.splugin` `assets/*` Image & SVG Decoding | **[IMPLEMENTED — v0.2]** | `icon_asset` via `paint_svg_bytes_icon`, `0x02 Shape` SVG `asset_ref` (`<= 128 KiB`), `0x04 Media` bundled refs + prefix cleanup on uninstall/disable |
| Cross-Board `BoardReadScope::Workspace` Queries | **[IMPLEMENTED — v0.2]** | `read_workspace` / `workspace_snapshot` (`64` boards / `64` items per board / `512` total) + `PluginExportRequest::workspace_boards` |
| Android SAF `ACTION_CREATE_DOCUMENT` Save Dialog | **[IMPLEMENTED — v0.2]** | `AndroidFileSaverBridge` / `nativeOnFileSaveResult` for `fs.user_picker` saves and plugin board exports |
| Mutable & Extended `PluginBoardOp`s (16 ops, 12 create kinds, 46 shapes) | **[IMPLEMENTED — v0.3]** | `CreateElement`, `UpdateElement`, `DeleteElements`, `SetSelection`, `ConnectElements`, `UpdateConnector`, `DeleteConnector`, `ManageLayer` + surface/text patches, 1-Undo, lock & delete-protection checks |
| Element `host_requests` / `HostReply` & Rich Input | **[IMPLEMENTED — v0.3]** | Canvas elements emit `host_requests` / `new_blob_refs` / `open_panel_id`; receive `PointerDown/Move/Up`, `Wheel`, `ImeCommit`, `ConnectorDetached`, `HostReply` (`<= 2 MiB`) |
| Binary `base64` I/O, 6 HTTP Methods & Safe Response Headers | **[IMPLEMENTED — v0.3]** | `GET`/`POST`/`PUT`/`PATCH`/`DELETE`/`HEAD` + lowercased safe `headers`; `base64` across HTTP, KV (`KvList`/`KvKeys`/`KvMutated`), `cloud.files`, `fs.user_picker` (`binary`/`multiple`/`files`), import/export |
| Pinned Blobs (`BlobStore`/`BlobRead`), Timers & Inter-Plugin Messaging | **[IMPLEMENTED — v0.3]** | Content-addressed `blob://` (`<= 4 MiB`, ownership-gated) + `preview_blob_ref` fallback; `<= 8` timers/plugin (`>= 50 ms`, `WaitUntil`); `SendPluginMessage` (`MAX_PLUGIN_MSG_DEPTH = 2`) |
| `on_host_event`, `on_state_migrate`, Visual Port Pins & PNG Export Hydration | **[IMPLEMENTED — v0.3]** | 5 host lifecycle flags (debounced viewport `200 ms`), `schema_version` migrations, reactive port pins + magnetic snapping + universal `ConnectorAttached`/`ConnectorDetached`, `SPDL` opt-in flags, PNG export hydration (DisplayLists + Tier-2/3 surfaces) |
| `crates/agent` v0.3 Parity & MCP `tools.listChanged` | **[IMPLEMENTED — v0.3]** | `ports: Option<Vec<_>>`, `plugin_preview_blob_ref`, outline `v{schema_version}` + ports, overview plugin counts, `audit_layout` `plugin_issues`, `notifications/tools/list_changed` |
| Track 3 SDKs, CLI, Diagnostics & UX Polish | **[IMPLEMENTED — Track 3]** | `sdk/rust` v0.3 (`SingularityStatefulPlugin`, `export_plugin_stateful!`, `JsonWriter`), `sdk/js` v0.3 (`singularity-plugin-global.d.ts`, `1,805,046` B runner, `\x1e` log forwarding + JS exceptions), Diagnostics modal & `PluginLogRing` (`64`), `PluginFilesUsageSummary`, clickable Quarantined/Disabled badges, `TreeItem` drag-to-canvas (`dropped_on_canvas`), `RichTextEditor` 100-step undo/navigation/horizontal scroll, Command Palette `matches_selection` & `Ctrl+K` drawer button |
| Track 4 Runtime Parity, CLI Install & Built-in Dogfooding | **[IMPLEMENTED — Track 4]** | Optional host clock/CSPRNG imports (`env.singularity_now_ms`, `env.singularity_random_u64`), Web Worker live `memBytes` diagnostics telemetry, single-finger touch routing to custom canvas tools, Android binary `fs.user_picker`, native bottom-center action notice toasts (`4 s`, max `3`, `<= 240` chars, `WaitUntil` wakeup), **11-subcommand** `singularity-plugin` CLI (`install --strict`/`--trusted-key`), and full `v0.2`/`v0.3` dogfooding across all 5 built-ins |
| Official Plugin Vault (`vault-index@1`) | **[IMPLEMENTED — V0–V5 Live]** | In-app `ActivePopup::PluginVault` (`Settings -> Plugins`, Drawer, `Ctrl+K`), dual-key Ed25519 TUF-lite verification, 9-step archive pipeline, revocation auto-quarantine, `PluginInstallSource` provenance, and live CDN at `https://hijacked-studio.github.io/Singularity-Plugins/` |

---

## 2. Core Mental Model (Design Every Plugin This Way)

1. **Single-Instance Flyweight**: Singularity loads **1 `.wasm` instance per `plugin_id`**, NOT 1 per element. Keep NO mutable per-element state in WASM globals. Receive `state_bytes` on every call and return updated `new_state` in `on_element_event`.
2. **Retained Binary UI**: Your plugin **never runs during pan, zoom, hover, or idle**. Emit a compact binary `SPDL` v1 DisplayList once on render/mutation; Singularity renders it natively on the GPU.
3. **Data-Only Boards**: Boards store only `PluginElementData` (`plugin_id`, `element_type`, `schema_version`, `state`, `blob_refs`, `caps`, `fallback`). Never assume your plugin is installed when a board is shared — always populate a clean `fallback` (`title`, `subtitle`, `searchable_text`).
4. **Atomic Undo**: Every interactive `on_element_event` that returns `new_state` commits exactly **1 Undo step** in Singularity's `HistoryStack` labeled with your `undo_label`.
5. **Theme-First Styling**: Prefer `ThemeTokenId` (`0..=7`) over hardcoded RGBA so your element automatically matches Singularity's `System 01–05` light/dark themes (and theme switches re-compile your DisplayList with **0 WASM calls**).

---

## 3. `.splugin` Package Format & `manifest.toml`

A `.splugin` file is a standard deflated/stored **ZIP archive** containing:
- `manifest.toml` (required, UTF-8 TOML, `<= 64 KiB`)
- `plugin.wasm` (required unless `script_entry` is declared, starts with `\0asm`, `<= 8 MiB`)
- `assets/...` (optional, relative paths, **kebab-case, zero spaces**, `<= 512 KiB` each; JS/TS plugins set `script_entry = "plugin.js"` pointing to `assets/plugin.js`)
- `SIGNATURE` (optional Ed25519 signature TOML, `<= 4096 B`)

**Archive hard caps & upgrade rules**: max total file size `16 MiB`, max entries `128`, max total extracted bytes `16 MiB`. Any `..`, leading `/`, `\`, `:`, control character, whitespace in `assets/`, duplicate ZIP central-directory entry (checked upfront before `ZipArchive::new()`), ZIP64 archive, or unexpected root file is **rejected**. External `.splugin` upgrades reject semver downgrades and stripping/switching an existing Ed25519 signing identity (uninstall first).

### Identifier Rules (`validate_plugin_identifier`)
Applies to `id`, `element_type`, `panel_id`, `tool_id`, `slot_id`, and port `name`:
- Non-empty ASCII lowercase `[a-z0-9._-]` only.
- Must **start and end** with `[a-z0-9]`.
- Must **never** contain `".."` (guarantees Drive chroot safety).
- Max lengths: `plugin_id <= 128` bytes, all other IDs `<= 64` bytes.

### Complete `manifest.toml` Example

```toml
id = "com.example.calculator"
name = "Calculator"
version = "0.1.0"
description = "Zero-permission Tier-1 calculator canvas element."
capabilities = [] # Default-deny: request ONLY what you need!

[api_version]
major = 0
minor = 3
patch = 0

[[elements]]
element_type = "calculator"
label = "Calculator"
default_size = [260.0, 360.0] # optional: width/height in 64.0..=2048.0
min_size = [220.0, 300.0]     # optional: width/height in 0.0..=16384.0
rotatable = true              # optional: default false
aspect_locked_by_default = false # optional: default false
connectable = true            # optional: default true
ui_icon = "calculator" # optional PluginUiIcon shown in Left Sidebar Plugins drawer
default_subtitle = "0"        # optional: initial fallback subtitle (<= 4096 B)
default_searchable_text = "Calculator 0" # optional: initial search text (<= 4096 B)
# icon_asset = "calc-icon.svg" # optional, relative under assets/, no spaces

# Optional table fields MUST come after scalar fields in TOML (`ValueAfterTable`).
[elements.default_state]
acc = 0.0
disp = "0"
expr = ""
fresh = true
op = ""
```

### Complete `manifest.toml` Table Reference

Top-level fields:
- `id` (string, required): reverse-DNS identifier (`<= 128 B`, lowercase `[a-z0-9._-]`, starts/ends `[a-z0-9]`, no `".."`). `com.singularity.*` is reserved for officially signed Vault archives.
- `name`, `version` (strings, required, non-empty; semver recommended for `version`), `description` (string, optional).
- `api_version` (table, required): `{ major = 0, minor = 3, patch = 0 }` (host requires `major == 0 && minor <= 3`).
- `script_entry` (string, optional): relative path under `assets/` ending with **lowercase `.js`** (e.g., `"plugin.js"` -> `assets/plugin.js`; no leading `/`, `\`, `..`, or whitespace). When set, `plugin.wasm` is omitted.
- `capabilities` (array of tagged tables, optional, default `[]`).

Surface declaration tables (all optional):
- `[[elements]]`: `element_type` (ID `<= 64 B`), `label`, `icon_asset?` (relative under `assets/`), `default_size?: [w, h]` (`64..=2048`), `min_size?: [w, h]` (`0..=16384`), `rotatable?: bool` (`false`), `aspect_locked_by_default?: bool` (`false`), `connectable?: bool` (`true`), `schema_version?: u32` (default `1`; bump to `2+` with `on_state_migrate`), `ui_icon?: PluginUiIcon`, `default_subtitle?` (`<= 4096 B`), `default_searchable_text?` (`<= 4096 B`), `[elements.default_state]` (canonical JSON), `[[elements.ports]]` (`<= 64`, unique `name`, `direction = "input"|"output"|"bidirectional"`, `value_kind = "any"|"number"|"text"|"bool"|"json"|"color"`, `label`).
- `[[hud_panels]]`: `panel_id`, `title`, `icon_asset?`, `default_shortcut?` (requires `Ctrl`/`Cmd` or `Alt`, e.g. `"Ctrl+Shift+M"`), `default_size?: [w, h]` (`280..=960 × 240..=840`), `ui_icon?`.
- `[[canvas_tools]]`: `tool_id`, `label` (non-empty), `icon_asset?`, `ui_icon?`, `cursor?` (**PascalCase**: `"Default"|"Pointer"|"Text"|"Grab"|"Crosshair"|"NotAllowed"`), `shortcut_hint?`.
- `[[importers]]`: `importer_id`, `label`, `extensions` (`1..=16` lowercase ASCII `[a-z0-9]`, `1..=16 B`, **no leading dot**), `mime_types?`.
- `[[exporters]]`: `exporter_id`, `label`, `extension` (single lowercase `[a-z0-9]` `1..=16 B`, **no leading dot**), `mime_type` (non-empty).
- `[[url_unfurlers]]`: `unfurler_id`, `label`, `domains` (`1..=16` exact HTTPS hostnames, no scheme/`*`/path/whitespace).
- `[[mcp_tools]]`: `tool_id` (`plugin__<plugin_slug>__<tool_slug>` `<= 64 B`), `description` (non-empty), `input_schema` (strict JSON Schema object with explicit `properties` and array `items`; no `$ref`/`$defs`), `read_only?: bool`, `destructive?: bool`.
- `[[actions]]` (`<= 32`): `action_id`, `label` (`1..=64 B`), `surfaces` (non-empty array of `"element_toolbar"|"context_menu"|"radial_menu"|"command_palette"`), `target?: "any"|"selection"|"own_elements"` (default `"any"`), `element_types?` (`<= 16`), `icon_asset?`, `ui_icon?`, `shortcut_hint?`, `destructive?: bool`.
- `[world_subscriptions]`: `element_kinds?: string[]` (`<= 16`; valid slugs: `"sticky_note"`, `"text"`, `"shape"`, `"mindmap"`, `"url"`, `"frame"`, `"checklist"`, `"kanban"`, `"table"`, `"plugin"`, `"element"`, or `"*"`), `selection?: bool`, `connectors?: bool`, `board_switched?: bool`, `theme_changed?: bool`, `viewport_changed?: bool`, `layers_changed?: bool`, `plugin_messages?: bool`.

### All 14 `PluginCapability` Variants (Tagged TOML/JSON)
- `{ capability = "board_read", scope = "selection" | "current_board" | "workspace" }`
- `{ capability = "board_write" }`
- `{ capability = "hud_panel", max_panels = 1, default_shortcut = "Ctrl+Shift+M" }`
- `{ capability = "canvas_tool", tool_ids = ["my-tool"] }`
- `{ capability = "net_http", allowed_domains = ["api.openai.com"] }` *(exact HTTPS domain, no `*`, no `://`, no path)*
- `{ capability = "net_local", loopback_ports = [11434] }` *(port `0` is rejected)*
- `{ capability = "secrets_inject", bindings = [{ slot_id = "openai", domain = "api.openai.com", header_name = "Authorization", header_prefix = "Bearer " }] }` *(`header_name` must be non-empty ASCII token chars with no `:`/whitespace/control chars and cannot be `host`/`cookie`/`proxy-authorization`/`content-length`/`transfer-encoding`/`connection`/`te`/`trailer`/`upgrade`; `header_prefix` cannot contain control chars)*
- `{ capability = "storage_kv", quota_bytes = 16777216 }` *(max `128 MiB`)*
- `{ capability = "cloud_files", quota_bytes = 67108864, allowed_extensions = ["md"] }` *(max `512 MiB`)*
- `{ capability = "render_pixel_surface", max_width = 512, max_height = 512 }` *(max `1024×1024`)*
- `{ capability = "render_wgsl_shader", max_fps = 30 }` *(range `1..=60`)*
- `{ capability = "mcp_tools", tool_ids = ["summarize"] }`
- `{ capability = "clipboard", read = false, write = true }`
- `{ capability = "fs_user_picker", allowed_extensions = ["csv", "json"] }`

**Strict MCP Tool Schema Rules** (checked at manifest load by `validate_mcp_tool_schema`):
- Root must have `"type": "object"`.
- Every `"type": "object"` must declare explicit `"properties"`.
- Every `"required"` entry must exist inside `"properties"`.
- Every `"type": "array"` must declare explicit `"items"`.
- **Forbidden**: `"$ref"`, `"$defs"`, opaque untyped objects, untyped arrays.

---

## 4. Core WASM Guest ABI v1 (Exact Contract)

### Core Exports & Optionality
A plugin exports `memory`, `singularity_abi_version`, `singularity_alloc`, and `singularity_dealloc`, plus the handler exports matching its declared surfaces:
- **Canvas element plugins (`[[elements]]`)**: export `on_element_render` + `on_element_event`.
- **Floating HUD panel plugins (`[[hud_panels]]`)**: export `on_panel_event`.
- Plugins may export **both** if they provide both elements and HUD panels.

| Export Name | Signature | Behavior |
| :--- | :--- | :--- |
| `memory` | linear memory | Single memory, max `32 MiB` default (`128 MiB` max elevated) |
| `singularity_abi_version` | `() -> i32` | MUST return `1` |
| `singularity_alloc` | `(len: i32) -> i32` | Returns non-zero pointer to `len`-byte writable buffer, or `0` on OOM |
| `singularity_dealloc` | `(ptr: i32, len: i32)` | Releases a buffer previously returned by `singularity_alloc` |
| `on_element_render` | `(elem_id: i64, state_ptr: i32, state_len: i32, width: f32, height: f32) -> i64` | Returns packed `(ptr \| (len << 32))` pointing to `SPDL` v1 bytes (`<= 256 KiB`), or `0` on error |
| `on_element_event` | `(elem_id: i64, state_ptr: i32, state_len: i32, event_ptr: i32, event_len: i32) -> i64` | Returns packed `(ptr \| (len << 32))` pointing to UTF-8 JSON `PluginElementEventResult` (`<= 128 KiB`), or `0` on error |
| `on_panel_event` | `(panel_ptr: i32, panel_len: i32, event_ptr: i32, event_len: i32) -> i64` | Returns packed `(ptr \| (len << 32))` pointing to UTF-8 JSON `PluginPanelOutcome` (`<= 2 MiB`), or `0` on error |
| `on_port_input` *(Phase 4)* | `(elem_id: i64, state_ptr: i32, state_len: i32, port_ptr: i32, port_len: i32) -> i64` | Delivers `PluginPortInputPayload` (`<= 64 KiB`); returns JSON `PluginElementEventResult` (`<= 128 KiB`) |
| `on_tool_event` *(Phase 4)* | `(tool_ptr: i32, tool_len: i32, event_ptr: i32, event_len: i32) -> i64` | Delivers `PluginToolInputEvent` (`<= 16 KiB`); returns JSON `PluginToolOutcome` (`<= 256 KiB`) |
| `on_import_file` *(Phase 4)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginImportRequest` (`<= 2 MiB` file content); returns JSON `PluginImportOutcome` (`<= 64` ops) |
| `on_export_board` *(Phase 4)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginExportRequest` (`<= 2 MiB` snapshot); returns JSON `PluginExportOutcome` (`<= 4 MiB`) |
| `on_unfurl_url` *(Phase 4)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginUrlUnfurlRequest` (`https://` exact-domain match); returns JSON `PluginUrlUnfurlOutcome` (falls back natively if `handled: false`) |
| `on_mcp_tool_call` *(Phase 4)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers validated `PluginMcpToolCallRequest`; returns JSON `PluginMcpToolCallOutcome` (`<= 512 KiB`) |
| `on_pixel_surface_render` *(Phase 5)* | `(elem_id: i64, handle: i64, state_ptr: i32, state_len: i32, max_w: i32, max_h: i32) -> i64` | Returns binary `SPSF` v1 RGBA8 frame (`<= 4 MiB + 32 B`) for Tier-2 pixel surfaces |
| `on_shader_spec` *(Phase 5)* | `(elem_id: i64, handle: i64, state_ptr: i32, state_len: i32) -> i64` | Returns JSON `PluginShaderSpec` (`<= 40 KiB`) containing `naga`-validated `plugin_fragment` WGSL |
| `on_action_triggered` *(v0.2)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginActionRequest` (toolbar/context/radial/Command Palette); returns JSON `PluginActionOutcome` (1-Undo `ops`, `open_panel_id`, `focus_element_id`, scrubbed `notice`) |
| `on_element_changed` *(v0.2)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers filtered `PluginElementChangedEvent` (`<= 64` items); returns JSON `PluginWorldEventOutcome` (re-entrancy depth `<= 2`) |
| `on_selection_changed` *(v0.2)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginSelectionChangedEvent`; returns JSON `PluginWorldEventOutcome` |
| `on_connector_changed` *(v0.2)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginConnectorChangedEvent` (`<= 128` connectors); returns JSON `PluginWorldEventOutcome` |
| `on_host_event` *(v0.3)* | `(req_ptr: i32, req_len: i32) -> i64` | Delivers `PluginHostLifecycleEvent` (`board_switched`, `theme_changed`, `viewport_changed`, `layers_changed`, `plugin_message`); returns JSON `PluginWorldEventOutcome` (`host_requests` supported) |
| `on_state_migrate` *(v0.3)* | `(elem_id: i64, from_ver: i32, to_ver: i32, state_ptr: i32, state_len: i32) -> i64` | Optional migration when persisted `schema_version < decl.schema_version`; returns JSON `PluginStateMigrationResult { state, fallback? }` (`<= 128 KiB`) |
| `singularity_load_script` *(JS runner)* | `(script_ptr: i32, script_len: i32) -> i32` | Optional script-engine bootstrap (used by `singularity_js_runner.wasm`); returns `0` on success |

### Packing Rule
```rust
fn pack_ptr_len(ptr: u32, len: u32) -> i64 {
    ((ptr as u64) | ((len as u64) << 32)) as i64
}
```
The host copies the output bytes synchronously immediately after the call returns, so you may reuse one static output scratch buffer (see `plugins/calculator/src/arena.rs`). The host always calls `singularity_dealloc` for every **input** buffer it allocated — and **never** on returned guest-owned output buffers (on `wasmtime`, `wasmi`, and Web Workers alike).

### Web Worker Sandbox Parity (`wasm32`)
- **1 Dedicated Web Worker per plugin** with Transferable `ArrayBuffer`s (`MessageChannel`, zero `SharedArrayBuffer`).
- Verifies `singularity_abi_version() === 1`, core exports (`memory`, `singularity_alloc`, `singularity_dealloc`), required surface exports, and `memory.buffer.byteLength <= maxMemoryBytes` on load.
- Passes `u64` IDs (`element_id`, `handle`, `req_id`) losslessly via JS `BigInt`, validates `MAX_*_INPUT_BYTES` before posting, and wraps `singularity_dealloc` in `try/catch` inside `finally`.
- Forwards worker `onerror` events cleanly, reports live `memBytes` telemetry back to `plugin_diagnostics()`, and enforces a worker-side `32/s` log rate cap + fatal UTF-8 `TextDecoder` on `env.singularity_log(level, ptr, len)` (capped at `2048 B`, PII/secret scrubbed).
- Enforces `15 s` load / `5 s` call timeouts (scheduled via `next_timeout_deadline()`, terminating hung workers without affecting other plugins) and `3` crashes / `10 s` auto-quarantine (including SPDL/JSON decode failures).

### Optional Host Imports
- `env.singularity_log(level: i32, ptr: i32, len: i32)`
  - `level`: `0..=1` debug, `2` warn, `3+` error (never spams `info!` per frame).
  - Capped at `2048` bytes per message and `32` messages/sec per plugin.
  - Host automatically redacts `Bearer <tok>`, `Authorization:`, API key prefixes (`sk-`, `pk_`, `ghp_`, `gho_`, `AIza`, `ya29.`), `token=`/`api_key=`/`key=`/`sig=`/`signature=` query params, and email addresses.
- `env.singularity_now_ms() -> f64` — wall-clock UTC milliseconds (`web_time::SystemTime` on native, `Date.now()` on Web Worker), wired into QuickJS `Date.now()` (with monotonic `performance.now()` fallback).
- `env.singularity_random_u64() -> i64` — CSPRNG 64-bit random value (`getrandom::fill` on native, `crypto.getRandomValues` on Web Worker), wired into QuickJS `Math.random()`.

### Sandbox Limits & Quarantine
- **Fuel & Timeouts**: `120_000_000` fuel per call (`wasmtime` + `wasmi`), with `100 ms` interactive timeout vs `5_000 ms` Desktop background timeout (`on_import_file`, `on_export_board`, `on_unfurl_url`, `on_mcp_tool_call`).
- **Linear Memory**: `32 MiB` default (`128 MiB` max elevated, honored **only** when the backing capability is **granted**, not merely declared); growth beyond ceiling traps with `MemoryLimitExceeded`.
- **Crash Isolation**: A trap, invalid `SPDL`, or invalid JSON affects *only* your plugin. **3 crashes within 10 seconds** auto-quarantine your plugin until reloaded.
- **When `on_element_event` returns `new_state: Some(...)`**: The host automatically invokes `on_element_render` with the updated canonical state so the canvas updates in one turn (`< 2 ms` on Desktop).

---

## 5. JSON Event & State Wire Schemas

### `CanonicalValue` Rules (Element State)
- Standard JSON restricted to `null`, `bool`, finite `number` (`-0.0` normalized to `0.0`), UTF-8 `string`, `array`, and object keys sorted canonically (`BTreeMap`).
- Max inline size: **`64 KiB`** (`MAX_PLUGIN_STATE_BYTES`).
- Max nesting depth: **`32`** (`MAX_CANONICAL_DEPTH`).

### Input Event (`PluginElementInputEvent`, passed to `on_element_event`)
```json
{ "type": "click", "region_id": 5, "local_x": 20.0, "local_y": 14.0, "click_count": 1 }
{ "type": "pointer_down", "region_id": 5, "local_x": 20.0, "local_y": 14.0, "button": 0 }
{ "type": "pointer_move", "region_id": 5, "local_x": 28.0, "local_y": 16.0 }
{ "type": "pointer_up", "region_id": 5, "local_x": 28.0, "local_y": 16.0, "button": 0 }
{ "type": "wheel", "region_id": 5, "local_x": 20.0, "local_y": 14.0, "delta_x": 0.0, "delta_y": -12.0 }
{ "type": "key_down", "key": "Enter", "shift": false, "ctrl": false, "alt": false }
{ "type": "ime_commit", "text": "こんにちは" }
{ "type": "resized", "width": 320.0, "height": 420.0 }
{ "type": "connector_attached", "connector_id": 9, "peer_element_id": 3 }
{ "type": "connector_detached", "connector_id": 9, "peer_element_id": 3 }
{ "type": "host_reply", "reply": { "type": "kv_value", "req_id": 2, "key": "k", "value": "v" } }
```
*Host caps event JSON at `16 KiB` (except `host_reply`, capped at `MAX_ELEMENT_HOST_REPLY_INPUT_BYTES = 2 MiB`). `pointer_*` requires `HIT_REGION_FLAG_DRAG` (`1 << 0`), and `wheel` requires `HIT_REGION_FLAG_WHEEL` (`1 << 1`). When `text_focused`, `ctrl`/`alt` combos pass through except reserved `Ctrl+K/F/Z/Y/W/Q`.*

### Event Result (`PluginElementEventResult`, returned from `on_element_event` / `on_port_input`)
```json
{
  "handled": true,
  "undo_label": "Calculator Input",
  "new_state": { "acc": 0, "disp": "7", "expr": "", "fresh": false, "op": "" },
  "new_fallback": {
    "title": "Calculator",
    "subtitle": "7",
    "searchable_text": "Calculator 7",
    "preview_blob_ref": "blob://<64-hex-sha256>"
  },
  "port_outputs": [{ "port": "result", "value": 7 }],
  "new_blob_refs": ["blob://<64-hex-sha256>"],
  "dirty_surfaces": [1],
  "open_panel_id": "inspector",
  "host_requests": [{ "op": "cancel_timer", "timer_id": 1 }]
}
```
If the event wasn't handled, return `{"handled":false}`. `new_state`, `new_fallback`, `port_outputs`, `new_blob_refs` (validated 64-hex SHA-256 with optional `"blob://"` prefix), `dirty_surfaces` (Tier-2 pixel surface handles to re-render), `open_panel_id`, and `host_requests` (`<= 16`) are optional; if `new_state`/`new_fallback` are omitted (e.g., on `connector_attached`), no Undo step is pushed.

---

## 6. Binary `SPDL` v1 `PluginDisplayList` Format (Byte-by-Byte, Little-Endian)

All integers and IEEE-754 `f32` values are **little-endian**. Every float must be finite (`!NaN`, `!Inf`). Every rect is `[x, y, w, h]` in **element-local logical coordinates** `(0, 0)` = top-left of element, with `w >= 0` and `h >= 0`.

### 6.1 Header (16 bytes)
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| `0` | `u32` | `magic` | MUST be `0x5350_444C` (`"SPDL"`) |
| `4` | `u16` | `version` | MUST be `1` |
| `6` | `u16` | `primitive_count` | `0..=512` |
| `8` | `u16` | `hit_region_count` | `0..=128` |
| `10` | `u16` | `imposter_offset` | MUST be `16` |
| `12` | `u32` | `reserved` | MUST be `0` |

### 6.2 `ColorSpec` (8 bytes)
- Explicit RGBA8: `[0, r, g, b, a, 0, 0, 0]`
- Semantic Theme Token: `[1, token_lo, token_hi, 0, 0, 0, 0, 0]` where `token: u16` is:
  - `0` = `CanvasBg`
  - `1` = `ElementBg`
  - `2` = `ElementText`
  - `3` = `UiAccent`
  - `4` = `UiBorder`
  - `5` = `UiIcon`
  - `6` = `ElementHighlight`
  - `7` = `Connector`

### 6.3 Mandatory `ImposterCard` (48 bytes, immediately after header)
Rendered automatically whenever `max(w, h) * camera_zoom < lod_min_screen_px` (recommended `32.0`).

| Offset | Type | Field |
| ---: | :--- | :--- |
| `0` | `[f32; 4]` | `rect` (`[x, y, w, h]`) |
| `16` | `f32` | `corner_radius` (`>= 0`) |
| `20` | `f32` | `border_width` (`>= 0`) |
| `24` | `u8` | `border_style` (`0 = Solid`, `1 = Dashed`, `2 = Dotted`) |
| `25` | `u8` | `has_shadow` (`0` or `1`) |
| `26` | `u16` | `reserved` (`0`) |
| `28` | `ColorSpec` | `fill` (8 B) |
| `36` | `ColorSpec` | `border` (8 B) |
| `44` | `f32` | `lod_min_screen_px` (`>= 0`) |

### 6.4 Primitive Stream (`primitive_count` entries)
Each entry begins with a **4-byte header**: `tag: u8`, `lod_min_px: u8`, `flags: u16` (`0`), followed by payload:

- **`0x01 Card` (44 B payload)**: `rect: [f32; 4]`, `corner_radius: f32`, `border_width: f32`, `border_style: u8`, `has_shadow: u8`, `pad: u16`, `fill: ColorSpec`, `border: ColorSpec`.
- **`0x02 Shape` (48 B payload)**: `shape_id: u16` (built-in index `0..46`), `has_asset: u16` (`0`/`1`), `rect: [f32; 4]`, `rotation: f32`, `stroke_width: f32`, `fill: ColorSpec`, `stroke: ColorSpec`, `asset_str_off: u32`, `asset_str_len: u32`.
- **`0x03 Text` (40 B payload)**: `rect: [f32; 4]`, `font_size: f32` (`> 0`), `align: u8` (`0=Left, 1=Center, 2=Right`), `pad: u8`, `weight: u16` (`>= 600` renders bold), `color: ColorSpec`, `str_off: u32`, `str_len: u32`. *Opt-in `flags` (`v0.3`): `TEXT_FLAG_VALIGN_TOP = 1`, `TEXT_FLAG_VALIGN_BOTTOM = 2` (default `0` = center), `TEXT_FLAG_ITALIC = 1 << 2` (`4`).*
- **`0x04 Media` (32 B payload)**: `rect: [f32; 4]`, `asset_str_off: u32`, `asset_str_len: u32`, `corner_radius: f32`, `mask_kind: u8` (`0 = None`, `1 = Rectangle`, `2 = Circle`), `pad: [u8; 3]`, `opacity: f32` (`0.0..=1.0`).
- **`0x05 Stroke` (16 B + `8 * N` B)**: `point_count: u16` (`<= 1024`), `pad: u16`, `width: f32`, `color: ColorSpec`, `points: [[f32; 2]; point_count]`.
- **`0x06 Surface` (28 B payload, Tier-2/Tier-3 Phase 5)**: `rect: [f32; 4]`, `kind: u8` (`0=PixelSurface, 1=WgslShader`), `pad: [u8; 3]`, `handle: u64`. *Opt-in `flags` (`v0.3`): `SURFACE_FLAG_EXPLICIT_RADIUS = 1 << 8` (low byte `0..=255` specifies explicit corner radius in px).*

### 6.5 `HitRegion` Table (`hit_region_count × 32` bytes)
Evaluated **back-to-front** (last matching region wins) in native Rust with zero WASM calls:

| Offset | Type | Field |
| ---: | :--- | :--- |
| `0` | `u32` | `region_id` (returned on `click` event) |
| `4` | `[f32; 4]` | `local_rect` (`[x, y, w, h]`) |
| `20` | `u8` | `cursor` (`0=Default, 1=Pointer, 2=Text, 3=Grab, 4=Crosshair, 5=NotAllowed`) |
| `21` | `u8` | `hover_alpha` (`0..=255` subtle tint strength) |
| `22` | `u16` | `flags` (`0`, or `HIT_REGION_FLAG_DRAG = 1 << 0` \| `HIT_REGION_FLAG_WHEEL = 1 << 1`) |
| `24` | `u32` | `tooltip_str_off` |
| `28` | `u32` | `tooltip_str_len` (`0` = no tooltip) |

### 6.6 String Table & Trailing-Byte Check
- `str_table_len: u32` (`<= 32768`) followed by exact `str_table_len` bytes of valid UTF-8.
- **No trailing bytes** permitted; decoder rejects any mismatch, overflow, non-finite float, invalid enum tag, or invalid UTF-8.
- **Total encoded `SPDL` cap**: `<= 256 KiB`.

### 6.7 Built-In `shape_id` Table (`0..=45` for `0x02 Shape` & `create_shape_card`)
| ID | `ShapeKind` | ID | `ShapeKind` | ID | `ShapeKind` | ID | `ShapeKind` |
| ---: | :--- | ---: | :--- | ---: | :--- | ---: | :--- |
| `0` | `Rectangle` | `12` | `Star` | `24` | `Lightning` | `36` | `FlowManualOp` |
| `1` | `RoundedRectangle` | `13` | `Arrow` | `25` | `Ring` | `37` | `FlowDelay` |
| `2` | `Circle` | `14` | `DoubleArrow` | `26` | `Shield` | `38` | `FlowDisplay` |
| `3` | `Ellipse` | `15` | `Trapezoid` | `27` | `Sparkle` | `39` | `FlowMerge` |
| `4` | `Triangle` | `16` | `SpeechBubble` | `28` | `Teardrop` | `40` | `FlowOr` |
| `5` | `RightTriangle` | `17` | `Cloud` | `29` | `FlowDecision` | `41` | `UmlActor` |
| `6` | `Diamond` | `18` | `Cross` | `30` | `FlowData` | `42` | `UmlPackage` |
| `7` | `Parallelogram` | `19` | `LeftBrace` | `31` | `FlowDatabase` | `43` | `UmlComponent` |
| `8` | `Pentagon` | `20` | `RightBrace` | `32` | `FlowTerminal` | `44` | `UmlNode` |
| `9` | `Hexagon` | `21` | `ChevronRight` | `33` | `FlowPredefined` | `45` | `UmlNote` |
| `10` | `Octagon` | `22` | `TagRight` | `34` | `FlowPreparation` | | |
| `11` | `Cylinder` | `23` | `Heart` | `35` | `FlowManualInput` | | |

*`create_shape_card.shape_kind` accepts snake_case, PascalCase, or common aliases (e.g., `"rounded_rectangle"`, `"RoundedRectangle"`, `"diamond"`, `"flow_database"`); unknown names fall back to `RoundedRectangle`.*

---

## 7. Tier-4 Floating HUD Panels (`on_panel_event`, `PluginUiTree` & `UiPatch`)

Declare panels in `manifest.toml` with `[[hud_panels]]` (`panel_id`, `title`, optional `icon_asset`, optional `default_shortcut`, optional `default_size` in `280..=960 × 240..=840`, optional `ui_icon`) and request `{ capability = "hud_panel", max_panels = 1, default_shortcut = "Ctrl+Shift+A" }`. Users launch both canvas elements and HUD panels from the Left Element Sidebar **`Plugins`** drawer and `Settings -> Plugins`.

- **Zero-work collapsed path**: While a panel pill is collapsed, Singularity invokes **zero WASM calls** and runs **zero tree layout/rendering**. `mount` fires on first expand.
- **Registry limits**: `MAX_FLOATING_PANELS = 16` (shared with `Layers` and `Media`). Panel body max `960 × 840` (clamped to screen safe margins). Pill anchors and body sizes persist across restarts.

### 7.1 `PluginPanelInputEvent` (Host → `on_panel_event`, tagged `"type"`, `<= 2 MiB`)
```json
{ "type": "mount", "has_secret_slots": { "openai_key": true }, "today_iso": "2026-12-23" }
{ "type": "secrets_updated", "has_secret_slots": { "openai_key": true, "gemini_key": true } }
{ "type": "ui", "panel_id": "chat", "node_id": 10, "kind": { "event": "clicked" } }
{ "type": "selection_snapshot", "req_id": 1, "items": [{ "element_id": 42, "kind": "sticky_note", "text": "Plan", "x": 0.0, "y": 0.0, "w": 200.0, "h": 120.0 }] }
{ "type": "kv_value", "req_id": 2, "key": "chat_history_v1", "value": "..." }
{ "type": "http_stream_chunk", "stream_id": 7, "data": "data: {\"choices\":[...]}\n\n" }
{ "type": "http_stream_done", "stream_id": 7, "status": 200, "error": null }
{ "type": "board_ops_result", "req_id": 3, "ok": true, "created_ids": [101, 102], "error": null }
{ "type": "rich_text_flush", "doc_id": "active_note" }
```
**`UiEventKind` variants** (nested inside `"kind": { "event": ... }`):
`clicked`, `text_changed { value }`, `toggled { checked }`, `selected { index }`, `slider_changed { value }`, `submitted { value }`, `dropped_on_canvas { payload, world_x, world_y }`.

> **Security**: `mount.has_secret_slots` and `secrets_updated.has_secret_slots` contain **booleans only** — raw API keys are never passed into WASM. Handle `secrets_updated` so status badges and missing-key banners refresh immediately when the user saves or clears a key. Phase 3 also delivers `rich_text_delta`, `rich_text_link_clicked`, `rich_text_autocomplete_picked`, `cloud_files_listed`, `cloud_file_read`, `cloud_file_written`, and `cloud_file_mutated` — see [Section 8](#8-tier-4-richtexteditor-chrooted-cloudfiles--markdown-vault-walkthrough).

### 7.2 `PluginPanelOutcome` (`on_panel_event` → Host, `<= 2 MiB`)
```json
{
  "ui_tree": { "panel_id": "chat", "title": "AI Chat", "root": { "id": 1, "kind": { "type": "column", "spacing": 8.0 }, "children": [] } },
  "ui_patch": { "panel_id": "chat", "ops": [{ "op": "append_text", "id": 2, "delta": "Hello!" }] },
  "host_requests": [
    { "op": "kv_get", "req_id": 1, "key": "chat_history_v1" }
  ]
}
```
All 3 fields are optional (`ui_tree`, `ui_patch`, `host_requests`). Max `16` `host_requests` per call.

### 7.3 All 25 `UiNodeKind`s (tagged `"type"`, snake_case)
Node shape: `{ "id": <u32>, "kind": { "type": "...", ... }, "children": [...] }`. Caps: `MAX_UI_NODES = 2048`, `MAX_UI_DEPTH = 32`, `MAX_UI_TEXT_BYTES = 262144` (`256 KiB`). All Phase 3.5 fields use `#[serde(default)]` for backward compatibility.

| `"type"` | Fields |
| :--- | :--- |
| `"column"` | `spacing: f32` (`>= 0`) |
| `"row"` | `spacing: f32` (`>= 0`), `wrap?: bool` (default `true`; set `false` for crisp single-row), `equal_columns?: bool` (default `false`; divides available width evenly across children), `item_height?: f32` (`18.0..=128.0`) |
| `"flex_spacer"` | *(pushes following `toolbar` children right-aligned)* |
| `"toolbar"` | `spacing?: f32` (single-row vertically centered; pairs with `flex_spacer`) |
| `"split_pane"` | `left_width: f32`, `min_left_width?: f32`, `max_left_width?: f32`, `left_collapsed?: bool` *(expects 2 children)* |
| `"card"` | `variant?: CardVariant`, `padding?: f32`, `spacing?: f32` |
| `"collapsible"` | `title: String`, `expanded: bool`, `badge?: String` *(emits `toggled`)* |
| `"scroll_area"` | `stick_to_bottom?: bool` (default **`false`**), `max_height?: f32`, `reserve_bottom?: f32` |
| `"label"` | `text: String`, `muted?: bool`, `role?: TextRole`, `font_size?: f32` (`9.0..=48.0`), `align?: "left" \| "center" \| "right"` (default `"left"`) |
| `"button"` | `label: String`, `primary?: bool`, `variant?: ButtonVariant`, `icon?: PluginUiIcon`, `disabled?: bool`, `tooltip?: String`, `copy_text?: String` |
| `"icon_button"` | `icon: PluginUiIcon`, `tooltip: String`, `active?: bool`, `disabled?: bool`, `variant?: ButtonVariant`, `copy_text?: String` |
| `"text_input"` | `value: String`, `placeholder: String`, `multiline?: bool`, `submit_on_enter?: bool`, `max_lines?: u8` |
| `"search_input"` | `value: String`, `placeholder: String` *(native search icon + trailing clear button)* |
| `"checkbox"` | `label: String`, `checked: bool` |
| `"dropdown"` | `options: String[]`, `selected_index: usize`, `min_width?: f32` |
| `"tabs"` | `items: String[]`, `selected_index: usize` *(segmented control)* |
| `"slider"` | `value: f32`, `min: f32`, `max: f32` (finite, `min <= max`) |
| `"divider"` | *(none)* |
| `"badge"` | `text: String`, `tone?: BadgeTone` |
| `"banner"` | `title: String`, `body?: String`, `tone?: BannerTone` *(optional child action buttons)* |
| `"empty_state"` | `icon?: PluginUiIcon`, `title: String`, `body?: String` *(optional starter chips)* |
| `"markdown_preview"` | `markdown: String` *(bold headings, blockquotes, ordered/bullet lists, bold/italic/strike/inline code, copyable fenced code blocks)* |
| `"rich_text_editor"` | `doc_id: String` (full virtualized Tier-4 editor — see Section 8.1) |
| `"tree_item"` | `label: String`, `expanded: bool`, `selected: bool`, `icon?: PluginUiIcon`, `is_folder?: bool`, `depth?: u8`, `secondary_label?: String`, `drag_payload?: String` (`<= 512 B`, enables drag-to-canvas emitting `dropped_on_canvas { payload, world_x, world_y }`) |
| `"spacer"` | `size: f32` (`>= 0`) |

**Closed-set styling enums (`snake_case`)**:
- `ButtonVariant`: `secondary` (default), `primary`, `ghost`, `danger`
- `CardVariant`: `surface` (default), `elevated`, `well`, `accent`, `danger`, `subtle`
- `BadgeTone`: `neutral` (default), `accent`, `success`, `warning`, `danger`
- `TextRole`: `body` (default), `title`, `section`, `caption`, `muted`, `code`, `danger`, `accent`
- `BannerTone`: `info` (default), `success`, `warning`, `danger`
- `PluginUiIcon` (31 semantic icons mapped onto bundled `IconId`s): `sparkles`, `chat`, `notes`, `calculator`, `plus`, `folder`, `folder_open`, `file_text`, `search`, `refresh`, `sync`, `cloud_off`, `settings`, `key`, `send`, `stop`, `copy`, `trash`, `edit`, `pin`, `mind_map`, `calendar`, `sidebar`, `chevron_right`, `chevron_down`, `alert`, `check`, `link`, `close`, `chart`, `tool`

> **Native declarative copy**: Setting `copy_text` on `button` or `icon_button` copies directly to the OS clipboard with 1.2s `"Copied"` feedback and **zero WASM round-trip**. Because the host executes this on direct user click without exposing clipboard contents to WASM, `copy_text` does **not** require the `clipboard` capability.

### 7.4 All 9 `UiPatchOp`s (tagged `"op"`, snake_case, `MAX_UI_PATCH_OPS = 512`)
`replace_node { node }`, `insert_child { parent, index, node }`, `remove_node { id }`, `set_text { id, text }` *(also updates `search_input.value` and `banner.body`)*, `append_text { id, delta }` (bounded by `MAX_UI_TEXT_BYTES`), `set_checked { id, checked }` *(also updates `collapsible.expanded`)*, `set_slider { id, value }`, `set_selected { id, index }` *(also updates `tabs.selected_index`)*, `set_disabled { id, disabled }` *(also updates `icon_button.disabled`)*.
*Tip: When filtering a file tree via `search_input`, emit `replace_node` targeting only the tree `scroll_area` node so `search_input` keeps focus and caret position.*

### 7.5 `PluginHostRequest` (tagged `"op"`) & `PluginBoardOp` (tagged `"kind"`)
- `read_selection { req_id }` → requires `board.read`. Replies with `selection_snapshot`.
- `read_board { req_id }` → requires `board.read` (`current_board` or `workspace`; reads the active board, capped at 512 elements). Replies with `board_snapshot { req_id, board_title, items }`.
- `read_workspace { req_id, query?, board_id? }` → requires `board.read` with `scope: "workspace"`. Replies with `workspace_snapshot { req_id, active_board_id, boards, error? }` (`<= 64` boards, `<= 64` items/board, `<= 512` total).
- `commit_board_ops { req_id, undo_label, ops }` → requires `board.write`. Non-empty `undo_label`, `<= 32` ops, executes as **1 Undo step**. Replies with `board_ops_result`.
  - `PluginBoardOp::CreateMindmapTree`: `{ "kind": "create_mindmap_tree", "root_title": "...", "branches": [{ "title": "...", "children": ["..."] }] }` (`<= 24` branches, `<= 16` leaves/branch).
  - `PluginBoardOp::CreateStickyNote`: `{ "kind": "create_sticky_note", "text": "...", "offset_x": 0.0, "offset_y": 0.0 }` (finite offsets).
  - `PluginBoardOp::CreateMarkdownNoteCard`: `{ "kind": "create_markdown_note_card", "title": "...", "markdown": "...", "vault_path": "Welcome.md", "offset_x": 0.0, "offset_y": 0.0, "x"?: 345.0, "y"?: 678.0 }` (`vault_path` optional & chroot-validated, `x`/`y` optional exact world placement for drops, `title`/`markdown <= 64 KiB` via `MAX_MARKDOWN_CARD_BYTES`, finite offsets/coords).
  - `PluginBoardOp::CreatePluginElement` *(Phase 4)*: `{ "kind": "create_plugin_element", "plugin_id": "...", "element_type": "...", "x": 0.0, "y": 0.0, "w": 320.0, "h": 220.0, "state": {...}, "fallback": {...}, "caps"?: {...} }`.
  - `PluginBoardOp::CreateUrlCard` *(Phase 4)*: `{ "kind": "create_url_card", "url": "https://...", "title": "...", "description"?: "...", "x": 0.0, "y": 0.0, "w"?: 320.0, "h"?: 112.0 }` (`http(s)://`, `<= 4096 B`).
  - `PluginBoardOp::CreateTextCard` *(Phase 4)*: `{ "kind": "create_text_card", "content": "...", "x": 0.0, "y": 0.0, "w": 240.0, "h": 60.0, "font_size"?: 18.0 }` (`8.0..=144.0`).
  - `PluginBoardOp::CreateShapeCard` *(Phase 4)*: `{ "kind": "create_shape_card", "shape_kind": "RoundedRectangle", "content": "...", "x": 0.0, "y": 0.0, "w": 180.0, "h": 80.0 }`.
  - `PluginBoardOp::ConnectCreated` *(Phase 4)*: `{ "kind": "connect_created", "from_index": 0, "to_index": 1, "label"?: "..." }` (no self-loops; indices refer to earlier ops in the same commit batch).
  - **Track 2 (`v0.3`) mutable, graph, layer & extended creation ops** (all inside 1 atomic Undo step; respect locks & `is_protected_from_delete()`):
    - `create_element`: any of 12 `PluginCreateKind`s (`frame`, `checklist`, `kanban`, `table`, `doc`, `image`, `video`, `audio`, `file_card`, `model3d`, `draw`, `color_swatch`) with optional `surface` (`PluginSurfacePatch`) & `text_style` (`PluginTextStylePatch`). **Wire note**: specify the native kind under `"element_kind"` (NOT `"kind"`, which selects `PluginBoardOp::CreateElement`). Fields: `{ kind: "create_element", element_kind, x?, y?, w, h, title?, subtitle?, content?, color?, asset_ref?, items?: [{ content, completed? }], columns?: string[], rows?: string[][], points?: [x, y][], stroke_width?, surface?, text_style? }` (`frame`: `title`, `subtitle?`; `checklist`: `title?`, `items`; `kanban`: `title?`; `table`: `title?`, `columns`, `rows`; `doc`: `content`; `image`/`model3d`: `title?`, `asset_ref?`; `video`/`audio`: `asset_ref?`; `file_card`: `title`, `subtitle?`, `asset_ref?`; `draw`: `color?`, `points`, `stroke_width?`; `color_swatch`: `title?`, `color?`). `create_shape_card` maps all **46** built-in `ShapeKind`s (see §6.7).
    - `PluginSurfacePatch`: `{ background?, background_end?, border_color?, border_width?, border_style?: "solid"|"dashed"|"dotted", corner_radius?, opacity?, shadow? }` (colors accept `"#rrggbb"`, `"#rrggbbaa"`, or `"none"`).
    - `PluginTextStylePatch`: `{ font_family?, font_size?, color?, bold?, italic?, underline?, strikethrough?, align?: "left"|"center"|"right", line_height? }`.
    - `update_element`: **flattened** top-level partial patch fields alongside `element_id` — NOT nested under `"patch"` (`x`, `y`, `w`, `h`, `rotation_deg`, `content`, `title`, `subtitle`, `locked`, `layer_id`, `parent_id`, `surface`, `text_style`, `plugin_state`, `plugin_fallback`, `plugin_blob_refs`).
    - `delete_elements { element_ids }` (cascades incident connectors) & `set_selection { element_ids }` (`<= 256` IDs).
    - `connect_elements { from_element_id, to_element_id, from_side?, to_side?, from_port?, to_port?, label? }` (`from_side`/`to_side`: `"top"|"right"|"bottom"|"left"`; defaults `"right"`/`"left"`; self-loops rejected; `from_port`/`to_port` auto-label `"<out>-><in>"`), `update_connector` (**flattened** top-level fields: `connector_id`, `from_element_id?`, `to_element_id?`, `label?` — NOT nested under `"patch"`), `delete_connector { connector_id }`.
    - `manage_layer { op }` where `op` is tagged `"action"`: `{ action: "create", name }`, `{ action: "rename", layer_id, name }`, `{ action: "set_visible", layer_id, visible }`, `{ action: "set_locked", layer_id, locked }`, or `{ action: "reorder", layer_id, index }`.
  - **Shared read summary shapes**:
    - `BoardSelectionSummary`: `{ element_id, kind, text, x, y, w, h, rotation_deg?, layer_id?, parent_id?, is_locked?, plugin_id?, element_type?, ports?: PluginPortSpec[], plugin_state? }`.
    - `WorkspaceBoardSummary`: `{ project_id, project_name, board_id, board_title, is_active, element_count, items?: BoardSelectionSummary[] }`.
- `kv_get { req_id, key }` / `kv_set { req_id?, key, value, value_base64? }` / `kv_delete { req_id?, key }` / `kv_list { req_id, prefix? }` → requires `storage.kv`. Isolated namespace `"{plugin_id}\0{key}"`. Limits: `key` non-empty, no `\0`, `<= 256 B`; `value <= 1 MiB`; `kv_list <= 1024` keys (`kv_keys` reply); `kv_set`/`kv_delete` with `req_id` reply with `kv_mutated { req_id, key, ok, error? }`; non-UTF-8 reads return `value_base64`.
- `http_stream_start { stream_id, method, url, headers, secret_slot, body, body_base64?, binary_response? }` → `method` is `"GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD"`, body `<= 4 MiB`. `http_stream_chunk` emits `data_base64` when `binary_response: true`; `http_stream_done` includes safe lowercased `headers` (`<= 64` headers, auth/cookie stripped).
- `blob_store { req_id, bytes_base64, mime_type }` → requires `board.write`, `<= 4 MiB`, pins content-addressed `blob://<sha256>` (replies `blob_stored`). `blob_read { req_id, blob_ref }` → requires `board.read` or plugin ownership (replies `blob_loaded`).
- `schedule_timer { timer_id, delay_ms, repeat }` / `cancel_timer { timer_id }` → `<= 8` active timers/plugin, `delay_ms >= 50` (replies `timer_fired { timer_id, now_ms }`, drives `ControlFlow::WaitUntil` with zero idle CPU).
- `send_plugin_message { target_plugin_id, channel, payload }` → delivered only when target is enabled and subscribes to `plugin_messages` (`MAX_PLUGIN_MESSAGE_BYTES = 64 KiB`, `MAX_PLUGIN_MSG_DEPTH = 2`).
- `open_plugin_settings { section }` → opens `"general"` (`Settings -> Plugins`), `"permissions"`, or `"secrets"` modal directly for this plugin.
- `clipboard_read { req_id }` → requires `clipboard` with `read: true` (`<= 8` ops/`2 s` per plugin). Replies with `clipboard_read_result { req_id, text?, error? }` (`<= 256 KiB`).
- `clipboard_write { req_id, text }` → requires `clipboard` with `write: true` (`<= 8` ops/`2 s` per plugin, `<= 256 KiB`). Replies with `clipboard_write_result { req_id, ok, error? }`.
- `fs_pick_read_file { req_id, title?, extensions?, binary?, multiple? }` → requires `fs.user_picker` (intersects requested extensions with manifest `allowed_extensions`, `<= 2 MiB`, `<= 16` files). Replies with `fs_file_picked { req_id, file_name?, content?, content_base64?, files, cancelled, error? }`.
- `fs_pick_save_file { req_id, suggested_name?, content, content_base64? }` → requires `fs.user_picker` (enforces `allowed_extensions`, rejects path separators/control chars, `<= 2 MiB`, atomic write on native / download on Web). Replies with `fs_file_saved { req_id, ok, cancelled, error? }`.
- **Phase 3 host requests**: `rich_text_load`, `rich_text_set_decorations`, `rich_text_apply_delta`, `focus_element`, and `cloud_files_*` (`list`, `read`, `write`, `mkdir`, `rename`, `trash`, `resolve_conflict`, `sync_now`) — see Section 8.

### 7.6 SSRF, Redirect & Blind Secret Injection Rules
- **HTTPS (`net.http`)**: `https://` port `443` only, public DNS hostname matching exact `allowed_domains` entry. Blocks private/loopback/link-local/CGNAT/reserved IPv4, hex/octal IP encodings, `.localhost`/`.local`/`.internal`/`.home.arpa`/`.lan`, IPv6 literals, special/transition IPv6 ranges (`::a.b.c.d`, `::ffff:0:0:0/96`, NAT64 `64:ff9b::/96` & `64:ff9b:1::/48`, 6to4 `2002::/16`, Teredo `2001::/32`, benchmarking `2001:2::/48`, ORCHID `2001:20::/28`, deprecated site-local `fec0::/10`, discard `100::/64`), and URL credentials (`user@host`).
- **Loopback (`net.local`)**: Plaintext `http://` allowed **only** to `127.0.0.1` or `localhost` on explicitly allowlisted non-zero ports. **Secrets can never be injected over plaintext loopback HTTP.**
- **Redirects**: Checked hop-by-hop (max `5` hops). Changing host away from a secret slot's bound `domain` **fails closed**. On native, `301..=303` redirects rewrite `POST -> GET` and strip the request body plus entity headers (`Content-Type`, `Content-Encoding`, `Content-Language`, `Content-Location`). On Web, `RequestRedirect::Manual` is set automatically.
- **Blind secrets (`secrets.inject`)**: Pass `secret_slot: "openai_key"` — the host loads the key from OS-sealed `plugin_secrets.secret` (`0600` atomic file on native; **memory-only ephemeral map on Web**, never persisted to `localStorage`/IndexedDB), validates `domain`, and injects `header_name: header_prefix + value`. Guest headers with CRLF/NUL or forbidden names (`host`, `cookie`, `proxy-authorization`, `content-length`, `transfer-encoding`, `connection`, `te`, `trailer`, `upgrade`) are rejected; collisions with the bound secret header are stripped.
- **Streaming limits**: Max `4` concurrent streams per plugin, `8 MiB` response ceiling, UTF-8-safe chunk boundaries (`MAX_HTTP_CHUNK_BYTES = 32 KiB`). Collapsing a panel cancels only that panel's active streams (`cancel_all_for_panel`), leaving other panels on the same plugin streaming undisturbed.

### 7.7 Walkthrough: [plugins/llm-chat/](../plugins/llm-chat/)
Official Vault plugin `com.singularity.llm-chat` (reference source in `plugins/llm-chat/`, distributed via the Official Plugin Vault; default panel size `440 × 580`, `ui_icon = "sparkles"`):
- `src/lib.rs` — exports `singularity_abi_version`, `singularity_alloc`, `singularity_dealloc`, `on_panel_event`, `on_action_triggered` (`ask_selection` opening `chat` panel + notice toast), `on_selection_changed` (`selection: true`), and `on_host_event` (`board_switched: true`).
- `src/providers.rs` — OpenAI/Anthropic/Gemini/Ollama defaults, sanitized custom model IDs, `anthropic-version: 2023-06-01` header, and live `GET` model discovery parser.
- `src/history.rs` — structured multi-turn JSON persistence (`chat_history_v1`, graceful legacy fallback) and native multi-turn request builder (`<= 20` turns / `48 KiB`).
- `src/state.rs` & `src/actions.rs` — handles `mount`, live `secrets_updated`, provider/model selection, custom model input, `GET` model refresh on `stream_id >= 1_000_000`, `POST` SSE streaming on `1..` with O(1) `append_text` patches, non-2xx JSON `error.message` banners (with Retry / API Keys / Refresh Models), and 1-Undo Mindmap / Sticky Note synthesis.
- `src/sse.rs` — incremental SSE/NDJSON delta parser + `extract_api_error` helper (including Gemini error arrays and 401/403/404/429 hints).
- `src/mindmap.rs`, `src/ui_json.rs` & `src/json.rs` — responsive `reserve_bottom: 122.0` chat scroll area, starter chips, User/Assistant cards with declarative copy buttons, and zero-dep JSON codecs.

---

## 8. Tier-4 `RichTextEditor`, Chrooted `cloud.files` & Markdown Vault Walkthrough

### 8.1 `RichTextEditor` Wire Protocol & Live Preview Decorations
Embed `{ "type": "rich_text_editor", "doc_id": "active-note" }` inside your `PluginUiTree` (`doc_id` non-empty, `<= 256 B`). The host owns the live buffer, viewport virtualization, UAX #29 graphemes, HarfRust/UAX #9 BiDi shaping, and OS IME; your plugin computes semantic decoration spans asynchronously.

- **Hard limits (`crates/plugin-api/src/rich_text.rs`)**:
  - `MAX_RICH_TEXT_DOC_BYTES = 1 MiB`
  - `MAX_RICH_TEXT_INSERT_BYTES = 256 KiB`
  - `MAX_RICH_TEXT_DECORATIONS = 16_384`
  - `MAX_AUTOCOMPLETE_ITEMS = 64`

**Host → Guest `PluginPanelInputEvent` variants** (tagged `"type"`):
```json
{ "type": "rich_text_delta", "doc_id": "active-note", "revision": 4, "delta": { "offset": 12, "delete_len": 0, "insert_text": "!" }, "cursor_byte": 13 }
{ "type": "rich_text_flush", "doc_id": "active-note" }
{ "type": "rich_text_link_clicked", "doc_id": "active-note", "target": "@42", "span_start": 20, "span_end": 27 }
{ "type": "rich_text_autocomplete_picked", "doc_id": "active-note", "insert_text": "Welcome", "cursor_byte": 18 }
```
*Debounced autosave pattern: update your in-memory buffer and return `rich_text_set_decorations` immediately on `rich_text_delta` (marking the note dirty). Defer `cloud_files_write` until `rich_text_flush` (emitted by the host after `500 ms` idle, on panel collapse, and on exit) or before switching/creating/renaming/syncing notes.*

**Guest → Host `PluginHostRequest` variants** (tagged `"op"`):
```json
{ "op": "rich_text_load", "doc_id": "active-note", "text": "# Hello", "decorations": [...] }
{ "op": "rich_text_set_decorations", "doc_id": "active-note", "revision": 4, "decorations": [...], "autocomplete": [{ "label": "Welcome", "detail": "Welcome.md", "insert_text": "Welcome" }] }
{ "op": "rich_text_apply_delta", "doc_id": "active-note", "delta": { "offset": 2, "delete_len": 3, "insert_text": "[x]" } }
{ "op": "focus_element", "element_id": 42 }
```
*The host shifts existing decoration byte offsets immediately when the user types and discards any `rich_text_set_decorations` reply whose `revision < current_revision`.*

- **`RichTextDecoration` object**: `{ "start": <u32>, "end": <u32>, "style": <DecorationStyle>, "flags": <u16>, "link_target"?: "<string>" }` (`start <= end`, UTF-8 byte offsets).
- **`DecorationStyle` variants** (`snake_case`, 13 total): `heading1`, `heading2`, `heading3`, `bold`, `italic`, `strikethrough`, `inline_code`, `code_block`, `blockquote`, `wiki_link`, `checkbox_unchecked`, `checkbox_checked`, `syntax_marker`.
- **`DecorationFlags` bitmask** (`u16`): `CLICKABLE = 1 << 0` (`1`), `HIDE_WHEN_INACTIVE = 1 << 1` (`2`), `MONOSPACE = 1 << 2` (`4`).
- **Canvas deep links**: Use `target: "@<element_id>"` (from `[[@42]]` wikilinks) and emit `focus_element { element_id: 42 }` on `rich_text_link_clicked` to center the Singularity canvas camera on that element.

### 8.2 Chrooted `cloud.files` Protocol, Offline Cache & CAS Conflicts
Declare `{ capability = "cloud_files", quota_bytes = 67108864, allowed_extensions = ["md", "markdown"] }` in `manifest.toml` (max quota `512 MiB`). All paths are strictly chrooted inside `Singularity/Plugins/<plugin_id>/` using the user's existing Google Drive `drive.file` OAuth scope — zero extra OAuth permissions are requested.

- **Path & size rules (`crates/plugin-api/src/cloud_files.rs`)**:
  - Relative POSIX paths only: `<= 256 B` (`MAX_CLOUD_FILE_PATH_BYTES`), depth `<= 8` (`MAX_CLOUD_FILE_PATH_DEPTH`).
  - Rejects `..`, `.`, leading/trailing `/`, empty segments (`//`), `\`, `:`, control characters, leading/trailing segment whitespace, and trailing `.`.
  - File extension must match `allowed_extensions` (case-insensitive; empty allowlist allows any valid filename).
  - Max file size `4 MiB` (`MAX_CLOUD_FILE_BYTES`), max directory listing entries `1024` (`MAX_CLOUD_DIR_ENTRIES`).
- **Offline-first & Drive sync semantics**: Reads and writes hit the local cache immediately (`PLUGIN_FILES_TABLE` in `redb` on native; IndexedDB `SingularityVault` v6 `"plugin_files"` store on Web, with base64 record encoding so full `4 MiB` payloads fit inside the `6 MiB` record cap and legacy byte arrays remain capped on decode). Directory renames and trashes cascade atomically in a single transaction (rejecting self-moves and collisions). Background sync pushes dirty changes to Google Drive via metadata `PATCH` for renames and in-place media `PATCH` for content (preserving Drive file IDs/revision history), propagates remote deletions when listings are not truncated, preserves newer local `Dirty` edits on sync apply, and detects concurrent edits via CAS `modifiedTime`/`etag` checks. For `cloud_files_resolve_conflict`: when **online**, the host triggers sync and replies with **`cloud_files_listed`** (plus `cloud_file_written` for remaining conflicts); when **offline** (or on local error / permission denied), it replies with **`cloud_file_mutated { req_id, path, ok, error? }`**. Dirty open `RichTextEditor` buffers auto-flush on app exit.

**Guest → Host `PluginHostRequest` ops** (tagged `"op"`):
- `cloud_files_list { req_id, path }` *(empty `path` = vault root)*
- `cloud_files_read { req_id, path }`
- `cloud_files_write { req_id, path, content, expected_etag? }`
- `cloud_files_mkdir { req_id, path }`
- `cloud_files_rename { req_id, from_path, to_path }`
- `cloud_files_trash { req_id, path }`
- `cloud_files_resolve_conflict { req_id, path, choice }` *(`"keep_local"` | `"keep_remote"`)*
- `cloud_files_sync_now { req_id }`

**Host → Guest `PluginPanelInputEvent` replies** (tagged `"type"`):
- `cloud_files_listed { req_id, path, entries, cloud_connected, error? }`
- `cloud_file_read { req_id, path, content?, etag?, modified_time?, sync_state, error? }`
- `cloud_file_written { req_id, path, ok, etag?, modified_time?, conflict?, error? }` *(when a remote edit conflicts, `conflict` carries `{ path, local_modified_time, remote_modified_time, remote_content }`)*
- `cloud_file_mutated { req_id, path, ok, error? }`
- **`CloudFileEntry` object** (elements of `cloud_files_listed.entries`): `{ "path": "<rel>", "is_dir": <bool>, "size_bytes": <u64>, "modified_time": "<str>", "etag"?: "<str>", "sync_state": <CloudFileSyncState> }`.
- **`CloudFileSyncState` values**: `local_only`, `synced`, `dirty`, `conflict`.

> [!NOTE]
> **Wire tag naming**: Request ops in `PluginHostRequest` are all **plural** (`cloud_files_*`), while single-file reply event tags in `PluginPanelInputEvent` are **singular** (`cloud_file_read`, `cloud_file_written`, `cloud_file_mutated`). Only `cloud_files_listed` is plural.

### 8.3 Walkthrough: [plugins/markdown-vault/](../plugins/markdown-vault/)
Official Vault plugin `com.singularity.markdown-vault` (`panel_id = "vault"`, shortcut `Ctrl+Shift+M`, default size `680 × 540`, `ui_icon = "notes"`, bundled monochrome `assets/notes.svg` via `icon_asset = "notes.svg"`), reference source in `plugins/markdown-vault/` and distributed via the Official Plugin Vault:
- `src/lib.rs` — Core ABI v1 exports (`singularity_abi_version`, `singularity_alloc`, `singularity_dealloc`, `on_panel_event`, `on_action_triggered`).
- `src/tree.rs` — hierarchical folder/file projection (`<= 300` rows), `drag_payload` on file `tree_item`s for drag-to-canvas note pinning, and case-insensitive live `SearchInput` filter.
- `src/state.rs` & `src/cloud_events.rs` — vault tree state, `today_iso` tracking, `dropped_on_canvas` pending drop pinning, debounced `rich_text_delta` + `rich_text_flush`, `[[` autocomplete, and `cloud.files` save/conflict state.
- `src/actions.rs` & `src/crud.rs` — sidebar toggle, `replace_node`-only search filtering (preserves `SearchInput` focus), real-date `Daily/YYYY-MM-DD.md` (`new_daily_note` Command Palette action), folder `mkdir`, inline rename, 2-click trash confirmation, conflict resolution banner, `sync_now`, 1-Undo `CreateMarkdownNoteCard::{x, y}` pinning, and `[[@id]]` `FocusElement`.
- `src/markdown_parse.rs` — single-pass Markdown Live Preview decoration parser (`headings`, `bold`, `italic`, `strikethrough`, `inline_code`, `code_block`, `blockquote`, `[[wikilink]]`, checkboxes with `HIDE_WHEN_INACTIVE` markers).
- `src/ui_json.rs` & `src/json.rs` — Obsidian-style `SplitPane` layout, collapsible Links footer, and single-buffer zero-dep JSON codecs.
- **Performance pattern (verified in Phase 3.5 release bench: `4.73 ms` avg / `5.16 ms` max on 50 KB / `8,548` decorations)**: bulk slice escaping in `json.rs`, fast byte-skip scanning in `markdown_parse.rs`, stack-formatted `checkbox_target` & `push_u32` (zero `core::fmt`), debounced `RichTextFlush`, and single-buffer `build_tree_with_writer`.

---

## 9. Phase 4 Extensions: Reactive Ports, Tools, IO Hooks & Dynamic MCP Tools

### 9.1 `manifest.toml` Declarations
Declare optional Phase 4 surfaces alongside `[[elements]]` (`ports`) and request matching capabilities (`canvas_tool`, `board_read`/`board_write`, `mcp_tools`):
- `[[elements]]` → `ports = [{ name = "value", direction = "input" | "output" | "bidirectional", value_kind = "any" | "number" | "text" | "bool" | "json" | "color", label = "Value" }]`
- `[[canvas_tools]]` → `tool_id`, `label`, `ui_icon`, `cursor` *(PascalCase, e.g. `"Crosshair"`)*, optional `shortcut_hint`
- `[[importers]]` → `importer_id`, `label`, `extensions = ["series", "chart"]`, `mime_types`
- `[[exporters]]` → `exporter_id`, `label`, `extension = "csv"`, `mime_type = "text/csv"`
- `[[url_unfurlers]]` → `unfurler_id`, `label`, `domains = ["github.com"]` *(exact HTTPS domain match)*
- `[[mcp_tools]]` → `tool_id`, `description`, `input_schema` *(strict JSON Schema, no `$ref`/`$defs`/opaque objects/untyped arrays)*, `read_only`, `destructive`

> [!IMPORTANT]
> **PascalCase Wire Tags for Tool Previews**: `CursorKind`, `ColorSpec`, and `ThemeTokenId` use default serde **PascalCase** tags — NOT `snake_case`:
> - `CursorKind`: `"Default"`, `"Pointer"`, `"Text"`, `"Grab"`, `"Crosshair"`, `"NotAllowed"`
> - `ColorSpec`: `{"ThemeToken":"UiAccent"}` or `{"Rgba":[127,86,217,32]}`
> - `ThemeTokenId`: `"CanvasBg"`, `"ElementBg"`, `"ElementText"`, `"UiAccent"`, `"UiBorder"`, `"UiIcon"`, `"ElementHighlight"`, `"Connector"`

### 9.2 Reactive Connector Ports (`on_port_input`)
- Creating/re-attaching a connector fires `connector_attached` on the source plugin element (return `port_outputs` without `new_state` so zero Undo step is pushed).
- **Input JSON (`PluginPortInputPayload`, `<= 64 KiB`)**: `{ "port": "<in_port>", "source_element_id": <u64>, "source_port": "<out_port>", "value": <CanonicalValue <= 32 KiB> }`. Returns `PluginElementEventResult` (`<= 128 KiB`).
- Downstream updates propagate asynchronously (including `dirty_surfaces` pixel-surface refreshes) with **`MAX_PORT_PROPAGATION_DEPTH = 16`**, **`MAX_WAVE_FANOUT = 128`**, and **ancestor-path raw element ID cycle detection** (allows diamond fan-in while blocking `A <-> B` loops).
- All downstream state changes coalesce into the originating Undo step via `HistoryStack::append_ops_to_last`.
- Optional connector label routing: `"<out_port>-><in_port>"` or `"<in_port>"`; otherwise matches the first compatible input/bidirectional port by `value_kind`.

### 9.3 Custom Canvas Tools, Importers, Exporters & URL Unfurlers
- **Canvas Tools (`on_tool_event`)**: Activated via Left Sidebar `"Plugins"` drawer (`"CANVAS TOOLS"`) or `Settings -> Plugins`.
  - **Input (`PluginToolInputEvent`, tagged `"type"`, `<= 16 KiB`)**:
    - `{ "type": "activated" }` | `{ "type": "deactivated" }` | `{ "type": "cancel" }`
    - `{ "type": "pointer_down" | "pointer_up", "world_x": f32, "world_y": f32, "shift"?: bool, "alt"?: bool }`
    - `{ "type": "pointer_move", "world_x": f32, "world_y": f32, "dragging"?: bool, "shift"?: bool, "alt"?: bool }`
    - `{ "type": "key_down", "key": string, "shift"?: bool, "ctrl"?: bool, "alt"?: bool }`
  - **Output (`PluginToolOutcome`, `<= 256 KiB`)**: `{ "handled": bool, "clear_preview"?: bool, "preview"?: PluginToolPreviewShape[], "cursor"?: CursorKind, "deactivate_tool"?: bool, "commit"?: { "undo_label": string, "ops": PluginBoardOp[] } }` (`<= 128` preview shapes, `<= 512` polyline pts, `<= 64` commit ops).
  - **`PluginToolPreviewShape` variants** (tagged `"kind"`):
    - `{ "kind": "rect", "rect": [x,y,w,h], "stroke_width": f32, "dashed"?: bool, "stroke": ColorSpec, "fill"?: ColorSpec }`
    - `{ "kind": "line", "from": [x,y], "to": [x,y], "stroke_width": f32, "dashed"?: bool, "color": ColorSpec }`
    - `{ "kind": "polyline", "points": [[x,y],...], "stroke_width": f32, "dashed"?: bool, "color": ColorSpec }`
    - `{ "kind": "circle", "center": [x,y], "radius": f32, "stroke_width": f32, "stroke": ColorSpec, "fill"?: ColorSpec }`
    - `{ "kind": "label", "pos": [x,y], "text": string, "color": ColorSpec }` (`<= 256 B`)
  - `Escape` sends `cancel` and exits cleanly.
- **Importers (`on_import_file`)**: Zero-disk-IO `has_matching_plugin_importer` check runs before reading up to `MAX_PLUGIN_IMPORT_BYTES` (`2 MiB`) via `.take()`.
  - **Input (`PluginImportRequest`)**: `{ "importer_id", "file_name", "extension", "mime_type"?, "content_utf8"?, "content_base64"?, "world_x", "world_y" }`.
  - **Output (`PluginImportOutcome`)**: `{ "handled": bool, "undo_label"?, "ops"?: PluginBoardOp[], "error"? }` (`<= 64` ops). Declining (`handled: false`), failing, or erroring falls back to native file ingest. **Coordinate contract**: host commits returned ops with `origin = Vec2::ZERO`, so emit **absolute world coordinates**.
- **Exporters (`on_export_board`)**: Listed in the Export popup when `board.read` is granted. Under `BoardReadScope::Selection`, connectors are filtered to those whose both endpoints lie inside the selection.
  - **Input (`PluginExportRequest`, `<= 2 MiB`)**: `{ "exporter_id", "board_title", "elements": [{ element_id, kind, title, text, x, y, w, h }], "connectors": [{ connector_id, from_element_id?, to_element_id?, label }], "workspace_boards"?: WorkspaceBoardSummary[] }`.
  - **Output (`PluginExportOutcome`, `<= 4 MiB`)**: `{ "ok": bool, "filename"?, "mime_type"?, "content_utf8"?, "content_base64"?, "error"? }` (no path separators/`..`/control chars in `filename`, `<= 128 B`).
- **URL Unfurlers (`on_unfurl_url`)**: Triggered on paste/drop of exact-domain `https://` URLs. Same absolute-world coordinate contract as importers (`world_x`/`world_y` -> `origin = Vec2::ZERO`).
  - **Input (`PluginUrlUnfurlRequest`)**: `{ "unfurler_id", "url", "domain", "world_x", "world_y" }`.
  - **Output (`PluginUrlUnfurlOutcome`)**: `{ "handled": bool, "undo_label"?, "ops"?: PluginBoardOp[], "error"? }`. Returning `handled: false` or error falls back to native URL card ingest.

### 9.4 Dynamic Live-Bridge MCP Tools (`on_mcp_tool_call`)
- Exposed only while desktop Singularity is running with the plugin enabled and `mcp.tools` granted.
- Canonical tool name: `plugin__<plugin_slug>__<tool_slug>` (`.` and `-` replaced by `_`, lowercase `[a-z0-9_]`, `<= 64` bytes via `MAX_MCP_TOOL_NAME_BYTES`).
- Host validates both tool schema (`validate_mcp_tool_schema`) and incoming call arguments (`validate_mcp_tool_arguments`) before dispatching off-thread; offline `tools/list` exposes only the 25 built-in tools.
- **Input (`PluginMcpToolCallRequest`)**: `{ "tool_id", "args": { ... }, "board_title"?, "selected_elements"?: BoardSelectionSummary[] }`.
- **Output (`PluginMcpToolCallOutcome`, `<= 512 KiB`)**: `{ "ok": bool, "result_json"?: <any JSON>, "error"?, "undo_label"?, "board_ops"?: PluginBoardOp[] }`. **Important**: the field name is **`board_ops`** (NOT `ops`), and the result payload field is **`result_json`** (NOT `result`).

### 9.5 Walkthrough: [plugins/live-chart/](../plugins/live-chart/)
Official Vault plugin `com.singularity.live-chart` (reference source in `plugins/live-chart/`, distributed via the Official Plugin Vault), exporting all 6 Phase 4 ABI hooks plus `on_action_triggered` (`clear_series` on `ContextMenu` + `CommandPalette` for `OwnElements`, destructive, returning v0.3 `UpdateElement`):
- `src/lib.rs` & `src/state.rs` — `value` (input) / `latest` (output) reactive ports (`<= 16` pts), `Bars`/`Line` toggle & `Clr` hit regions.
- `src/spdl.rs` — retained `SPDL` v1 bar/line chart encoder (`0` WASM calls on pan/zoom).
- `src/tool.rs` — `draw_chart` interactive drag tool using `thread_local! Cell` (zero `static mut`), emitting PascalCase `"Crosshair"` / `{"ThemeToken":"UiAccent"}` / `{"Rgba":[127,86,217,32]}` dashed `Rect` preview and committing a Chart in 1 Undo.
- `src/io_hooks.rs` — `.series`/`.chart` importer, `.mmd`/`.mermaid` flowchart importer (`create_shape_card` + `connect_created`), RFC-4180 `board_csv` exporter, and `github.com` issue/PR/repo URL unfurler.
- `src/mcp.rs` — `plot_series` dynamic MCP tool computing `{ count, min, max, mean, latest }` and creating a populated Live Chart in 1 Undo.

---

## 10. Phase 5: Tier-2 Pixel Surfaces, Tier-3 WGSL Shaders, SDKs, CLI & Signing

### 10.1 Tier-2 RGBA8 Pixel Surfaces (`on_pixel_surface_render`, `SPSF` v1)
Declare `{ capability = "render_pixel_surface", max_width = 512, max_height = 512 }` (hard cap `1024×1024`, `4 MiB`). Emit `SPDL` opcode `0x06 Surface` with `SurfaceKind::PixelSurface` (`0`) and a `u64` handle; return `dirty_surfaces: [<handle>]` from `on_element_event` whenever pixels need re-uploading.

- **Binary `SPSF` v1 wire layout** (`32 B` little-endian header + `dirty_width * dirty_height * 4` RGBA8 bytes):
  - `magic: u32 = 0x5350_5346` (`"SPSF"`), `version: u16 = 1`, `flags: u16` (`1 = full_clear`)
  - `surface_width: u32`, `surface_height: u32`, `dirty_x: u32`, `dirty_y: u32`, `dirty_width: u32`, `dirty_height: u32`
- **Host guarantees**: Validated against declared bounds and `max_texture_dimension_2d`, uploaded under the `1.5 ms/frame` staging budget, tracked in `VramCategory::PluginTexture`, and LRU-evicted (`64 MiB` Desktop / `32 MiB` Web & Mobile; coldest off-screen first).

### 10.2 Tier-3 `naga`-Validated WGSL Shaders (`on_shader_spec`)
Declare `{ capability = "render_wgsl_shader", max_fps = 30 }` (`1..=60`). Emit `SPDL` opcode `0x06 Surface` with `SurfaceKind::WgslShader` (`1`). Implement `on_shader_spec(element_id, handle, state_ptr, state_len) -> i64` returning JSON:
```json
{ "wgsl_source": "fn plugin_fragment(uv: vec2<f32>, time_sec: f32, size_px: vec2<f32>, params0: vec4<f32>, params1: vec4<f32>) -> vec4<f32> { ... }", "target_fps": 30, "params": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], "cache_key": 1 }
```
- **Host wrapper contract**: Supply **only** `plugin_fragment(...)` (no entrypoints, bindings, or globals). Host binds `@group(1) @binding(0)` (`64 B` `PluginShaderUniform`: `rect`, `rot_time`, `params0`, `params1`), clamps output NaN-safely to `0..=1`, and applies SDF corner rounding + AA.
- **Static `naga` bans & caps** (`<= 32 KiB` WGSL, `<= 40 KiB` JSON): rejects `enable `, `requires `, `diagnostic`, `@group`, `@binding`, `@vertex`, `@fragment`, `@compute`, `var<storage`, `var<workgroup`, `var<uniform`, `var<private`, `atomic`, `texture_`, `sampler`, `override`; caps `32` functions, `2048` expressions, loop depth `<= 2`, total loops `<= 8`.
- **Execution & TDR safety**: Animates strictly while visible in `Detail` mode and window is focused, at `<= target_fps` (`0` WASM calls across render frames). On validation error or GPU device-lost reset, the plugin's shaders are auto-disabled until explicitly reloaded.

### 10.3 Rust SDK (`sdk/rust`) & JS/TS SDK (`sdk/js`)
- **Rust SDK ([sdk/rust/](../sdk/rust/))**: `singularity-plugin-sdk` (crate `v0.1.0`, targeting `singularity:plugin@0.3.0`) provides safe helpers for Core ABI v1 (`abi.rs` + `export.rs` — `export_plugin!` and stateful `export_plugin_stateful!` over `SingularityStatefulPlugin` generating all 3 core exports + all hooks including Phase 4, `v0.2`, and `v0.3` `on_host_event`/`on_state_migrate` with full `// SAFETY:` proofs; host logging, `now_ms()`, and `random_u64()` in `logging.rs`; `JsonWriter` + `protocol/{mod,board_ops,requests}.rs` typed builders with flattened `BoardOp::update_element`), complete `SPDL` v1 (`spdl.rs` + `spdl_types.rs`: `imposter_prim`, `card_prim` w/ `BorderStyle`, `shape`, `text_prim`, `media` w/ `MaskKind`, `stroke`, `surface`/`surface_with_radius`, `hit_region_prim`, and per-primitive `lod_min_px`), `SPSF` v1 & `ShaderSpec` (`surface.rs`), and Tier-4 UI trees (`ui/{mod,patch}.rs`). Note that 3 methods on `SingularityPlugin` / `SingularityStatefulPlugin` drop the raw WASM `on_` prefix: `render_element` (exports `on_element_render`), `render_pixel_surface` (exports `on_pixel_surface_render`), and `shader_spec` (exports `on_shader_spec`).
- **JS/TS SDK ([sdk/js/](../sdk/js/))**: `@singularity/plugin-sdk` v0.3 (`singularity-plugin-sdk.js`, `.d.ts`, `singularity-plugin-global.d.ts`, ESM `index.mjs`, single growable `ByteWriter`) includes all 6 `SPDL` opcodes + `MaskKind` + `BorderStyle` + `lodMinPx`, `read_workspace`, `dropped_on_canvas`, optional `x`/`y` on `create_markdown_note_card`, flattened `BoardOp.updateElement`/`updateConnector`, `cloud_files_write` optional `content_base64`, typed `PluginHostLifecycleEvent` (`theme_changed.preset_id`, `layers_changed.layers`), and runs inside Singularity's **external** shared QuickJS-in-WASM runner (`plugins/js-runner/`, `singularity_js_runner.wasm`, `1,805,046 B`), with host clock/CSPRNG imports (`env.singularity_now_ms` / `env.singularity_random_u64`), native `console.{debug,log,info,warn,error}`, `__singularityHostLog`, and `performance.now()` globals, `24 MiB` QuickJS heap cap, `\x1eERR:`/`\x1eWARN:`/`\x1eINFO:` guest log forwarding, full `name`/`message`/`stack` JS exception logging, and a `4x interactive_fuel` one-time `invoke_script_init` budget (`render_pixel_surface_impl` stays `2x`). Both SDKs are also published standalone under `https://github.com/hijacked-studio/Singularity-Plugins` (`sdk/rust/`, `sdk/js/`). It exposes all **17** Core ABI v1 hooks (`renderElement`, `onElementEvent`, `onPanelEvent`, `onPortInput`, `onToolEvent`, `onImportFile`, `onExportBoard`, `onUnfurlUrl`, `onMcpToolCall`, `renderPixelSurface`, `shaderSpec`, `onActionTriggered`, `onElementChanged`, `onSelectionChanged`, `onConnectorChanged`, `onHostEvent`, `onStateMigrate`). **Lossless `u64` IDs**: element IDs and surface handles `<= 2^53 - 1` arrive as JS `Number`; larger 64-bit values arrive as exact decimal `String`s (use `String(id)` or `BigInt(id)`). The host loads the runner lazily from `SINGULARITY_JS_RUNNER_WASM` / `<data_root>/runtime/` / `<exe_dir>/` on native, or fetches `./runtime/singularity_js_runner.wasm` on demand on Web. Set `script_entry = "plugin.js"` in `manifest.toml` and ship only `manifest.toml` + `assets/plugin.js` (no `plugin.wasm` needed). See [plugins/sticky-formatter/](../plugins/sticky-formatter/) and [plugins/color-palette/](../plugins/color-palette/).

### 10.4 `singularity-plugin` CLI & Ed25519 Signing
Install/run from workspace via `cargo run -p singularity-plugin-cli -- <cmd>` (11 subcommands):
- `new <dir> [--name N] [--id ID] [--lang rust|ts|js] [--template element|panel|shader|tool|action|full] [--sdk-path <path>]` *(all 6 templates scaffold runnable code; `--lang ts` writes `src/plugin.ts`, `tsconfig.json` [`ES2020`/`bundler`/`isolatedModules`], embedded `types/singularity.d.ts`, and an initial runnable `assets/plugin.js`)*
- `build [dir]` — compiles Rust plugin to `wasm32-unknown-unknown --release` (`Cargo.toml`-aware `.wasm` lookup with deterministic fallback), or compiles `src/plugin.ts` via `esbuild --bundle` / `tsc` when present (errors cleanly if `src/plugin.ts` is newer than `assets/plugin.js` without a compiler on PATH)
- `pack [dir] [--out file.splugin] [--sign-key secret.key]` — validates manifest (and verifies `assets/<script_entry>` exists) & packs (optionally Ed25519-signed) `.splugin`
- `install <dir|archive.splugin> [--data-dir <dir>] [--sign-key <secret.key>] [--trusted-key <hex-or-.pub-path>] [--strict]` — packs (if dir), enforces strict Ed25519 signature checks when requested, blocks overwriting reserved `com.singularity.*` built-in IDs, and atomically writes `<data_dir>/plugins/<id>.splugin`
- `validate <dir|archive.splugin>` — checks manifest schema, identifier rules, asset references, and `script_entry` integrity without running WASM
- `inspect <archive.splugin>` — displays manifest metadata, capabilities, extensions, asset inventory, and Ed25519 signature status
- `test <dir|archive.splugin> [--js-runner <path>]` — smoke-tests both `Wasmtime` and `Wasmi` backends across declared elements, panels, `WgslShader`, and `PixelSurface` (using manifest-declared `max_fps` / `max_width`×`max_height`, clamped to API hard caps)
- `keygen [--out dir]` — generates `plugin-signing.key` (`0600` on Unix) and `plugin-signing.pub` (64-char hex)
- `sign <archive.splugin> --key <secret.key> [--out out.splugin]`
- `verify <archive.splugin> [--trusted-key <hex-or-.pub-path>] [--strict]` *(fail-closed when unsigned/untrusted under `--strict` or when `--trusted-key` is supplied)*
- `hot-reload [dir] [--target <file.splugin>] [--sign-key secret.key] [--interval-ms 500] [--once]` *(defaults `--target` to `<dir>/<manifest.id>.splugin`; ignores `.git`, `node_modules`, `target`, `*.splugin`, `*.tmp`, `*.tmp.*`, and generated TS `assets/<script_entry>`)*

### 10.5 Panel Shortcuts, Canvas Keyboard Focus & `v0.2` Surfaces
- **Generic panel shortcuts**: Any enabled, `hud.panel`-granted plugin's `default_shortcut` (e.g. `"Ctrl+Shift+P"`, `"Ctrl+Alt+N"`, requiring `Ctrl`/`Cmd` or `Alt`) toggles its floating HUD panel globally.
- **Canvas keyboard routing**: Clicking a `HitRegion` with `cursor: CursorKind::Text` focuses that plugin element and routes printable keys, `Space`, `Tab`, `Enter`, `Backspace`, `Delete`, `Home`/`End`, and arrows to `on_element_event` (`Escape` releases focus). Without text focus, safe calculator/operator keys and `Tab` forward without stealing canvas shortcuts.
- **`v0.2` declarative actions & subscriptions (`singularity:plugin@0.2.0`)**:
  - `[[actions]]` (`action_id`, `label`, `surfaces = ["element_toolbar", "context_menu", "radial_menu", "command_palette"]`, `target = "any" | "selection" | "own_elements"`, optional `element_types`, `icon_asset`, `ui_icon`, `shortcut_hint`, `destructive`) -> invokes `on_action_triggered` (`MAX_DECL_ACTIONS = 32`).
    - **Input (`PluginActionRequest`, `<= 128 KiB`)**: `{ "action_id", "surface": "element_toolbar"|"context_menu"|"radial_menu"|"command_palette", "world_x": f32, "world_y": f32, "target_element_id"?: u64, "selected_elements"?: BoardSelectionSummary[] }`.
    - **Output (`PluginActionOutcome`, `<= 256 KiB`)**: `{ "handled": bool, "undo_label"?, "ops"?: PluginBoardOp[], "open_panel_id"?, "focus_element_id"?, "notice"? }` (`<= 256 B`). Returning `notice: "..."` displays a scrubbed bottom-center native HUD toast pill (`4 s` expiry, max `3` stacked, `<= 240` chars, renders even with zero open panels, `ControlFlow::WaitUntil` timer wakeup). Single-finger touch (`Started`/`Moved`/`Ended`/`Cancelled`) routes cleanly to active custom canvas tools.
  - `[world_subscriptions]` (`element_kinds` [`<= 16`, slugs `"sticky_note"|"text"|"shape"|"mindmap"|"url"|"frame"|"checklist"|"kanban"|"table"|"plugin"|"element"|"*"`], `selection: bool`, `connectors: bool`, plus `v0.3` flags `board_switched`, `theme_changed`, `viewport_changed`, `layers_changed`, `plugin_messages`) -> invokes `on_element_changed`, `on_selection_changed`, `on_connector_changed`, and (`v0.3`) `on_host_event` (`MAX_WORLD_SUB_REENTRANCY = 2`; viewport debounced `200 ms`).
    - **`on_element_changed` (`<= 256 KiB`)**: `{ "board_id", "changes": [{ element_id, change: "upserted"|"moved"|"removed", kind, text, x, y, w, h }] }` (`<= 64` items).
    - **`on_selection_changed`**: `{ "board_id", "selected": BoardSelectionSummary[] }`.
    - **`on_connector_changed`**: `{ "board_id", "connectors": [{ connector_id, from_element_id?, to_element_id?, label }] }` (`<= 128` items).
    - **`on_host_event` (`PluginHostLifecycleEvent`, tagged `"type"`)**:
      - `{ "type": "board_switched", "board_id": string, "board_title": string }`
      - `{ "type": "theme_changed", "preset_id": string, "is_dark": bool }`
      - `{ "type": "viewport_changed", "x": f32, "y": f32, "zoom": f32, "width": f32, "height": f32 }`
      - `{ "type": "layers_changed", "layers": [{ "layer_id": u64, "name": string, "visible": bool, "locked": bool, "active": bool }] }`
      - `{ "type": "plugin_message", "from_plugin_id": string, "channel": string, "payload": CanonicalValue }`
      - `{ "type": "host_reply", "reply": PluginPanelInputEvent }`
    - **Shared outcome (`PluginWorldEventOutcome`, `<= 256 KiB`)**: `{ "handled": bool, "undo_label"?, "ops"?: PluginBoardOp[], "host_requests"?: PluginHostRequest[] }`.
  - **`v0.3` schema migrations, visual port pins, export hydration & agent parity (`singularity:plugin@0.3.0`)**:
    - Declare `[[elements]] schema_version = 2` (default `1`) and export `on_state_migrate` to upgrade persisted board elements lazily once per `(element_id, from_version, to_version)`. Returns **`PluginStateMigrationResult`** (`<= 128 KiB`): `{ "state": CanonicalValue, "fallback"?: PluginFallbackSummary }`.
    - Declarative `ports` render as visual reactive pins (`Input` left, `Output` right, `Bidirectional` bottom) with magnetic connector snapping, `"<out>-><in>"` auto-labeling (preferring strict `Output`/`Input` over `Bidirectional`), and universal `ConnectorAttached`/`ConnectorDetached` lifecycle events.
    - `EntireBoard` PNG exports automatically hydrate visible plugins (DisplayLists + Tier-2/3 surfaces) before offscreen capture; unhydrated elements display `fallback.preview_blob_ref` when set.
    - `crates/agent` exposes `plugin_caps.ports` (omitted preserves, `[]` clears), `plugin_preview_blob_ref`, outline `v{schema_version}` + ports, overview counts, `audit_layout` `plugin_issues`, and MCP `tools.listChanged: true` + `notifications/tools/list_changed`.
  - **Bundled `assets/*` & cross-board reads**: `icon_asset` renders in pills, headers, drawers, and Command Palette via `paint_svg_bytes_icon`; `0x02 Shape` `asset_ref` resolves SVG paths (`<= 128 KiB`); `0x04 Media` resolves bundled image refs; `BoardReadScope::Workspace` enables `{ "op": "read_workspace", "req_id": 1, "query": "...", "board_id": "..." }` (`workspace_snapshot` reply) and populates `PluginExportRequest::workspace_boards`. Android `fs.user_picker` saves and plugin board exports route through `ACTION_CREATE_DOCUMENT` (`AndroidFileSaverBridge`).

### 10.6 Walkthrough: [plugins/shader-canvas/](../plugins/shader-canvas/)
Official Vault plugin `com.singularity.shader-canvas` (`pixel_canvas` & `shader_canvas` elements, reference source in `plugins/shader-canvas/`, bundled monochrome `assets/shader.svg`, distributed via the Official Plugin Vault):
- `src/pixel_canvas.rs` — procedural Plasma (`0`) and Julia fractal (`1`) `SPSF` v1 generator (`256×256`) + surgical `32×32` dirty-rect click & drag paint brush (`HIT_REGION_FLAG_DRAG`) emitting `dirty_surfaces: [1]`.
- `src/shader_elem.rs` — animated `plugin_fragment` WGSL shader specs with explicit `surface_with_radius(..., 10, 0)`, wheel speed control (`HIT_REGION_FLAG_WHEEL`, `0.25..=3.0`), and palette cycling (`0` WASM calls across frames).
- `src/lib.rs` & `src/state.rs` — Core ABI v1 + `on_pixel_surface_render` + `on_shader_spec` + `on_action_triggered` (`next_palette` returning v0.3 `UpdateElement` + notice toast in 1 Undo, reading `selected_elements` / `target_element_id`).

---

## 11. Quickstart: Build a Plugin Without Access to Singularity's Source Code

You do **not** need Singularity's main repository to build, package, or publish a plugin. All public SDKs (`sdk/rust/`, `sdk/js/`) and the standalone validator/packager (`tools/vault-builder/`) live at `https://github.com/hijacked-studio/Singularity-Plugins`.

### Path A — QuickJS / JS Plugin (Fastest, Zero Rust Toolchain Needed)

Create `my-plugin/manifest.toml` and `my-plugin/assets/plugin.js`:

```toml
id = "com.example.hello-js"
name = "Hello JS"
version = "1.0.0"
description = "Minimal element + HUD panel + action plugin."
script_entry = "plugin.js"
capabilities = [
  { capability = "hud_panel", max_panels = 1 },
  { capability = "board_write" },
]

[api_version]
major = 0
minor = 3
patch = 0

[[elements]]
element_type = "card"
label = "Hello Card"
default_size = [240.0, 140.0]
[elements.default_state]
count = 0

[[hud_panels]]
panel_id = "main"
title = "Hello Panel"
default_size = [320.0, 260.0]

[[actions]]
action_id = "add_note"
label = "Drop Hello Note"
surfaces = ["command_palette"]
```

```js
// assets/plugin.js — runs inside Singularity's shared QuickJS-in-WASM runner.
// Full TypeScript types: https://github.com/hijacked-studio/Singularity-Plugins/tree/main/sdk/js
const {
  ThemeToken, BorderStyle, TextAlign, CursorKind,
  themeColor, DisplayListBuilder, Ui, BoardOp,
} = globalThis.SingularitySDK;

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
    dl.hitRegion(1, [0, 0, w, h], CursorKind.Pointer, 18, 'Increment');
    return dl.finish();
  },
  onElementEvent(_id, state, ev) {
    if (ev.type === 'click' && ev.region_id === 1) {
      const next = Number(state.count || 0) + 1;
      return {
        handled: true,
        undo_label: 'Increment Hello Card',
        new_state: { count: next },
        new_fallback: { title: 'Hello Card', subtitle: `${next}`, searchable_text: `Hello ${next}` },
      };
    }
    return { handled: false };
  },
  onPanelEvent(panelId, ev) {
    if (ev.type === 'mount') {
      return { ui_tree: Ui.tree(panelId, 'Hello Panel', Ui.column(1, 8, [Ui.label(2, 'Ready from JS!')])) };
    }
    return {};
  },
  onActionTriggered(req) {
    if (req.action_id === 'add_note') {
      return {
        handled: true,
        undo_label: 'Drop Hello Note',
        ops: [BoardOp.createStickyNote('Hello from JS plugin!', 0, 0)],
        notice: 'Added sticky note',
      };
    }
    return { handled: false };
  },
});
```

**Package `.splugin` ZIP (no Singularity source required)**:
- ZIP root must contain **only** `manifest.toml` + `assets/plugin.js` (plus optional `assets/*` files & `SIGNATURE`). Use standard Stored/Deflate ZIP (no ZIP64, no duplicate entries, forward-slash entry paths, `<= 16 MiB` total).
- Option 1 — standard Python `zipfile` (deterministic, portable):
  ```sh
  python3 -c "import zipfile; z=zipfile.ZipFile('hello-js.splugin','w',zipfile.ZIP_DEFLATED); z.write('my-plugin/manifest.toml','manifest.toml'); z.write('my-plugin/assets/plugin.js','assets/plugin.js'); z.close()"
  ```
- Option 2 — `vault-builder` from `https://github.com/hijacked-studio/Singularity-Plugins`:
  ```sh
  cargo run --manifest-path tools/vault-builder/Cargo.toml -- build-plugin \
    --source-dir my-plugin --out hello-js.splugin --build-kind js_script
  ```
- **Install in Singularity**: Open **Settings → Plugins → Install Plugin (.splugin)** and select `hello-js.splugin`.

### Path B — Rust WASM Plugin (Source-Free via `Singularity-Plugins` Git SDK)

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
major = 0
minor = 3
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

**Build & package**:
```sh
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
# Pack manifest.toml + plugin.wasm (rename target/wasm32-unknown-unknown/release/hello_wasm_plugin.wasm)
python3 -c "import zipfile; z=zipfile.ZipFile('hello-wasm.splugin','w',zipfile.ZIP_DEFLATED); z.write('manifest.toml','manifest.toml'); z.write('target/wasm32-unknown-unknown/release/hello_wasm_plugin.wasm','plugin.wasm'); z.close()"
# Or with vault-builder from Singularity-Plugins:
cargo run --manifest-path tools/vault-builder/Cargo.toml -- build-plugin \
  --source-dir . --out hello-wasm.splugin --build-kind rust_wasm
```
**Install in Singularity**: Open **Settings → Plugins → Install Plugin (.splugin)** and select `hello-wasm.splugin`.
*(In `Singularity-Plugins`, remember every `.rs` file must be `<= 400` lines and avoid `unwrap`/`expect`/`panic` in production code.)*

### Path C — Singularity Workspace CLI (Optional, For Main-Repo Contributors)

1. `cargo run -p singularity-plugin-cli -- new my-widget --id com.example.my-widget --name "My Widget" --lang rust --template element --sdk-path ./sdk/rust` *(or `--lang ts --template full`)*
2. `build` → `validate` → `pack` → `inspect` → `test` *(smoke-tests both `Wasmtime` and `Wasmi`)* → `hot-reload` *(defaults to `my-widget/<manifest.id>.splugin`)*.
3. Install locally via **Settings → Plugins → Install Plugin (.splugin)** or `singularity-plugin install my-widget.splugin`.
   - To test an official `com.singularity.*` plugin locally without an official signature, pass `--dev` (rewrites `com.singularity.<slug>` → `dev.singularity.<slug>` and appends ` (Dev)` to `name` in memory without modifying `manifest.toml`) or `--dev-id <id>` to `singularity-plugin pack|install|hot-reload` or `vault-builder build-plugin`.

*(For zero-dependency `#![no_std]` bare-metal authoring without `sdk/rust`, see `plugins/calculator/` in `Singularity-Plugins`.)*

---

## 12. Performance & Troubleshooting Checklist

- **Keep `on_element_render` pure and fast (`< 0.5 ms`)**: allocate zero heap memory per call if possible, emit only visible primitives (prefer `<= 60` primitives for widgets that users may copy 10,000+ times).
- **Always set `lod_min_screen_px >= 32.0`**: zoomed-out boards collapse 100k elements to 96 B single cards.
- **Avoid hardcoded colors**: use `ThemeTokenId` (`0..=7`) for crisp dark/light parity.
- **Diagnostics & Scrubbed Log Console**: Open `Settings -> Plugins -> Diagnostics` (or right-click a plugin element -> `Plugin Diagnostics`) to inspect backend (`Wasmtime`/`Wasmi`/`WebWorker`), memory usage vs limit, call count, crash count, declared extensions, and the last **64** scrubbed log records (with Copy Logs / Clear Logs / Reload).
- **Common Errors**:
  - `UnsupportedAbiVersion`: `singularity_abi_version()` did not return `1`.
  - `PluginRuntimeError::Archive`: malformed `.splugin` ZIP, duplicate central-directory entry, ZIP64 archive, missing `manifest.toml`/`plugin.wasm`/`script_entry`, or unsafe asset path (empty, leading `/`, `\`, `:`, NUL/control chars, `.`/`..` segments, or whitespace in `assets/`; uppercase letters are accepted by `validate_archive_entry_name`, though lowercase `kebab-case` is recommended by convention).
  - `InvalidDisplayList("trailing bytes")` / `offset overflow`: header counts or string table length do not match exact emitted bytes.
  - `NonFiniteFloat`: a `0.0 / 0.0` or `inf` leaked into a rect, corner radius, or state number.
  - `FuelExhausted`: unbounded loop in guest — bound every loop! (JS/TS `singularity_load_script` gets `4x interactive_fuel` once on load.)
  - `PluginQuarantined`: 3 traps/errors occurred within 10 seconds; click the red `"Plugin error — Reload"` canvas badge or open `Plugin Diagnostics` to inspect scrubbed logs and reload.

---

## 13. Publishing to the Official Plugin Vault

The **Singularity Official Plugin Vault** distributes cryptographically signed `.splugin` packages over GitHub Pages with zero binary blobs in Git history. Vault docs & registries: [CONTRIBUTING.md](../CONTRIBUTING.md) · [registry/keys.toml](../registry/keys.toml) · [registry/revocations.toml](../registry/revocations.toml) (main-repo specs: `docs/PLUGIN_VAULT_SPEC.md`, `docs/PLUGIN_VAULT_LIVE.md`).

- **Vault Repository**: `https://github.com/hijacked-studio/Singularity-Plugins`
- **Live Static CDN**: `https://hijacked-studio.github.io/Singularity-Plugins/` *(case-sensitive!)*

### 13.1 Registry Entry (`registry/plugins/<plugin_id>.toml`)

Submit a PR adding or updating `registry/plugins/<plugin_id>.toml` (filename stem must equal `id`). Do **not** commit compiled `.splugin` binaries or private keys:

- **Top-level metadata**: `id`, `name`, `tagline` (`<= 200 B`), `description` (`<= 4 KiB`), `license`, `trust_tier` (`"official"` or `"verified_community"`), `featured`, `categories` (`<= 3`), `tags` (`<= 8`), `icon = "registry/icons/<plugin_id>.svg"`, optional HTTPS `repository`/`homepage`, and `[author] { name, github? }`.
- **Per-release `[[releases]]`**: `version` (semver), `published_at_unix`, `changelog` (`<= 4 KiB`), `source_repo` (HTTPS), **`source_commit`** (immutable **40-character lowercase hex SHA** — branches/tags are rejected), `source_subdir`, `build_kind` (`"rust_wasm"` or `"js_script"`), and `platforms` (`["desktop", "web", "android"]`).

### 13.2 Icon & Namespace Rules

- **SVG Icon (`registry/icons/<plugin_id>.svg`)**: Valid UTF-8 `<svg>`, `1..=32 KiB`. Must **not** contain `<script`, `<foreignObject`, `javascript:`, `<!ENTITY`, or inline `on*=` event handler attributes.
- **Reserved Namespace (`com.singularity.*`)**: All install paths reject `com.singularity.*` archives unless signed by Singularity's official Ed25519 trust root (`OFFICIAL_TRUSTED_PLUGIN_PUBLIC_KEYS`). Community authors must use their own reverse-DNS identifier (e.g., `com.yourname.my-plugin`). For local testing of official plugins before signing/merge, use `--dev` (in-memory rewrite to `dev.singularity.<slug>` + ` (Dev)`) or `--dev-id <id>` on `singularity-plugin pack|install|hot-reload` and `vault-builder build-plugin`.

### 13.3 Pre-Flight Validation & PR Lifecycle

1. **Test locally before opening your PR**:
   ```powershell
   cargo run -p singularity-plugin-cli -- validate my-plugin
   cargo run -p singularity-plugin-cli -- test my-plugin --js-runner crates\plugin-runtime\assets\singularity_js_runner.wasm
   cargo run --manifest-path tools/vault-builder/Cargo.toml -- validate --registry registry
   ```
   *(All Rust crates in `Singularity-Plugins` enforce `RUST_STANDARDS.md`: `<= 400` lines/file, `cargo fmt --check`, `clippy --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`, and zero `unsafe` in `vault-builder`.)*
2. **Automated Secretless Audit (`pr-validate.yml`)**: Checks formatting, lints, line caps, registry schemas, SVG safety, builds from pinned `source_commit`, and posts/updates a sticky PR comment listing size, `SHA-256`, and declared capability risks.
3. **Merge-Commit Rule**: Maintainers **must** merge via **Create a merge commit** (never squash/rebase) when `source_commit` lives inside `Singularity-Plugins`, so pinned commit SHAs remain reachable.
4. **Automated Signing & Deploy (`publish-vault.yml`)**: Runs solely in the `main`-restricted `vault-publish` Environment, signs new `.splugin` archives and `index.sig.json` (`30`-day TTL, refreshed weekly Monday 06:00 UTC), backs up assets to GitHub Release `vault-seq-<N>`, verifies offline with `vault-builder verify-site`, and deploys atomically to GitHub Pages.
5. **Emergency Revocations (`registry/revocations.toml`)**:
   - `severity = "warning"`: surfaces an advisory banner while keeping installed copies runnable.
   - `severity = "block"`: blocks new downloads **and** auto-quarantines matching installed versions until uninstalled.
