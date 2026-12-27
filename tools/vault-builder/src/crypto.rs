use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::schema::{
    MAX_VAULT_INDEX_BYTES, MAX_VAULT_SIG_BYTES, SignatureEnvelope, VAULT_SIG_VERSION,
    VaultIndexSignature,
};

pub(crate) const VAULT_SIG_DOMAIN: &[u8] = b"singularity-vault-index-v1\0";
pub(crate) const VAULT_SIG_PAYLOAD_BYTES: usize = 87;
const SIGNATURE_VERSION: u32 = 1;
const ALGORITHM_ED25519: &str = "ed25519";

#[derive(Debug, Clone, Copy)]
pub(crate) struct VaultSigFields {
    pub(crate) version: u32,
    pub(crate) sequence: u64,
    pub(crate) generated_at_unix: u64,
    pub(crate) expires_at_unix: u64,
    pub(crate) index_sha256: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SigStatus {
    Verified { key_id: String, trusted: bool },
}

pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

const DIGEST_DOMAIN: &[u8] = b"singularity-splugin-v1\0";
const SIG_DOMAIN: &[u8] = b"singularity-splugin-sig-v1\0";

pub(crate) fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    encode_hex(&sha256_bytes(bytes))
}

pub(crate) fn compute_key_id(public_key: &[u8; 32]) -> String {
    let digest: [u8; 32] = Sha256::digest(public_key).into();
    encode_hex(&digest[..8])
}

pub(crate) fn decode_hex_fixed<const N: usize>(hex: &str, label: &str) -> Result<[u8; N], String> {
    let trimmed = hex.trim();
    if trimmed.len() != N * 2 || !trimmed.is_ascii() {
        return Err(format!("{label} must be {} hex chars", N * 2));
    }
    let mut out = [0u8; N];
    let bytes = trimmed.as_bytes();
    for (idx, dst) in out.iter_mut().enumerate() {
        let hi = from_hex_nibble(bytes[idx * 2], label)?;
        let lo = from_hex_nibble(bytes[idx * 2 + 1], label)?;
        *dst = (hi << 4) | lo;
    }
    Ok(out)
}

fn from_hex_nibble(b: u8, label: &str) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("{label} contains non-hex character")),
    }
}

pub(crate) fn load_signing_key(
    env_name: Option<&str>,
    file_path: Option<&Path>,
) -> Result<Option<[u8; 32]>, String> {
    if let Some(var) = env_name {
        let raw = env::var(var)
            .map_err(|_| format!("signing key environment variable '{var}' is not set"))?;
        return decode_hex_fixed::<32>(&raw, "signing key env").map(Some);
    }
    if let Some(path) = file_path {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("failed reading signing key file '{}': {e}", path.display()))?;
        return decode_hex_fixed::<32>(&raw, "signing key file").map(Some);
    }
    Ok(None)
}

pub(crate) fn compute_package_digest(
    manifest_raw: &[u8],
    wasm_bytes: &[u8],
    assets: &BTreeMap<String, Vec<u8>>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(DIGEST_DOMAIN);
    feed_framed(&mut hasher, b"manifest.toml", manifest_raw);
    feed_framed(&mut hasher, b"plugin.wasm", wasm_bytes);
    hasher.update((assets.len() as u64).to_le_bytes());
    for (rel, bytes) in assets {
        feed_framed(&mut hasher, rel.as_bytes(), bytes);
    }
    hasher.finalize().into()
}

fn feed_framed(hasher: &mut Sha256, label: &[u8], payload: &[u8]) {
    hasher.update((label.len() as u64).to_le_bytes());
    hasher.update(label);
    hasher.update((payload.len() as u64).to_le_bytes());
    hasher.update(payload);
}

fn domain_package_sig_msg(digest: &[u8; 32]) -> Vec<u8> {
    let mut msg = Vec::with_capacity(SIG_DOMAIN.len() + digest.len());
    msg.extend_from_slice(SIG_DOMAIN);
    msg.extend_from_slice(digest);
    msg
}

