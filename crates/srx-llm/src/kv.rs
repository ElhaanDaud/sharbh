#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Two-slot volatile KV-cache arena for the native pure-Rust GQA decoder.
//!
//! Preallocates per-layer `[1, n_kv_head, capacity, head_dim]` tensors (`F16` on Metal, `F32` on
//! CPU) updated in place via `Tensor::slice_set` to eliminate per-token `Tensor::cat` copies.
//! Provides `O(1)` longest-common-prefix truncation and `Slot 0` / `Slot 1` isolation between
//! `EditPredict` and foreground intents.

use crate::{KvResidencyStats, ModelIntent};
use candle_core::{DType, Device, Tensor};

/// Slot reserved for low-latency `EditPredict` completions (`<= 2K` context).
pub const SLOT_EDIT_PREDICT: usize = 0;

/// Slot reserved for foreground intents (`Quick`, `Standard`, `LocalPrivate`, `Verify`).
pub const SLOT_FOREGROUND: usize = 1;

/// Maximum token capacity for `Slot 0` (`EditPredict`).
pub const SLOT_EDIT_MAX_TOKENS: usize = 2_048;

/// Default foreground token capacity when budget permits.
pub const SLOT_FG_DEFAULT_MAX_TOKENS: usize = 8_192;

/// Hard upper bound for `Slot 1` foreground capacity.
pub const SLOT_FG_MAX_CAP_TOKENS: usize = 14_336;

/// Hard upper bound on transformer layers allowed in a single KV slot.
pub const MAX_KV_LAYERS: usize = 256;

/// Hard safety cap on bytes allocated by a single KV slot (`16 GiB`).
pub const MAX_KV_SLOT_BYTES: u64 = 16 * 1024 * 1024 * 1024;

const INITIAL_SLOT_CAPACITY: usize = 512;
const OVERHEAD_RESERVE_BYTES: u64 = 256 * 1024 * 1024;
const MIN_SLOT_TOKENS: usize = 512;

/// Computes a memory-bounded `Slot 1` maximum token count from model geometry and host budget.
pub fn compute_slot1_max_tokens(
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    weight_bytes: u64,
    budget_bytes: u64,
    model_context_length: usize,
) -> usize {
    let model_ctx = model_context_length.max(1);
    let hard_cap = model_ctx.min(SLOT_FG_MAX_CAP_TOKENS);
    let min_tokens = MIN_SLOT_TOKENS.min(hard_cap);

    let bytes_per_tok = (2u64)
        .saturating_mul(n_layers as u64)
        .saturating_mul(n_kv_head as u64)
        .saturating_mul(head_dim as u64)
        .saturating_mul(kv_dtype.size_in_bytes() as u64);
    if bytes_per_tok == 0 {
        return SLOT_FG_DEFAULT_MAX_TOKENS.min(hard_cap);
    }

    let slot0_tokens = SLOT_EDIT_MAX_TOKENS.min(model_ctx) as u64;
    let slot0_bytes = slot0_tokens.saturating_mul(bytes_per_tok);
    let reserved = weight_bytes
        .saturating_add(OVERHEAD_RESERVE_BYTES)
        .saturating_add(slot0_bytes);
    let remaining = budget_bytes.saturating_sub(reserved);
    let fit_tokens = usize::try_from(remaining / bytes_per_tok).unwrap_or(hard_cap);
    fit_tokens.clamp(min_tokens, hard_cap)
}

#[derive(Debug)]
struct LayerKv {
    k: Tensor,
    v: Tensor,
}

/// One preallocated, volatile per-layer KV-cache slot paired with its committed token prefix.
#[derive(Debug)]
pub struct KvSlot {
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    max_tokens: usize,
    capacity: usize,
    valid_len: usize,
    dtype: DType,
    device: Device,
    layers: Vec<LayerKv>,
    tokens: Vec<u32>,
}

