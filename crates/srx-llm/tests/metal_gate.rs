#![cfg(feature = "local-infer")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Wave 2 Apple Silicon Metal micro-benchmark gate for `QTensor::embedding`, static `F16` KV +
//! `candle_nn::ops::sdpa`, real Qwen2.5-3B speculative verify ratio `T(K)/T(1)`, and on-device
//! confidence-check latency.

use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
use candle_core::{DType, Device, IndexOp, Tensor};
use candle_transformers::models::quantized_qwen2;
use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::Path;
use std::time::Instant;

const DEFAULT_BENCH_MODEL: &str =
    "/Users/sarvex/Library/Caches/srx/bench/qwen2.5-coder-3b-instruct-q4_k_m.gguf";

fn median_ms(samples: &mut [f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    let mid = samples.len() / 2;
    if samples.len().is_multiple_of(2) {
        (samples[mid - 1] + samples[mid]) * 0.5
    } else {
        samples[mid]
    }
}

fn repeat_kv(x: &Tensor, n_rep: usize) -> candle_core::Result<Tensor> {
    if n_rep == 1 {
        return Ok(x.clone());
    }
    let (b_sz, n_kv_head, seq_len, head_dim) = x.dims4()?;
    x.unsqueeze(2)?
        .expand((b_sz, n_kv_head, n_rep, seq_len, head_dim))?
        .reshape((b_sz, n_kv_head * n_rep, seq_len, head_dim))
}

#[test]
fn wave2_cpu_qtensor_embedding_and_sdpa_smoke() -> Result<(), Box<dyn std::error::Error>> {
    let dev = Device::Cpu;
    let src = Tensor::randn(0.0f32, 0.2f32, (32, 64), &dev)?;
    let qemb = QTensor::quantize(&src, GgmlDType::Q8_0)?;
    let ids = Tensor::new(&[0u32, 3, 7, 31], &dev)?;

    let fast = qemb.embedding(&ids)?.to_vec2::<f32>()?;
    let ref_emb = qemb
        .dequantize(&dev)?
        .index_select(&ids, 0)?
        .to_vec2::<f32>()?;
    assert_eq!(fast.len(), ref_emb.len());
    let mut max_emb_diff = 0.0f32;
    for (row_a, row_b) in fast.iter().zip(ref_emb.iter()) {
        for (&a, &b) in row_a.iter().zip(row_b.iter()) {
            max_emb_diff = max_emb_diff.max((a - b).abs());
        }
    }
    assert!(max_emb_diff < 1e-4, "max_emb_diff={max_emb_diff}");

    // Compare static KV + slice_set + candle_nn::ops::sdpa against Tensor::cat + matmul GQA.
    let (n_head, n_kv_head, head_dim) = (4usize, 2usize, 64usize);
    let n_rep = n_head / n_kv_head;
    let scale = 1.0 / (head_dim as f32).sqrt();
    let base_len = 8usize;
    let max_len = 16usize;

    let k_init = Tensor::randn(0.0f32, 0.2f32, (1, n_kv_head, base_len, head_dim), &dev)?;
    let v_init = Tensor::randn(0.0f32, 0.2f32, (1, n_kv_head, base_len, head_dim), &dev)?;
    let k_new = Tensor::randn(0.0f32, 0.2f32, (1, n_kv_head, 1, head_dim), &dev)?;
    let v_new = Tensor::randn(0.0f32, 0.2f32, (1, n_kv_head, 1, head_dim), &dev)?;
    let q = Tensor::randn(0.0f32, 0.2f32, (1, n_head, 1, head_dim), &dev)?;

    // Naive Tensor::cat path (matches candle-transformers quantized_qwen2).
    let k_cat = Tensor::cat(&[&k_init, &k_new], 2)?;
    let v_cat = Tensor::cat(&[&v_init, &v_new], 2)?;
    let k_rep = repeat_kv(&k_cat, n_rep)?;
    let v_rep = repeat_kv(&v_cat, n_rep)?;
    let att = (q.matmul(&k_rep.t()?)? * f64::from(scale))?;
    let att = candle_nn::ops::softmax_last_dim(&att)?;
    let ref_out = att
        .matmul(&v_rep.contiguous()?)?
        .flatten_all()?
        .to_vec1::<f32>()?;

    // Static KV buffer + slice_set + narrow matches Tensor::cat on CPU (candle-nn sdpa is Metal-only).
    let k_buf = Tensor::zeros((1, n_kv_head, max_len, head_dim), DType::F32, &dev)?;
    let v_buf = Tensor::zeros((1, n_kv_head, max_len, head_dim), DType::F32, &dev)?;
    k_buf.slice_set(&k_init, 2, 0)?;
    v_buf.slice_set(&v_init, 2, 0)?;
    k_buf.slice_set(&k_new, 2, base_len)?;
    v_buf.slice_set(&v_new, 2, base_len)?;
    let k_view = k_buf.narrow(2, 0, base_len + 1)?;
    let v_view = v_buf.narrow(2, 0, base_len + 1)?;
    let k_view_rep = repeat_kv(&k_view, n_rep)?;
    let v_view_rep = repeat_kv(&v_view, n_rep)?;
    let att_static = (q.matmul(&k_view_rep.t()?)? * f64::from(scale))?;
    let att_static = candle_nn::ops::softmax_last_dim(&att_static)?;
    let static_out = att_static
        .matmul(&v_view_rep.contiguous()?)?
        .flatten_all()?
        .to_vec1::<f32>()?;

    let mut max_attn_diff = 0.0f32;
    for (&a, &b) in static_out.iter().zip(ref_out.iter()) {
        max_attn_diff = max_attn_diff.max((a - b).abs());
    }
    assert!(max_attn_diff < 1e-4, "max_attn_diff={max_attn_diff}");
    Ok(())
}

#[test]
#[ignore]
fn wave2_metal_microbenchmark_gate() -> Result<(), Box<dyn std::error::Error>> {
    let model_path_str =
        std::env::var("SRX_BENCH_MODEL").unwrap_or_else(|_| DEFAULT_BENCH_MODEL.to_owned());
    let model_path = Path::new(&model_path_str);
    if !model_path.is_file() {
        return Err(format!("benchmark model not found: {}", model_path.display()).into());
    }

    let device = if cfg!(feature = "local-infer-metal") {
        Device::new_metal(0)?
    } else {
        Device::Cpu
    };
    let dev_label = if device.is_metal() { "metal" } else { "cpu" };

    let mut file = File::open(model_path)?;
    let ct = gguf_file::Content::read(&mut file)?;

    // --- Gate 2A: QTensor::embedding vs eager F32 dequantize ---
    let qemb = ct.tensor(&mut file, "token_embd.weight", &device)?;
    let qtensor_storage_bytes = qemb.storage_size_in_bytes();
    let elem_count = qemb.shape().elem_count();
    let dequant_f32_bytes = elem_count * 4;
    let rss_savings_mib =
        (dequant_f32_bytes.saturating_sub(qtensor_storage_bytes)) as f64 / (1024.0 * 1024.0);
    let dequant_f32 = qemb.dequantize(&device)?;

    let ids_1 = Tensor::new(&[42u32], &device)?;
    let ids_256_vec: Vec<u32> = (0..256u32).map(|i| (i * 17 + 3) % 1024).collect();
    let ids_256 = Tensor::new(ids_256_vec.as_slice(), &device)?;
    device.synchronize()?;

    let bench_emb = |ids: &Tensor, is_qtensor: bool| -> Result<f64, candle_core::Error> {
        for _ in 0..5 {
            let _ = if is_qtensor {
                qemb.embedding(ids)?
            } else {
                dequant_f32.index_select(ids, 0)?
            };
        }
        device.synchronize()?;
        let mut samples = Vec::with_capacity(30);
        for _ in 0..30 {
            let t0 = Instant::now();
            let _ = if is_qtensor {
                qemb.embedding(ids)?
            } else {
                dequant_f32.index_select(ids, 0)?
            };
            device.synchronize()?;
            samples.push(t0.elapsed().as_secs_f64() * 1_000.0);
        }
        Ok(median_ms(&mut samples))
    };

    let qemb_seq1_ms = bench_emb(&ids_1, true)?;
    let f32_seq1_ms = bench_emb(&ids_1, false)?;
    let qemb_seq256_ms = bench_emb(&ids_256, true)?;
    let f32_seq256_ms = bench_emb(&ids_256, false)?;

    drop(dequant_f32);
    drop(qemb);
    device.synchronize()?;

    // --- Gate 2B: Preallocated F16 KV + sdpa vs Tensor::cat F32 attention (36 layers) ---
    let (layers, n_head, n_kv_head, head_dim) = (36usize, 16usize, 2usize, 128usize);
    let n_rep = n_head / n_kv_head;
    let scale = 1.0 / (head_dim as f32).sqrt();
    let mut kv_results = Vec::new();

    for kv_len in [128usize, 1_024, 4_096] {
        let max_len = kv_len + 32;
        let q_f32 = Tensor::randn(0.0f32, 0.1f32, (1, n_head, 1, head_dim), &device)?;
        let k_new_f32 = Tensor::randn(0.0f32, 0.1f32, (1, n_kv_head, 1, head_dim), &device)?;
        let v_new_f32 = Tensor::randn(0.0f32, 0.1f32, (1, n_kv_head, 1, head_dim), &device)?;
        let mut k_cat_cache =
            Tensor::randn(0.0f32, 0.1f32, (1, n_kv_head, kv_len, head_dim), &device)?;
        let mut v_cat_cache =
            Tensor::randn(0.0f32, 0.1f32, (1, n_kv_head, kv_len, head_dim), &device)?;
        device.synchronize()?;

        for _ in 0..3 {
            let k_step = Tensor::cat(&[&k_cat_cache, &k_new_f32], 2)?;
            let v_step = Tensor::cat(&[&v_cat_cache, &v_new_f32], 2)?;
            let kr = repeat_kv(&k_step, n_rep)?;
            let vr = repeat_kv(&v_step, n_rep)?;
            let att = (q_f32.matmul(&kr.t()?)? * f64::from(scale))?;
            let att = candle_nn::ops::softmax_last_dim(&att)?;
            let _ = att.matmul(&vr.contiguous()?)?;
        }
        device.synchronize()?;

        let mut cat_samples = Vec::with_capacity(10);
        for _ in 0..10 {
            let t0 = Instant::now();
            for _ in 0..layers {
                let k_step = Tensor::cat(&[&k_cat_cache, &k_new_f32], 2)?;
                let v_step = Tensor::cat(&[&v_cat_cache, &v_new_f32], 2)?;
                let kr = repeat_kv(&k_step, n_rep)?;
                let vr = repeat_kv(&v_step, n_rep)?;
                let att = (q_f32.matmul(&kr.t()?)? * f64::from(scale))?;
                let att = candle_nn::ops::softmax_last_dim(&att)?;
                let _ = att.matmul(&vr.contiguous()?)?;
            }
            device.synchronize()?;
            cat_samples.push(t0.elapsed().as_secs_f64() * 1_000.0);
        }
        let cat_f32_ms = median_ms(&mut cat_samples);
        k_cat_cache = k_cat_cache.narrow(2, 0, 1)?;
        v_cat_cache = v_cat_cache.narrow(2, 0, 1)?;
        drop(k_cat_cache);
        drop(v_cat_cache);

        let q_f16 = q_f32.to_dtype(DType::F16)?;
        let k_new_f16 = k_new_f32.to_dtype(DType::F16)?;
        let v_new_f16 = v_new_f32.to_dtype(DType::F16)?;
        let k_buf = Tensor::zeros((1, n_kv_head, max_len, head_dim), DType::F16, &device)?;
        let v_buf = Tensor::zeros((1, n_kv_head, max_len, head_dim), DType::F16, &device)?;
        device.synchronize()?;

        for _ in 0..3 {
            k_buf.slice_set(&k_new_f16, 2, kv_len)?;
            v_buf.slice_set(&v_new_f16, 2, kv_len)?;
            let kv = k_buf.narrow(2, 0, kv_len + 1)?;
            let vv = v_buf.narrow(2, 0, kv_len + 1)?;
            let _ = candle_nn::ops::sdpa(&q_f16, &kv, &vv, None, false, scale, 1.0)?;
        }
        device.synchronize()?;

        let mut sdpa_samples = Vec::with_capacity(10);
        for _ in 0..10 {
            let t0 = Instant::now();
            for _ in 0..layers {
                k_buf.slice_set(&k_new_f16, 2, kv_len)?;
                v_buf.slice_set(&v_new_f16, 2, kv_len)?;
                let kv = k_buf.narrow(2, 0, kv_len + 1)?;
                let vv = v_buf.narrow(2, 0, kv_len + 1)?;
                let _ = candle_nn::ops::sdpa(&q_f16, &kv, &vv, None, false, scale, 1.0)?;
            }
            device.synchronize()?;
            sdpa_samples.push(t0.elapsed().as_secs_f64() * 1_000.0);
        }
        let static_f16_sdpa_ms = median_ms(&mut sdpa_samples);
        let sdpa_speedup_x = if static_f16_sdpa_ms > 0.0 {
            cat_f32_ms / static_f16_sdpa_ms
        } else {
            0.0
        };
        kv_results.push(serde_json::json!({
            "kv_len": kv_len,
            "cat_f32_ms": (cat_f32_ms * 100.0).round() / 100.0,
            "static_f16_sdpa_ms": (static_f16_sdpa_ms * 100.0).round() / 100.0,
            "sdpa_speedup_x": (sdpa_speedup_x * 100.0).round() / 100.0,
        }));
    }

    // --- Gate 2C: Real Qwen2.5-3B speculative verify ratio T(K) / T(1) ---
    file.seek(SeekFrom::Start(0))?;
    let ct_full = gguf_file::Content::read(&mut file)?;
    let mut model = quantized_qwen2::ModelWeights::from_gguf(ct_full, &mut file, &device)?;

    let prefill_ids: Vec<u32> = (0..512u32).map(|i| (i * 13 + 7) % 1024).collect();
    let prefill_t = Tensor::new(prefill_ids.as_slice(), &device)?.unsqueeze(0)?;

    let mut verify_ms = serde_json::Map::new();
    let mut t_k1_ms = 0.0f64;
    for k in [1usize, 2, 4, 5, 8] {
        model.clear_kv_cache();
        let _ = model.forward(&prefill_t, 0)?;
        device.synchronize()?;

        let mut pos = prefill_ids.len();
        let step_ids: Vec<u32> = (0..k as u32).map(|i| i + 10).collect();
        let step_t = Tensor::new(step_ids.as_slice(), &device)?.unsqueeze(0)?;
        for _ in 0..3 {
            let _ = model.forward(&step_t, pos)?;
            device.synchronize()?;
            pos += k;
        }
        let mut samples = Vec::with_capacity(12);
        for _ in 0..12 {
            let t0 = Instant::now();
            let _ = model.forward(&step_t, pos)?;
            device.synchronize()?;
            samples.push(t0.elapsed().as_secs_f64() * 1_000.0);
            pos += k;
        }
        let med = median_ms(&mut samples);
        if k == 1 {
            t_k1_ms = med;
        }
        verify_ms.insert(
            format!("k{k}"),
            serde_json::json!((med * 100.0).round() / 100.0),
        );
    }
    let ratio = |key: &str| -> f64 {
        let v = verify_ms
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        if t_k1_ms > 0.0 {
            ((v / t_k1_ms) * 1000.0).round() / 1000.0
        } else {
            0.0
        }
    };
    let ratio_k2 = ratio("k2");
    let ratio_k4 = ratio("k4");
    let ratio_k5 = ratio("k5");
    let ratio_k8 = ratio("k8");
    let wave4_speculative_go = ratio_k5 > 0.0 && ratio_k5 <= 1.35;

    // --- Gate 2D: On-device confidence checks on [151_936] F32 logits ---
    drop(model);
    device.synchronize()?;
    let logits = Tensor::randn(0.0f32, 3.0f32, (151_936,), &device)?;
    device.synchronize()?;

    let mut argmax_samples = Vec::with_capacity(50);
    let mut entropy_samples = Vec::with_capacity(50);
    let mut top2_samples = Vec::with_capacity(50);
    let mut readback_samples = Vec::with_capacity(50);

    let min_val = Tensor::new(f32::NEG_INFINITY, &device)?;
    for _ in 0..5 {
        let _ = logits.argmax(0)?.to_scalar::<u32>()?;
        let lp = candle_nn::ops::log_softmax(&logits, 0)?;
        let _ = (lp.exp()? * &lp)?.sum(0)?.neg()?.to_scalar::<f32>()?;
        let _ = logits.max(0)?.to_scalar::<f32>()?;
        let _ = logits.to_vec1::<f32>()?;
    }
    device.synchronize()?;

    for _ in 0..50 {
        let t0 = Instant::now();
        let _ = logits.argmax(0)?.to_scalar::<u32>()?;
        device.synchronize()?;
        argmax_samples.push(t0.elapsed().as_secs_f64() * 1_000.0);

        let t1 = Instant::now();
        let lp = candle_nn::ops::log_softmax(&logits, 0)?;
        let _ = (lp.exp()? * &lp)?.sum(0)?.neg()?.to_scalar::<f32>()?;
        device.synchronize()?;
        entropy_samples.push(t1.elapsed().as_secs_f64() * 1_000.0);

        let t2 = Instant::now();
        let max_idx = logits.argmax(0)?;
        let max1_idx = max_idx.to_scalar::<u32>()?;
        let max1 = logits.i(max1_idx as usize)?.to_scalar::<f32>()?;
        let masked = logits.copy()?;
        let idx_t = Tensor::new(&[max1_idx], &device)?;
        masked.scatter_set(&idx_t, &min_val.reshape((1,))?, 0)?;
        let _ = (max1 - masked.max(0)?.to_scalar::<f32>()?).abs();
        device.synchronize()?;
        top2_samples.push(t2.elapsed().as_secs_f64() * 1_000.0);

        let t3 = Instant::now();
        let _ = logits.to_vec1::<f32>()?;
        device.synchronize()?;
        readback_samples.push(t3.elapsed().as_secs_f64() * 1_000.0);
    }

    let report = serde_json::json!({
        "device": dev_label,
        "model": model_path_str,
        "gate_2a_embedding": {
            "qtensor_storage_bytes": qtensor_storage_bytes,
            "dequant_f32_bytes": dequant_f32_bytes,
            "rss_savings_mib": (rss_savings_mib * 100.0).round() / 100.0,
            "qemb_seq1_ms": (qemb_seq1_ms * 1000.0).round() / 1000.0,
            "f32_seq1_ms": (f32_seq1_ms * 1000.0).round() / 1000.0,
            "qemb_seq256_ms": (qemb_seq256_ms * 1000.0).round() / 1000.0,
            "f32_seq256_ms": (f32_seq256_ms * 1000.0).round() / 1000.0,
        },
        "gate_2b_attention_36l": kv_results,
        "gate_2c_speculative_verify": {
            "median_ms": verify_ms,
            "ratio_k2": ratio_k2,
            "ratio_k4": ratio_k4,
            "ratio_k5": ratio_k5,
            "ratio_k8": ratio_k8,
            "threshold_k5": 1.35,
            "wave4_speculative_go": wave4_speculative_go,
        },
        "gate_2d_confidence_151936": {
            "argmax_only_ms": (median_ms(&mut argmax_samples) * 1000.0).round() / 1000.0,
            "gpu_entropy_ms": (median_ms(&mut entropy_samples) * 1000.0).round() / 1000.0,
            "top2_margin_ms": (median_ms(&mut top2_samples) * 1000.0).round() / 1000.0,
            "cpu_readback_ms": (median_ms(&mut readback_samples) * 1000.0).round() / 1000.0,
        }
    });
    println!("WAVE2_METAL_GATE_JSON={report}");
    Ok(())
}