pub(crate) fn sign_package_digest(
    digest: &[u8; 32],
    sk_bytes: &[u8; 32],
) -> Result<String, String> {
    let sk = SigningKey::from_bytes(sk_bytes);
    let pk_bytes = sk.verifying_key().to_bytes();
    let sig = sk.sign(&domain_package_sig_msg(digest));
    let env = SignatureEnvelope {
        version: SIGNATURE_VERSION,
        algorithm: ALGORITHM_ED25519.to_owned(),
        key_id: compute_key_id(&pk_bytes),
        public_key: encode_hex(&pk_bytes),
        package_digest: encode_hex(digest),
        signature: encode_hex(&sig.to_bytes()),
    };
    toml::to_string(&env).map_err(|e| format!("encode SIGNATURE TOML: {e}"))
}

pub(crate) fn verify_signature_entry(
    sig_raw: &[u8],
    expected_digest: &[u8; 32],
    trusted_keys_hex: &[String],
) -> Result<SigStatus, String> {
    let sig_str = std::str::from_utf8(sig_raw).map_err(|_| "SIGNATURE is not UTF-8".to_owned())?;
    let env: SignatureEnvelope =
        toml::from_str(sig_str).map_err(|e| format!("invalid SIGNATURE TOML: {e}"))?;
    if env.version != SIGNATURE_VERSION {
        return Err(format!("unsupported SIGNATURE version {}", env.version));
    }
    if env.algorithm != ALGORITHM_ED25519 {
        return Err(format!(
            "unsupported signature algorithm '{}'",
            env.algorithm
        ));
    }
    let expected_hex = encode_hex(expected_digest);
    if !env.package_digest.eq_ignore_ascii_case(&expected_hex) {
        return Err("SIGNATURE package_digest mismatch".to_owned());
    }
    let pk_bytes: [u8; 32] = decode_hex_fixed(&env.public_key, "public_key")?;
    let sig_bytes: [u8; 64] = decode_hex_fixed(&env.signature, "signature")?;
    let vk = VerifyingKey::from_bytes(&pk_bytes).map_err(|e| format!("invalid public_key: {e}"))?;
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify_strict(&domain_package_sig_msg(expected_digest), &sig)
        .map_err(|_| "package Ed25519 verification failed".to_owned())?;
    let pk_hex = encode_hex(&pk_bytes);
    let key_id = compute_key_id(&pk_bytes);
    if !env.key_id.eq_ignore_ascii_case(&key_id) {
        return Err("SIGNATURE key_id does not match public_key fingerprint".to_owned());
    }
    let trusted = trusted_keys_hex
        .iter()
        .any(|k| k.trim().eq_ignore_ascii_case(&pk_hex));
    Ok(SigStatus::Verified { key_id, trusted })
}

pub(crate) fn build_vault_sig_message(fields: &VaultSigFields) -> [u8; VAULT_SIG_PAYLOAD_BYTES] {
    let mut msg = [0u8; VAULT_SIG_PAYLOAD_BYTES];
    let mut pos = 0usize;
    let dlen = VAULT_SIG_DOMAIN.len();
    msg[pos..pos + dlen].copy_from_slice(VAULT_SIG_DOMAIN);
    pos += dlen;
    msg[pos..pos + 4].copy_from_slice(&fields.version.to_le_bytes());
    pos += 4;
    msg[pos..pos + 8].copy_from_slice(&fields.sequence.to_le_bytes());
    pos += 8;
    msg[pos..pos + 8].copy_from_slice(&fields.generated_at_unix.to_le_bytes());
    pos += 8;
    msg[pos..pos + 8].copy_from_slice(&fields.expires_at_unix.to_le_bytes());
    pos += 8;
    msg[pos..pos + 32].copy_from_slice(&fields.index_sha256);
    msg
}

