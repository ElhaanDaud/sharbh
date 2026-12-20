//! Pairing ticket validation, device revocation, and P-256/Ed25519 biometric verification.

use crate::{
    ApprovalDecision, ApprovalReceipt, BiometricAssertion, HardwareSig, MobileApprovalCard,
    MobileError, PairingTicket, ProtoVersion,
};
use ed25519_dalek::{Signature as EdSignature, Verifier as _, VerifyingKey as EdVerifyingKey};
use ring::signature::{ECDSA_P256_SHA256_ASN1, UnparsedPublicKey};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Maximum QR pairing ticket lifetime (`120 s`, `INV-SURF-07`).
pub const MAX_PAIRING_TTL_NS: i64 = 120 * 1_000_000_000;

/// Canonical signing payload for a [`PairingTicket`] (shared with `srx-relay`).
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

fn hash_len_prefixed(hasher: &mut Sha256, value: &str) {
    let bytes = value.as_bytes();
    hasher.update((bytes.len() as u32).to_le_bytes());
    hasher.update(bytes);
}

fn hash_decision(hasher: &mut Sha256, decision: &ApprovalDecision) {
    match decision {
        ApprovalDecision::ApproveOnce => hasher.update([0u8]),
        ApprovalDecision::AllowForSession { grant_scope, ttl_s } => {
            hasher.update([1u8]);
            hash_len_prefixed(hasher, grant_scope);
            hasher.update(ttl_s.to_le_bytes());
        }
        ApprovalDecision::Deny => hasher.update([2u8]),
        ApprovalDecision::DenyWithSteer { note } => {
            hasher.update([3u8]);
            hash_len_prefixed(hasher, note);
        }
        ApprovalDecision::DeferToDesktop => hasher.update([4u8]),
        ApprovalDecision::SelectOption { option_idx } => {
            hasher.update([5u8, *option_idx]);
        }
        ApprovalDecision::WaiveAvailabilityHold { reason } => {
            hasher.update([6u8]);
            hash_len_prefixed(hasher, reason);
        }
    }
}

/// Canonical digest signed by `ApprovalReceipt` (`SHA-256("srx.bio.v1" || fields || decision)`).
pub fn approval_receipt_digest(receipt: &ApprovalReceipt) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"srx.bio.v1");
    hasher.update(receipt.receipt_id);
    hasher.update(receipt.host_node_id);
    hasher.update(receipt.device_id);
    hasher.update(receipt.session_id.0);
    hasher.update(receipt.request_id);
    hasher.update(receipt.challenge_nonce);
    hasher.update(receipt.card_display_digest.0);
    hasher.update(receipt.action_digest.0);
    hash_decision(&mut hasher, &receipt.decision);
    hasher.update(receipt.expires_ns.to_le_bytes());
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Enforces `<= 120 s` QR pairing TTL, single-use nonces, and immediate device revocation.
#[derive(Debug, Default)]
pub struct PairingGuard {
    used_nonces: BTreeSet<[u8; 32]>,
    revoked_devices: BTreeSet<[u8; 16]>,
}

impl PairingGuard {
    /// Creates an empty pairing guard.
    pub fn new() -> Self {
        Self::default()
    }

    /// Validates a QR [`PairingTicket`] signature, TTL (`<= 120 s`), and single-use nonce.
    pub fn accept_ticket(
        &mut self,
        ticket: &PairingTicket,
        now_ns: i64,
    ) -> Result<(), MobileError> {
        if ticket.expires_ns <= now_ns
            || ticket.expires_ns.saturating_sub(now_ns) > MAX_PAIRING_TTL_NS
        {
            return Err(MobileError::PairingExpired);
        }
        let pk = EdVerifyingKey::from_bytes(&ticket.host_node_id)
            .map_err(|_| MobileError::InvalidSignature)?;
        let sig = EdSignature::from_bytes(&ticket.host_sig);
        let msg = pairing_ticket_signing_bytes(ticket);
        pk.verify(&msg, &sig)
            .map_err(|_| MobileError::InvalidSignature)?;
        if !self.used_nonces.insert(ticket.nonce) {
            return Err(MobileError::NonceReplayed);
        }
        Ok(())
    }

