#![forbid(unsafe_code)]

//! Phase 2 wired `--dedicated` `PersonalFleet` pipeline-parallelism tests (`ADR-0022`).

use srx_llm::{
    PipelineRejectReason, check_wired_pipeline_gate, dequantize_activation_group_i8,
    plan_pipeline_stages, quantize_activation_group_i8,
};
use srx_proto::{DonorProfile, EgressTier, MeshTrustTier, WiredLinkMetrics};

#[test]
fn wired_pipeline_gate_enforces_all_prerequisites() {
    let ok_link = WiredLinkMetrics {
        wired: true,
        rtt_us: 1_500,
        bandwidth_mbps: 10_000,
    };
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Ok(())
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::AirgapLocal,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Err(PipelineRejectReason::AirgapForbidden)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::TeamPeer,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Err(PipelineRejectReason::TrustTierMustBePersonalFleet)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Opportunistic,
            ok_link,
        ),
        Err(PipelineRejectReason::DonorMustBeDedicated)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                wired: false,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::LinkNotWired)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                rtt_us: 2_001,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::RttExceeds2Ms)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                bandwidth_mbps: 4_999,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::BandwidthBelow5Gbps)
    );
}

#[test]
fn pipeline_planner_partitions_homogeneously_and_heterogeneously() -> Result<(), String> {
    let even = plan_pipeline_stages(64, &[16_384, 16_384, 16_384, 16_384])?;
    assert_eq!(even.len(), 4);
    assert!(even[0].owns_embedding && !even[0].owns_lm_head);
    assert!(!even[3].owns_embedding && even[3].owns_lm_head);
    let mut cursor = 0u16;
    for st in &even {
        assert_eq!(st.start_layer, cursor);
        assert_eq!(st.end_layer - st.start_layer, 16);
        cursor = st.end_layer;
    }
    assert_eq!(cursor, 64);

    let hetero = plan_pipeline_stages(40, &[8_192, 24_576])?;
    assert_eq!(hetero[0].start_layer, 0);
    assert_eq!(hetero[0].end_layer, hetero[1].start_layer);
    assert_eq!(hetero[1].end_layer, 40);
    assert!(hetero[1].end_layer - hetero[1].start_layer > hetero[0].end_layer);

    assert!(plan_pipeline_stages(2, &[1024, 1024, 1024]).is_err());
    assert!(plan_pipeline_stages(8, &[1024, 0]).is_err());
    Ok(())
}

#[test]
fn activation_group_i8_round_trips_and_rejects_non_finite() -> Result<(), String> {
    let values: Vec<f32> = (0..128).map(|i| (i as f32 - 64.0) * 0.25).collect();
    let block = quantize_activation_group_i8(&values, 4, 32, 16, 1)?;
    assert_eq!(block.header.scales_count, 8);
    let recon = dequantize_activation_group_i8(&block)?;
    let max_err = values
        .iter()
        .zip(recon.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    // Max dynamic range is 32.0; 1% = 0.32.
    assert!(max_err < 0.32, "round-trip error too large: {max_err}");

    let zeros = vec![0.0f32; 32];
    let zblock = quantize_activation_group_i8(&zeros, 2, 16, 8, 0)?;
    assert_eq!(dequantize_activation_group_i8(&zblock)?, zeros);

    assert!(quantize_activation_group_i8(&[f32::NAN; 4], 2, 2, 2, 0).is_err());
    assert!(quantize_activation_group_i8(&[f32::INFINITY; 4], 2, 2, 2, 0).is_err());
    Ok(())
}
