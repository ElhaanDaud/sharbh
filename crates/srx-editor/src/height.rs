//! Auxiliary `O(log n)` prefix-sum height index (`ADR-0004`, `specs/surfaces.md` §2.1).

/// Auxiliary prefix-sum height adapter for folds, wraps, diff hunks, and PTY blocks.
pub trait HeightIndex: Send + Sync {
    fn total_height_px(&self) -> u64;
    fn line_to_y(&self, line: u64) -> u64;
    fn y_to_line(&self, y_px: u64) -> u64;
    fn set_block_height(&mut self, line: u64, height_px: u32);
}

/// Fenwick-tree (Binary Indexed Tree) implementation of [`HeightIndex`].
///
/// Supports `O(log n)` block-height updates, prefix sums (`line_to_y`),
/// and binary lifting (`y_to_line`).
#[derive(Debug, Clone)]
pub struct FenwickHeightIndex {
    heights: Vec<u32>,
    bit: Vec<u64>,
    default_line_px: u32,
}

impl FenwickHeightIndex {
    /// Creates an index for `line_count` lines initialized to `default_line_px`.
    pub fn new(line_count: usize, default_line_px: u32) -> Self {
        let heights = vec![default_line_px; line_count];
        let mut bit = vec![0u64; line_count + 1];
        for i in 1..=line_count {
            bit[i] = bit[i].saturating_add(u64::from(default_line_px));
            let parent = i + (i & i.wrapping_neg());
            if parent <= line_count {
                bit[parent] = bit[parent].saturating_add(bit[i]);
            }
        }
        Self {
            heights,
            bit,
            default_line_px,
        }
    }

    /// Returns the number of tracked lines.
    pub fn len(&self) -> usize {
        self.heights.len()
    }

    /// Returns `true` when zero lines are tracked.
    pub fn is_empty(&self) -> bool {
        self.heights.is_empty()
    }

    /// Returns the configured default line height in pixels.
    pub fn default_line_px(&self) -> u32 {
        self.default_line_px
    }

    fn prefix_sum(&self, count: usize) -> u64 {
        let mut idx = count.min(self.heights.len());
        let mut sum = 0u64;
        while idx > 0 {
            sum = sum.saturating_add(self.bit[idx]);
            idx -= idx & idx.wrapping_neg();
        }
        sum
    }

    fn add_delta(&mut self, line_idx: usize, delta: i64) {
        let n = self.heights.len();
        let mut idx = line_idx + 1;
        while idx <= n {
            if delta >= 0 {
                self.bit[idx] = self.bit[idx].saturating_add(delta as u64);
            } else {
                self.bit[idx] = self.bit[idx].saturating_sub(delta.unsigned_abs());
            }
            idx += idx & idx.wrapping_neg();
        }
    }
}

impl HeightIndex for FenwickHeightIndex {
    fn total_height_px(&self) -> u64 {
        self.prefix_sum(self.heights.len())
    }

    fn line_to_y(&self, line: u64) -> u64 {
        let count = usize::try_from(line).unwrap_or(self.heights.len());
        self.prefix_sum(count)
    }

    fn y_to_line(&self, y_px: u64) -> u64 {
        let n = self.heights.len();
        if n == 0 {
            return 0;
        }
        // Binary lift to find the largest prefix whose sum is <= y_px.
        let mut idx = 0usize;
        let mut remaining = y_px;
        let mut step = if n.is_power_of_two() {
            n
        } else {
            n.next_power_of_two() >> 1
        };
        while step > 0 {
            let next = idx + step;
            if next <= n && self.bit[next] <= remaining {
                remaining -= self.bit[next];
                idx = next;
            }
            step >>= 1;
        }
        idx.min(n - 1) as u64
    }

    fn set_block_height(&mut self, line: u64, height_px: u32) {
        let Ok(idx) = usize::try_from(line) else {
            return;
        };
        if idx >= self.heights.len() {
            return;
        }
        let old = self.heights[idx];
        if old == height_px {
            return;
        }
        self.heights[idx] = height_px;
        let delta = i64::from(height_px) - i64::from(old);
        self.add_delta(idx, delta);
    }
}