impl KvSlot {
    /// Creates an empty slot with lazy buffer allocation capped at `max_tokens`.
    pub fn new(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        max_tokens: usize,
        dtype: DType,
        device: Device,
    ) -> Self {
        Self {
            n_layers,
            n_kv_head,
            head_dim,
            max_tokens: max_tokens.max(1),
            capacity: 0,
            valid_len: 0,
            dtype,
            device,
            layers: Vec::new(),
            tokens: Vec::new(),
        }
    }

    /// Ensures backing layer buffers can hold at least `needed_len` tokens.
    pub fn ensure_capacity(&mut self, needed_len: usize) -> candle_core::Result<()> {
        if self.n_layers == 0 || self.n_layers > MAX_KV_LAYERS {
            candle_core::bail!(
                "kv n_layers {} out of bounds (1..={MAX_KV_LAYERS})",
                self.n_layers
            );
        }
        if self.n_kv_head == 0 || self.head_dim == 0 {
            candle_core::bail!(
                "kv geometry must be positive (n_kv_head={}, head_dim={})",
                self.n_kv_head,
                self.head_dim
            );
        }
        if needed_len > self.max_tokens {
            candle_core::bail!(
                "kv length {needed_len} exceeds slot max {}",
                self.max_tokens
            );
        }
        if needed_len == 0 {
            return Ok(());
        }
        if needed_len <= self.capacity && !self.layers.is_empty() {
            return Ok(());
        }

        let target = needed_len.max(INITIAL_SLOT_CAPACITY.min(self.max_tokens));
        let new_cap = target
            .checked_next_power_of_two()
            .unwrap_or(self.max_tokens)
            .min(self.max_tokens)
            .max(needed_len);

        let total_bytes = (2u64)
            .checked_mul(self.n_layers as u64)
            .and_then(|v| v.checked_mul(self.n_kv_head as u64))
            .and_then(|v| v.checked_mul(new_cap as u64))
            .and_then(|v| v.checked_mul(self.head_dim as u64))
            .and_then(|v| v.checked_mul(self.dtype.size_in_bytes() as u64))
            .ok_or_else(|| candle_core::Error::Msg("kv allocation size overflow".to_owned()))?;
        if total_bytes > MAX_KV_SLOT_BYTES {
            candle_core::bail!(
                "kv allocation {total_bytes} bytes exceeds safety cap {MAX_KV_SLOT_BYTES}"
            );
        }

        let mut next_layers = Vec::with_capacity(self.n_layers);
        for layer_idx in 0..self.n_layers {
            let k = Tensor::zeros(
                (1, self.n_kv_head, new_cap, self.head_dim),
                self.dtype,
                &self.device,
            )?;
            let v = Tensor::zeros(
                (1, self.n_kv_head, new_cap, self.head_dim),
                self.dtype,
                &self.device,
            )?;
            if self.valid_len > 0
                && let Some(old) = self.layers.get(layer_idx)
            {
                let old_k = old.k.narrow(2, 0, self.valid_len)?.contiguous()?;
                let old_v = old.v.narrow(2, 0, self.valid_len)?.contiguous()?;
                k.slice_set(&old_k, 2, 0)?;
                v.slice_set(&old_v, 2, 0)?;
            }
            next_layers.push(LayerKv { k, v });
        }
        self.layers = next_layers;
        self.capacity = new_cap;
        Ok(())
    }

