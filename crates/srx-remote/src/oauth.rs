//! Loopback-only `host-oauth` PKCE `S256` broker (`FF-118`).
//! Keeps all OAuth state handling outside `srx-store` with zero HTTP deps in storage.

use crate::{RemoteError, base64url_encode_no_pad, sha256_bytes, validate_short_id};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::net::SocketAddr;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

/// Configuration for the loopback `host-oauth` PKCE `S256` broker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostOAuthBrokerConfig {
    pub bind_addr: SocketAddr,
    pub state_ttl_secs: i64,
    pub max_pending_states: usize,
}

impl HostOAuthBrokerConfig {
    /// Rejects non-loopback binds, port `0`, and zero TTL/capacity settings.
    pub fn validate(&self) -> Result<(), RemoteError> {
        if !self.bind_addr.ip().is_loopback() {
            return Err(RemoteError::LoopbackRequired(self.bind_addr.to_string()));
        }
        if self.bind_addr.port() == 0 {
            return Err(RemoteError::LoopbackRequired(
                "loopback bind port must be >= 1".to_owned(),
            ));
        }
        if self.state_ttl_secs <= 0 || self.max_pending_states == 0 {
            return Err(RemoteError::InvalidInput(
                "state_ttl_secs and max_pending_states must be >= 1".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Computes the RFC 7636 PKCE `S256` challenge (`BASE64URL-NO-PAD(SHA256(verifier))`).
pub fn compute_pkce_s256_challenge(code_verifier: &str) -> Result<String, RemoteError> {
    let verifier = Zeroizing::new(code_verifier.as_bytes().to_vec());
    if !(43..=128).contains(&verifier.len()) {
        return Err(RemoteError::InvalidInput(
            "PKCE code_verifier length must be 43..=128 bytes".to_owned(),
        ));
    }
    let valid_chars = verifier
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'));
    if !valid_chars {
        return Err(RemoteError::InvalidInput(
            "PKCE code_verifier contains non-RFC-7636 characters".to_owned(),
        ));
    }
    let digest = sha256_bytes(&verifier);
    Ok(base64url_encode_no_pad(&digest))
}

/// Pending PKCE session ticket issued by [`HostOAuthBroker::begin_session`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkceSessionTicket {
    pub state: String,
    pub provider_host: String,
    pub expires_secs: i64,
}

#[derive(Debug, Clone)]
struct PendingPkce {
    code_challenge: String,
    provider_host: String,
    expires_secs: i64,
}

/// Stateful loopback PKCE `S256` verifier enforcing single-use state and replay bounds.
#[derive(Debug)]
pub struct HostOAuthBroker {
    cfg: HostOAuthBrokerConfig,
    pending: BTreeMap<String, PendingPkce>,
    consumed_order: VecDeque<String>,
    consumed_set: HashSet<String>,
}

impl HostOAuthBroker {
    pub fn new(cfg: HostOAuthBrokerConfig) -> Result<Self, RemoteError> {
        cfg.validate()?;
        Ok(Self {
            cfg,
            pending: BTreeMap::new(),
            consumed_order: VecDeque::new(),
            consumed_set: HashSet::new(),
        })
    }

    /// Registers a new pending PKCE `S256` OAuth session.
    pub fn begin_session(
        &mut self,
        state: &str,
        code_challenge: &str,
        provider_host: &str,
        now_secs: i64,
    ) -> Result<PkceSessionTicket, RemoteError> {
        validate_short_id("state", state, 128)?;
        validate_short_id("code_challenge", code_challenge, 128)?;
        validate_short_id("provider_host", provider_host, 253)?;
        if self.consumed_set.contains(state) || self.pending.contains_key(state) {
            return Err(RemoteError::NonceReplayed);
        }
        if self.pending.len() >= self.cfg.max_pending_states {
            return Err(RemoteError::InvalidInput(
                "max pending PKCE sessions reached".to_owned(),
            ));
        }
        let expires_secs = now_secs
            .checked_add(self.cfg.state_ttl_secs)
            .ok_or_else(|| RemoteError::InvalidInput("expiry overflow".to_owned()))?;
        self.pending.insert(
            state.to_owned(),
            PendingPkce {
                code_challenge: code_challenge.to_owned(),
                provider_host: provider_host.to_owned(),
                expires_secs,
            },
        );
        Ok(PkceSessionTicket {
            state: state.to_owned(),
            provider_host: provider_host.to_owned(),
            expires_secs,
        })
    }

    /// Completes a PKCE exchange, checking expiry, single-use state, and constant-time `S256`.
    pub fn complete_exchange(
        &mut self,
        state: &str,
        code_verifier: &str,
        now_secs: i64,
    ) -> Result<String, RemoteError> {
        if self.consumed_set.contains(state) {
            return Err(RemoteError::NonceReplayed);
        }
        let entry = self
            .pending
            .remove(state)
            .ok_or(RemoteError::InvalidInput("unknown OAuth state".to_owned()))?;
        // Record state consumed regardless of outcome to prevent brute-force replay.
        if self.consumed_order.len() >= self.cfg.max_pending_states.saturating_mul(4)
            && let Some(old) = self.consumed_order.pop_front()
        {
            self.consumed_set.remove(&old);
        }
        self.consumed_set.insert(state.to_owned());
        self.consumed_order.push_back(state.to_owned());

        if now_secs > entry.expires_secs {
            return Err(RemoteError::StateExpired);
        }
        let computed = compute_pkce_s256_challenge(code_verifier)?;
        if computed.len() != entry.code_challenge.len()
            || !bool::from(computed.as_bytes().ct_eq(entry.code_challenge.as_bytes()))
        {
            return Err(RemoteError::PkceMismatch);
        }
        Ok(entry.provider_host)
    }
}
