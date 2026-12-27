# Security Policy

## Trust Architecture
- **Dual-key offline Ed25519 root**: Public keys are tracked in `registry/keys.toml` and pinned directly inside Singularity (`OFFICIAL_TRUSTED_PLUGIN_PUBLIC_KEYS`).
- **Primary key**: Stored solely in the `main`-restricted GitHub Actions Environment secret `VAULT_ED25519_PRIVATE_KEY` (`vault-publish`).
- **Standby key**: Stored strictly offline for emergency key rotation.
- **Secretless PR validation**: `pr-validate.yml` never mounts signing secrets.
- **TUF-lite verification**: Clients verify the Ed25519-signed `index.sig.json` (with monotonic `sequence` and 30-day `expires_at_unix`) before parsing `index.json`, and verify raw archive `SHA-256`, `package_digest`, and `SIGNATURE` before installing.

## Reporting Vulnerabilities & Emergency Revocations
Please report security issues privately to the `hijacked-studio` maintainers. Confirmed critical issues are revoked via `registry/revocations.toml` (`severity = "block"`), which immediately blocks new downloads and quarantines matching installed plugins inside Singularity.
