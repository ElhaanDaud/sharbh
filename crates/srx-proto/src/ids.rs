//! Dual Git 3.0 object identifiers, digest newtypes, and opaque IDs.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

/// Git object hash algorithm tag.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum RepoHashAlgo {
    Sha1 = 1,
    Sha256 = 2,
}

impl RepoHashAlgo {
    /// Returns the exact digest length in bytes.
    pub const fn byte_len(self) -> usize {
        match self {
            Self::Sha1 => 20,
            Self::Sha256 => 32,
        }
    }
}

/// Algorithm-tagged Git object identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Oid {
    pub algo: RepoHashAlgo,
    /// Raw digest bytes. Bytes past `algo.byte_len()` must be zero.
    pub bytes: [u8; 32],
}

#[derive(Serialize)]
struct RawOidRef<'a> {
    algo: RepoHashAlgo,
    bytes: &'a [u8; 32],
}

impl Serialize for Oid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if !self.is_canonical() {
            return Err(ser::Error::custom("non-canonical OID padding bytes"));
        }
        RawOidRef {
            algo: self.algo,
            bytes: &self.bytes,
        }
        .serialize(serializer)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOid {
    algo: RepoHashAlgo,
    bytes: [u8; 32],
}

impl<'de> Deserialize<'de> for Oid {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawOid::deserialize(deserializer)?;
        let oid = Self {
            algo: raw.algo,
            bytes: raw.bytes,
        };
        if !oid.is_canonical() {
            return Err(de::Error::custom("non-canonical OID padding bytes"));
        }
        Ok(oid)
    }
}

impl Oid {
    /// Constructs an `Oid` after checking exact digest length.
    pub fn from_slice(algo: RepoHashAlgo, raw: &[u8]) -> Option<Self> {
        if raw.len() != algo.byte_len() {
            return None;
        }
        let mut bytes = [0u8; 32];
        bytes[..raw.len()].copy_from_slice(raw);
        Some(Self { algo, bytes })
    }

    /// Returns the active digest slice.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.algo.byte_len()]
    }

    /// Returns true if trailing padding bytes past `algo.byte_len()` are zero.
    pub fn is_canonical(&self) -> bool {
        self.bytes[self.algo.byte_len()..].iter().all(|b| *b == 0)
    }
}

/// Rebase-stable logical change identifier (128-bit opaque value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ChangeId(pub [u8; 16]);

/// Opaque session identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SessionId(pub [u8; 16]);

/// Opaque 128-bit wait handle identifier brokered by `srxd` for `srx --wait`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct WaitHandleId(pub [u8; 16]);

/// Opaque workspace-group identifier shared by `srxd` and `srx-pty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct WorkspaceGroupId(pub [u8; 16]);

/// Strictly monotonic stream or PTY output sequence identifier.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct SeqId(pub u64);

/// Opaque request idempotency key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct IdempotencyKey(pub [u8; 16]);

/// BLAKE3 digest of a canonical payload or CAS artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ContentDigest(pub [u8; 32]);

impl ContentDigest {
    /// Computes the BLAKE3 digest of `bytes`.
    pub fn compute(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }
}

/// Canonical SHA-256 digest newtype shared across crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct Sha256Digest(pub [u8; 32]);

/// SHA-384 digest for descriptor-pinned tree and file custody records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Sha384Digest(#[serde(with = "crate::codec::fixed_bytes_48")] pub [u8; 48]);

/// Canonical opaque resource lease identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct LeaseId(pub [u8; 16]);

/// 128-bit distributed trace identifier propagated via `EXT_TAG_TRACE_CTX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct TraceId(pub [u8; 16]);

/// 64-bit distributed span identifier propagated via `EXT_TAG_TRACE_CTX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SpanId(pub [u8; 8]);

/// Normalized child process exit state for PTY supervision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChildExitStatus {
    Running,
    Exited(i32),
    Signaled(i32),
    Reaped,
}

impl ChildExitStatus {
    /// Encodes the exit status as `(tag, code)` for deterministic framing.
    pub const fn to_wire(self) -> (u8, i32) {
        match self {
            Self::Running => (0, 0),
            Self::Exited(code) => (1, code),
            Self::Signaled(sig) => (2, sig),
            Self::Reaped => (3, 0),
        }
    }

    /// Decodes a `(tag, code)` pair into a typed exit status.
    pub const fn from_wire(tag: u8, code: i32) -> Option<Self> {
        match tag {
            0 => Some(Self::Running),
            1 => Some(Self::Exited(code)),
            2 => Some(Self::Signaled(code)),
            3 => Some(Self::Reaped),
            _ => None,
        }
    }
}
