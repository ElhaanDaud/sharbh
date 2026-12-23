#![forbid(unsafe_code)]

//! Phase 2 wired `--dedicated` `PersonalFleet` pipeline-parallelism (PP) gate,
//! capacity-weighted contiguous stage planner, and symmetric group-wise `i8` 3D
//! activation quantization (`ADR-0022`).
//!
//! Pure Rust with zero `iroh` or `candle` dependencies so both default `srx-llm`
//! and `--features local-infer` share identical invariants.

use srx_proto::{
    ActivationQuantHeader, DonorProfile, EgressTier, MAX_PIPELINE_RTT_US, MIN_PIPELINE_BW_MBPS,
    MeshTrustTier, PipelineStagePlan, WiredLinkMetrics,
};

/// Fail-closed reason wired pipeline parallelism is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineRejectReason {
    AirgapForbidden,
    TrustTierMustBePersonalFleet,
    DonorMustBeDedicated,
    LinkNotWired,
    RttExceeds2Ms,
    BandwidthBelow5Gbps,
}

/// Checks every `ADR-0022` Phase 2 prerequisite for wired pipeline parallelism.
pub fn check_wired_pipeline_gate(
    egress: EgressTier,
    trust_tier: MeshTrustTier,
    donor_profile: DonorProfile,
    link: WiredLinkMetrics,
) -> Result<(), PipelineRejectReason> {
    if egress == EgressTier::AirgapLocal {
        return Err(PipelineRejectReason::AirgapForbidden);
    }
    if trust_tier != MeshTrustTier::PersonalFleet {
        return Err(PipelineRejectReason::TrustTierMustBePersonalFleet);
    }
    if donor_profile != DonorProfile::Dedicated {
        return Err(PipelineRejectReason::DonorMustBeDedicated);
    }
    if !link.wired {
        return Err(PipelineRejectReason::LinkNotWired);
    }
    if link.rtt_us > MAX_PIPELINE_RTT_US {
        return Err(PipelineRejectReason::RttExceeds2Ms);
    }
    if link.bandwidth_mbps < MIN_PIPELINE_BW_MBPS {
        return Err(PipelineRejectReason::BandwidthBelow5Gbps);
    }
    Ok(())
}

/// Partitions `[0..total_layers)` proportionally across `stage_capacities_mib`.
///
/// Guarantees every stage owns at least `1` layer with contiguous, non-overlapping coverage.
pub fn plan_pipeline_stages(
    total_layers: u16,
    stage_capacities_mib: &[u32],
) -> Result<Vec<PipelineStagePlan>, String> {
    let stage_count = stage_capacities_mib.len();
    if stage_count == 0 {
        return Err("stage_capacities_mib must be non-empty".to_owned());
    }
    if usize::from(total_layers) < stage_count {
        return Err(format!(
            "total_layers ({total_layers}) must be >= stage_count ({stage_count})"
        ));
    }
    if stage_capacities_mib.contains(&0) {
        return Err("every stage capacity must be > 0 MiB".to_owned());
    }
    let total_cap: u128 = stage_capacities_mib.iter().map(|c| u128::from(*c)).sum();
    let remaining_layers = usize::from(total_layers) - stage_count;

    // Seed every stage with 1 layer, then distribute remaining proportionally via largest-remainder.
    let mut counts = vec![1usize; stage_count];
    let mut remainders: Vec<(usize, u128)> = Vec::with_capacity(stage_count);
    let mut assigned: usize = 0;
    for (idx, cap) in stage_capacities_mib.iter().enumerate() {
        let num = u128::from(*cap) * (remaining_layers as u128);
        let extra = (num / total_cap) as usize;
        let rem = num % total_cap;
        counts[idx] = counts[idx].saturating_add(extra);
        assigned = assigned.saturating_add(extra);
        remainders.push((idx, rem));
    }
    remainders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let leftover = remaining_layers.saturating_sub(assigned);
    for (idx, _) in remainders.into_iter().take(leftover) {
        counts[idx] = counts[idx].saturating_add(1);
    }

    let stage_count_u16 =
        u16::try_from(stage_count).map_err(|_| "stage_count exceeds u16::MAX".to_owned())?;
    let mut cursor: u16 = 0;
    let mut plan = Vec::with_capacity(stage_count);
    for (idx, count) in counts.into_iter().enumerate() {
        let stage_index =
            u16::try_from(idx).map_err(|_| "stage_index exceeds u16::MAX".to_owned())?;
        let count_u16 =
            u16::try_from(count).map_err(|_| "stage layer count overflow".to_owned())?;
        let end_layer = cursor
            .checked_add(count_u16)
            .ok_or_else(|| "layer index overflow".to_owned())?;
        plan.push(PipelineStagePlan {
            stage_index,
            stage_count: stage_count_u16,
            start_layer: cursor,
            end_layer,
            owns_embedding: stage_index == 0,
            owns_lm_head: stage_index + 1 == stage_count_u16,
        });
        cursor = end_layer;
    }
    Ok(plan)
}

