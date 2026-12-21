//! Companion helpers: push-box decrypt, speculative echo, offline drafts, TV focus, and stylus.

use crate::{
    DpadDirection, EncryptedPushBox, MAX_PUSH_BOX_BYTES, MobileError, PushEventKind, StylusStroke,
    TvSafeArea,
};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::IdempotencyKey;
use std::collections::{BTreeSet, VecDeque};
use zeroize::Zeroize;

/// Hard upper bound for queued offline drafts per session.
pub const MAX_OFFLINE_DRAFTS: usize = 1_024;
/// Maximum seen push-box IDs retained for replay defense inside [`PushBoxDecryptor`].
pub const MAX_SEEN_PUSH_BOXES: usize = 4_096;
/// Maximum retained confirmed terminal echo bytes inside [`PredictiveTerminalState`].
pub const MAX_PREDICTIVE_CONFIRMED_BYTES: usize = 64 * 1024;
/// Maximum buffered speculative terminal echo bytes inside [`PredictiveTerminalState`].
pub const MAX_PREDICTIVE_SPECULATIVE_BYTES: usize = 4 * 1024;
/// Maximum queued stylus strokes inside [`StylusQueue`].
pub const MAX_STYLUS_STROKES: usize = 4_096;
/// Maximum sample points accepted in one [`StylusStroke`].
pub const MAX_STYLUS_POINTS_PER_STROKE: usize = 4_096;

/// Decrypts `<= 2,600 B` E2E push boxes and tracks signed `Clear` dismissals (`VER-SURF-56`).
#[derive(Debug, Default)]
pub struct PushBoxDecryptor {
    dismissed_boxes: BTreeSet<[u8; 16]>,
    seen_boxes: BTreeSet<[u8; 16]>,
    seen_order: VecDeque<[u8; 16]>,
}

impl PushBoxDecryptor {
    /// Creates a push-box decryptor.
    pub fn new() -> Self {
        Self::default()
    }

    fn record_seen(&mut self, box_id: [u8; 16]) {
        if self.seen_boxes.contains(&box_id) {
            return;
        }
        if self.seen_boxes.len() >= MAX_SEEN_PUSH_BOXES
            && let Some(oldest) = self.seen_order.pop_front()
        {
            self.seen_boxes.remove(&oldest);
        }
        self.seen_boxes.insert(box_id);
        self.seen_order.push_back(box_id);
    }

    /// Verifies sender/device binding, TTL, replay uniqueness, and signature before decrypting.
    pub fn decrypt_verified(
        &mut self,
        push_box: &EncryptedPushBox,
        aead_key: &[u8; 32],
        expected_sender_node_id: &[u8; 32],
        expected_device_id: [u8; 16],
        now_ns: i64,
    ) -> Result<(PushEventKind, Vec<u8>), MobileError> {
        if &push_box.sender_node_id != expected_sender_node_id
            || push_box.device_id != expected_device_id
        {
            return Err(MobileError::InvalidSignature);
        }
        if push_box.expires_ns <= now_ns {
            return Err(MobileError::PairingExpired);
        }
        if self.seen_boxes.contains(&push_box.box_id) {
            return Err(MobileError::NonceReplayed);
        }
        let out = self.decrypt(push_box, aead_key)?;
        self.record_seen(push_box.box_id);
        Ok(out)
    }

    /// Verifies signature and decrypts one [`EncryptedPushBox`] (`ChaCha20-Poly1305`).
    pub fn decrypt(
        &mut self,
        push_box: &EncryptedPushBox,
        aead_key: &[u8; 32],
    ) -> Result<(PushEventKind, Vec<u8>), MobileError> {
        if push_box.version != 1 {
            return Err(MobileError::InvalidSignature);
        }
        if self.dismissed_boxes.contains(&push_box.box_id) {
            return Err(MobileError::NonceReplayed);
        }
        let encoded =
            postcard::to_allocvec(push_box).map_err(|e| MobileError::Codec(e.to_string()))?;
        if encoded.len() > MAX_PUSH_BOX_BYTES {
            return Err(MobileError::PushBoxTooLarge {
                bytes: encoded.len(),
            });
        }

        let mut aad = Vec::with_capacity(1 + 16 + 32 + 16 + 8);
        aad.push(push_box.version);
        aad.extend_from_slice(&push_box.box_id);
        aad.extend_from_slice(&push_box.sender_node_id);
        aad.extend_from_slice(&push_box.device_id);
        aad.extend_from_slice(&push_box.expires_ns.to_le_bytes());

        let mut signed = aad.clone();
        signed.extend_from_slice(&push_box.ciphertext);

        let pk = VerifyingKey::from_bytes(&push_box.sender_node_id)
            .map_err(|_| MobileError::InvalidSignature)?;
        let sig = Signature::from_bytes(&push_box.ed25519_sig);
        pk.verify(&signed, &sig)
            .map_err(|_| MobileError::InvalidSignature)?;

        let unbound = UnboundKey::new(&CHACHA20_POLY1305, aead_key)
            .map_err(|_| MobileError::InvalidSignature)?;
        let key = LessSafeKey::new(unbound);
        let mut buf = push_box.ciphertext.clone();
        let plain = match key.open_in_place(
            Nonce::assume_unique_for_key(push_box.nonce),
            Aad::from(&aad),
            &mut buf,
        ) {
            Ok(p) => p,
            Err(_) => {
                buf.zeroize();
                return Err(MobileError::InvalidSignature);
            }
        };

        let result = (|| -> Result<(PushEventKind, Vec<u8>), MobileError> {
            let Some((&kind_byte, payload)) = plain.split_first() else {
                return Err(MobileError::Codec("empty push box plaintext".to_owned()));
            };
            let kind = match kind_byte {
                1 => PushEventKind::Permission,
                2 => PushEventKind::Form,
                3 => PushEventKind::Turn,
                4 => PushEventKind::Plugin,
                5 => PushEventKind::Clear,
                _ => return Err(MobileError::Codec("unknown PushEventKind".to_owned())),
            };
            Ok((kind, payload.to_vec()))
        })();
        buf.zeroize();
        let (kind, out_payload) = result?;
        if kind == PushEventKind::Clear {
            self.dismissed_boxes.insert(push_box.box_id);
        }
        Ok((kind, out_payload))
    }

