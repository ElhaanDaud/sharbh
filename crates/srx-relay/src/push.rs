//! E2E push-box hub, single-encode SSE byte backpressure, and lazy bridge mode (`RLY-01..04`).

use crate::RelayError;
use async_trait::async_trait;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use srx_proto::{ActionRisk, EgressTier, PairingTicket};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

pub use srx_proto::{EncryptedPushBox, MAX_PUSH_BOX_BYTES, PushEventKind};

/// Maximum pairing ticket lifetime in seconds (`INV-SURF-07`).
pub const MAX_PAIRING_TTL_NS: i64 = 120 * 1_000_000_000;

/// Normative transport trait for authenticated E2E push boxes (`specs/collab.md` Section 6.2).
#[async_trait]
pub trait RelayPushTransport: Send + Sync {
    async fn verify_ed25519_challenge(
        &self,
        challenge: &[u8; 32],
        peer_pubkey: &[u8; 32],
        sig: &[u8; 64],
    ) -> Result<(), RelayError>;

    async fn enqueue_push_box(
        &self,
        device_id: [u8; 16],
        push_box: &EncryptedPushBox,
    ) -> Result<(), RelayError>;

    async fn submit_inline_reply(
        &self,
        box_id: [u8; 16],
        nonce: [u8; 16],
        ciphertext: &[u8],
    ) -> Result<(), RelayError>;

    async fn broadcast_clear(
        &self,
        box_id: [u8; 16],
        sender_sig: &[u8; 64],
    ) -> Result<(), RelayError>;
}

/// Computes canonical AAD: `version || box_id || sender_node_id || device_id || expires_ns`.
pub fn push_box_aad(push_box: &EncryptedPushBox) -> Vec<u8> {
    let mut aad = Vec::with_capacity(1 + 16 + 32 + 16 + 8);
    aad.push(push_box.version);
    aad.extend_from_slice(&push_box.box_id);
    aad.extend_from_slice(&push_box.sender_node_id);
    aad.extend_from_slice(&push_box.device_id);
    aad.extend_from_slice(&push_box.expires_ns.to_le_bytes());
    aad
}

/// Computes the canonical signing payload for an [`EncryptedPushBox`].
pub fn push_box_signing_bytes(push_box: &EncryptedPushBox) -> Vec<u8> {
    let mut msg = push_box_aad(push_box);
    msg.extend_from_slice(&push_box.ciphertext);
    msg
}

/// Canonical signing payload for a [`PairingTicket`] (shared with `srx-mobile`).
pub fn pairing_ticket_signing_bytes(ticket: &PairingTicket) -> Vec<u8> {
    let mut out = Vec::with_capacity(11 + 16 + 32 + 1 + 1 + 32 + 8 + 16);
    out.extend_from_slice(b"srx.pair.v1");
    out.extend_from_slice(&ticket.ticket_id);
    out.extend_from_slice(&ticket.host_node_id);
    out.push(ticket.intended_surface as u8);
    out.push(ticket.max_role as u8);
    push_opt_str(&mut out, ticket.lan_hint.as_deref());
    push_opt_str(&mut out, ticket.relay_hint.as_deref());
    out.extend_from_slice(&ticket.nonce);
    out.extend_from_slice(&ticket.expires_ns.to_le_bytes());
    out
}

fn push_opt_str(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        None => out.push(0),
        Some(s) => {
            let bytes = s.as_bytes();
            out.push(1);
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            out.extend_from_slice(bytes);
        }
    }
}

/// Computes the canonical signing payload for a cross-device `PushEventKind::Clear` frame.
pub fn clear_event_signing_bytes(box_id: &[u8; 16]) -> [u8; 28] {
    let mut out = [0u8; 28];
    out[..12].copy_from_slice(b"srx.clear.v1");
    out[12..].copy_from_slice(box_id);
    out
}

