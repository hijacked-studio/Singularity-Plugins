# Contributing to Singularity Official Plugin Vault

For the complete standalone plugin authoring specification (`singularity:plugin@2.0.0` UI Kernel, `SHDL`/`SPDL`/`SPSF`, `manifest.toml`, Rust & JS SDKs, and packaging without access to Singularity's source code), read [docs/PLUGIN_AUTHORING_GUIDE.md](docs/PLUGIN_AUTHORING_GUIDE.md).

## Submitting or Updating a Plugin

1. Fork this repository and open a Pull Request against `main`.
2. Add or update `registry/plugins/<plugin_id>.toml` referencing an **immutable 40-character lowercase git commit SHA** (`source_commit`).
3. Add a clean vector icon at `registry/icons/<plugin_id>.svg` (`<= 32 KiB`, no `<script>`, `<foreignObject>`, `javascript:`, or inline `on*=` attributes).
4. Include required AI-agent and MCP metadata: top-level `description`, concise `description` on every declared surface, `format_hint` on every importer, `path_hint` on every URL unfurler, `[elements.state_schema]` on every custom element, and strict `input_schema` definitions on any `[[mcp_tools]]`. `vault-builder validate` enforces all of these with zero legacy exemptions. See [docs/PLUGIN_AUTHORING_GUIDE.md §7](docs/PLUGIN_AUTHORING_GUIDE.md).
5. Validate locally before opening your PR:
   ```sh
   cargo run --manifest-path tools/vault-builder/Cargo.toml -- validate --registry registry
   ```
6. The secretless `pr-validate` workflow will build your plugin from the pinned commit and post a capability & SHA-256 audit comment.

## Testing Official Plugins Locally

Unsigned `com.singularity.*` archives are rejected by Singularity's installer. To side-load an official plugin locally without weakening signature verification or modifying `manifest.toml` on disk, pass `--dev` (rewrites `com.singularity.<slug>` → `dev.singularity.<slug>` and appends ` (Dev)` to `name` in memory) or `--dev-id <id>`:

```sh
cargo run --manifest-path tools/vault-builder/Cargo.toml -- build-plugin \
  --source-dir plugins/<plugin-slug> --out dev.singularity.<plugin-slug>.splugin --build-kind rust_wasm --dev
# Or with the workspace CLI:
singularity-plugin pack plugins/<plugin-slug> --dev
```

## Merge Policy
- Always use **Create a merge commit** (not squash/rebase) when merging PRs whose `registry/plugins/*.toml` entries reference commits inside this repository so `source_commit` SHAs remain reachable.
- Never commit private keys (`*.key`) or compiled `.splugin` binaries to `main`.