    /// Writes `k` and `v` at `offset` in place and returns views covering `[0..offset + seq_len]`.
    pub fn append_layer(
        &mut self,
        layer_idx: usize,
        k: &Tensor,
        v: &Tensor,
        offset: usize,
    ) -> candle_core::Result<(Tensor, Tensor)> {
        if k.dtype() != self.dtype || v.dtype() != self.dtype {
            candle_core::bail!(
                "kv dtype mismatch: expected {:?}, got k={:?} v={:?}",
                self.dtype,
                k.dtype(),
                v.dtype()
            );
        }
        let (kb, kh, k_seq, kd) = k.dims4()?;
        let (vb, vh, v_seq, vd) = v.dims4()?;
        if kb != 1
            || vb != 1
            || kh != self.n_kv_head
            || vh != self.n_kv_head
            || kd != self.head_dim
            || vd != self.head_dim
            || k_seq == 0
            || k_seq != v_seq
        {
            candle_core::bail!(
                "kv tensor shape mismatch: expected (1, {}, >0, {}), got k=({kb}, {kh}, {k_seq}, {kd}) v=({vb}, {vh}, {v_seq}, {vd})",
                self.n_kv_head,
                self.head_dim
            );
        }
        let end = offset
            .checked_add(k_seq)
            .ok_or_else(|| candle_core::Error::Msg("kv offset overflow".to_owned()))?;
        if end > self.capacity {
            candle_core::bail!(
                "kv write end {end} exceeds allocated capacity {}",
                self.capacity
            );
        }
        let Some(layer) = self.layers.get(layer_idx) else {
            candle_core::bail!("kv layer index {layer_idx} out of range");
        };
        let k_src = k.contiguous()?;
        let v_src = v.contiguous()?;
        layer.k.slice_set(&k_src, 2, offset)?;
        layer.v.slice_set(&v_src, 2, offset)?;
        let k_view = layer.k.narrow(2, 0, end)?;
        let v_view = layer.v.narrow(2, 0, end)?;
        Ok((k_view, v_view))
    }

    /// Atomically updates the committed logical token prefix after all layers finish forward.
    pub fn commit_tokens(&mut self, new_tokens: &[u32], expected_offset: usize) {
        let keep = expected_offset.min(self.tokens.len()).min(self.max_tokens);
        self.tokens.truncate(keep);
        let avail = self.max_tokens.saturating_sub(keep);
        self.tokens
            .extend_from_slice(&new_tokens[..new_tokens.len().min(avail)]);
        self.valid_len = self.tokens.len();
    }

    /// Returns the length of the leading token prefix matching `prompt_ids`.
    pub fn longest_common_prefix(&self, prompt_ids: &[u32]) -> usize {
        self.tokens
            .iter()
            .zip(prompt_ids.iter())
            .take_while(|(a, b)| a == b)
            .count()
    }

    /// Rewinds the logical prefix length in `O(1)` without releasing preallocated buffers.
    pub fn truncate(&mut self, new_len: usize) {
        let clamped = new_len.min(self.valid_len);
        self.valid_len = clamped;
        self.tokens.truncate(clamped);
    }

    /// Releases all backing KV buffers and clears the committed token prefix.
    pub fn clear(&mut self) {
        self.layers.clear();
        self.capacity = 0;
        self.valid_len = 0;
        self.tokens.clear();
    }

    /// Returns total allocated tensor bytes across all layers in this slot.
    pub fn allocated_bytes(&self) -> u64 {
        if self.layers.is_empty() || self.capacity == 0 {
            return 0;
        }
        (2u64)
            .saturating_mul(self.layers.len() as u64)
            .saturating_mul(self.n_kv_head as u64)
            .saturating_mul(self.capacity as u64)
            .saturating_mul(self.head_dim as u64)
            .saturating_mul(self.dtype.size_in_bytes() as u64)
    }

    /// Returns the committed valid token count.
    pub fn valid_len(&self) -> usize {
        self.valid_len
    }

    /// Returns the configured hard maximum token capacity.
    pub fn max_tokens(&self) -> usize {
        self.max_tokens
    }

    /// Returns the element storage dtype (`F16` on Metal, `F32` on CPU).
    pub fn dtype(&self) -> DType {
        self.dtype
    }

    /// Returns the configured layer count.
    pub fn n_layers(&self) -> usize {
        self.n_layers
    }

    /// Returns the configured KV head count.
    pub fn n_kv_head(&self) -> usize {
        self.n_kv_head
    }

    /// Returns the configured per-head dimension.
    pub fn head_dim(&self) -> usize {
        self.head_dim
    }

    /// Returns the telemetry label for this slot's KV element dtype.
    pub fn quant_label(&self) -> &'static str {
        match self.dtype {
            DType::F16 => "F16",
            DType::BF16 => "BF16",
            _ => "F32",
        }
    }
}

