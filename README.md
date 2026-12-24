# Singularity Official Plugin Vault

Canonical, Ed25519-signed plugin registry and GitHub Pages CDN for [Singularity](https://github.com/Hassan-Nasser/Singularity).

- **Live CDN URL**: `https://hijacked-studio.github.io/Singularity-Plugins/` *(case-sensitive)*
- **Signed Envelope**: `https://hijacked-studio.github.io/Singularity-Plugins/index.sig.json`
- **Catalog JSON**: `https://hijacked-studio.github.io/Singularity-Plugins/index.json`
- **Contract**: `vault-index@1` over `singularity:plugin@0.3.0`

## Starter Official Plugins

| Plugin ID | Runtime | Permissions | Description |
| :--- | :--- | :--- | :--- |
| `com.singularity.pomodoro` | Rust WASM | `hud.panel` (Low) | Focus timer canvas widget and floating HUD pill using v0.3 timers |
| `com.singularity.sticky-formatter` | QuickJS | `board.read` (Low), `board.write` (Medium) | Whitespace cleanup, Title Case, checklist conversion, and sticky splitting |
| `com.singularity.color-palette` | QuickJS | `hud.panel` (Low), `board.write` (Medium) | Presets and HSL harmony generator placing native `ColorSwatch` elements |

## Repository Structure

- `registry/keys.toml` — public Ed25519 trust root (`primary` + offline `standby`)
- `registry/revocations.toml` — emergency `warning` / `block` revocations
- `registry/icons/*.svg` — reviewed SVG icons (`<= 32 KiB`)
- `registry/plugins/*.toml` — source-pinned plugin metadata (no binary blobs in git)
- `plugins/` — first-party official plugins maintained in this repo
- `tools/vault-builder/` — standalone Rust CLI validating, building, signing, and verifying the Vault
- `site/index.html` — static human-browsable showcase landing page
- `.github/workflows/pr-validate.yml` — secretless PR validation & capability audit comment
- `.github/workflows/publish-vault.yml` — `main`-only Ed25519 signing, Release backup, and Pages deploy