/// Encrypts and Ed25519-signs an [`EncryptedPushBox`] (`ChaCha20-Poly1305`).
#[allow(clippy::too_many_arguments)]
pub fn seal_push_box(
    box_id: [u8; 16],
    device_id: [u8; 16],
    sender_key: &SigningKey,
    aead_key: &[u8; 32],
    nonce: [u8; 12],
    expires_ns: i64,
    kind: PushEventKind,
    payload: &[u8],
) -> Result<EncryptedPushBox, RelayError> {
    let mut push_box = EncryptedPushBox {
        version: 1,
        box_id,
        device_id,
        sender_node_id: sender_key.verifying_key().to_bytes(),
        sender_ephemeral_x25519: [0u8; 32],
        nonce,
        expires_ns,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let mut in_out = Vec::with_capacity(1 + payload.len());
    in_out.push(kind as u8);
    in_out.extend_from_slice(payload);

    let unbound =
        UnboundKey::new(&CHACHA20_POLY1305, aead_key).map_err(|_| RelayError::ConfigInvalid {
            detail: "invalid AEAD key".to_owned(),
        })?;
    let key = LessSafeKey::new(unbound);
    let aad_bytes = push_box_aad(&push_box);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::from(&aad_bytes),
        &mut in_out,
    )
    .map_err(|_| RelayError::ConfigInvalid {
        detail: "AEAD seal failed".to_owned(),
    })?;

    push_box.ciphertext = in_out;
    let sig_input = push_box_signing_bytes(&push_box);
    push_box.ed25519_sig = sender_key.sign(&sig_input).to_bytes();

    let encoded = postcard::to_allocvec(&push_box).map_err(|e| RelayError::Io(e.to_string()))?;
    if encoded.len() > MAX_PUSH_BOX_BYTES {
        return Err(RelayError::PushBoxTooLarge {
            bytes: encoded.len(),
        });
    }
    Ok(push_box)
}

/// Verifies an [`EncryptedPushBox`] signature and encoded byte ceiling without decrypting.
pub fn verify_push_box_envelope(
    push_box: &EncryptedPushBox,
    now_ns: i64,
) -> Result<(), RelayError> {
    let encoded = postcard::to_allocvec(push_box).map_err(|e| RelayError::Io(e.to_string()))?;
    if encoded.len() > MAX_PUSH_BOX_BYTES {
        return Err(RelayError::PushBoxTooLarge {
            bytes: encoded.len(),
        });
    }
    if push_box.version != 1 || push_box.ciphertext.len() < 17 {
        return Err(RelayError::ChallengeFailed);
    }
    if push_box.expires_ns <= now_ns {
        return Err(RelayError::NonceReplayed);
    }
    let pk = VerifyingKey::from_bytes(&push_box.sender_node_id)
        .map_err(|_| RelayError::ChallengeFailed)?;
    let sig = Signature::from_bytes(&push_box.ed25519_sig);
    let msg = push_box_signing_bytes(push_box);
    pk.verify(&msg, &sig)
        .map_err(|_| RelayError::ChallengeFailed)
}

/// Single-encode SSE subscriber queue bounded by exact byte ceiling (`RLY-02`).
#[derive(Debug)]
struct SseSubscriber {
    queued_bytes: usize,
    queue: VecDeque<Arc<Vec<u8>>>,
    disconnected: bool,
}

/// Single-encode SSE fanout hub disconnecting slow consumers at exact byte caps (`RLY-02`).
#[derive(Debug)]
pub struct SseFanoutHub {
    max_subscriber_bytes: usize,
    subscribers: BTreeMap<u64, SseSubscriber>,
    next_id: u64,
    encode_count: u64,
}

impl SseFanoutHub {
    /// Creates a hub with per-subscriber byte cap `max_subscriber_bytes`.
    pub fn new(max_subscriber_bytes: usize) -> Self {
        Self {
            max_subscriber_bytes,
            subscribers: BTreeMap::new(),
            next_id: 1,
            encode_count: 0,
        }
    }

    /// Registers one SSE subscriber and returns its opaque ID.
    pub fn subscribe(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.subscribers.insert(
            id,
            SseSubscriber {
                queued_bytes: 0,
                queue: VecDeque::new(),
                disconnected: false,
            },
        );
        id
    }

    /// Encodes `payload` once into `Arc<Vec<u8>>` and pushes to all live subscribers.
    pub fn broadcast(&mut self, seq: u64, payload: &[u8]) -> Vec<u64> {
        let mut frame = Vec::with_capacity(payload.len() + 32);
        frame.extend_from_slice(format!("id: {seq}\n").as_bytes());
        for line in payload.split(|&b| b == b'\n') {
            let clean = line.strip_suffix(b"\r").unwrap_or(line);
            frame.extend_from_slice(b"data: ");
            frame.extend_from_slice(clean);
            frame.push(b'\n');
        }
        frame.push(b'\n');
        let shared = Arc::new(frame);
        let frame_len = shared.len();
        self.encode_count = self.encode_count.saturating_add(1);

        let mut evicted = Vec::new();
        for (id, sub) in &mut self.subscribers {
            if sub.disconnected {
                continue;
            }
            if sub.queued_bytes.saturating_add(frame_len) > self.max_subscriber_bytes {
                sub.queue.clear();
                sub.queued_bytes = 0;
                sub.disconnected = true;
                evicted.push(*id);
            } else {
                sub.queued_bytes += frame_len;
                sub.queue.push_back(Arc::clone(&shared));
            }
        }
        evicted
    }

