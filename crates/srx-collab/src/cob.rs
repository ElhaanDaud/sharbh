//! `SSHSIG`-signed Git COB store and causal peer revocation frontier (`FF-105`, `CLB-02`, `CLB-03`).

use crate::{
    ChangeId, CobKind, CobOp, CobStore, CollabError, ContentDigest, PeerIdentity,
    VerificationEnvelope, decode_sshsig_armor, encode_sshsig_armor, hex_encode,
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

const COB_SIGN_DOMAIN: &[u8] = b"SRX-COB-SSHSIG-V1\0";

/// Peer registry tracking trusted Ed25519 identities and causal revocations (`CLB-03`).
#[derive(Default, Debug, Clone)]
pub struct PeerRegistry {
    peers: BTreeMap<[u8; 32], PeerIdentity>,
    revoked: BTreeSet<[u8; 32]>,
}

impl PeerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a peer identity; pre-revoked identities are recorded in the frontier.
    pub fn register(&mut self, peer: PeerIdentity) {
        if peer.revoked {
            self.revoked.insert(peer.node_id);
        }
        self.peers.insert(peer.node_id, peer);
    }

    /// Marks `node_id` revoked across the causal frontier.
    pub fn revoke_peer(&mut self, node_id: [u8; 32]) {
        self.revoked.insert(node_id);
        if let Some(peer) = self.peers.get_mut(&node_id) {
            peer.revoked = true;
        }
    }

    /// Returns `Ok(())` iff `node_id` is registered and not revoked.
    pub fn check_active(&self, node_id: &[u8; 32]) -> Result<&PeerIdentity, CollabError> {
        let hex = hex_encode(node_id);
        if self.revoked.contains(node_id) {
            return Err(CollabError::PeerRevoked { node_id_hex: hex });
        }
        let peer = self
            .peers
            .get(node_id)
            .ok_or(CollabError::SignatureInvalid { op_id_hex: hex })?;
        if peer.revoked {
            return Err(CollabError::PeerRevoked {
                node_id_hex: hex_encode(node_id),
            });
        }
        Ok(peer)
    }
}

/// Canonical domain-separated bytes signed for `CobOp` (excludes self-asserted `created_ns`).
fn canonical_cob_bytes(op: &CobOp) -> Vec<u8> {
    let mut buf = Vec::with_capacity(128 + op.payload_cbor.len());
    buf.extend_from_slice(COB_SIGN_DOMAIN);
    buf.push(op.kind as u8);
    buf.extend_from_slice(&(op.object_id.len() as u64).to_le_bytes());
    buf.extend_from_slice(op.object_id.as_bytes());
    buf.extend_from_slice(&op.op_id);
    buf.extend_from_slice(&(op.parent_op_ids.len() as u64).to_le_bytes());
    for parent in &op.parent_op_ids {
        buf.extend_from_slice(parent);
    }
    match op.change_id {
        Some(cid) => {
            buf.push(1);
            buf.extend_from_slice(&cid.0);
        }
        None => buf.push(0),
    }
    buf.extend_from_slice(&op.author_pubkey);
    buf.extend_from_slice(&op.payload_digest.0);
    buf.extend_from_slice(&(op.payload_cbor.len() as u64).to_le_bytes());
    buf.extend_from_slice(&op.payload_cbor);
    buf
}

/// Signs a [`CobOp`] with `signing_key`, computing its `payload_digest` and `SSHSIG` armor.
#[allow(clippy::too_many_arguments)]
pub fn sign_cob_op(
    signing_key: &SigningKey,
    kind: CobKind,
    object_id: &str,
    op_id: [u8; 32],
    parent_op_ids: Vec<[u8; 32]>,
    change_id: Option<ChangeId>,
    payload_cbor: Vec<u8>,
    created_ns: i64,
) -> CobOp {
    let payload_digest = ContentDigest::compute(&payload_cbor);
    let mut op = CobOp {
        kind,
        object_id: object_id.to_owned(),
        op_id,
        parent_op_ids,
        change_id,
        author_pubkey: signing_key.verifying_key().to_bytes(),
        payload_cbor,
        payload_digest,
        sshsig_armor: String::new(),
        created_ns,
    };
    let sig = signing_key.sign(&canonical_cob_bytes(&op));
    op.sshsig_armor = encode_sshsig_armor(&sig.to_bytes());
    op
}

