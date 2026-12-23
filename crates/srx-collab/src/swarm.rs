//! `BEP 52` Merkle pointers, `BEP 27` private lock, and `EgressTier` discovery policy
//! (`FF-105`, `COL-02`, `CLB-04`).

use crate::{BlobPointer, BlobSwarm, CollabError, EgressTier, hex_encode};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use subtle::ConstantTimeEq;

/// Maximum `.srx/blobs/<name>.torrent` pointer size (`2048` bytes).
pub const MAX_TORRENT_POINTER_BYTES: usize = 2048;
/// Default `BEP 52` piece length (`16 KiB`).
pub const DEFAULT_PIECE_LENGTH: usize = 16 * 1024;
/// Minimum permitted `BEP 52` piece length (`16 KiB`).
pub const MIN_PIECE_LENGTH: u32 = 16 * 1024;
/// Maximum permitted `BEP 52` piece length (`16 MiB`).
pub const MAX_PIECE_LENGTH: u32 = 16 * 1024 * 1024;
/// Maximum entries held in [`LocalBlobSwarm`]'s in-memory CAS.
pub const MAX_SWARM_CAS_ENTRIES: usize = 256;
const MAX_POINTER_SOURCE_BYTES: u64 = 64 * 1024 * 1024;

fn validate_blob_name(name: &str) -> Result<(), CollabError> {
    if name
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
        || name.trim().is_empty()
        || name.len() > 255
        || matches!(name, "." | "..")
        || name.ends_with('.')
        || name.ends_with(' ')
        || name.contains(['/', '\\', '\0'])
    {
        return Err(CollabError::Transport(format!(
            "invalid blob name '{name}'"
        )));
    }
    Ok(())
}

