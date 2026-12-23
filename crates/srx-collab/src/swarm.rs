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