    /// Returns `true` when `box_id` was dismissed by a signed `Clear` event.
    pub fn is_dismissed(&self, box_id: &[u8; 16]) -> bool {
        self.dismissed_boxes.contains(box_id)
    }
}

/// Predictive terminal echo buffer with sticky modifier latches (`VER-SURF-56`).
#[derive(Clone, Debug, Default)]
pub struct PredictiveTerminalState {
    pub confirmed: String,
    pub speculative: String,
    pub ctrl_latched: bool,
    pub alt_latched: bool,
    pub meta_latched: bool,
}

impl PredictiveTerminalState {
    /// Appends local speculative echo bytes up to [`MAX_PREDICTIVE_SPECULATIVE_BYTES`].
    pub fn push_speculative(&mut self, text: &str) {
        let remaining = MAX_PREDICTIVE_SPECULATIVE_BYTES.saturating_sub(self.speculative.len());
        if remaining == 0 {
            return;
        }
        let mut end = remaining.min(text.len());
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        self.speculative.push_str(&text[..end]);
    }

    /// Reconciles daemon echo bytes, reverting speculative text on mismatch and bounding history.
    pub fn reconcile_daemon_echo(&mut self, daemon_text: &str) -> bool {
        let matched = self.speculative == daemon_text;
        self.confirmed.push_str(daemon_text);
        if self.confirmed.len() > MAX_PREDICTIVE_CONFIRMED_BYTES {
            let mut cut = self.confirmed.len() - MAX_PREDICTIVE_CONFIRMED_BYTES;
            while cut < self.confirmed.len() && !self.confirmed.is_char_boundary(cut) {
                cut += 1;
            }
            self.confirmed.drain(..cut);
        }
        self.speculative.clear();
        matched
    }

    /// Consumes active sticky modifier latches after emitting one chord.
    pub fn consume_latches(&mut self) -> (bool, bool, bool) {
        let out = (self.ctrl_latched, self.alt_latched, self.meta_latched);
        self.ctrl_latched = false;
        self.alt_latched = false;
        self.meta_latched = false;
        out
    }
}

/// One queued offline outbound draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfflineDraft {
    pub idempotency_key: IdempotencyKey,
    pub body: String,
    pub requires_approval: bool,
}

/// Idempotent FIFO offline draft queue with secret scanning (`VER-SURF-56`).
#[derive(Debug, Default)]
pub struct OfflineDraftQueue {
    queue: VecDeque<OfflineDraft>,
    seen_keys: BTreeSet<[u8; 16]>,
    replayed_keys: BTreeSet<[u8; 16]>,
    secrets: LinearSecretMatcher,
}

