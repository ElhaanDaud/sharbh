//! Sticky-cache credential pool with single-flight OAuth refresh (`V-LLM-01..04`).

use crate::{
    AccountHandle, BlobDigest, CredentialPool, LlmError, QuarantineState, RotationStrategy,
};
use async_trait::async_trait;
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex as AsyncMutex;

/// Maximum retry attempts for HTTP `429` or `529` responses.
pub const MAX_RETRY_ATTEMPTS: u8 = 5;
/// Maximum total retry duration in milliseconds.
pub const MAX_RETRY_WALL_MS: u64 = 120_000;
/// Consecutive transient faults before an account enters quarantine.
pub const MAX_CONSECUTIVE_FAULTS: u8 = 3;
/// Maximum number of sticky-cache pins retained in memory.
pub const MAX_STICKY_PINS: usize = 4_096;
/// Maximum number of providers registered in one pool.
pub const MAX_PROVIDERS: usize = 64;
/// Maximum number of accounts registered per provider.
pub const MAX_ACCOUNTS_PER_PROVIDER: usize = 64;
/// Timeout for one single-flight token refresh call in milliseconds.
pub const DEFAULT_REFRESH_TIMEOUT_MS: u64 = 10_000;

/// Callback called once for each refresh cycle of an expired account.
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
    refresh_lock: Arc<AsyncMutex<()>>,
}

struct PoolInner {
    providers: BTreeMap<String, Vec<AccountSlot>>,
    sticky_pins: BTreeMap<(String, BlobDigest), AccountHandle>,
    pin_order: VecDeque<(String, BlobDigest)>,
    rr_cursor: usize,
}

struct RefreshInFlightGuard<'a> {
    inner: &'a Mutex<PoolInner>,
    account: &'a AccountHandle,
    armed: bool,
}

