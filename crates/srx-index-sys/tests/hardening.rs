#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-index-sys`.

use srx_index_sys::{
    MAX_VECTOR_DIM, VecSysError, cosine_similarity, decode_f32_le, normalize_l2, try_encode_f32_le,
};

#[test]
fn cosine_similarity_small_magnitude_empty_subnormal_and_extremes() {
    let sim_small = cosine_similarity(&[1e-20_f32, 0.0], &[1e-20_f32, 0.0]);
    match sim_small {
        Ok(v) => assert!((v - 1.0).abs() < 1e-5, "expected ~1.0, got {v}"),
        Err(e) => panic!("small-magnitude cosine failed: {e}"),
    }

    assert_eq!(cosine_similarity(&[], &[]), Err(VecSysError::ZeroNorm));
    assert_eq!(
        cosine_similarity(&[0.0, 0.0], &[1.0, 0.0]),
        Err(VecSysError::ZeroNorm)
    );
    let subnormal = f32::MIN_POSITIVE / 16.0;
    assert_eq!(
        cosine_similarity(&[subnormal, 0.0], &[1.0, 0.0]),
        Err(VecSysError::ZeroNorm)
    );

    assert_eq!(
        cosine_similarity(&[1.0], &[1.0, 2.0]),
        Err(VecSysError::DimensionMismatch { left: 1, right: 2 })
    );
    let big = vec![1.0_f32; MAX_VECTOR_DIM + 1];
    assert_eq!(
        cosine_similarity(&big, &big),
        Err(VecSysError::DimensionTooLarge {
            dim: MAX_VECTOR_DIM + 1,
            max: MAX_VECTOR_DIM
        })
    );

    let sim_max = cosine_similarity(&[f32::MAX, -f32::MAX], &[f32::MAX, -f32::MAX]);
    match sim_max {
        Ok(v) => assert!((-1.0..=1.0).contains(&v) && (v - 1.0).abs() < 1e-5),
        Err(e) => panic!("extreme cosine failed: {e}"),
    }
    let sim_opp = cosine_similarity(&[f32::MAX, -f32::MAX], &[-f32::MAX, f32::MAX]);
    match sim_opp {
        Ok(v) => assert!((-1.0..=1.0).contains(&v) && (v + 1.0).abs() < 1e-5),
        Err(e) => panic!("opposite extreme cosine failed: {e}"),
    }
}

#[test]
fn normalize_l2_preserves_input_on_error() {
    let mut nan_vec = [3.0_f32, f32::NAN, 4.0];
    assert_eq!(normalize_l2(&mut nan_vec), Err(VecSysError::NonFiniteValue));
    assert_eq!(nan_vec[0].to_bits(), 3.0_f32.to_bits());
    assert!(nan_vec[1].is_nan());
    assert_eq!(nan_vec[2].to_bits(), 4.0_f32.to_bits());

    let mut zero_vec = [0.0_f32, 0.0];
    assert_eq!(normalize_l2(&mut zero_vec), Err(VecSysError::ZeroNorm));
    assert_eq!(zero_vec, [0.0_f32, 0.0]);

    let mut over_vec = vec![1.0_f32; MAX_VECTOR_DIM + 1];
    assert_eq!(
        normalize_l2(&mut over_vec),
        Err(VecSysError::DimensionTooLarge {
            dim: MAX_VECTOR_DIM + 1,
            max: MAX_VECTOR_DIM
        })
    );
    assert_eq!(over_vec[0], 1.0_f32);
}

#[test]
fn try_encode_f32_le_validates_bounds_and_finiteness_and_roundtrips() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            try_encode_f32_le(&[1.0, bad]),
            Err(VecSysError::NonFiniteValue)
        );
    }
    let over = vec![0.5_f32; MAX_VECTOR_DIM + 1];
    assert_eq!(
        try_encode_f32_le(&over),
        Err(VecSysError::DimensionTooLarge {
            dim: MAX_VECTOR_DIM + 1,
            max: MAX_VECTOR_DIM
        })
    );

    let input = [1.5_f32, -2.25, 0.0, 42.0];
    let encoded = match try_encode_f32_le(&input) {
        Ok(b) => b,
        Err(e) => panic!("try_encode_f32_le failed: {e}"),
    };
    let decoded = match decode_f32_le(&encoded) {
        Ok(v) => v,
        Err(e) => panic!("decode_f32_le failed: {e}"),
    };
    assert_eq!(decoded, input);
}
