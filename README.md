# Singularity Official Plugin Vault

Canonical, Ed25519-signed plugin registry and GitHub Pages CDN for [Singularity](https://github.com/Hassan-Nasser/Singularity).

- **Live CDN URL**: `https://hijacked-studio.github.io/Singularity-Plugins/` *(case-sensitive)*
- **Signed Envelope**: `https://hijacked-studio.github.io/Singularity-Plugins/index.sig.json`
- **Catalog JSON**: `https://hijacked-studio.github.io/Singularity-Plugins/index.json`
- **Contract**: `vault-index@1` over `singularity:plugin@0.3.0`

## Official Plugins

Singularity ships zero built-in plugins in production binaries; all official plugins are distributed and updated through this Vault.

| Plugin ID | Runtime | Permissions | Description |
| :--- | :--- | :--- | :--- |
| `com.singularity.calculator` | Rust WASM | *(none)* | Zero-permission Tier-1 calculator canvas element with reactive number ports |
| `com.singularity.llm-chat` | Rust WASM | `hud.panel`, `board.read`, `board.write`, `storage.kv`, `net.http`, `net.local`, `secrets.inject` | Floating HUD LLM chat with streaming SSE, blind API keys, and 1-Undo Mindmap synthesis |
| `com.singularity.markdown-vault` | Rust WASM | `hud.panel`, `board.read`, `board.write`, `storage.kv`, `cloud.files` | Obsidian-style Live Preview Markdown vault HUD synced via Google Drive |
| `com.singularity.live-chart` | Rust WASM | `board.read`, `board.write`, `canvas.tool`, `mcp.tools` | Reactive chart widget, draw tool, `.series`/`.mmd` importers, CSV exporter, GitHub unfurler, and `plot_series` MCP tool |
| `com.singularity.shader-canvas` | Rust WASM | `board.write`, `render.pixel_surface`, `render.wgsl_shader` | Procedural RGBA8 pixel canvas and animated `naga`-validated WGSL shader |
| `com.singularity.pomodoro` | Rust WASM | `hud.panel` | Focus timer canvas widget and floating HUD pill using v0.3 timers |
| `com.singularity.sticky-formatter` | QuickJS | `board.read`, `board.write` | Whitespace cleanup, Title Case, checklist conversion, and sticky splitting |
| `com.singularity.color-palette` | QuickJS | `hud.panel`, `board.write` | Presets and HSL harmony generator placing native `ColorSwatch` elements |

## Repository Structure

- `registry/keys.toml` — public Ed25519 trust root (`primary` + offline `standby`)
- `registry/revocations.toml` — emergency `warning` / `block` revocations
- `registry/icons/*.svg` — reviewed SVG icons (`<= 32 KiB`)
- `registry/plugins/*.toml` — source-pinned plugin metadata (no binary blobs in git)
- `plugins/` — first-party official plugins maintained in this repo
- `sdk/rust/` — zero-dependency Rust plugin SDK (`singularity-plugin-sdk`, MIT)
- `sdk/js/` — zero-dependency JS/TS plugin SDK & TypeScript definitions (`@singularity/plugin-sdk`, MIT)
- `docs/PLUGIN_AUTHORING_GUIDE.md` — standalone AI-ready plugin authoring reference (no app source needed)
- `tools/vault-builder/` — standalone Rust CLI validating, building, signing, and verifying the Vault
- `site/index.html` — static human-browsable showcase landing page
- `.github/workflows/pr-validate.yml` — secretless PR validation & capability audit comment
- `.github/workflows/publish-vault.yml` — `main`-only Ed25519 signing, Release backup, and Pages deploy
