#![cfg(feature = "local-infer")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Wave 3 parity and two-slot KV tests for the native pure-Rust GQA decoder (`gqa.rs` + `kv.rs`).

use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
use candle_core::{DType, Device, Tensor};
use srx_llm::LlmError;
use srx_llm::gguf_engine::{KvBackend, LoadedGgufModel};
use srx_llm::kv::{KvQuant, SLOT_EDIT_PREDICT, SLOT_FOREGROUND};
use srx_llm::{
    CacheMissReason, CacheRetention, CancelToken, GrammarConstraint, ModelIntent, WorkerInferReq,
};
use std::path::{Path, PathBuf};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() % 1_000_000_000) as u64)
        .unwrap_or(0);
    let pid = std::process::id();
    let dir = PathBuf::from(format!("/tmp/srx-gqa-{tag}-{pid}-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn tiny_vocab_values(vocab_size: usize) -> (Vec<gguf_file::Value>, Vec<gguf_file::Value>) {
    let mut vocab = vec![
        "<|bos|>".to_owned(),
        "<|eos|>".to_owned(),
        "h".to_owned(),
        "e".to_owned(),
        "l".to_owned(),
        "o".to_owned(),
        "_".to_owned(),
        "w".to_owned(),
        "r".to_owned(),
        "d".to_owned(),
        "t".to_owned(),
        "i".to_owned(),
        "a".to_owned(),
    ];
    while vocab.len() < vocab_size {
        vocab.push(format!("x{}", vocab.len()));
    }
    let vals = vocab.into_iter().map(gguf_file::Value::String).collect();
    let types = (0..vocab_size)
        .map(|i| gguf_file::Value::I32(if i < 2 { 3 } else { 1 }))
        .collect();
    (vals, types)
}

fn det_q8(rows: usize, cols: usize, seed: f32) -> QTensor {
    let len = rows * cols;
    let data: Vec<f32> = (0..len)
        .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.08)
        .collect();
    let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)
        .unwrap_or_else(|e| panic!("det_q8 tensor: {e}"));
    QTensor::quantize(&t, GgmlDType::Q8_0).unwrap_or_else(|e| panic!("quantize Q8_0: {e}"))
}

fn norm_f32(len: usize, seed: f32) -> QTensor {
    let data: Vec<f32> = (0..len)
        .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
        .collect();
    let t =
        Tensor::from_vec(data, len, &Device::Cpu).unwrap_or_else(|e| panic!("norm tensor: {e}"));
    QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
}

fn bias_f32(len: usize, seed: f32) -> QTensor {
    let data: Vec<f32> = (0..len)
        .map(|i| (((i as f32) * 0.23 + seed).sin()) * 0.03)
        .collect();
    let t =
        Tensor::from_vec(data, len, &Device::Cpu).unwrap_or_else(|e| panic!("bias tensor: {e}"));
    QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
}

