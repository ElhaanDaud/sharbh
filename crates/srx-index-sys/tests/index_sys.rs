use srx_index_sys::{
    EMBEDDING_DIM, MAX_VECTOR_DIM, SQLITE_VEC_VERSION, VecSysError, cosine_similarity,
    decode_f32_le, encode_f32_le, ensure_vec_registered, init_count, normalize_l2,
};
use std::thread;

#[test]
fn v_idx_10_concurrent_registration_runs_once() {
    let mut handles = Vec::new();
    for _ in 0..8 {
        handles.push(thread::spawn(|| {
            let state = ensure_vec_registered();
            assert_eq!(state.version, SQLITE_VEC_VERSION);
            assert_eq!(state.registrations_attempted, 1);
        }));
    }
    for handle in handles {
        assert!(handle.join().is_ok());
    }
    assert_eq!(init_count(), 1);
}

#[test]
fn vector_math_and_le_codec_roundtrip() {
    let mut a = vec![0.0_f32; EMBEDDING_DIM];
    a[0] = 3.0;
    a[1] = 4.0;
    assert!(normalize_l2(&mut a).is_ok());
    let norm_sq: f32 = a.iter().map(|v| v * v).sum();
    assert!((norm_sq - 1.0).abs() < 1e-5);

    let mut b = vec![0.0_f32; EMBEDDING_DIM];
    b[0] = 1.0;
    let sim = cosine_similarity(&a, &b).unwrap_or_else(|e| panic!("cos: {e}"));
    assert!((sim - 0.6).abs() < 1e-5);

    let bytes = encode_f32_le(&a);
    let decoded = decode_f32_le(&bytes).unwrap_or_else(|e| panic!("decode: {e}"));
    assert_eq!(decoded, a);

    assert_eq!(
        decode_f32_le(&[1, 2, 3]),
        Err(VecSysError::InvalidByteLength(3))
    );
    assert_eq!(
        cosine_similarity(&[1.0], &[1.0, 2.0]),
        Err(VecSysError::DimensionMismatch { left: 1, right: 2 })
    );
    assert_eq!(normalize_l2(&mut [0.0, 0.0]), Err(VecSysError::ZeroNorm));
}

#[test]
fn rejects_non_finite_floats_caps_dims_and_avoids_f32_overflow() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            normalize_l2(&mut [bad, 1.0]),
            Err(VecSysError::NonFiniteValue)
        );
        assert_eq!(
            cosine_similarity(&[bad, 1.0], &[1.0, 0.0]),
            Err(VecSysError::NonFiniteValue)
        );
        assert_eq!(
            decode_f32_le(&bad.to_le_bytes()),
            Err(VecSysError::NonFiniteValue)
        );
    }

    let mut huge = [1e20_f32, 0.0_f32];
    assert!(normalize_l2(&mut huge).is_ok());
    assert!((huge[0] - 1.0).abs() < 1e-5);

    let mut tiny = [1e-20_f32, 0.0_f32];
    assert!(normalize_l2(&mut tiny).is_ok());
    assert!((tiny[0] - 1.0).abs() < 1e-5);

    let sim = cosine_similarity(&[1e20_f32, 0.0], &[1e20_f32, 0.0])
        .unwrap_or_else(|e| panic!("huge cos: {e}"));
    assert!((-1.0..=1.0).contains(&sim));
    assert!((sim - 1.0).abs() < 1e-5);

    let oversized = vec![0u8; (MAX_VECTOR_DIM + 1) * 4];
    assert_eq!(
        decode_f32_le(&oversized),
        Err(VecSysError::DimensionTooLarge {
            dim: MAX_VECTOR_DIM + 1,
            max: MAX_VECTOR_DIM
        })
    );
}
