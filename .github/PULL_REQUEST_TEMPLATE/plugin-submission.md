## Plugin Submission Checklist

- **Plugin ID**: `com.example.my-plugin`
- **Version**: `1.0.0`
- **Build Kind**: `rust_wasm` | `js_script`
- **Pinned `source_commit` (40-char lowercase SHA)**: `<sha>`

### Verification
- [ ] `registry/plugins/<plugin_id>.toml` filename matches `id`
- [ ] `source_commit` is an immutable 40-char commit SHA (no branches/tags)
- [ ] Reviewed icon added at `registry/icons/<plugin_id>.svg` (`<= 32 KiB`, no scripts/foreignObject/event handlers)
- [ ] Declared capabilities are minimal and justified below
- [ ] Tested on Singularity Desktop, Web, and/or Android

### Capability Justification
- Describe why each requested capability is required.