fn write_synthetic_gguf(path: &Path, arch: &str) {
    const VOCAB: usize = 64;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const KV_HEADS: usize = 1;
    const Q_DIM: usize = HEADS * HEAD_DIM; // 64
    const KV_DIM: usize = KV_HEADS * HEAD_DIM; // 32
    let hidden: usize = if arch == "qwen3" { 32 } else { 64 };
    let inter: usize = 128;

    let (vocab_vals, token_types) = tiny_vocab_values(VOCAB);
    let prefix = match arch {
        "llama" | "mistral" => "llama",
        "qwen2" => "qwen2",
        "qwen3" => "qwen3",
        other => panic!("unexpected arch {other}"),
    };

    let mut metadata: Vec<(String, gguf_file::Value)> = vec![
        (
            "general.architecture".to_owned(),
            gguf_file::Value::String(arch.to_owned()),
        ),
        (
            format!("{prefix}.attention.head_count"),
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            format!("{prefix}.attention.head_count_kv"),
            gguf_file::Value::U32(KV_HEADS as u32),
        ),
        (format!("{prefix}.block_count"), gguf_file::Value::U32(1)),
        (
            format!("{prefix}.embedding_length"),
            gguf_file::Value::U32(hidden as u32),
        ),
        (
            format!("{prefix}.context_length"),
            gguf_file::Value::U32(256),
        ),
        (
            format!("{prefix}.attention.layer_norm_rms_epsilon"),
            gguf_file::Value::F32(1e-5),
        ),
        (
            format!("{prefix}.rope.freq_base"),
            gguf_file::Value::F32(10_000.0),
        ),
        (
            "tokenizer.ggml.model".to_owned(),
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        (
            "tokenizer.ggml.pre".to_owned(),
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        (
            "tokenizer.ggml.tokens".to_owned(),
            gguf_file::Value::Array(vocab_vals),
        ),
        (
            "tokenizer.ggml.merges".to_owned(),
            gguf_file::Value::Array(Vec::new()),
        ),
        (
            "tokenizer.ggml.token_type".to_owned(),
            gguf_file::Value::Array(token_types),
        ),
        (
            "tokenizer.ggml.bos_token_id".to_owned(),
            gguf_file::Value::U32(0),
        ),
        (
            "tokenizer.ggml.eos_token_id".to_owned(),
            gguf_file::Value::U32(1),
        ),
    ];
    if arch == "llama" {
        metadata.push((
            "llama.rope.dimension_count".to_owned(),
            gguf_file::Value::U32(HEAD_DIM as u32),
        ));
    }
    if arch == "qwen3" {
        metadata.push(("general.dtype".to_owned(), gguf_file::Value::U32(0)));
        metadata.push((
            "qwen3.attention.key_length".to_owned(),
            gguf_file::Value::U32(HEAD_DIM as u32),
        ));
    }
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (k.as_str(), v)).collect();

    let mut named: Vec<(&str, QTensor)> = vec![
        ("token_embd.weight", det_q8(VOCAB, hidden, 0.1)),
        ("output_norm.weight", norm_f32(hidden, 0.2)),
        ("blk.0.attn_norm.weight", norm_f32(hidden, 0.3)),
        ("blk.0.ffn_norm.weight", norm_f32(hidden, 0.4)),
        ("blk.0.attn_q.weight", det_q8(Q_DIM, hidden, 0.5)),
        ("blk.0.attn_k.weight", det_q8(KV_DIM, hidden, 0.6)),
        ("blk.0.attn_v.weight", det_q8(KV_DIM, hidden, 0.7)),
        ("blk.0.attn_output.weight", det_q8(hidden, Q_DIM, 0.8)),
        ("blk.0.ffn_gate.weight", det_q8(inter, hidden, 0.9)),
        ("blk.0.ffn_up.weight", det_q8(inter, hidden, 1.0)),
        ("blk.0.ffn_down.weight", det_q8(hidden, inter, 1.1)),
    ];
    // Omit output.weight for qwen3 to test tied token_embd.weight Arc sharing.
    if arch != "qwen3" {
        named.push(("output.weight", det_q8(VOCAB, hidden, 0.15)));
    }
    if arch == "qwen2" {
        named.push(("blk.0.attn_q.bias", bias_f32(Q_DIM, 2.1)));
        named.push(("blk.0.attn_k.bias", bias_f32(KV_DIM, 2.2)));
        named.push(("blk.0.attn_v.bias", bias_f32(KV_DIM, 2.3)));
    }
    if arch == "qwen3" {
        named.push(("blk.0.attn_q_norm.weight", norm_f32(HEAD_DIM, 3.1)));
        named.push(("blk.0.attn_k_norm.weight", norm_f32(HEAD_DIM, 3.2)));
    }

    let tensor_refs: Vec<(&str, &QTensor)> = named.iter().map(|(k, v)| (*k, v)).collect();
    let mut file =
        std::fs::File::create(path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
    gguf_file::write(&mut file, &metadata_refs, &tensor_refs)
        .unwrap_or_else(|e| panic!("write gguf {}: {e}", path.display()));
}

fn max_abs_diff(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "logit length mismatch");
    let mut max_d = 0.0f32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        assert!(x.is_finite(), "native logit non-finite: {x}");
        assert!(y.is_finite(), "legacy logit non-finite: {y}");
        max_d = max_d.max((x - y).abs());
    }
    max_d
}

