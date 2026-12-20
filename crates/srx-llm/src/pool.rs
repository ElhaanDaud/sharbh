//! Sticky-cache credential pool with single-flight OAuth refresh (`V-LLM-01..04`).

use crate::{
    AccountHandle, BlobDigest, CredentialPool, LlmError, QuarantineState, RotationStrategy,
};
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

/// Maximum retry attempts for HTTP `429` or `529` responses.
pub const MAX_RETRY_ATTEMPTS: u8 = 5;
/// Maximum cumulative retry wall-clock duration in milliseconds.
pub const MAX_RETRY_WALL_MS: u64 = 120_000;
/// Consecutive transient faults before an account enters quarantine.
pub const MAX_CONSECUTIVE_FAULTS: u8 = 3;

/// Callback invoked once per expired account refresh cycle.
#[async_trait]
pub trait TokenRefresher: Send + Sync + 'static {
    async fn refresh(&self, account: &AccountHandle) -> Result<(), LlmError>;
}

struct AccountSlot {
    handle: AccountHandle,
    weight: u32,
    active_requests: u32,
    state: QuarantineState,
    consecutive_faults: u8,
    retry_wall_ms: u64,
    refresh_epoch: u64,
    refresh_lock: Arc<Mutex<()>>,
}

struct PoolInner {
    providers: BTreeMap<String, Vec<AccountSlot>>,
    sticky_pins: BTreeMap<(String, BlobDigest), AccountHandle>,
    rr_cursor: usize,
}

/// Pure-Rust credential pool with single-flight refresh and status taxonomy.
pub struct StickyCredentialPool {
    inner: Mutex<PoolInner>,
    refresher: Arc<dyn TokenRefresher>,
    now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
    total_refreshes: AtomicU64,
}

impl StickyCredentialPool {
    /// Creates an empty pool with the given [`TokenRefresher`].
    pub fn new(refresher: Arc<dyn TokenRefresher>) -> Self {
        Self::with_clock(refresher, Arc::new(system_now_ns))
    }

    /// Creates an empty pool with an injectable clock for deterministic tests.
    pub fn with_clock(
        refresher: Arc<dyn TokenRefresher>,
        now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self {
            inner: Mutex::new(PoolInner {
                providers: BTreeMap::new(),
                sticky_pins: BTreeMap::new(),
                rr_cursor: 0,
            }),
            refresher,
            now_ns_fn,
            total_refreshes: AtomicU64::new(0),
        }
    }

    /// Registers one opaque account handle under `provider`.
    pub async fn add_account(&self, provider: &str, handle: AccountHandle, weight: u32) {
        let mut inner = self.inner.lock().await;
        inner
            .providers
            .entry(provider.to_owned())
            .or_default()
            .push(AccountSlot {
                handle,
                weight: weight.max(1),
                active_requests: 0,
                state: QuarantineState::Active,
                consecutive_faults: 0,
                retry_wall_ms: 0,
                refresh_epoch: 0,
                refresh_lock: Arc::new(Mutex::new(())),
            });
    }

    /// Resets a quarantined account back to [`QuarantineState::Active`].
    pub async fn reset_account(&self, handle: &AccountHandle) -> bool {
        let mut inner = self.inner.lock().await;
        for slots in inner.providers.values_mut() {
            if let Some(slot) = slots.iter_mut().find(|s| &s.handle == handle) {
                slot.state = QuarantineState::Active;
                slot.consecutive_faults = 0;
                slot.retry_wall_ms = 0;
                return true;
            }
        }
        false
    }

    /// Returns the total count of completed single-flight refresh calls.
    pub fn refresh_count(&self) -> u64 {
        self.total_refreshes.load(Ordering::SeqCst)
    }

    /// Returns the current [`QuarantineState`] of `handle`, if registered.
    pub async fn state_of(&self, handle: &AccountHandle) -> Option<QuarantineState> {
        let inner = self.inner.lock().await;
        for slots in inner.providers.values() {
            if let Some(slot) = slots.iter().find(|s| &s.handle == handle) {
                return Some(slot.state);
            }
        }
        None
    }

