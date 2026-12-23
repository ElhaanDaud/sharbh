//! Debounced filesystem event coalescer deduplicating paths in sorted order.

use crate::EventCoalescer;
use std::collections::BTreeSet;

/// Default coalescing window: `75 ms`.
pub const DEFAULT_COALESCE_WINDOW_NS: i64 = 75_000_000;
/// Maximum unique pending paths buffered before forcing a flush.
pub const MAX_COALESCE_PENDING_PATHS: usize = 65_536;

/// Batches rapid relative-path changes and flushes sorted unique paths per window.
#[derive(Debug, Clone)]
pub struct DefaultEventCoalescer {
    window_ns: i64,
    first_event_ns: Option<i64>,
    pending: BTreeSet<String>,
}

impl Default for DefaultEventCoalescer {
    fn default() -> Self {
        Self::new(DEFAULT_COALESCE_WINDOW_NS)
    }
}

impl DefaultEventCoalescer {
    /// Creates a coalescer with the given debounce window in nanoseconds (clamped to `>= 0`).
    pub const fn new(window_ns: i64) -> Self {
        let clamped = if window_ns < 0 { 0 } else { window_ns };
        Self {
            window_ns: clamped,
            first_event_ns: None,
            pending: BTreeSet::new(),
        }
    }

    /// Flushes all pending paths immediately in sorted order.
    pub fn flush(&mut self) -> Vec<String> {
        self.first_event_ns = None;
        core::mem::take(&mut self.pending).into_iter().collect()
    }
}

impl EventCoalescer for DefaultEventCoalescer {
    fn push_path(&mut self, rel_path: String, now_ns: i64) -> Vec<String> {
        let start = *self.first_event_ns.get_or_insert(now_ns);
        self.pending.insert(rel_path);
        if now_ns.saturating_sub(start) >= self.window_ns
            || self.pending.len() >= MAX_COALESCE_PENDING_PATHS
        {
            self.flush()
        } else {
            Vec::new()
        }
    }
}