impl OfflineDraftQueue {
    /// Creates an empty draft queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues one draft after scanning for secrets (`K-INV-12`) and deduplicating by key.
    pub fn enqueue(
        &mut self,
        idempotency_key: IdempotencyKey,
        body: impl Into<String>,
        requires_approval: bool,
    ) -> Result<usize, MobileError> {
        let body = body.into();
        if matches!(
            self.secrets.scan(body.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) {
            return Err(MobileError::SecretBlocked);
        }
        if !self.seen_keys.contains(&idempotency_key.0) && self.queue.len() >= MAX_OFFLINE_DRAFTS {
            return Err(MobileError::Codec("offline draft queue full".to_owned()));
        }
        if !self.seen_keys.insert(idempotency_key.0) {
            return Ok(self.queue.len());
        }
        self.queue.push_back(OfflineDraft {
            idempotency_key,
            body,
            requires_approval,
        });
        Ok(self.queue.len())
    }

    /// Replays pending drafts exactly once in FIFO order without auto-approving mutations.
    pub fn replay_once(&mut self) -> Vec<OfflineDraft> {
        let mut out = Vec::new();
        while let Some(draft) = self.queue.pop_front() {
            if self.replayed_keys.insert(draft.idempotency_key.0) {
                out.push(draft);
            }
        }
        out
    }

    /// Clears queued draft text on memory pressure or suspension.
    pub fn clear(&mut self) {
        for draft in &mut self.queue {
            draft.body.zeroize();
        }
        self.queue.clear();
    }
}

/// Tablet offline stylus stroke queue deduplicated by `stroke_id` (`VER-SURF-14`).
#[derive(Debug, Default)]
pub struct StylusQueue {
    strokes: Vec<StylusStroke>,
    seen_ids: BTreeSet<u64>,
}

impl StylusQueue {
    /// Creates an empty stylus stroke queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Buffers one stroke losslessly without duplicating `stroke_id` or exceeding [`MAX_STYLUS_STROKES`].
    pub fn push(&mut self, stroke: StylusStroke) -> bool {
        if self.strokes.len() >= MAX_STYLUS_STROKES {
            return false;
        }
        if !self.seen_ids.insert(stroke.stroke_id) {
            return false;
        }
        self.strokes.push(stroke);
        true
    }

    /// Validates stroke metadata, point bounds, finite coordinates, and queue cap before buffering.
    pub fn push_validated(&mut self, stroke: StylusStroke) -> Result<bool, MobileError> {
        if stroke.doc_ref.trim().is_empty() || stroke.doc_ref.chars().any(char::is_control) {
            return Err(MobileError::Codec(
                "stylus doc_ref must be non-empty and free of control characters".to_owned(),
            ));
        }
        if stroke.points.len() > MAX_STYLUS_POINTS_PER_STROKE {
            return Err(MobileError::Codec(format!(
                "stylus stroke point count {} exceeds {MAX_STYLUS_POINTS_PER_STROKE}",
                stroke.points.len()
            )));
        }
        for pt in &stroke.points {
            if !pt.x_px.is_finite()
                || !pt.y_px.is_finite()
                || !pt.pressure.is_finite()
                || !pt.tilt_x_deg.is_finite()
                || !pt.tilt_y_deg.is_finite()
            {
                return Err(MobileError::Codec(
                    "stylus point contains non-finite coordinate".to_owned(),
                ));
            }
        }
        if self.strokes.len() >= MAX_STYLUS_STROKES {
            return Err(MobileError::Codec("stylus queue full".to_owned()));
        }
        Ok(self.push(stroke))
    }

    /// Drains all buffered strokes for handoff sync.
    pub fn drain(&mut self) -> Vec<StylusStroke> {
        std::mem::take(&mut self.strokes)
    }
}

/// TV wallboard D-pad focus and overscan safe-area controller (`VER-SURF-15`).
#[derive(Clone, Debug)]
pub struct TvFocusController {
    pub safe_area: TvSafeArea,
    pub cols: u8,
    pub rows: u8,
    pub focus_col: u8,
    pub focus_row: u8,
}

impl TvFocusController {
    /// Creates a TV controller enforcing at least `5%` overscan margin (`INV-SURF-11`).
    pub fn new(mut safe_area: TvSafeArea, cols: u8, rows: u8) -> Self {
        safe_area.overscan_margin_pct = safe_area.overscan_margin_pct.max(5);
        Self {
            safe_area,
            cols: cols.max(1),
            rows: rows.max(1),
            focus_col: 0,
            focus_row: 0,
        }
    }

    /// Steps focus using D-pad navigation, clamping cleanly inside grid bounds.
    pub fn step(&mut self, dir: DpadDirection) -> Result<u64, MobileError> {
        match dir {
            DpadDirection::Left => self.focus_col = self.focus_col.saturating_sub(1),
            DpadDirection::Right => {
                self.focus_col = self
                    .focus_col
                    .saturating_add(1)
                    .min(self.cols.saturating_sub(1));
            }
            DpadDirection::Up => self.focus_row = self.focus_row.saturating_sub(1),
            DpadDirection::Down => {
                self.focus_row = self
                    .focus_row
                    .saturating_add(1)
                    .min(self.rows.saturating_sub(1));
            }
            DpadDirection::Select | DpadDirection::Back => {}
        }
        Ok(u64::from(self.focus_row) * u64::from(self.cols) + u64::from(self.focus_col))
    }

    /// Rejects every destructive mutation initiated from a TV remote (`INV-SURF-10`).
    pub fn confirm_mutation(&self, reversible: bool) -> Result<(), MobileError> {
        if !reversible {
            return Err(MobileError::TvRemoteConfirmRejected);
        }
        Ok(())
    }
}