    fn is_selectable(slot: &mut AccountSlot, now_ns: i64) -> bool {
        match slot.state {
            QuarantineState::Active => true,
            QuarantineState::Cooldown { until_ns, .. } => {
                if now_ns >= until_ns {
                    slot.state = QuarantineState::Active;
                    true
                } else {
                    false
                }
            }
            QuarantineState::AuthExpired { .. } | QuarantineState::Quarantined { .. } => false,
        }
    }

    fn deterministic_jitter_ms(account: &AccountHandle, attempt: u8) -> u64 {
        let mut acc: u64 = 17;
        for b in account.0.as_bytes() {
            acc = acc.wrapping_mul(31).wrapping_add(u64::from(*b));
        }
        acc.wrapping_add(u64::from(attempt)) % 250
    }
}

#[async_trait]
impl CredentialPool for StickyCredentialPool {
    async fn select(
        &self,
        provider: &str,
        strategy: RotationStrategy,
        prefix_hash: BlobDigest,
    ) -> Result<AccountHandle, LlmError> {
        let now_ns = (self.now_ns_fn)();
        let mut inner = self.inner.lock().await;

        let pinned = if strategy == RotationStrategy::StickyCache {
            inner
                .sticky_pins
                .get(&(provider.to_owned(), prefix_hash))
                .cloned()
        } else {
            None
        };

        let rr = inner.rr_cursor;
        let slots = inner
            .providers
            .get_mut(provider)
            .ok_or_else(|| LlmError::PoolExhausted {
                provider: provider.to_owned(),
            })?;

        if let Some(pin) = pinned
            && let Some(slot) = slots.iter_mut().find(|s| s.handle == pin)
            && Self::is_selectable(slot, now_ns)
        {
            return Ok(slot.handle.clone());
        }

        let healthy_indices: Vec<usize> = slots
            .iter_mut()
            .enumerate()
            .filter_map(|(idx, slot)| Self::is_selectable(slot, now_ns).then_some(idx))
            .collect();

        if healthy_indices.is_empty() {
            return Err(LlmError::PoolExhausted {
                provider: provider.to_owned(),
            });
        }

        let chosen_idx = match strategy {
            RotationStrategy::StickyCache | RotationStrategy::FillFirst => healthy_indices[0],
            RotationStrategy::LeastLoaded => healthy_indices
                .iter()
                .copied()
                .min_by_key(|idx| slots[*idx].active_requests)
                .unwrap_or(healthy_indices[0]),
            RotationStrategy::WeightedTier => {
                let total_weight: usize = healthy_indices
                    .iter()
                    .fold(0usize, |acc, idx| {
                        acc.saturating_add(slots[*idx].weight as usize)
                    });
                let target = rr % total_weight.max(1);
                let mut cursor = 0usize;
                let mut picked = healthy_indices[0];
                for idx in healthy_indices {
                    cursor = cursor.saturating_add(slots[idx].weight as usize);
                    if target < cursor {
                        picked = idx;
                        break;
                    }
                }
                picked
            }
        };

        let chosen = slots[chosen_idx].handle.clone();
        if strategy == RotationStrategy::WeightedTier {
            inner.rr_cursor = rr.wrapping_add(1);
        }
        if strategy == RotationStrategy::StickyCache {
            inner
                .sticky_pins
                .insert((provider.to_owned(), prefix_hash), chosen.clone());
        }
        Ok(chosen)
    }