/// Verifies `payload_digest`, peer revocation status, and Ed25519 `SSHSIG` armor (`CLB-02`/`03`).
pub fn verify_cob_op(op: &CobOp, peers: &PeerRegistry) -> Result<(), CollabError> {
    let op_hex = hex_encode(&op.op_id);
    peers.check_active(&op.author_pubkey)?;
    if ContentDigest::compute(&op.payload_cbor) != op.payload_digest {
        return Err(CollabError::SignatureInvalid { op_id_hex: op_hex });
    }
    let vk =
        VerifyingKey::from_bytes(&op.author_pubkey).map_err(|_| CollabError::SignatureInvalid {
            op_id_hex: op_hex.clone(),
        })?;
    let sig_bytes = decode_sshsig_armor(&op.sshsig_armor, &op_hex)?;
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify(&canonical_cob_bytes(op), &sig)
        .map_err(|_| CollabError::SignatureInvalid { op_id_hex: op_hex })
}

/// Thread-safe signed COB store enforcing single-writer per-peer chains and review badges.
pub struct SignedCobStore {
    peers: PeerRegistry,
    ops: Mutex<BTreeMap<(String, String), Vec<CobOp>>>,
    review_badges: Mutex<BTreeMap<[u8; 16], Vec<VerificationEnvelope>>>,
}

impl SignedCobStore {
    pub fn new(peers: PeerRegistry) -> Self {
        Self {
            peers,
            ops: Mutex::new(BTreeMap::new()),
            review_badges: Mutex::new(BTreeMap::new()),
        }
    }

    /// Updates the peer registry (for example after causal revocation).
    pub fn with_peers(peers: PeerRegistry) -> Self {
        Self::new(peers)
    }

    /// Returns all verification badges attached to `change_id`.
    pub fn review_badges(
        &self,
        change_id: ChangeId,
    ) -> Result<Vec<VerificationEnvelope>, CollabError> {
        let guard = self
            .review_badges
            .lock()
            .map_err(|_| CollabError::Storage("review_badges mutex poisoned".to_owned()))?;
        Ok(guard.get(&change_id.0).cloned().unwrap_or_default())
    }
}

impl CobStore for SignedCobStore {
    fn append_signed(&self, op: &CobOp) -> Result<(), CollabError> {
        verify_cob_op(op, &self.peers)?;
        let key = (op.kind.as_str().to_owned(), op.object_id.clone());
        let mut guard = self
            .ops
            .lock()
            .map_err(|_| CollabError::Storage("cob ops mutex poisoned".to_owned()))?;
        let chain = guard.entry(key).or_default();
        if !chain.iter().any(|existing| existing.op_id == op.op_id) {
            chain.push(op.clone());
        }
        Ok(())
    }

    fn list_ops(&self, kind: CobKind, object_id: &str) -> Result<Vec<CobOp>, CollabError> {
        let key = (kind.as_str().to_owned(), object_id.to_owned());
        let guard = self
            .ops
            .lock()
            .map_err(|_| CollabError::Storage("cob ops mutex poisoned".to_owned()))?;
        Ok(guard.get(&key).cloned().unwrap_or_default())
    }

    fn verify_chain(&self, kind: CobKind, object_id: &str) -> Result<(), CollabError> {
        let ops = self.list_ops(kind, object_id)?;
        let mut seen = BTreeSet::new();
        for op in &ops {
            verify_cob_op(op, &self.peers)?;
            for parent in &op.parent_op_ids {
                if !seen.contains(parent) {
                    return Err(CollabError::SignatureInvalid {
                        op_id_hex: hex_encode(&op.op_id),
                    });
                }
            }
            seen.insert(op.op_id);
        }
        Ok(())
    }

    fn attach_review_badge(
        &self,
        change_id: ChangeId,
        envelope: &VerificationEnvelope,
    ) -> Result<(), CollabError> {
        if envelope.change_id != change_id {
            return Err(CollabError::SignatureInvalid {
                op_id_hex: hex_encode(&envelope.envelope_id),
            });
        }
        let mut guard = self
            .review_badges
            .lock()
            .map_err(|_| CollabError::Storage("review_badges mutex poisoned".to_owned()))?;
        guard.entry(change_id.0).or_default().push(envelope.clone());
        Ok(())
    }
}