/// Two-slot KV-cache arena isolating `EditPredict` (`Slot 0`) from foreground intents (`Slot 1`).
#[derive(Debug)]
pub struct KvArena {
    slots: [KvSlot; 2],
    last_active_slot: usize,
}

impl KvArena {
    /// Creates a new two-slot KV arena sized for `slot0_max_tokens` and `slot1_max_tokens`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        slot0_max_tokens: usize,
        slot1_max_tokens: usize,
        dtype: DType,
        device: Device,
    ) -> Self {
        let slot0 = KvSlot::new(
            n_layers,
            n_kv_head,
            head_dim,
            slot0_max_tokens,
            dtype,
            device.clone(),
        );
        let slot1 = KvSlot::new(
            n_layers,
            n_kv_head,
            head_dim,
            slot1_max_tokens,
            dtype,
            device,
        );
        Self {
            slots: [slot0, slot1],
            last_active_slot: SLOT_FOREGROUND,
        }
    }

    /// Maps an inference intent to its dedicated KV slot.
    pub const fn slot_for_intent(intent: ModelIntent) -> usize {
        match intent {
            ModelIntent::EditPredict => SLOT_EDIT_PREDICT,
            _ => SLOT_FOREGROUND,
        }
    }

    /// Creates an isolated lazy ephemeral slot matching this arena's geometry and dtype.
    pub fn new_ephemeral_slot(&self, max_tokens: usize) -> KvSlot {
        let proto = &self.slots[SLOT_FOREGROUND];
        KvSlot::new(
            proto.n_layers,
            proto.n_kv_head,
            proto.head_dim,
            max_tokens,
            proto.dtype,
            proto.device.clone(),
        )
    }

    /// Returns a mutable reference to `slot_id` and records it as the last active slot.
    pub fn slot_mut(&mut self, slot_id: usize) -> &mut KvSlot {
        let clamped = if slot_id == SLOT_EDIT_PREDICT {
            SLOT_EDIT_PREDICT
        } else {
            SLOT_FOREGROUND
        };
        self.last_active_slot = clamped;
        &mut self.slots[clamped]
    }

    /// Clears one slot and releases its backing buffers.
    pub fn clear_slot(&mut self, slot_id: usize) {
        let clamped = if slot_id == SLOT_EDIT_PREDICT {
            SLOT_EDIT_PREDICT
        } else {
            SLOT_FOREGROUND
        };
        self.slots[clamped].clear();
    }

    /// Clears both slots and releases all backing KV buffers.
    pub fn clear_all(&mut self) {
        self.slots[0].clear();
        self.slots[1].clear();
    }

    /// Returns aggregate KV residency telemetry across both slots.
    pub fn stats(&self) -> KvResidencyStats {
        let bytes = self.slots[0]
            .allocated_bytes()
            .saturating_add(self.slots[1].allocated_bytes());
        KvResidencyStats {
            kv_cache_bytes: bytes,
            kv_quant: self.slots[self.last_active_slot].quant_label().to_owned(),
            slot_id: self.last_active_slot as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        KvArena, KvSlot, SLOT_EDIT_MAX_TOKENS, SLOT_EDIT_PREDICT, SLOT_FG_MAX_CAP_TOKENS,
        SLOT_FOREGROUND, compute_slot1_max_tokens,
    };
    use crate::ModelIntent;
    use candle_core::{DType, Device, Tensor};

    #[test]
    fn compute_slot1_bounds_qwen3_4b_under_active_build_budget() {
        // Qwen3-4B: 36 layers, 8 kv heads, 128 head_dim, F16 = 147,456 bytes/token.
        // Under 4.5 GiB active-build cap with 2.4 GiB weights, Slot 1 must stay bounded.
        let budget = (4_500u64) * 1024 * 1024;
        let weights = (2_450u64) * 1024 * 1024;
        let slot1 = compute_slot1_max_tokens(36, 8, 128, DType::F16, weights, budget, 32_768);
        assert!(slot1 < SLOT_FG_MAX_CAP_TOKENS, "got {slot1}");
        let total_kv_bytes = (SLOT_EDIT_MAX_TOKENS + slot1) as u64 * (2 * 36 * 8 * 128 * 2);
        assert!(
            weights + total_kv_bytes + 256 * 1024 * 1024 <= budget,
            "exceeded budget: weights={weights} kv={total_kv_bytes} budget={budget}"
        );

        // Qwen2.5-3B: 36 layers, 2 kv heads, 128 head_dim, F16 = 36,864 bytes/token.
        let qwen2_slot1 =
            compute_slot1_max_tokens(36, 2, 128, DType::F16, 2_000 * 1024 * 1024, budget, 32_768);
        assert_eq!(qwen2_slot1, SLOT_FG_MAX_CAP_TOKENS);
    }

    #[test]
    fn kv_slot_growth_lcp_truncate_and_clear() {
        let dev = Device::Cpu;
        let mut slot = KvSlot::new(1, 2, 4, 1_024, DType::F32, dev.clone());
        assert_eq!(slot.allocated_bytes(), 0);

        assert!(slot.ensure_capacity(3).is_ok());
        let initial_bytes = slot.allocated_bytes();
        assert!(initial_bytes > 0);

        let k1 = Tensor::ones((1, 2, 3, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("k1: {e}"));
        let v1 = Tensor::ones((1, 2, 3, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("v1: {e}"));
        let (kv, vv) = slot
            .append_layer(0, &k1, &v1, 0)
            .unwrap_or_else(|e| panic!("append: {e}"));
        assert_eq!(kv.dims(), &[1, 2, 3, 4]);
        assert_eq!(vv.dims(), &[1, 2, 3, 4]);
        slot.commit_tokens(&[10, 20, 30], 0);
        assert_eq!(slot.valid_len(), 3);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 99]), 2);

        // Geometric growth preserves previously committed prefix tokens.
        assert!(slot.ensure_capacity(600).is_ok());
        assert!(slot.allocated_bytes() > initial_bytes);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 30, 40]), 3);

        // O(1) truncate rewinds logical length without freeing buffers.
        let bytes_before_trunc = slot.allocated_bytes();
        slot.truncate(2);
        assert_eq!(slot.valid_len(), 2);
        assert_eq!(slot.allocated_bytes(), bytes_before_trunc);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 30]), 2);

        // Over-limit request fails cleanly.
        assert!(slot.ensure_capacity(1_025).is_err());

        // Clear releases all tensor allocations.
        slot.clear();
        assert_eq!(slot.valid_len(), 0);
        assert_eq!(slot.allocated_bytes(), 0);
    }

    #[test]
    fn kv_arena_isolates_edit_predict_and_foreground_slots() {
        let mut arena = KvArena::new(1, 1, 4, 256, 512, DType::F32, Device::Cpu);
        assert_eq!(
            KvArena::slot_for_intent(ModelIntent::EditPredict),
            SLOT_EDIT_PREDICT
        );
        assert_eq!(
            KvArena::slot_for_intent(ModelIntent::Quick),
            SLOT_FOREGROUND
        );

        let fg = arena.slot_mut(SLOT_FOREGROUND);
        assert!(fg.ensure_capacity(4).is_ok());
        fg.commit_tokens(&[1, 2, 3, 4], 0);

        let edit = arena.slot_mut(SLOT_EDIT_PREDICT);
        assert!(edit.ensure_capacity(2).is_ok());
        edit.commit_tokens(&[9, 8], 0);

        // Foreground slot remains intact after EditPredict runs in Slot 0.
        assert_eq!(arena.slot_mut(SLOT_FOREGROUND).valid_len(), 4);
        assert_eq!(arena.slot_mut(SLOT_EDIT_PREDICT).valid_len(), 2);
        assert!(arena.stats().kv_cache_bytes > 0);

        arena.clear_all();
        assert_eq!(arena.stats().kv_cache_bytes, 0);
    }
}