impl Drop for RefreshInFlightGuard<'_> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for slots in inner.providers.values_mut() {
            if let Some(slot) = slots.iter_mut().find(|s| &s.handle == self.account) {
                if matches!(
                    slot.state,
                    QuarantineState::AuthExpired {
                        refresh_in_flight: true
                    }
                ) {
                    slot.state = QuarantineState::AuthExpired {
                        refresh_in_flight: false,
                    };
                }
                break;
            }
        }
    }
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
                pin_order: VecDeque::new(),
                rr_cursor: 0,
            }),
            refresher,
            now_ns_fn,
            total_refreshes: AtomicU64::new(0),
        }
    }

    /// Registers one opaque account handle under `provider`.
    /// Updates `weight` in place when the handle already exists under that provider.
    /// Ignores duplicate handles registered under a different provider and enforces pool bounds.
    pub async fn add_account(&self, provider: &str, handle: AccountHandle, weight: u32) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for (existing_provider, slots) in &inner.providers {
            if existing_provider != provider && slots.iter().any(|s| s.handle == handle) {
                return;
            }
        }
        if !inner.providers.contains_key(provider) && inner.providers.len() >= MAX_PROVIDERS {
            return;
        }
        let slots = inner.providers.entry(provider.to_owned()).or_default();
        if let Some(existing) = slots.iter_mut().find(|s| s.handle == handle) {
            existing.weight = weight.max(1);
            return;
        }
        if slots.len() >= MAX_ACCOUNTS_PER_PROVIDER {
            return;
        }
        slots.push(AccountSlot {
            handle,
            weight: weight.max(1),
            active_requests: 0,
            state: QuarantineState::Active,
            consecutive_faults: 0,
            retry_wall_ms: 0,
            refresh_epoch: 0,
            refresh_lock: Arc::new(AsyncMutex::new(())),
        });
    }

    /// Resets a quarantined account to [`QuarantineState::Active`].
    pub async fn reset_account(&self, handle: &AccountHandle) -> bool {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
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

    /// Returns the total number of completed single-flight refreshes.
    pub fn refresh_count(&self) -> u64 {
        self.total_refreshes.load(Ordering::SeqCst)
    }

    /// Returns the current [`QuarantineState`] of `handle`, if registered.
    pub async fn state_of(&self, handle: &AccountHandle) -> Option<QuarantineState> {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for slots in inner.providers.values() {
            if let Some(slot) = slots.iter().find(|s| &s.handle == handle) {
                return Some(slot.state);
            }
        }
        None
    }

    /// Returns the count of retained sticky-cache pins (bounded by [`MAX_STICKY_PINS`]).
    pub fn sticky_pin_count(&self) -> usize {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.sticky_pins.len()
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
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());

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
                let total_weight: usize = healthy_indices.iter().fold(0usize, |acc, idx| {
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
            let key = (provider.to_owned(), prefix_hash);
            if !inner.sticky_pins.contains_key(&key) {
                while inner.sticky_pins.len() >= MAX_STICKY_PINS {
                    if let Some(oldest) = inner.pin_order.pop_front() {
                        inner.sticky_pins.remove(&oldest);
                    } else {
                        break;
                    }
                }
                inner.pin_order.push_back(key.clone());
            }
            inner.sticky_pins.insert(key, chosen.clone());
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
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for slots in inner.providers.values_mut() {
            let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) else {
                continue;
            };
            // Only explicit reset_account clears quarantine (V-LLM-03).
            if matches!(slot.state, QuarantineState::Quarantined { .. }) {
                return slot.state;
            }
            match http_status {
                200..=299 => {
                    // Do not let a stale 200 cancel an active token refresh.
                    if matches!(
                        slot.state,
                        QuarantineState::AuthExpired {
                            refresh_in_flight: true
                        }
                    ) {
                        return slot.state;
                    }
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
        let (provider_name, refresh_lock, observed_epoch) = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let mut found = None;
            for (provider, slots) in &inner.providers {
                if let Some(slot) = slots.iter().find(|s| &s.handle == account) {
                    found = Some((
                        provider.clone(),
                        Arc::clone(&slot.refresh_lock),
                        slot.refresh_epoch,
                    ));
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
            let now_ns = (self.now_ns_fn)();
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            for slots in inner.providers.values_mut() {
                if let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) {
                    if let QuarantineState::Quarantined { reason_code } = slot.state {
                        return quarantine_error(reason_code, &provider_name);
                    }
                    if let QuarantineState::Cooldown { until_ns, .. } = slot.state
                        && now_ns < until_ns
                    {
                        let retry_after_ms =
                            ((until_ns.saturating_sub(now_ns) as u128).saturating_add(999_999)
                                / 1_000_000)
                                .min(u128::from(u64::MAX)) as u64;
                        return Err(LlmError::RateLimited { retry_after_ms });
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

        let mut guard = RefreshInFlightGuard {
            inner: &self.inner,
            account,
            armed: true,
        };
        let result = tokio::time::timeout(
            Duration::from_millis(DEFAULT_REFRESH_TIMEOUT_MS),
            self.refresher.refresh(account),
        )
        .await
        .unwrap_or_else(|_| {
            Err(LlmError::TransportFailed {
                detail: "token refresh timed out".to_owned(),
            })
        });
        guard.armed = false;
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for slots in inner.providers.values_mut() {
            if let Some(slot) = slots.iter_mut().find(|s| &s.handle == account) {
                if let QuarantineState::Quarantined { reason_code } = slot.state {
                    return quarantine_error(reason_code, &provider_name);
                }
                if !matches!(
                    slot.state,
                    QuarantineState::AuthExpired {
                        refresh_in_flight: true
                    }
                ) {
                    // Concurrent reset_account() updated the state; do not overwrite it.
                    return result;
                }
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

fn quarantine_error(reason_code: u16, provider_name: &str) -> Result<(), LlmError> {
    match reason_code {
        402 => Err(LlmError::BillingExhausted),
        401 | 403 => Err(LlmError::PermissionDenied {
            status: reason_code,
        }),
        _ => Err(LlmError::PoolExhausted {
            provider: provider_name.to_owned(),
        }),
    }
}

fn system_now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}