/// Group-wise symmetrically `i8`-quantized 3D activation payload for `sharbh/tensor/1`.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantizedActivationBlock {
    pub header: ActivationQuantHeader,
    pub scales: Vec<f32>,
    pub data: Vec<i8>,
}

/// Quantizes a finite `f32` activation tensor into symmetric group-wise `i8` values.
pub fn quantize_activation_group_i8(
    values: &[f32],
    seq_len: u32,
    hidden_dim: u32,
    group_size: u16,
    stage_index: u16,
) -> Result<QuantizedActivationBlock, String> {
    if group_size == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected = usize::try_from(seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(hidden_dim)
                .ok()
                .and_then(|h| s.checked_mul(h))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    if values.len() != expected {
        return Err(format!(
            "activation len {} does not match seq_len * hidden_dim ({expected})",
            values.len()
        ));
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err("activation tensor contains non-finite value (NaN/Inf)".to_owned());
    }

    let gs = usize::from(group_size);
    let num_groups = values.len().div_ceil(gs);
    let scales_count =
        u32::try_from(num_groups).map_err(|_| "scales_count overflows u32".to_owned())?;
    let mut scales = Vec::with_capacity(num_groups);
    let mut data = Vec::with_capacity(values.len());

    for chunk in values.chunks(gs) {
        let mut max_abs = 0.0f32;
        for &v in chunk {
            let a = v.abs();
            if a > max_abs {
                max_abs = a;
            }
        }
        let scale = if max_abs == 0.0 {
            1.0f32
        } else {
            max_abs / 127.0f32
        };
        scales.push(scale);
        for &v in chunk {
            let q = (v / scale).round().clamp(-127.0, 127.0) as i8;
            data.push(q);
        }
    }

    Ok(QuantizedActivationBlock {
        header: ActivationQuantHeader {
            seq_len,
            hidden_dim,
            group_size,
            stage_index,
            scales_count,
        },
        scales,
        data,
    })
}

/// Dequantizes a group-wise `i8` activation block back to `f32`.
pub fn dequantize_activation_group_i8(
    block: &QuantizedActivationBlock,
) -> Result<Vec<f32>, String> {
    let gs = usize::from(block.header.group_size);
    if gs == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected = usize::try_from(block.header.seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(block.header.hidden_dim)
                .ok()
                .and_then(|h| s.checked_mul(h))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    if block.data.len() != expected {
        return Err("quantized data length mismatch".to_owned());
    }
    let expected_groups = expected.div_ceil(gs);
    if block.scales.len() != expected_groups
        || usize::try_from(block.header.scales_count).ok() != Some(expected_groups)
    {
        return Err("quantized scales length mismatch".to_owned());
    }
    if block.scales.iter().any(|s| !s.is_finite() || *s <= 0.0) {
        return Err("quantized scale must be finite and > 0".to_owned());
    }

    let mut out = Vec::with_capacity(expected);
    for (g_idx, chunk) in block.data.chunks(gs).enumerate() {
        let scale = block.scales[g_idx];
        for &q in chunk {
            out.push(f32::from(q) * scale);
        }
    }
    Ok(out)
}