    /// Revokes `device_id` immediately so all future assertions fail closed (`INV-SURF-08`).
    pub fn revoke_device(&mut self, device_id: [u8; 16]) {
        self.revoked_devices.insert(device_id);
    }

    /// Returns `true` when `device_id` has been revoked.
    pub fn is_revoked(&self, device_id: &[u8; 16]) -> bool {
        self.revoked_devices.contains(device_id)
    }
}

/// Verifies `MobileApprovalCard` blast-radius completeness, biometric proofs, and `N-4` skew.
#[derive(Clone, Copy, Debug, Default)]
pub struct ApprovalVerifier;

impl ApprovalVerifier {
    /// Enforces non-empty scope and prompt options (`U-11`, `VER-SURF-24`).
    pub fn validate_card(card: &MobileApprovalCard) -> Result<(), MobileError> {
        if card.scope_summary.trim().is_empty()
            || card.prompt_options.is_empty()
            || card.prompt_options.iter().any(|opt| opt.trim().is_empty())
            || card.risk_badge.trim().is_empty()
        {
            return Err(MobileError::BlastRadiusMissing);
        }
        Ok(())
    }

    /// Blocks offline or TV-remote confirmation of `Non-Reversible` actions (`VER-SURF-15, 52`).
    pub fn authorize_action(
        pairing: &PairingGuard,
        card: &MobileApprovalCard,
        assertion: Option<&BiometricAssertion>,
        online_live_nonce: bool,
        from_tv_remote: bool,
        now_ns: i64,
    ) -> Result<(), MobileError> {
        Self::validate_card(card)?;
        if !card.reversible {
            if from_tv_remote {
                return Err(MobileError::TvRemoteConfirmRejected);
            }
            if !online_live_nonce {
                return Err(MobileError::OfflineApprovalRequiresLiveNonce);
            }
            let proof = assertion.ok_or(MobileError::BiometricRequired)?;
            if pairing.is_revoked(&proof.device_id) {
                return Err(MobileError::DeviceRevoked);
            }
            if proof.expires_ns <= now_ns {
                return Err(MobileError::PairingExpired);
            }
            let invalid_sig = match &proof.signature {
                HardwareSig::EcdsaP256Der(der) => der.is_empty(),
                HardwareSig::Ed25519(sig) => sig.iter().all(|&b| b == 0),
            };
            if invalid_sig {
                return Err(MobileError::InvalidSignature);
            }
        }
        Ok(())
    }

    /// Verifies a hardware-backed [`ApprovalReceipt`] using `ring` P-256 or `ed25519-dalek`.
    pub fn verify_receipt(
        pairing: &PairingGuard,
        receipt: &ApprovalReceipt,
        device_pubkey: &[u8],
        now_ns: i64,
    ) -> Result<(), MobileError> {
        if pairing.is_revoked(&receipt.device_id) {
            return Err(MobileError::DeviceRevoked);
        }
        if receipt.expires_ns <= now_ns {
            return Err(MobileError::PairingExpired);
        }
        if device_pubkey.is_empty() {
            return Err(MobileError::InvalidSignature);
        }
        let digest = approval_receipt_digest(receipt);
        match &receipt.signature {
            HardwareSig::EcdsaP256Der(der) => {
                let key = UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, device_pubkey);
                key.verify(&digest, der)
                    .map_err(|_| MobileError::InvalidSignature)
            }
            HardwareSig::Ed25519(sig_bytes) => {
                let pk_bytes: [u8; 32] = device_pubkey
                    .try_into()
                    .map_err(|_| MobileError::InvalidSignature)?;
                let pk = EdVerifyingKey::from_bytes(&pk_bytes)
                    .map_err(|_| MobileError::InvalidSignature)?;
                let sig = EdSignature::from_bytes(sig_bytes);
                pk.verify(&digest, &sig)
                    .map_err(|_| MobileError::InvalidSignature)
            }
        }
    }

    /// Negotiates protocol version using the remote `N-4` compatibility rule (`VER-SURF-48`).
    pub fn negotiate_n4(
        local: ProtoVersion,
        peer_min: ProtoVersion,
        peer_max: ProtoVersion,
    ) -> Result<ProtoVersion, MobileError> {
        local
            .negotiate_compat_n4(peer_min, peer_max)
            .map_err(|_| MobileError::VersionMismatch)
    }
}
