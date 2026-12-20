//! Local `RefineryQueue` state machine and append-only `TasteDiffFeed`.

use crate::{
    RefineryBatch, RefineryItem, RefineryQueue, RefineryState, TasteDiffEvent, TasteDiffFeed,
    VcsError,
};
use std::collections::VecDeque;
use std::sync::Mutex;

/// Thread-safe in-memory sequential/batching `Refinery` merge queue.
pub struct LocalRefineryQueue {
    inner: Mutex<QueueState>,
}

struct QueueState {
    next_queue_id: u64,
    next_batch_id: u64,
    items: VecDeque<RefineryItem>,
    batches: Vec<RefineryBatch>,
    decisions: Vec<TasteDiffEvent>,
}

impl Default for LocalRefineryQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalRefineryQueue {
    /// Creates an empty merge queue.
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(QueueState {
                next_queue_id: 1,
                next_batch_id: 1,
                items: VecDeque::new(),
                batches: Vec::new(),
                decisions: Vec::new(),
            }),
        }
    }
}

impl RefineryQueue for LocalRefineryQueue {
    fn enqueue(&self, mut item: RefineryItem) -> Result<u64, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("refinery lock poisoned".to_owned()))?;
        let id = guard.next_queue_id;
        guard.next_queue_id += 1;
        item.queue_id = id;
        item.state = RefineryState::Queued;
        guard.items.push_back(item);
        Ok(id)
    }

    fn step_next(&self) -> Result<Option<RefineryItem>, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("refinery lock poisoned".to_owned()))?;
        Ok(guard.items.pop_front().map(|mut item| {
            item.state = RefineryState::Verifying;
            item
        }))
    }

    fn claim_batch(&self, max_batch: usize) -> Result<Option<RefineryBatch>, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("refinery lock poisoned".to_owned()))?;
        if guard.items.is_empty() || max_batch == 0 {
            return Ok(None);
        }
        let mut item_ids = Vec::new();
        let mut head_oid = None;
        while item_ids.len() < max_batch {
            if let Some(item) = guard.items.pop_front() {
                head_oid = Some(item.head_oid);
                item_ids.push(item.queue_id);
            } else {
                break;
            }
        }
        let Some(head_oid) = head_oid else {
            return Ok(None);
        };
        let batch_id = guard.next_batch_id;
        guard.next_batch_id += 1;
        let batch = RefineryBatch {
            batch_id,
            item_ids,
            head_oid,
            bisect_depth: 0,
            state: RefineryState::Batched,
        };
        guard.batches.push(batch.clone());
        Ok(Some(batch))
    }

    fn record_batch_state(&self, batch_id: u64, state: RefineryState) -> Result<(), VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("refinery lock poisoned".to_owned()))?;
        if let Some(b) = guard.batches.iter_mut().find(|b| b.batch_id == batch_id) {
            b.state = state;
        }
        Ok(())
    }

    fn record_decision(&self, event: TasteDiffEvent) -> Result<(), VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("refinery lock poisoned".to_owned()))?;
        guard.decisions.push(event);
        Ok(())
    }
}

/// Append-only in-memory `TasteDiffFeed` backing `.srx/taste.md` extraction.
#[derive(Default)]
pub struct InMemoryTasteDiffFeed {
    events: Mutex<Vec<TasteDiffEvent>>,
}

impl InMemoryTasteDiffFeed {
    /// Creates an empty taste diff feed.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TasteDiffFeed for InMemoryTasteDiffFeed {
    fn append(&self, event: &TasteDiffEvent) -> Result<(), VcsError> {
        let mut guard = self
            .events
            .lock()
            .map_err(|_| VcsError::Io("taste feed lock poisoned".to_owned()))?;
        guard.push(event.clone());
        Ok(())
    }

    fn read_since(&self, cursor: u64, limit: usize) -> Result<Vec<TasteDiffEvent>, VcsError> {
        let guard = self
            .events
            .lock()
            .map_err(|_| VcsError::Io("taste feed lock poisoned".to_owned()))?;
        let start = usize::try_from(cursor)
            .unwrap_or(usize::MAX)
            .min(guard.len());
        Ok(guard[start..].iter().take(limit).cloned().collect())
    }
}
