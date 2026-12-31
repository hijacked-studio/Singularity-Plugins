# Singularity Official Plugin Vault

Canonical, Ed25519-signed plugin registry and GitHub Pages CDN for [Singularity](https://github.com/Hassan-Nasser/Singularity).

- **Live CDN URL**: `https://hijacked-studio.github.io/Singularity-Plugins/` *(case-sensitive)*
- **Signed Envelope**: `https://hijacked-studio.github.io/Singularity-Plugins/index.sig.json`
- **Catalog JSON**: `https://hijacked-studio.github.io/Singularity-Plugins/index.json`
- **Contract**: `vault-index@1` over `singularity:plugin@2.0.0`

## Official Plugins

Singularity ships zero built-in plugins in production binaries; all official `singularity:plugin@2.0.0` plugins are built, signed, and distributed through this Vault.

| Plugin | ID | Version | Surfaces | Source |
| :--- | :--- | :--- | :--- | :--- |
| Calculator | `com.singularity.calculator` | `2.1.0` | HUD Panel + Canvas Element + MCP Tools | [`plugins/calculator`](plugins/calculator) |
| Palette Studio | `com.singularity.palette-studio` | `2.1.0` | HUD Panel + Board Actions + Exporter + MCP Tools | [`plugins/palette-studio`](plugins/palette-studio) |
| AI Chat | `com.singularity.ai-chat` | `2.1.0` | HUD Panel + Board Actions + Media + MCP Tools | [`plugins/ai-chat`](plugins/ai-chat) |

## Automated Deployment Pipeline

1. **Pull Requests (`.github/workflows/pr-validate.yml`)**: Secretless validation enforcing Rust file-size caps (`<= 400` lines), formatting, Clippy, rustdoc, tests across `tools/vault-builder`, `sdk/rust`, and `plugins/*`, JS syntax checks (`sdk/js` and `plugins/*/assets`), `registry/` schema/icon verification, and a sticky PR capability & SHA-256 audit comment.
2. **Main Branch & Weekly Refresh (`.github/workflows/publish-vault.yml`)**: `main`-only build using the `vault-publish` environment secret `VAULT_ED25519_PRIVATE_KEY` to monotonically increment `sequence`, build and Ed25519-sign `index.json` + `index.sig.json` (30-day TTL), verify offline with `vault-builder verify-site`, archive an immutable GitHub Release (`vault-seq-<N>`), and deploy `public/` to GitHub Pages.

## Repository Structure

- `registry/keys.toml` — public Ed25519 trust root (`primary` + offline `standby`)
- `registry/revocations.toml` — emergency `warning` / `block` revocations
- `registry/icons/` — reviewed SVG icons (`<= 32 KiB`, one per registered plugin)
- `registry/plugins/` — source-pinned plugin metadata TOML files (no binary blobs in git)
- `plugins/` — first-party official `singularity:plugin@2.0.0` plugins
- `sdk/rust/` — zero-dependency Rust plugin SDK (`singularity-plugin-sdk` v2.0.0, MIT)
- `sdk/rust/egui-guest/` — pure-userland `egui 0.38.0` guest adapter (`singularity-egui-guest` v2.0.0, MIT)
- `sdk/js/` — zero-dependency JS/TS plugin SDK & TypeScript definitions (`@singularity/plugin-sdk` v2.0.0, MIT)
- `sdk/schemas/` — Draft 2020-12 JSON Schemas (`manifest.schema.json`, `hud-scene.schema.json`)
- `docs/PLUGIN_AUTHORING_GUIDE.md` — standalone AI-ready plugin authoring reference (no app source needed)
- `tools/vault-builder/` — standalone Rust CLI validating, building, signing, and verifying the Vault
- `site/index.html` — static human-browsable showcase landing page
- `.github/workflows/pr-validate.yml` — secretless PR validation & capability audit comment
- `.github/workflows/publish-vault.yml` — `main`-only Ed25519 signing, Release backup, and Pages deploy