pub(crate) fn sign_vault_index(
    raw_index_bytes: &[u8],
    sequence: u64,
    generated_at_unix: u64,
    expires_at_unix: u64,
    sk_bytes: &[u8; 32],
) -> Result<VaultIndexSignature, String> {
    if raw_index_bytes.len() > MAX_VAULT_INDEX_BYTES {
        return Err(format!("index.json exceeds {MAX_VAULT_INDEX_BYTES} bytes"));
    }
    if expires_at_unix < generated_at_unix {
        return Err("expires_at_unix must be >= generated_at_unix".to_owned());
    }
    let index_sha256 = sha256_bytes(raw_index_bytes);
    let msg = build_vault_sig_message(&VaultSigFields {
        version: VAULT_SIG_VERSION,
        sequence,
        generated_at_unix,
        expires_at_unix,
        index_sha256,
    });
    let sk = SigningKey::from_bytes(sk_bytes);
    let pk_bytes = sk.verifying_key().to_bytes();
    let sig = sk.sign(&msg);
    Ok(VaultIndexSignature {
        version: VAULT_SIG_VERSION,
        algorithm: ALGORITHM_ED25519.to_owned(),
        key_id: compute_key_id(&pk_bytes),
        public_key: encode_hex(&pk_bytes),
        sequence,
        generated_at_unix,
        expires_at_unix,
        index_sha256: encode_hex(&index_sha256),
        signature: encode_hex(&sig.to_bytes()),
    })
}

pub(crate) fn verify_vault_index_signature(
    sig_raw: &[u8],
    trusted_keys_hex: &[String],
    min_sequence: u64,
) -> Result<VaultIndexSignature, String> {
    if sig_raw.len() > MAX_VAULT_SIG_BYTES {
        return Err(format!(
            "index.sig.json exceeds {MAX_VAULT_SIG_BYTES} bytes"
        ));
    }
    let env: VaultIndexSignature =
        serde_json::from_slice(sig_raw).map_err(|e| format!("invalid index.sig.json: {e}"))?;
    if env.version != VAULT_SIG_VERSION {
        return Err(format!("unsupported vault sig version {}", env.version));
    }
    if env.algorithm != ALGORITHM_ED25519 {
        return Err(format!(
            "unsupported vault sig algorithm '{}'",
            env.algorithm
        ));
    }
    if env.expires_at_unix < env.generated_at_unix {
        return Err("vault sig expires_at_unix < generated_at_unix".to_owned());
    }
    let pk_bytes: [u8; 32] = decode_hex_fixed(&env.public_key, "public_key")?;
    let sig_bytes: [u8; 64] = decode_hex_fixed(&env.signature, "signature")?;
    let index_sha256: [u8; 32] = decode_hex_fixed(&env.index_sha256, "index_sha256")?;
    let pk_hex = encode_hex(&pk_bytes);
    let key_id = compute_key_id(&pk_bytes);
    if !env.key_id.eq_ignore_ascii_case(&key_id) {
        return Err("vault sig key_id mismatch".to_owned());
    }
    if !trusted_keys_hex
        .iter()
        .any(|k| k.trim().eq_ignore_ascii_case(&pk_hex))
    {
        return Err(format!("vault signing key '{key_id}' is not trusted"));
    }
    let vk = VerifyingKey::from_bytes(&pk_bytes).map_err(|e| format!("invalid public_key: {e}"))?;
    let sig = Signature::from_bytes(&sig_bytes);
    let msg = build_vault_sig_message(&VaultSigFields {
        version: env.version,
        sequence: env.sequence,
        generated_at_unix: env.generated_at_unix,
        expires_at_unix: env.expires_at_unix,
        index_sha256,
    });
    vk.verify_strict(&msg, &sig)
        .map_err(|_| "vault index Ed25519 verification failed".to_owned())?;
    if env.sequence < min_sequence {
        return Err(format!(
            "vault rollback rejected ({} < {min_sequence})",
            env.sequence
        ));
    }
    Ok(env)
}
