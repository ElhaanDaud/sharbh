//! Pure-Rust LRU memory-budget manager for per-worktree LSP servers (`specs/agent.md` §1.3).

use crate::types::{DEFAULT_LSP_BUDGET_BYTES, IndexError, LspPool, MAX_LSP_BUDGET_BYTES};
use async_trait::async_trait;
use std::collections::VecDeque;
use std::sync::Mutex;

#[derive(Debug, Clone)]
struct LspEntry {
    key: String,
    rss_bytes: u64,
}

/// Thread-safe LRU pool clamping configured budgets to `400 MiB..=2 GiB`.
pub struct DefaultLspPool {
    budget_bytes: u64,
    entries: Mutex<VecDeque<LspEntry>>,
}

impl Default for DefaultLspPool {
    fn default() -> Self {
        Self::new(DEFAULT_LSP_BUDGET_BYTES)
    }
}

impl DefaultLspPool {
    /// Creates an LRU pool with a budget clamped to `DEFAULT_LSP_BUDGET_BYTES..=MAX_LSP_BUDGET_BYTES`.
    pub fn new(budget_bytes: u64) -> Self {
        Self {
            budget_bytes: budget_bytes.clamp(DEFAULT_LSP_BUDGET_BYTES, MAX_LSP_BUDGET_BYTES),
            entries: Mutex::new(VecDeque::new()),
        }
    }

    /// Returns the clamped pool RSS budget in bytes.
    pub const fn budget_bytes(&self) -> u64 {
        self.budget_bytes
    }

    /// Updates recorded RSS for one `(language, worktree_id)` entry.
    pub fn record_rss(
        &self,
        language: &str,
        worktree_id: &str,
        rss_bytes: u64,
    ) -> Result<(), IndexError> {
        let key = format!("{language}:{worktree_id}");
        let mut guard = self.entries.lock().map_err(|_| IndexError::Storage {
            detail: "lsp pool lock poisoned".to_owned(),
        })?;
        if let Some(pos) = guard.iter().position(|e| e.key == key)
            && let Some(mut entry) = guard.remove(pos)
        {
            entry.rss_bytes = rss_bytes;
            guard.push_back(entry);
            return Ok(());
        }
        guard.push_back(LspEntry { key, rss_bytes });
        Ok(())
    }

    /// Returns the number of tracked LSP entries.
    pub fn entry_count(&self) -> usize {
        self.entries.lock().map(|g| g.len()).unwrap_or(0)
    }
}

#[async_trait]
impl LspPool for DefaultLspPool {
    async fn touch(&self, language: &str, worktree_id: &str) -> Result<(), IndexError> {
        let key = format!("{language}:{worktree_id}");
        let mut guard = self.entries.lock().map_err(|_| IndexError::Storage {
            detail: "lsp pool lock poisoned".to_owned(),
        })?;
        if let Some(pos) = guard.iter().position(|e| e.key == key) {
            if let Some(entry) = guard.remove(pos) {
                guard.push_back(entry);
            }
        } else {
            guard.push_back(LspEntry { key, rss_bytes: 0 });
        }
        Ok(())
    }

    async fn evict_lru_to_budget(&self, max_bytes: u64) -> Result<u32, IndexError> {
        let mut guard = self.entries.lock().map_err(|_| IndexError::Storage {
            detail: "lsp pool lock poisoned".to_owned(),
        })?;
        let mut total: u64 = guard.iter().map(|e| e.rss_bytes).sum();
        let mut evicted = 0u32;
        while total > max_bytes {
            let Some(oldest) = guard.pop_front() else {
                break;
            };
            total = total.saturating_sub(oldest.rss_bytes);
            evicted = evicted.saturating_add(1);
        }
        Ok(evicted)
    }

    fn total_rss_bytes(&self) -> u64 {
        self.entries
            .lock()
            .map(|g| g.iter().map(|e| e.rss_bytes).sum())
            .unwrap_or(0)
    }
}