fn open_regular_nofollow(file_path: &Path) -> Result<File, CollabError> {
    if file_path.as_os_str().is_empty()
        || file_path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        || file_path
            .to_string_lossy()
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(CollabError::Io(format!(
            "invalid pointer source path '{}'",
            file_path.display()
        )));
    }
    let pre_meta = std::fs::symlink_metadata(file_path)
        .map_err(|e| CollabError::Io(format!("stat {}: {e}", file_path.display())))?;
    if pre_meta.file_type().is_symlink() || !pre_meta.file_type().is_file() {
        return Err(CollabError::Io(format!(
            "pointer source '{}' must be a regular non-symlink file",
            file_path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = opts
        .open(file_path)
        .map_err(|e| CollabError::Io(format!("open {}: {e}", file_path.display())))?;
    let meta = file
        .metadata()
        .map_err(|e| CollabError::Io(format!("stat {}: {e}", file_path.display())))?;
    if !meta.file_type().is_file() {
        return Err(CollabError::Io(format!(
            "pointer source '{}' must be a regular non-symlink file",
            file_path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.dev() != pre_meta.dev() || meta.ino() != pre_meta.ino() {
            return Err(CollabError::Io(format!(
                "pointer source '{}' changed during open (TOCTOU detected)",
                file_path.display()
            )));
        }
    }
    if meta.len() > MAX_POINTER_SOURCE_BYTES {
        return Err(CollabError::PointerTooLarge {
            bytes: usize::try_from(meta.len()).unwrap_or(usize::MAX),
            max_bytes: MAX_POINTER_SOURCE_BYTES as usize,
        });
    }
    Ok(file)
}

/// Exact discovery rules mapped from `specs/collab.md` §3.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryPolicy {
    pub private_required: bool,
    pub allow_dht_bep5: bool,
    pub allow_pex: bool,
    pub allow_lan_bep14: bool,
    pub allow_relay: bool,
}

impl DiscoveryPolicy {
    /// Returns the fail-closed discovery policy for `(tier, public_release)`.
    pub const fn for_tier(tier: EgressTier, public_release: bool) -> Self {
        match tier {
            EgressTier::AirgapLocal => Self {
                private_required: true,
                allow_dht_bep5: false,
                allow_pex: false,
                allow_lan_bep14: false,
                allow_relay: false,
            },
            EgressTier::LanVpnMesh => Self {
                private_required: true,
                allow_dht_bep5: false,
                allow_pex: false,
                allow_lan_bep14: true,
                allow_relay: true,
            },
            EgressTier::InternetRelay => Self {
                private_required: !public_release,
                allow_dht_bep5: public_release,
                allow_pex: public_release,
                allow_lan_bep14: true,
                allow_relay: true,
            },
        }
    }
}

/// Computes a pure-Rust `BEP 52` SHA-256 binary Merkle tree root over `piece_length` chunks.
pub fn compute_bep52_merkle_root(bytes: &[u8], piece_length: usize) -> [u8; 32] {
    let chunk = piece_length.max(1);
    let mut leaves: Vec<[u8; 32]> = if bytes.is_empty() {
        vec![Sha256::digest([]).into()]
    } else {
        bytes
            .chunks(chunk)
            .map(|c| Sha256::digest(c).into())
            .collect()
    };
    while leaves.len() > 1 {
        let mut next = Vec::with_capacity(leaves.len().div_ceil(2));
        let mut i = 0usize;
        while i < leaves.len() {
            let mut hasher = Sha256::new();
            hasher.update(leaves[i]);
            if i + 1 < leaves.len() {
                hasher.update(leaves[i + 1]);
            } else {
                hasher.update([0u8; 32]);
            }
            next.push(hasher.finalize().into());
            i += 2;
        }
        leaves = next;
    }
    leaves[0]
}

fn encode_bencode_pointer(
    name: &str,
    root: &[u8; 32],
    total_bytes: u64,
    piece_len: u32,
    private_flag: bool,
) -> Vec<u8> {
    let priv_num = u8::from(private_flag);
    let root_hex = hex_encode(root);
    format!(
        "d4:infod6:lengthi{total_bytes}e12:meta versioni2e4:name{}:{name}12:piece lengthi{piece_len}e11:pieces root64:{root_hex}7:privatei{priv_num}eee",
        name.len()
    )
    .into_bytes()
}

/// In-memory `BEP 52` swarm engine enforcing `BEP 27`, pointer caps, and Merkle verification.
#[derive(Default)]
pub struct LocalBlobSwarm {
    cas: Mutex<BTreeMap<[u8; 32], Vec<u8>>>,
}

impl LocalBlobSwarm {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts raw bytes under `root` for seeding or Byzantine fault-injection tests.
    pub fn put_raw_block(&self, root: [u8; 32], bytes: Vec<u8>) -> Result<(), CollabError> {
        if bytes.len() as u64 > MAX_POINTER_SOURCE_BYTES {
            return Err(CollabError::PointerTooLarge {
                bytes: bytes.len(),
                max_bytes: MAX_POINTER_SOURCE_BYTES as usize,
            });
        }
        let mut cas = self
            .cas
            .lock()
            .map_err(|_| CollabError::Storage("swarm CAS mutex poisoned".to_owned()))?;
        if !cas.contains_key(&root) && cas.len() >= MAX_SWARM_CAS_ENTRIES {
            return Err(CollabError::CrdtRssBudgetExceeded {
                rss_bytes: cas.len() + 1,
                limit_bytes: MAX_SWARM_CAS_ENTRIES,
            });
        }
        cas.insert(root, bytes);
        Ok(())
    }
}

impl BlobSwarm for LocalBlobSwarm {
    fn create_pointer(
        &self,
        file_path: &Path,
        public_release: bool,
    ) -> Result<BlobPointer, CollabError> {
        let file = open_regular_nofollow(file_path)?;
        let mut bytes = Vec::new();
        file.take(MAX_POINTER_SOURCE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| CollabError::Io(format!("read {}: {e}", file_path.display())))?;
        if bytes.len() as u64 > MAX_POINTER_SOURCE_BYTES {
            return Err(CollabError::PointerTooLarge {
                bytes: bytes.len(),
                max_bytes: MAX_POINTER_SOURCE_BYTES as usize,
            });
        }

        let name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("blob")
            .to_owned();
        validate_blob_name(&name)?;
        let root = compute_bep52_merkle_root(&bytes, DEFAULT_PIECE_LENGTH);
        let private_flag = !public_release;
        let torrent_bytes = encode_bencode_pointer(
            &name,
            &root,
            bytes.len() as u64,
            DEFAULT_PIECE_LENGTH as u32,
            private_flag,
        );
        if torrent_bytes.len() > MAX_TORRENT_POINTER_BYTES {
            return Err(CollabError::PointerTooLarge {
                bytes: torrent_bytes.len(),
                max_bytes: MAX_TORRENT_POINTER_BYTES,
            });
        }

        let source_len = bytes.len() as u64;
        self.put_raw_block(root, bytes)?;
        Ok(BlobPointer {
            name,
            pieces_root_sha256: root,
            total_bytes: source_len,
            piece_length: DEFAULT_PIECE_LENGTH as u32,
            private_flag,
            public_release,
            torrent_bytes,
        })
    }

    fn validate_pointer(&self, ptr: &BlobPointer, tier: EgressTier) -> Result<(), CollabError> {
        if ptr.torrent_bytes.len() > MAX_TORRENT_POINTER_BYTES {
            return Err(CollabError::PointerTooLarge {
                bytes: ptr.torrent_bytes.len(),
                max_bytes: MAX_TORRENT_POINTER_BYTES,
            });
        }
        let policy = DiscoveryPolicy::for_tier(tier, ptr.public_release);
        if ptr.public_release && !policy.allow_dht_bep5 {
            return Err(CollabError::PublicDhtDenied { tier });
        }
        if policy.private_required && !ptr.private_flag {
            return Err(CollabError::PrivateFlagMissing);
        }
        validate_blob_name(&ptr.name)?;
        if ptr.total_bytes > MAX_POINTER_SOURCE_BYTES {
            return Err(CollabError::PointerTooLarge {
                bytes: usize::try_from(ptr.total_bytes).unwrap_or(usize::MAX),
                max_bytes: MAX_POINTER_SOURCE_BYTES as usize,
            });
        }
        if !(MIN_PIECE_LENGTH..=MAX_PIECE_LENGTH).contains(&ptr.piece_length)
            || !ptr.piece_length.is_power_of_two()
        {
            return Err(CollabError::Transport(format!(
                "invalid BEP 52 piece length {}",
                ptr.piece_length
            )));
        }
        let expected_bencode = encode_bencode_pointer(
            &ptr.name,
            &ptr.pieces_root_sha256,
            ptr.total_bytes,
            ptr.piece_length,
            ptr.private_flag,
        );
        if ptr.torrent_bytes != expected_bencode {
            return Err(CollabError::SignatureInvalid {
                op_id_hex: hex_encode(&ptr.pieces_root_sha256),
            });
        }
        Ok(())
    }

    fn fetch_to_cas(&self, ptr: &BlobPointer, tier: EgressTier) -> Result<[u8; 32], CollabError> {
        self.validate_pointer(ptr, tier)?;
        let cas = self
            .cas
            .lock()
            .map_err(|_| CollabError::Storage("swarm CAS mutex poisoned".to_owned()))?;
        let data = cas
            .get(&ptr.pieces_root_sha256)
            .ok_or_else(|| CollabError::Transport("blob missing from swarm".to_owned()))?;
        if data.len() as u64 != ptr.total_bytes {
            return Err(CollabError::SignatureInvalid {
                op_id_hex: hex_encode(&ptr.pieces_root_sha256),
            });
        }
        let actual = compute_bep52_merkle_root(data, ptr.piece_length as usize);
        if !bool::from(actual.ct_eq(&ptr.pieces_root_sha256)) {
            return Err(CollabError::SignatureInvalid {
                op_id_hex: hex_encode(&ptr.pieces_root_sha256),
            });
        }
        Ok(actual)
    }

    fn seed_from_cas(&self, ptr: &BlobPointer, tier: EgressTier) -> Result<(), CollabError> {
        let _ = self.fetch_to_cas(ptr, tier)?;
        Ok(())
    }
}

const BLOB_POINTER_SIGN_DOMAIN: &[u8] = b"SRX-BLOB-POINTER-SSHSIG-V1\0";
const MAX_HINT_URLS: usize = 32;
const MAX_HINT_URL_BYTES: usize = 512;
const MAX_AUDIT_URL_BYTES: usize = 512;

fn reject_toml_floats_or_dates(val: &toml::Value) -> Result<(), CollabError> {
    match val {
        toml::Value::Float(_) | toml::Value::Datetime(_) => Err(CollabError::Transport(
            "TOML floats and datetimes are forbidden in blob pointer manifests".to_owned(),
        )),
        toml::Value::Array(items) => {
            for item in items {
                reject_toml_floats_or_dates(item)?;
            }
            Ok(())
        }
        toml::Value::Table(map) => {
            for v in map.values() {
                reject_toml_floats_or_dates(v)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn is_lower_hex_len(s: &str, expected_len: usize) -> bool {
    s.len() == expected_len && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_nonzero_lower_hex(s: &str, expected_len: usize) -> bool {
    is_lower_hex_len(s, expected_len) && s.bytes().any(|b| b != b'0')
}

fn validate_hint_urls(urls: &[String], label: &str) -> Result<(), CollabError> {
    if urls.len() > MAX_HINT_URLS {
        return Err(CollabError::Transport(format!(
            "blob pointer {label} hints exceed {MAX_HINT_URLS}"
        )));
    }
    for u in urls {
        if u.is_empty()
            || u.len() > MAX_HINT_URL_BYTES
            || u.chars()
                .any(|c| c.is_control() || c.is_whitespace() || crate::is_invisible_format(c))
            || !u
                .get(..8)
                .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
        {
            return Err(CollabError::Transport(format!(
                "invalid blob pointer {label} hint URL"
            )));
        }
    }
    Ok(())
}

fn validate_blob_pointer_manifest(
    manifest: &srx_proto::BlobPointerManifest,
) -> Result<(), CollabError> {
    if manifest.schema_version != srx_proto::BLOB_POINTER_SCHEMA_VERSION {
        return Err(CollabError::Transport(format!(
            "unsupported blob pointer schema_version {}",
            manifest.schema_version
        )));
    }
    validate_blob_name(&manifest.name)?;
    if !(srx_proto::MIN_BLOB_PIECE_LENGTH..=srx_proto::MAX_BLOB_PIECE_LENGTH)
        .contains(&manifest.piece_length)
        || !manifest.piece_length.is_power_of_two()
    {
        return Err(CollabError::Transport(format!(
            "invalid piece_length {}",
            manifest.piece_length
        )));
    }
    if manifest.file_count == 0 || manifest.file_count > srx_proto::MAX_BLOB_FILE_COUNT {
        return Err(CollabError::Transport(format!(
            "invalid file_count {}",
            manifest.file_count
        )));
    }
    let piece_count = manifest
        .total_bytes
        .div_ceil(u64::from(manifest.piece_length));
    if piece_count > u64::from(srx_proto::MAX_BLOB_PIECE_COUNT) {
        return Err(CollabError::Transport(format!(
            "piece count {piece_count} exceeds {}",
            srx_proto::MAX_BLOB_PIECE_COUNT
        )));
    }
    if !is_nonzero_lower_hex(&manifest.digests.btmh_sha256, 64)
        || !is_nonzero_lower_hex(&manifest.digests.iroh_blake3, 64)
    {
        return Err(CollabError::Transport(
            "btmh_sha256 and iroh_blake3 must be non-zero lowercase 64-hex digests".to_owned(),
        ));
    }
    if let Some(btih) = &manifest.digests.btih_sha1
        && !is_nonzero_lower_hex(btih, 40)
    {
        return Err(CollabError::Transport(
            "btih_sha1 must be non-zero lowercase 40-hex digest".to_owned(),
        ));
    }
    if let Some(file_sha) = &manifest.digests.file_sha256
        && !is_nonzero_lower_hex(file_sha, 64)
    {
        return Err(CollabError::Transport(
            "file_sha256 must be non-zero lowercase 64-hex digest".to_owned(),
        ));
    }
    if let Some(meta_b3) = &manifest.torrent_meta_blake3
        && !is_nonzero_lower_hex(meta_b3, 64)
    {
        return Err(CollabError::Transport(
            "torrent_meta_blake3 must be non-zero lowercase 64-hex digest".to_owned(),
        ));
    }
    validate_hint_urls(&manifest.hints.trackers, "tracker")?;
    validate_hint_urls(&manifest.hints.webseeds, "webseed")?;
    Ok(())
}

/// Parses and validates a canonical `.srx/blobs/<name>.toml` pointer manifest (`<= 4 KiB`).
pub fn parse_blob_pointer_toml(raw: &str) -> Result<srx_proto::BlobPointerManifest, CollabError> {
    if raw.len() > srx_proto::MAX_BLOB_POINTER_BYTES {
        return Err(CollabError::PointerTooLarge {
            bytes: raw.len(),
            max_bytes: srx_proto::MAX_BLOB_POINTER_BYTES,
        });
    }
    let val: toml::Value = toml::from_str(raw)
        .map_err(|e| CollabError::Transport(format!("malformed blob pointer TOML: {e}")))?;
    reject_toml_floats_or_dates(&val)?;
    let manifest: srx_proto::BlobPointerManifest = val
        .try_into()
        .map_err(|e| CollabError::Transport(format!("invalid blob pointer fields: {e}")))?;
    validate_blob_pointer_manifest(&manifest)?;
    Ok(manifest)
}

/// Serializes a validated [`srx_proto::BlobPointerManifest`] into canonical TOML (`<= 4 KiB`).
pub fn encode_blob_pointer_toml(
    manifest: &srx_proto::BlobPointerManifest,
) -> Result<String, CollabError> {
    validate_blob_pointer_manifest(manifest)?;
    let encoded = toml::to_string(manifest)
        .map_err(|e| CollabError::Transport(format!("encode blob pointer TOML: {e}")))?;
    if encoded.len() > srx_proto::MAX_BLOB_POINTER_BYTES {
        return Err(CollabError::PointerTooLarge {
            bytes: encoded.len(),
            max_bytes: srx_proto::MAX_BLOB_POINTER_BYTES,
        });
    }
    Ok(encoded)
}

/// Serializes manifest fields (excluding `sshsig` and advisory `hints`) to RFC 8785 `JCS`.
pub fn blob_manifest_signing_jcs(
    manifest: &srx_proto::BlobPointerManifest,
) -> Result<String, CollabError> {
    let mut obj = serde_json::Map::new();
    obj.insert(
        "schema_version".to_owned(),
        serde_json::json!(manifest.schema_version),
    );
    obj.insert("name".to_owned(), serde_json::json!(manifest.name));
    obj.insert("private".to_owned(), serde_json::json!(manifest.private));
    obj.insert(
        "total_bytes".to_owned(),
        serde_json::json!(manifest.total_bytes),
    );
    obj.insert(
        "piece_length".to_owned(),
        serde_json::json!(manifest.piece_length),
    );
    obj.insert(
        "file_count".to_owned(),
        serde_json::json!(manifest.file_count),
    );
    obj.insert(
        "artifact_kind".to_owned(),
        serde_json::to_value(manifest.artifact_kind)
            .map_err(|e| CollabError::Transport(format!("artifact_kind json: {e}")))?,
    );
    obj.insert(
        "digests".to_owned(),
        serde_json::to_value(&manifest.digests)
            .map_err(|e| CollabError::Transport(format!("digests json: {e}")))?,
    );
    if let Some(meta) = &manifest.torrent_meta_blake3 {
        obj.insert("torrent_meta_blake3".to_owned(), serde_json::json!(meta));
    }
    srx_kernel::to_jcs(&serde_json::Value::Object(obj))
        .map_err(|e| CollabError::Transport(format!("JCS canonicalization failed: {e}")))
}

/// Signs a blob pointer manifest using domain-separated Ed25519 `SSHSIG` armor.
pub fn sign_blob_pointer_manifest(
    manifest: &mut srx_proto::BlobPointerManifest,
    signing_key: &ed25519_dalek::SigningKey,
) -> Result<(), CollabError> {
    use ed25519_dalek::Signer;
    validate_blob_pointer_manifest(manifest)?;
    let jcs = blob_manifest_signing_jcs(manifest)?;
    let mut payload = Vec::with_capacity(BLOB_POINTER_SIGN_DOMAIN.len() + jcs.len());
    payload.extend_from_slice(BLOB_POINTER_SIGN_DOMAIN);
    payload.extend_from_slice(jcs.as_bytes());
    let sig = signing_key.sign(&payload);
    manifest.sshsig = Some(crate::encode_sshsig_armor(&sig.to_bytes()));
    Ok(())
}

/// Verifies a blob pointer manifest's `SSHSIG` against any key in `allowed_keys`.
pub fn verify_blob_pointer_manifest(
    manifest: &srx_proto::BlobPointerManifest,
    allowed_keys: &[ed25519_dalek::VerifyingKey],
) -> Result<(), CollabError> {
    validate_blob_pointer_manifest(manifest)?;
    let op_id_hex = manifest.digests.iroh_blake3.clone();
    let Some(armor) = manifest.sshsig.as_deref() else {
        return Err(CollabError::SignatureInvalid { op_id_hex });
    };
    let sig_bytes = crate::decode_sshsig_armor(armor, &op_id_hex)?;
    if sig_bytes == [0u8; 64] {
        return Err(CollabError::SignatureInvalid { op_id_hex });
    }
    let sig = ed25519_dalek::Signature::from_bytes(&sig_bytes);
    let jcs = blob_manifest_signing_jcs(manifest)?;
    let mut payload = Vec::with_capacity(BLOB_POINTER_SIGN_DOMAIN.len() + jcs.len());
    payload.extend_from_slice(BLOB_POINTER_SIGN_DOMAIN);
    payload.extend_from_slice(jcs.as_bytes());
    for vk in allowed_keys {
        if !vk.is_weak() && vk.verify_strict(&payload, &sig).is_ok() {
            return Ok(());
        }
    }
    Err(CollabError::SignatureInvalid { op_id_hex })
}

/// Fails closed when a pure-v2 manifest (`btih_sha1 == None`) has zero supported fetch paths.
pub fn check_v2_peer_wire_support(
    manifest: &srx_proto::BlobPointerManifest,
    has_iroh_peer: bool,
    has_allowlisted_webseed: bool,
    bt_enabled: bool,
) -> Result<(), srx_proto::BlobError> {
    if manifest.digests.btih_sha1.is_none()
        && !has_iroh_peer
        && !has_allowlisted_webseed
        && !bt_enabled
    {
        return Err(srx_proto::BlobError::V2WirePeersUnsupported);
    }
    Ok(())
}

/// Strips `user:pass@`, `?query`, `#fragment`, and control/BiDi chars from URLs before logging
/// or writing audit events (`ADR-0016`).
pub fn sanitize_url_for_audit(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !crate::is_invisible_format(*c))
        .collect();
    let without_frag = cleaned.split('#').next().unwrap_or("");
    let without_query = without_frag.split('?').next().unwrap_or("");
    let result = if let Some((scheme, rest)) = without_query.split_once("://") {
        let (authority, path) = match rest.find('/') {
            Some(idx) => rest.split_at(idx),
            None => (rest, ""),
        };
        let host_only = match authority.rfind('@') {
            Some(idx) => &authority[idx + 1..],
            None => authority,
        };
        format!("{scheme}://{host_only}{path}")
    } else {
        without_query.to_owned()
    };
    if result.len() <= MAX_AUDIT_URL_BYTES {
        return result;
    }
    let mut end = MAX_AUDIT_URL_BYTES;
    while !result.is_char_boundary(end) {
        end -= 1;
    }
    result[..end].to_owned()
}
