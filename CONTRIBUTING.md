# Contributing to Singularity Official Plugin Vault

For the complete standalone plugin authoring specification (wire schemas, `manifest.toml`, `SPDL` v1, Rust & JS SDKs, and packaging without access to Singularity's source code), read [docs/PLUGIN_AUTHORING_GUIDE.md](docs/PLUGIN_AUTHORING_GUIDE.md).

## Submitting or Updating a Plugin

1. Fork this repository and open a Pull Request against `main`.
2. Add or update `registry/plugins/<plugin_id>.toml` referencing an **immutable 40-character lowercase git commit SHA** (`source_commit`).
3. Add a clean vector icon at `registry/icons/<plugin_id>.svg` (`<= 32 KiB`, no `<script>`, `<foreignObject>`, `javascript:`, or inline `on*=` attributes).
4. Validate locally before opening your PR:
   ```sh
   cargo run --manifest-path tools/vault-builder/Cargo.toml -- validate --registry registry
   ```
5. The secretless `pr-validate` workflow will build your plugin from the pinned commit and post a capability & SHA-256 audit comment.

## Merge Policy
- Always use **Create a merge commit** (not squash/rebase) when merging PRs whose `registry/plugins/*.toml` entries reference commits inside this repository so `source_commit` SHAs remain reachable.
- Never commit private keys (`*.key`) or compiled `.splugin` binaries to `main`.