fn argmax_slice(xs: &[f32]) -> usize {
    let mut best_i = 0usize;
    let mut best_v = f32::NEG_INFINITY;
    for (i, &v) in xs.iter().enumerate() {
        if v > best_v {
            best_v = v;
            best_i = i;
        }
    }
    best_i
}

#[test]
fn gqa_native_matches_legacy_across_llama_qwen2_qwen3() {
    let dir = temp_dir("parity");
    let tol = if cfg!(feature = "local-infer-metal") {
        1.5e-2f32
    } else {
        1e-3f32
    };

    for arch in ["llama", "qwen2", "qwen3"] {
        let gguf_path = dir.join(format!("{arch}.gguf"));
        write_synthetic_gguf(&gguf_path, arch);

        let mut native = LoadedGgufModel::load_with_backend(&gguf_path, KvBackend::Native)
            .unwrap_or_else(|e| panic!("load native {arch}: {e}"));
        let mut legacy = LoadedGgufModel::load_with_backend(&gguf_path, KvBackend::Legacy)
            .unwrap_or_else(|e| panic!("load legacy {arch}: {e}"));
        assert_eq!(native.backend_label(), "native");
        assert_eq!(legacy.backend_label(), "legacy");

        // 1. Prefill index_pos == 0, seq_len == 5.
        let p0 = [2u32, 3, 4, 5, 6];
        let n0 = native
            .forward_raw_logits(&p0, 0, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("native p0 {arch}: {e}"));
        let l0 = legacy
            .forward_raw_logits(&p0, 0, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("legacy p0 {arch}: {e}"));
        let d0 = max_abs_diff(&n0, &l0);
        assert!(d0 < tol, "{arch} prefill p0 max_abs_diff={d0} >= {tol}");

        // 2. Chunked / suffix prefill index_pos == 5, seq_len == 4 (rectangular mask on Metal SDPA).
        let p1 = [7u32, 8, 9, 10];
        let n1 = native
            .forward_raw_logits(&p1, 5, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("native p1 {arch}: {e}"));
        let l1 = legacy
            .forward_raw_logits(&p1, 5, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("legacy p1 {arch}: {e}"));
        let d1 = max_abs_diff(&n1, &l1);
        assert!(
            d1 < tol,
            "{arch} suffix prefill p1 max_abs_diff={d1} >= {tol}"
        );

        // 3. Single-token decode index_pos == 9, seq_len == 1 (vector SDPA on Metal).
        let p2 = [11u32];
        let n2 = native
            .forward_raw_logits(&p2, 9, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("native p2 {arch}: {e}"));
        let l2 = legacy
            .forward_raw_logits(&p2, 9, SLOT_FOREGROUND)
            .and_then(|t| {
                t.to_vec1::<f32>()
                    .map_err(|e| srx_llm::LlmError::TransportFailed {
                        detail: e.to_string(),
                    })
            })
            .unwrap_or_else(|e| panic!("legacy p2 {arch}: {e}"));
        let d2 = max_abs_diff(&n2, &l2);
        assert!(d2 < tol, "{arch} decode p2 max_abs_diff={d2} >= {tol}");

        eprintln!(
            "gqa_parity[{arch}/{}]: d0={d0:.6} d1={d1:.6} d2={d2:.6}",
            native.device_label()
        );

        if !cfg!(feature = "local-infer-metal") {
            assert_eq!(argmax_slice(&n0), argmax_slice(&l0), "{arch} p0 argmax");
            assert_eq!(argmax_slice(&n1), argmax_slice(&l1), "{arch} p1 argmax");
            assert_eq!(argmax_slice(&n2), argmax_slice(&l2), "{arch} p2 argmax");
        }

        // Verify greedy generate_stream runs cleanly on both and matches token-for-token on CPU.
        native.clear_kv_cache();
        legacy.clear_kv_cache();
        let req = WorkerInferReq {
            req_id: 1,
            model_label: arch.to_owned(),
            prompt: "hello".to_owned(),
            max_tokens: 4,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::EditPredict,
            cache_retention: CacheRetention::Default,
        };
        let mut n_text = String::new();
        let mut l_text = String::new();
        native
            .generate_stream(&req, &CancelToken::new(), |ch| {
                n_text.push_str(&ch.text_delta)
            })
            .unwrap_or_else(|e| panic!("native stream {arch}: {e}"));
        legacy
            .generate_stream(&req, &CancelToken::new(), |ch| {
                l_text.push_str(&ch.text_delta)
            })
            .unwrap_or_else(|e| panic!("legacy stream {arch}: {e}"));
        if !cfg!(feature = "local-infer-metal") {
            assert_eq!(n_text, l_text, "{arch} greedy stream mismatch");
        }
    }

    // Smoke-check tensor dtype import wasn't unused warning on Metal.
    let _ = DType::F32;
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn native_partial_prefix_lcp_rewind_and_two_slot_isolation() {
    let dir = temp_dir("slots");
    let gguf_path = dir.join("llama.gguf");
    write_synthetic_gguf(&gguf_path, "llama");

    let mut model = LoadedGgufModel::load_with_backend(&gguf_path, KvBackend::Native)
        .unwrap_or_else(|e| panic!("load native llama: {e}"));

    let run =
        |m: &mut LoadedGgufModel, req_id: u64, prompt: &str, intent: ModelIntent, max_tok: u32| {
            let mut text = String::new();
            let mut usage = None;
            m.generate_stream(
                &WorkerInferReq {
                    req_id,
                    model_label: "llama".to_owned(),
                    prompt: prompt.to_owned(),
                    max_tokens: max_tok,
                    grammar: GrammarConstraint::None,
                    intent,
                    cache_retention: CacheRetention::Default,
                },
                &CancelToken::new(),
                |ch| {
                    text.push_str(&ch.text_delta);
                    if let Some(u) = ch.usage {
                        usage = Some(u);
                    }
                },
            )
            .unwrap_or_else(|e| panic!("run {req_id}: {e}"));
            (
                text,
                usage.unwrap_or_else(|| panic!("missing usage {req_id}")),
            )
        };

    // Baseline cold run of "hello_there".
    let (cold_text, cold_usage) = run(&mut model, 1, "hello_there", ModelIntent::Quick, 4);
    assert_eq!(cold_usage.cached_input_tokens, 0);
    model.clear_kv_cache();
    assert_eq!(model.kv_stats().map(|s| s.kv_cache_bytes), Some(0));

    // Turn 1: populate Slot 1 with "hello_world".
    let (_, u1) = run(&mut model, 2, "hello_world", ModelIntent::Quick, 3);
    assert_eq!(u1.cached_input_tokens, 0);

    // Turn 2: diverging prompt "hello_there" reuses leading "hello_" prefix via O(1) truncate.
    let (warm_text, u2) = run(&mut model, 3, "hello_there", ModelIntent::Quick, 4);
    assert!(
        u2.cached_input_tokens > 0 && u2.cached_input_tokens < u2.input_tokens,
        "expected partial LCP reuse, got {u2:?}"
    );
    assert_eq!(
        warm_text, cold_text,
        "partial LCP output drifted from cold run"
    );

    // Turn 3: exact-match prompt rewinds 1 token (pos = matched - 1).
    let (exact_text, u3) = run(&mut model, 4, "hello_there", ModelIntent::Quick, 4);
    assert_eq!(
        u3.cached_input_tokens,
        u3.input_tokens.saturating_sub(1),
        "expected exact-match 1-token rewind, got {u3:?}"
    );
    assert_eq!(
        exact_text, cold_text,
        "exact rewind output drifted from cold run"
    );

    // Turn 4: EditPredict runs on Slot 0 without evicting Slot 1.
    let (_, _) = run(&mut model, 5, "edit", ModelIntent::EditPredict, 2);
    assert_eq!(
        model.kv_stats().map(|s| s.slot_id),
        Some(SLOT_EDIT_PREDICT as u8)
    );

    // Turn 5: foreground continuation on Slot 1 still reuses warm prefix!
    let (_, u5) = run(&mut model, 6, "hello_therea", ModelIntent::Quick, 2);
    assert!(
        u5.cached_input_tokens > 0,
        "expected Slot 1 preserved after EditPredict on Slot 0, got {u5:?}"
    );

    model.clear_kv_cache();
    assert_eq!(model.kv_stats().map(|s| s.kv_cache_bytes), Some(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cache_retention_none_preserves_slot1_kv_and_prefix_hit() {
    let dir = temp_dir("ephemeral");
    let gguf_path = dir.join("llama.gguf");
    write_synthetic_gguf(&gguf_path, "llama");

    let mut model = LoadedGgufModel::load_with_backend(&gguf_path, KvBackend::Native)
        .unwrap_or_else(|e| panic!("load native llama: {e}"));

    let run = |m: &mut LoadedGgufModel,
               req_id: u64,
               prompt: &str,
               retention: CacheRetention,
               max_tok: u32| {
        let mut text = String::new();
        let mut usage = None;
        m.generate_stream(
            &WorkerInferReq {
                req_id,
                model_label: "llama".to_owned(),
                prompt: prompt.to_owned(),
                max_tokens: max_tok,
                grammar: GrammarConstraint::None,
                intent: ModelIntent::Quick,
                cache_retention: retention,
            },
            &CancelToken::new(),
            |ch| {
                text.push_str(&ch.text_delta);
                if let Some(u) = ch.usage {
                    usage = Some(u);
                }
            },
        )
        .unwrap_or_else(|e| panic!("run {req_id}: {e}"));
        (
            text,
            usage.unwrap_or_else(|| panic!("missing usage {req_id}")),
        )
    };

    // Turn 1: warm Slot 1 with a shared prefix.
    let (_, u1) = run(&mut model, 1, "hello_world", CacheRetention::Default, 2);
    assert_eq!(u1.cached_input_tokens, 0);
    assert_eq!(u1.cache_miss_reason, None);

    // Turn 2: ephemeral /btw query uses an isolated scratch slot and leaves Slot 1 intact.
    let (_, u2) = run(&mut model, 2, "zzzz_btw_query", CacheRetention::None, 2);
    assert_eq!(u2.cached_input_tokens, 0);
    assert_eq!(
        u2.cache_miss_reason,
        Some(CacheMissReason::CacheRetentionNone)
    );

    // Turn 3: extending Turn 1's prompt hits the untouched warm prefix in Slot 1.
    let (_, u3) = run(&mut model, 3, "hello_worlda", CacheRetention::Default, 2);
    assert_eq!(
        u3.cached_input_tokens, u1.input_tokens,
        "expected Slot 1 prefix preserved after CacheRetention::None, got u3={u3:?} vs u1={u1:?}"
    );
    assert_eq!(u3.cache_miss_reason, None);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gqa_q8_0_kv_matches_uncompressed_generation_and_reduces_bytes() {
    let dir = temp_dir("q8-0");
    for arch in ["llama", "qwen2", "qwen3"] {
        let gguf_path = dir.join(format!("{arch}.gguf"));
        write_synthetic_gguf(&gguf_path, arch);

        let mut unc = LoadedGgufModel::load_with_backend_and_quant(
            &gguf_path,
            KvBackend::Native,
            KvQuant::Uncompressed,
        )
        .unwrap_or_else(|e| panic!("load unc {arch}: {e}"));
        let mut q8 = LoadedGgufModel::load_with_backend_and_quant(
            &gguf_path,
            KvBackend::Native,
            KvQuant::Q8_0,
        )
        .unwrap_or_else(|e| panic!("load q8 {arch}: {e}"));

        let run = |m: &mut LoadedGgufModel, req_id: u64, prompt: &str| {
            let mut text = String::new();
            let mut usage = None;
            m.generate_stream(
                &WorkerInferReq {
                    req_id,
                    model_label: arch.to_owned(),
                    prompt: prompt.to_owned(),
                    max_tokens: 4,
                    grammar: GrammarConstraint::None,
                    intent: ModelIntent::Quick,
                    cache_retention: CacheRetention::Default,
                },
                &CancelToken::new(),
                |ch| {
                    text.push_str(&ch.text_delta);
                    if let Some(u) = ch.usage {
                        usage = Some(u);
                    }
                },
            )
            .unwrap_or_else(|e| panic!("run {arch} req {req_id}: {e}"));
            (
                text,
                usage.unwrap_or_else(|| panic!("missing usage {arch} req {req_id}")),
            )
        };

        let (unc_t1, unc_u1) = run(&mut unc, 1, "hello_world");
        let (q8_t1, q8_u1) = run(&mut q8, 1, "hello_world");
        assert_eq!(q8_t1, unc_t1, "{arch} turn1 greedy mismatch");

        let (unc_t2, unc_u2) = run(&mut unc, 2, "hello_worlda");
        let (q8_t2, q8_u2) = run(&mut q8, 2, "hello_worlda");
        assert_eq!(q8_t2, unc_t2, "{arch} turn2 greedy mismatch");
        assert_eq!(q8_u2.cached_input_tokens, q8_u1.input_tokens);
        assert_eq!(unc_u2.cached_input_tokens, unc_u1.input_tokens);

        let unc_stats = unc
            .kv_stats()
            .unwrap_or_else(|| panic!("missing unc kv_stats {arch}"));
        let q8_stats = q8
            .kv_stats()
            .unwrap_or_else(|| panic!("missing q8 kv_stats {arch}"));
        assert_eq!(q8_stats.kv_quant, "Q8_0");
        assert!(
            q8_stats.kv_cache_bytes < unc_stats.kv_cache_bytes,
            "{arch}: expected q8 bytes < unc ({} vs {})",
            q8_stats.kv_cache_bytes,
            unc_stats.kv_cache_bytes
        );
        if unc_stats.kv_quant == "F32" {
            assert!(q8_stats.kv_cache_bytes * 2 < unc_stats.kv_cache_bytes);
        } else {
            assert!(q8_stats.kv_cache_bytes * 2 < unc_stats.kv_cache_bytes * 11 / 10);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gqa_q4_0_kv_runs_cleanly_across_arches_and_reduces_bytes() {
    let dir = temp_dir("q4-0");
    for arch in ["llama", "qwen2", "qwen3"] {
        let gguf_path = dir.join(format!("{arch}.gguf"));
        write_synthetic_gguf(&gguf_path, arch);

        let unc = LoadedGgufModel::load_with_backend_and_quant(
            &gguf_path,
            KvBackend::Native,
            KvQuant::Uncompressed,
        )
        .unwrap_or_else(|e| panic!("load unc {arch}: {e}"));
        let mut q8 = LoadedGgufModel::load_with_backend_and_quant(
            &gguf_path,
            KvBackend::Native,
            KvQuant::Q8_0,
        )
        .unwrap_or_else(|e| panic!("load q8 {arch}: {e}"));
        let mut q4 = LoadedGgufModel::load_with_backend_and_quant(
            &gguf_path,
            KvBackend::Native,
            KvQuant::Q4_0,
        )
        .unwrap_or_else(|e| panic!("load q4 {arch}: {e}"));

        let run = |m: &mut LoadedGgufModel, req_id: u64, prompt: &str| {
            let mut text = String::new();
            let mut usage = None;
            m.generate_stream(
                &WorkerInferReq {
                    req_id,
                    model_label: arch.to_owned(),
                    prompt: prompt.to_owned(),
                    max_tokens: 4,
                    grammar: GrammarConstraint::None,
                    intent: ModelIntent::Quick,
                    cache_retention: CacheRetention::Default,
                },
                &CancelToken::new(),
                |ch| {
                    text.push_str(&ch.text_delta);
                    if let Some(u) = ch.usage {
                        usage = Some(u);
                    }
                },
            )
            .unwrap_or_else(|e| panic!("run {arch} req {req_id}: {e}"));
            (
                text,
                usage.unwrap_or_else(|| panic!("missing usage {arch} req {req_id}")),
            )
        };

        let (q4_t1, q4_u1) = run(&mut q4, 1, "hello_world");
        let (q4_t2, q4_u2) = run(&mut q4, 2, "hello_worlda");
        assert!(!q4_t1.is_empty(), "{arch} q4 turn1 empty");
        assert!(!q4_t2.is_empty(), "{arch} q4 turn2 empty");
        assert_eq!(q4_u2.cached_input_tokens, q4_u1.input_tokens);

        // Warm Q8_0 and Uncompressed lazily so allocated_bytes are comparable.
        let mut unc = unc;
        let _ = run(&mut unc, 1, "hello_world");
        let _ = run(&mut q8, 1, "hello_world");

        let unc_stats = unc
            .kv_stats()
            .unwrap_or_else(|| panic!("missing unc kv_stats {arch}"));
        let q8_stats = q8
            .kv_stats()
            .unwrap_or_else(|| panic!("missing q8 kv_stats {arch}"));
        let q4_stats = q4
            .kv_stats()
            .unwrap_or_else(|| panic!("missing q4 kv_stats {arch}"));
        assert_eq!(q4_stats.kv_quant, "Q4_0");
        assert!(
            q4_stats.kv_cache_bytes < q8_stats.kv_cache_bytes
                && q8_stats.kv_cache_bytes < unc_stats.kv_cache_bytes,
            "{arch}: expected q4 ({}) < q8 ({}) < unc ({})",
            q4_stats.kv_cache_bytes,
            q8_stats.kv_cache_bytes,
            unc_stats.kv_cache_bytes
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn write_minimal_gguf_with_arch(path: &std::path::Path, arch: &str) {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"GGUF");
    buf.extend_from_slice(&3u32.to_le_bytes()); // version 3
    buf.extend_from_slice(&0u64.to_le_bytes()); // tensor_count = 0
    buf.extend_from_slice(&1u64.to_le_bytes()); // kv_count = 1
    let key = b"general.architecture";
    buf.extend_from_slice(&(key.len() as u64).to_le_bytes());
    buf.extend_from_slice(key);
    buf.extend_from_slice(&8u32.to_le_bytes()); // GGUF_TYPE_STRING
    buf.extend_from_slice(&(arch.len() as u64).to_le_bytes());
    buf.extend_from_slice(arch.as_bytes());
    if buf.len() < 128 {
        buf.resize(128, 0);
    }
    std::fs::write(path, buf).unwrap_or_else(|e| panic!("write minimal gguf: {e}"));
}

#[test]
fn gguf_load_fast_fails_unsupported_arch_with_typed_error() {
    let dir = temp_dir("unsupported-arch");
    let gguf_path = dir.join("gemma2.gguf");
    write_minimal_gguf_with_arch(&gguf_path, "gemma2");

    let res = LoadedGgufModel::load(&gguf_path);
    assert!(
        matches!(res, Err(LlmError::UnsupportedModelArch { ref arch }) if arch == "gemma2"),
        "expected UnsupportedModelArch(gemma2), got {:?}",
        res.err()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
