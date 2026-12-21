//! Fenced local [`ClusterEventBus`] rejecting wildcards and stale `fence_token`s (`TC-31`).

use crate::types::{BusEnvelope, ClusterEventBus, HoldReason};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Mutex;
use subtle::ConstantTimeEq;

/// Maximum deduplication keys retained in [`FencedEventBus`].
pub const MAX_SEEN_KEYS: usize = 16_384;
/// Maximum acknowledged `(topic, seq)` records retained in [`FencedEventBus`].
pub const MAX_ACKED_ENTRIES: usize = 16_384;

fn validate_topic(topic: &str) -> Result<(), HoldReason> {
    if topic.trim().is_empty()
        || topic.len() > 128
        || topic.chars().any(|c| c.is_control() || c.is_whitespace())
        || topic.contains('*')
        || topic.contains('>')
        || topic.contains('?')
        || topic.contains("..")
    {
        return Err(HoldReason::WildcardTopicRejected(topic.to_owned()));
    }
    Ok(())
}

struct BusState {
    next_seq: u64,
    active_fence: u64,
    seen_keys: BTreeMap<[u8; 16], u64>,
    acked: BTreeMap<(String, u64), u64>,
}

/// In-memory fenced event bus matching `specs/compute.md` §2.3 (zero `async-nats`).
pub struct FencedEventBus {
    state: Mutex<BusState>,
}

impl Default for FencedEventBus {
    fn default() -> Self {
        Self::new(1)
    }
}

impl FencedEventBus {
    pub fn new(initial_fence: u64) -> Self {
        Self {
            state: Mutex::new(BusState {
                next_seq: 1,
                active_fence: initial_fence,
                seen_keys: BTreeMap::new(),
                acked: BTreeMap::new(),
            }),
        }
    }

    /// Advances the active fencing epoch monotonically.
    pub fn advance_fence(&self, new_fence: u64) -> Result<(), HoldReason> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if new_fence < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: new_fence,
            });
        }
        guard.active_fence = new_fence;
        Ok(())
    }
}

impl ClusterEventBus for FencedEventBus {
    fn publish(&self, env: &BusEnvelope) -> Result<u64, HoldReason> {
        validate_topic(&env.topic)?;
        let actual_digest: [u8; 32] = Sha256::digest(&env.payload_bytes).into();
        if !bool::from(actual_digest.ct_eq(&env.payload_digest.0)) {
            return Err(HoldReason::InvalidJobSpec(
                "bus envelope payload_digest mismatch".to_owned(),
            ));
        }

        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if env.fence_token < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: env.fence_token,
            });
        }
        if let Some(&seq) = guard.seen_keys.get(&env.idempotency_key.0) {
            return Ok(seq);
        }
        if guard.seen_keys.len() >= MAX_SEEN_KEYS {
            return Err(HoldReason::TransportLost(
                "event bus capacity exceeded".to_owned(),
            ));
        }
        let seq = guard.next_seq;
        guard.next_seq = guard.next_seq.saturating_add(1);
        guard.seen_keys.insert(env.idempotency_key.0, seq);
        Ok(seq)
    }

    fn ack(&self, topic: &str, seq: u64, fence_token: u64) -> Result<(), HoldReason> {
        validate_topic(topic)?;
        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if fence_token < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: fence_token,
            });
        }
        let key = (topic.to_owned(), seq);
        if !guard.acked.contains_key(&key) && guard.acked.len() >= MAX_ACKED_ENTRIES {
            return Err(HoldReason::TransportLost(
                "event bus capacity exceeded".to_owned(),
            ));
        }
        guard.acked.insert(key, fence_token);
        Ok(())
    }
}
