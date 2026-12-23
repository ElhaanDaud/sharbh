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

#[cfg(feature = "local-infer")]
#[test]
fn gqa_stage_validates_bounds_and_quantized_handoff_shape() -> Result<(), Box<dyn std::error::Error>>
{
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{ArchSpec, kv::KvSlot, validate_stage_plan};
    use srx_proto::PipelineStagePlan;

    let spec = ArchSpec {
        arch: "qwen2".to_owned(),
        block_count: 32,
        embedding_length: 64,
        head_count: 4,
        head_count_kv: 2,
        head_dim: 16,
        context_length: 1024,
        rms_norm_eps: 1e-5,
        rope_freq_base: 10_000.0,
        rope_is_neox: true,
        sliding_window: None,
    };

    let stages = plan_pipeline_stages(32, &[8_192, 8_192])?;
    for st in &stages {
        let (s, e) = validate_stage_plan(&spec, st)?;
        assert_eq!(s, usize::from(st.start_layer));
        assert_eq!(e, usize::from(st.end_layer));
    }

    let empty = PipelineStagePlan {
        stage_index: 0,
        stage_count: 1,
        start_layer: 4,
        end_layer: 4,
        owns_embedding: false,
        owns_lm_head: false,
    };
    let inverted = PipelineStagePlan {
        start_layer: 8,
        end_layer: 4,
        ..empty
    };
    let oob = PipelineStagePlan {
        start_layer: 16,
        end_layer: 33,
        ..empty
    };
    assert!(validate_stage_plan(&spec, &empty).is_err());
    assert!(validate_stage_plan(&spec, &inverted).is_err());
    assert!(validate_stage_plan(&spec, &oob).is_err());

    let mut kv = KvSlot::new(16, 2, 16, 64, DType::F32, Device::Cpu);
    kv.commit_hidden_positions(4, 0);
    assert_eq!(kv.valid_len(), 4);
    kv.commit_hidden_positions(1, 4);
    assert_eq!(kv.valid_len(), 5);

    let data: Vec<f32> = (0..(4 * 64)).map(|i| (i as f32 - 128.0) * 0.125).collect();
    let hidden = Tensor::from_vec(data.clone(), (1, 4, 64), &Device::Cpu)?;
    let flat = hidden.flatten_all()?.to_vec1::<f32>()?;
    let block = quantize_activation_group_i8(&flat, 4, 64, 16, 0)?;
    let recon = dequantize_activation_group_i8(&block)?;
    let recon_tensor = Tensor::from_vec(recon.clone(), (1, 4, 64), &Device::Cpu)?;
    assert_eq!(recon_tensor.dims3()?, (1, 4, 64));

    let max_err = data
        .iter()
        .zip(recon.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    // Max dynamic range is 32.0; 1% = 0.32.
    assert!(max_err < 0.32, "stage handoff error too large: {max_err}");
    Ok(())
}