    /// Drains the next encoded frame for subscriber `id`.
    pub fn poll(&mut self, id: u64) -> Result<Option<Arc<Vec<u8>>>, RelayError> {
        let Some(sub) = self.subscribers.get_mut(&id) else {
            return Err(RelayError::BackpressureExceeded);
        };
        if sub.disconnected {
            return Err(RelayError::BackpressureExceeded);
        }
        let item = sub.queue.pop_front();
        if let Some(frame) = &item {
            sub.queued_bytes = sub.queued_bytes.saturating_sub(frame.len());
        }
        Ok(item)
    }

    /// Returns total single-encode operations performed by this hub.
    pub fn encode_count(&self) -> u64 {
        self.encode_count
    }
}

struct RelayHubState {
    boxes: BTreeMap<[u8; 16], EncryptedPushBox>,
    box_risks: BTreeMap<[u8; 16], (ActionRisk, bool)>,
    device_queues: BTreeMap<[u8; 16], Vec<EncryptedPushBox>>,
    seen_reply_nonces: BTreeSet<[u8; 16]>,
    cleared_boxes: BTreeSet<[u8; 16]>,
    inline_replies: Vec<([u8; 16], Vec<u8>)>,
    fanout: SseFanoutHub,
    clear_seq: u64,
}

/// In-memory relay hub verifying Ed25519 signatures, replay nonces, clear fanout, and backpressure.
pub struct InMemoryRelayHub {
    state: Mutex<RelayHubState>,
    now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl InMemoryRelayHub {
    /// Creates a relay hub using the system clock and `max_subscriber_bytes` SSE cap.
    pub fn new(max_subscriber_bytes: usize) -> Self {
        Self::with_clock(max_subscriber_bytes, Arc::new(system_now_ns))
    }

    /// Creates a relay hub with an injectable clock for deterministic tests.
    pub fn with_clock(
        max_subscriber_bytes: usize,
        now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self {
            state: Mutex::new(RelayHubState {
                boxes: BTreeMap::new(),
                box_risks: BTreeMap::new(),
                device_queues: BTreeMap::new(),
                seen_reply_nonces: BTreeSet::new(),
                cleared_boxes: BTreeSet::new(),
                inline_replies: Vec::new(),
                fanout: SseFanoutHub::new(max_subscriber_bytes),
                clear_seq: 1,
            }),
            now_ns_fn,
        }
    }

    /// Records risk classification metadata for inline reply enforcement (`RLY-04`).
    pub async fn register_box_policy(
        &self,
        box_id: [u8; 16],
        risk: ActionRisk,
        is_non_reversible_approve: bool,
    ) {
        let mut guard = self.state.lock().await;
        guard
            .box_risks
            .insert(box_id, (risk, is_non_reversible_approve));
    }

    /// Subscribes a paired device to signed `Clear` fanout events (`RLY-03`).
    pub async fn subscribe_clears(&self) -> u64 {
        let mut guard = self.state.lock().await;
        guard.fanout.subscribe()
    }

    /// Polls the next encoded `Clear` fanout event for subscriber `id`.
    pub async fn poll_clear(&self, id: u64) -> Result<Option<Arc<Vec<u8>>>, RelayError> {
        let mut guard = self.state.lock().await;
        guard.fanout.poll(id)
    }

    /// Returns queued encrypted push boxes for `device_id`.
    pub async fn queued_for_device(&self, device_id: [u8; 16]) -> Vec<EncryptedPushBox> {
        let guard = self.state.lock().await;
        guard
            .device_queues
            .get(&device_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Returns `true` when `box_id` was dismissed by a signed `Clear` event.
    pub async fn is_cleared(&self, box_id: [u8; 16]) -> bool {
        let guard = self.state.lock().await;
        guard.cleared_boxes.contains(&box_id)
    }
}

#[async_trait]
impl RelayPushTransport for InMemoryRelayHub {
    async fn verify_ed25519_challenge(
        &self,
        challenge: &[u8; 32],
        peer_pubkey: &[u8; 32],
        sig: &[u8; 64],
    ) -> Result<(), RelayError> {
        let pk = VerifyingKey::from_bytes(peer_pubkey).map_err(|_| RelayError::ChallengeFailed)?;
        let signature = Signature::from_bytes(sig);
        pk.verify(challenge, &signature)
            .map_err(|_| RelayError::ChallengeFailed)
    }

    async fn enqueue_push_box(
        &self,
        device_id: [u8; 16],
        push_box: &EncryptedPushBox,
    ) -> Result<(), RelayError> {
        let now_ns = (self.now_ns_fn)();
        verify_push_box_envelope(push_box, now_ns)?;
        if push_box.device_id != device_id {
            return Err(RelayError::ChallengeFailed);
        }
        let mut guard = self.state.lock().await;
        if guard.cleared_boxes.contains(&push_box.box_id)
            || guard.boxes.contains_key(&push_box.box_id)
        {
            return Err(RelayError::NonceReplayed);
        }
        guard.boxes.insert(push_box.box_id, push_box.clone());
        guard
            .device_queues
            .entry(device_id)
            .or_default()
            .push(push_box.clone());
        Ok(())
    }

    async fn submit_inline_reply(
        &self,
        box_id: [u8; 16],
        nonce: [u8; 16],
        ciphertext: &[u8],
    ) -> Result<(), RelayError> {
        if ciphertext.len() > MAX_PUSH_BOX_BYTES {
            return Err(RelayError::PushBoxTooLarge {
                bytes: ciphertext.len(),
            });
        }
        let mut guard = self.state.lock().await;
        if guard.cleared_boxes.contains(&box_id) {
            return Err(RelayError::NonceReplayed);
        }
        let Some((risk, is_approve)) = guard.box_risks.get(&box_id).copied() else {
            return Err(RelayError::InlineApprovalForbidden);
        };
        if is_approve && risk >= ActionRisk::LocalStateWrite {
            return Err(RelayError::InlineApprovalForbidden);
        }
        if !guard.seen_reply_nonces.insert(nonce) {
            return Err(RelayError::NonceReplayed);
        }
        guard.inline_replies.push((box_id, ciphertext.to_vec()));
        Ok(())
    }

    async fn broadcast_clear(
        &self,
        box_id: [u8; 16],
        sender_sig: &[u8; 64],
    ) -> Result<(), RelayError> {
        let mut guard = self.state.lock().await;
        let sender_pk_bytes = guard
            .boxes
            .get(&box_id)
            .map(|b| b.sender_node_id)
            .ok_or(RelayError::ChallengeFailed)?;
        let pk =
            VerifyingKey::from_bytes(&sender_pk_bytes).map_err(|_| RelayError::ChallengeFailed)?;
        let sig = Signature::from_bytes(sender_sig);
        let msg = clear_event_signing_bytes(&box_id);
        pk.verify(&msg, &sig)
            .map_err(|_| RelayError::ChallengeFailed)?;

        guard.cleared_boxes.insert(box_id);
        for queue in guard.device_queues.values_mut() {
            queue.retain(|b| b.box_id != box_id);
        }
        let seq = guard.clear_seq;
        guard.clear_seq = seq.saturating_add(1);
        let mut payload = Vec::with_capacity(17);
        payload.push(PushEventKind::Clear as u8);
        payload.extend_from_slice(&box_id);
        let mut hex = String::with_capacity(payload.len() * 2);
        for b in payload {
            hex.push_str(&format!("{b:02x}"));
        }
        guard.fanout.broadcast(seq, hex.as_bytes());
        Ok(())
    }
}

/// Lazy host-side `srx-relay bridge` session keeping `rustls` outside `srxd`.
#[derive(Debug)]
pub struct BridgeSession {
    egress: EgressTier,
    used_nonces: BTreeSet<[u8; 32]>,
}

impl BridgeSession {
    /// Creates a bridge session bound to `egress`.
    pub fn new(egress: EgressTier) -> Self {
        Self {
            egress,
            used_nonces: BTreeSet::new(),
        }
    }

    /// Validates a single-use `PairingTicket` (`<= 120 s` TTL) and rejects airgap egress.
    pub fn accept_pairing_ticket(
        &mut self,
        ticket: &PairingTicket,
        now_ns: i64,
    ) -> Result<(), RelayError> {
        if self.egress == EgressTier::AirgapLocal {
            return Err(RelayError::AirgapBlocked);
        }
        if ticket.expires_ns <= now_ns
            || ticket.expires_ns.saturating_sub(now_ns) > MAX_PAIRING_TTL_NS
        {
            return Err(RelayError::NonceReplayed);
        }
        let pk = VerifyingKey::from_bytes(&ticket.host_node_id)
            .map_err(|_| RelayError::ChallengeFailed)?;
        let sig = Signature::from_bytes(&ticket.host_sig);
        let msg = pairing_ticket_signing_bytes(ticket);
        pk.verify(&msg, &sig)
            .map_err(|_| RelayError::ChallengeFailed)?;
        if !self.used_nonces.insert(ticket.nonce) {
            return Err(RelayError::NonceReplayed);
        }
        Ok(())
    }
}

fn system_now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}