    async fn report_status(
        &self,
        account: &AccountHandle,
        http_status: u16,
        retry_after_ms: Option<u64>,
    ) -> QuarantineState {
        let now_ns = (self.now_ns_fn)();
        let mut inner = self.inner.lock().await;
        for slots in inner.providers.values_mut() {
            let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) else {
                continue;
            };
            match http_status {
                200..=299 => {
                    slot.state = QuarantineState::Active;
                    slot.consecutive_faults = 0;
                    slot.retry_wall_ms = 0;
                }
                402 => {
                    // Billing caps move directly to Quarantined without 429 retries (V-LLM-03).
                    slot.state = QuarantineState::Quarantined { reason_code: 402 };
                }
                401 => {
                    slot.state = QuarantineState::AuthExpired {
                        refresh_in_flight: false,
                    };
                }
                403 => {
                    slot.state = QuarantineState::Quarantined { reason_code: 403 };
                }
                429 | 529 => {
                    let next_faults = slot.consecutive_faults.saturating_add(1);
                    let base_delay = retry_after_ms.unwrap_or(1_000);
                    let jitter = Self::deterministic_jitter_ms(account, next_faults);
                    let delay_ms = base_delay.saturating_add(jitter);
                    let next_wall = slot.retry_wall_ms.saturating_add(delay_ms);

                    slot.consecutive_faults = next_faults;
                    slot.retry_wall_ms = next_wall;

                    if next_faults >= MAX_CONSECUTIVE_FAULTS
                        || next_faults >= MAX_RETRY_ATTEMPTS
                        || next_wall > MAX_RETRY_WALL_MS
                    {
                        slot.state = QuarantineState::Quarantined {
                            reason_code: http_status,
                        };
                    } else {
                        let delay_ns = i64::try_from(delay_ms)
                            .unwrap_or(i64::MAX)
                            .saturating_mul(1_000_000);
                        let until_ns = now_ns.saturating_add(delay_ns);
                        slot.state = QuarantineState::Cooldown {
                            until_ns,
                            retry_count: next_faults,
                        };
                    }
                }
                _ => {}
            }
            return slot.state;
        }
        QuarantineState::Quarantined { reason_code: 404 }
    }

    async fn refresh_once(&self, account: &AccountHandle) -> Result<(), LlmError> {
        let (refresh_lock, observed_epoch) = {
            let inner = self.inner.lock().await;
            let mut found = None;
            for slots in inner.providers.values() {
                if let Some(slot) = slots.iter().find(|s| &s.handle == account) {
                    found = Some((Arc::clone(&slot.refresh_lock), slot.refresh_epoch));
                    break;
                }
            }
            found.ok_or_else(|| LlmError::PoolExhausted {
                provider: "unknown".to_owned(),
            })?
        };

        // Serialize concurrent refresh callers per account handle (V-LLM-01).
        let _single_flight = refresh_lock.lock().await;
        {
            let mut inner = self.inner.lock().await;
            for slots in inner.providers.values_mut() {
                if let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) {
                    if slot.state == (QuarantineState::Quarantined { reason_code: 402 }) {
                        return Err(LlmError::BillingExhausted);
                    }
                    if slot.state == (QuarantineState::Quarantined { reason_code: 403 }) {
                        return Err(LlmError::PermissionDenied { status: 403 });
                    }
                    if slot.refresh_epoch > observed_epoch && slot.state == QuarantineState::Active
                    {
                        return Ok(());
                    }
                    slot.state = QuarantineState::AuthExpired {
                        refresh_in_flight: true,
                    };
                    break;
                }
            }
        }

        let result = self.refresher.refresh(account).await;
        let mut inner = self.inner.lock().await;
        for slots in inner.providers.values_mut() {
            if let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) {
                match &result {
                    Ok(()) => {
                        slot.state = QuarantineState::Active;
                        slot.consecutive_faults = 0;
                        slot.retry_wall_ms = 0;
                        slot.refresh_epoch = slot.refresh_epoch.saturating_add(1);
                        self.total_refreshes.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(_) => {
                        slot.state = QuarantineState::Quarantined { reason_code: 401 };
                    }
                }
                break;
            }
        }
        result
    }
}

fn system_now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}
