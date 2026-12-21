#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust quantized GGUF inference engine (`candle-core` + `candle-transformers` + `llguidance`).
//!
//! Offline-only: zero `hf-hub`, zero `reqwest`, zero `onig`. Loads local GGUF files from disk and
//! masks logits per token with `llguidance::Constraint`.

use crate::{
    CancelToken, GrammarConstraint, LlmError, LlmUsage, ModelIntent, StreamChunk, WorkerInferReq,
};
use candle_core::quantized::gguf_file;
use candle_core::quantized::tokenizer::TokenizerFromGguf;
use candle_core::{DType, Device, Tensor};
use candle_transformers::models::{quantized_llama, quantized_qwen2, quantized_qwen3};
use llguidance::api::TopLevelGrammar;
use llguidance::toktrie::{ApproximateTokEnv, TokEnv, TokRxInfo, TokTrie};
use llguidance::{Constraint, ParserFactory, token_bytes_from_tokenizer_json};
use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use tokenizers::Tokenizer;

const STUB_GGUF_MAX_BYTES: u64 = 64;
const MAX_RAW_PROMPT_BYTES: usize = 512 * 1024;
const EDIT_PREDICT_MAX_PROMPT_TOKENS: usize = 2_048;
const DEFAULT_MAX_PROMPT_TOKENS: usize = 8_192;
const MAX_DECODE_TOKENS: u32 = 4_096;

/// Returns `true` when `path` is missing or smaller than a real GGUF file (`< 64` bytes).
///
/// Tiny test fixtures stay on `LocalStubEngine`; any real GGUF (`>= 64` bytes) loads strictly
/// through [`LoadedGgufModel::load`] and fails closed on corruption or unsupported architecture.
pub fn is_stub_gguf_path(path: &Path) -> bool {
    !path.is_file()
        || std::fs::metadata(path)
            .map(|m| m.len() < STUB_GGUF_MAX_BYTES)
            .unwrap_or(false)
}

/// Compiles a [`GrammarConstraint`] into an `llguidance` [`TopLevelGrammar`].
pub fn compile_top_level_grammar(
    grammar: &GrammarConstraint,
) -> Result<Option<TopLevelGrammar>, LlmError> {
    match grammar {
        GrammarConstraint::None => Ok(None),
        GrammarConstraint::JsonObject => {
            let schema = serde_json::json!({ "type": "object" });
            Ok(Some(TopLevelGrammar::from_json_schema(schema)))
        }
        GrammarConstraint::JsonSchema(raw) => {
            let val: serde_json::Value =
                serde_json::from_str(raw).map_err(|_| LlmError::GrammarRejected)?;
            Ok(Some(TopLevelGrammar::from_json_schema(val)))
        }
        GrammarConstraint::Ebnf(raw) => TopLevelGrammar::from_lark_or_grammar_list(raw)
            .map(Some)
            .map_err(|_| LlmError::GrammarRejected),
    }
}

/// Supported quantized GGUF model families in pure Rust.
pub enum QuantizedModel {
    Llama(quantized_llama::ModelWeights),
    Qwen2(quantized_qwen2::ModelWeights),
    Qwen3(quantized_qwen3::ModelWeights),
}

impl QuantizedModel {
    fn forward(&mut self, input: &Tensor, index_pos: usize) -> candle_core::Result<Tensor> {
        match self {
            Self::Llama(m) => m.forward(input, index_pos),
            Self::Qwen2(m) => m.forward(input, index_pos),
            Self::Qwen3(m) => m.forward(input, index_pos),
        }
    }

    fn clear_kv_cache(&mut self) {
        match self {
            Self::Llama(m) => m.clear_kv_cache(),
            Self::Qwen2(m) => m.clear_kv_cache(),
            Self::Qwen3(m) => m.clear_kv_cache(),
        }
    }
}

/// Resident quantized GGUF model paired with its embedded tokenizer and `llguidance` factory.
pub struct LoadedGgufModel {
    pub arch: String,
    device: Device,
    model: QuantizedModel,
    tokenizer: Tokenizer,
    parser_factory: ParserFactory,
    eos_token: u32,
    bos_token: Option<u32>,
    pub vocab_size: usize,
    pub weight_bytes: u64,
}

impl LoadedGgufModel {
    /// Loads a local quantized GGUF file, builds its embedded BPE tokenizer, and compiles the
    /// `llguidance` token trie strictly offline.
    pub fn load(path: &Path) -> Result<Self, LlmError> {
        if path.to_string_lossy().chars().any(char::is_control) {
            return Err(LlmError::TransportFailed {
                detail: "gguf path contains control characters".to_owned(),
            });
        }
        let link_meta = std::fs::symlink_metadata(path).map_err(|e| LlmError::TransportFailed {
            detail: format!("stat gguf {}: {e}", path.display()),
        })?;
        if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
            return Err(LlmError::TransportFailed {
                detail: format!("gguf {} must be a regular non-symlink file", path.display()),
            });
        }
        let mut file = File::open(path).map_err(|e| LlmError::TransportFailed {
            detail: format!("open gguf {}: {e}", path.display()),
        })?;
        let file_meta = file.metadata().map_err(|e| LlmError::TransportFailed {
            detail: format!("metadata gguf {}: {e}", path.display()),
        })?;
        if !file_meta.file_type().is_file() {
            return Err(LlmError::TransportFailed {
                detail: format!("opened gguf {} is not a regular file", path.display()),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (file_meta.dev(), file_meta.ino()) != (link_meta.dev(), link_meta.ino()) {
                return Err(LlmError::TransportFailed {
                    detail: format!("gguf {} changed between stat and open", path.display()),
                });
            }
        }
        let weight_bytes = file_meta.len();
        let ct = gguf_file::Content::read(&mut file).map_err(|e| LlmError::TransportFailed {
            detail: format!("parse gguf header {}: {e}", path.display()),
        })?;

        let arch = ct
            .metadata
            .get("general.architecture")
            .and_then(|v| v.to_string().ok())
            .map(|s| s.to_ascii_lowercase())
            .ok_or_else(|| LlmError::TransportFailed {
                detail: "gguf missing general.architecture metadata".to_owned(),
            })?;

        let tokenizer = Tokenizer::from_gguf(&ct).map_err(|e| LlmError::TransportFailed {
            detail: format!("load gguf tokenizer: {e}"),
        })?;

        let tok_json_str = tokenizer
            .to_string(false)
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("serialize tokenizer json: {e}"),
            })?;
        let tok_json: serde_json::Value =
            serde_json::from_str(&tok_json_str).map_err(|e| LlmError::TransportFailed {
                detail: format!("parse serialized tokenizer json: {e}"),
            })?;
        let mut token_bytes =
            token_bytes_from_tokenizer_json(&tok_json).map_err(|e| LlmError::TransportFailed {
                detail: format!("extract toktrie token bytes: {e}"),
            })?;

        let tok_vocab = tokenizer.get_vocab_size(true);
        if token_bytes.len() < tok_vocab {
            token_bytes.resize(tok_vocab, Vec::new());
        }
        if token_bytes.is_empty() {
            return Err(LlmError::TransportFailed {
                detail: "gguf tokenizer contains zero tokens".to_owned(),
            });
        }
        let vocab_size = token_bytes.len();
        let vocab_u32 = u32::try_from(vocab_size).map_err(|_| LlmError::TransportFailed {
            detail: "gguf vocabulary size exceeds u32".to_owned(),
        })?;

        let raw_eos = ct
            .metadata
            .get("tokenizer.ggml.eos_token_id")
            .and_then(gguf_meta_to_u32)
            .unwrap_or(0);
        let eos_token = raw_eos.min(vocab_u32.saturating_sub(1));
        let bos_token = ct
            .metadata
            .get("tokenizer.ggml.bos_token_id")
            .and_then(gguf_meta_to_u32)
            .filter(|&id| id < vocab_u32);

        let info = TokRxInfo {
            vocab_size: vocab_u32,
            tok_eos: eos_token,
            tok_bos: bos_token,
            tok_pad: None,
            tok_unk: None,
            tok_end_of_turn: None,
        };
        let trie = TokTrie::from(&info, &token_bytes);
        let tok_env: TokEnv = Arc::new(ApproximateTokEnv::new(trie));
        let mut parser_factory =
            ParserFactory::new_simple(&tok_env).map_err(|e| LlmError::TransportFailed {
                detail: format!("create llguidance factory: {e}"),
            })?;
        parser_factory.quiet();

        let device = select_device();
        let (device, model) = if device.is_metal() {
            let warmup_tok = bos_token.unwrap_or(eos_token);
            let metal_res =
                load_weights_on_device(&arch, ct, &mut file, &device).and_then(|mut w| {
                    prewarm_model(&mut w, &device, warmup_tok)?;
                    Ok(w)
                });
            match metal_res {
                Ok(w) => (device, w),
                Err(err) => {
                    eprintln!("srx-llm-local: metal warmup failed ({err}); falling back to cpu");
                    file.seek(SeekFrom::Start(0))
                        .map_err(|e| LlmError::TransportFailed {
                            detail: format!("rewind gguf {}: {e}", path.display()),
                        })?;
                    let cpu_ct = gguf_file::Content::read(&mut file).map_err(|e| {
                        LlmError::TransportFailed {
                            detail: format!("reparse gguf header {}: {e}", path.display()),
                        }
                    })?;
                    let cpu_dev = Device::Cpu;
                    let w = load_weights_on_device(&arch, cpu_ct, &mut file, &cpu_dev)?;
                    (cpu_dev, w)
                }
            }
        } else {
            let w = load_weights_on_device(&arch, ct, &mut file, &device)?;
            (device, w)
        };

        Ok(Self {
            arch,
            device,
            model,
            tokenizer,
            parser_factory,
            eos_token,
            bos_token,
            vocab_size,
            weight_bytes,
        })
    }

    /// Runs greedy autoregressive decoding with optional per-token `llguidance` grammar masking.
    pub fn generate_stream(
        &mut self,
        req: &WorkerInferReq,
        cancel: &CancelToken,
        mut on_chunk: impl FnMut(StreamChunk),
    ) -> Result<(), LlmError> {
        let mut constraint = match compile_top_level_grammar(&req.grammar)? {
            Some(tlg) => {
                let parser = self
                    .parser_factory
                    .create_parser(tlg)
                    .map_err(|_| LlmError::GrammarRejected)?;
                let mut c = Constraint::new(parser);
                c.start_without_prompt();
                Some(c)
            }
            None => None,
        };

        self.model.clear_kv_cache();

        if req.prompt.len() > MAX_RAW_PROMPT_BYTES {
            return Err(LlmError::TransportFailed {
                detail: format!("prompt exceeds {MAX_RAW_PROMPT_BYTES} byte cap"),
            });
        }
        let encoding = self
            .tokenizer
            .encode(req.prompt.as_str(), true)
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("tokenize prompt: {e}"),
            })?;
        let mut prompt_ids: Vec<u32> = encoding.get_ids().to_vec();
        let prompt_cap = if req.intent == ModelIntent::EditPredict {
            EDIT_PREDICT_MAX_PROMPT_TOKENS
        } else {
            DEFAULT_MAX_PROMPT_TOKENS
        };
        if prompt_ids.len() > prompt_cap {
            let drain_len = prompt_ids.len() - prompt_cap;
            prompt_ids.drain(0..drain_len);
        }
        if prompt_ids.is_empty() {
            prompt_ids.push(self.bos_token.unwrap_or(self.eos_token));
        }

        let input_tokens = u32::try_from(prompt_ids.len()).unwrap_or(u32::MAX);
        let mut output_tokens = 0u32;
        let mut seq = 0u64;

        let mut logits = self.forward_last_logits(&prompt_ids, 0)?;
        let mut pos = prompt_ids.len();
        let max_steps = req.max_tokens.clamp(1, MAX_DECODE_TOKENS) as usize;
        let mut emitted_done = false;

        for step_idx in 0..max_steps {
            if cancel.is_cancelled() {
                return Err(LlmError::StreamCancelled);
            }
            let logit_vec = logits
                .to_dtype(DType::F32)
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| LlmError::TransportFailed {
                    detail: format!("extract logits: {e}"),
                })?;

            if let Some(ref mut c) = constraint {
                let step_res = c.compute_mask().map_err(|_| LlmError::GrammarRejected)?;
                if step_res.is_stop() {
                    break;
                }
                let next_tok = match step_res.sample_mask {
                    Some(ref mask) => pick_argmax_masked(&logit_vec, |id| mask.is_allowed(id)),
                    None => pick_argmax_masked(&logit_vec, |_| true),
                };
                let Some(next_tok) = next_tok else {
                    break;
                };
                let commit = c
                    .commit_token(Some(next_tok))
                    .map_err(|_| LlmError::GrammarRejected)?;
                let emitted: Vec<u32> = if commit.ff_tokens.is_empty() {
                    vec![next_tok]
                } else {
                    commit.ff_tokens
                };
                let text_delta = self.decode_tokens(&emitted);
                output_tokens =
                    output_tokens.saturating_add(u32::try_from(emitted.len()).unwrap_or(u32::MAX));
                seq = seq.saturating_add(1);
                let is_last = commit.stop
                    || emitted.contains(&self.eos_token)
                    || output_tokens >= max_steps as u32
                    || step_idx + 1 == max_steps;
                if is_last {
                    emitted_done = true;
                    on_chunk(StreamChunk {
                        seq,
                        text_delta,
                        done: true,
                        usage: Some(LlmUsage {
                            input_tokens,
                            cached_input_tokens: 0,
                            output_tokens,
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        }),
                    });
                    break;
                }
                on_chunk(StreamChunk {
                    seq,
                    text_delta,
                    done: false,
                    usage: None,
                });
                logits = self.forward_last_logits(&emitted, pos)?;
                pos = pos.saturating_add(emitted.len());
            } else {
                let Some(next_tok) = pick_argmax_masked(&logit_vec, |_| true) else {
                    break;
                };
                if next_tok == self.eos_token {
                    break;
                }
                let text_delta = self.decode_tokens(&[next_tok]);
                output_tokens = output_tokens.saturating_add(1);
                seq = seq.saturating_add(1);
                if step_idx + 1 == max_steps {
                    emitted_done = true;
                    on_chunk(StreamChunk {
                        seq,
                        text_delta,
                        done: true,
                        usage: Some(LlmUsage {
                            input_tokens,
                            cached_input_tokens: 0,
                            output_tokens,
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        }),
                    });
                    break;
                }
                on_chunk(StreamChunk {
                    seq,
                    text_delta,
                    done: false,
                    usage: None,
                });
                logits = self.forward_last_logits(&[next_tok], pos)?;
                pos = pos.saturating_add(1);
            }
        }

        if !emitted_done {
            seq = seq.saturating_add(1);
            on_chunk(StreamChunk {
                seq,
                text_delta: String::new(),
                done: true,
                usage: Some(LlmUsage {
                    input_tokens,
                    cached_input_tokens: 0,
                    output_tokens,
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                }),
            });
        }
        Ok(())
    }

    fn forward_last_logits(
        &mut self,
        tokens: &[u32],
        index_pos: usize,
    ) -> Result<Tensor, LlmError> {
        let input = Tensor::new(tokens, &self.device)
            .and_then(|t| t.unsqueeze(0))
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("build input tensor: {e}"),
            })?;
        let out = self
            .model
            .forward(&input, index_pos)
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("model forward failed: {e}"),
            })?;
        let squeezed = match out.dims() {
            [_b, _seq, _vocab] => {
                let s_len = out.dim(1).map_err(|e| LlmError::TransportFailed {
                    detail: format!("read seq dim: {e}"),
                })?;
                out.get(0).and_then(|t| t.get(s_len.saturating_sub(1)))
            }
            [_b, _vocab] => out.get(0),
            [_vocab] => Ok(out),
            other => {
                return Err(LlmError::TransportFailed {
                    detail: format!("unexpected logits shape {other:?}"),
                });
            }
        };
        squeezed.map_err(|e| LlmError::TransportFailed {
            detail: format!("slice logits: {e}"),
        })
    }

    /// Returns the active compute device label (`"metal"` or `"cpu"`).
    pub fn device_label(&self) -> &'static str {
        match self.device {
            Device::Metal(_) => "metal",
            _ => "cpu",
        }
    }

    fn decode_tokens(&self, tokens: &[u32]) -> String {
        self.tokenizer
            .decode(tokens, true)
            .or_else(|_| self.tokenizer.decode(tokens, false))
            .unwrap_or_default()
    }
}

/// Returns the recommended GPU/unified-memory working-set budget in MiB.
pub fn recommended_working_set_mib() -> u32 {
    #[cfg(target_os = "macos")]
    {
        if let Ok(total_bytes) = srx_sandbox::total_memory_bytes() {
            let two_thirds = total_bytes.saturating_mul(2) / 3;
            let mib = two_thirds / (1024 * 1024);
            return u32::try_from(mib.max(1_024)).unwrap_or(u32::MAX);
        }
    }
    10_240
}

fn load_weights_on_device(
    arch: &str,
    ct: gguf_file::Content,
    file: &mut File,
    device: &Device,
) -> Result<QuantizedModel, LlmError> {
    match arch {
        "llama" | "mistral" => {
            let w = quantized_llama::ModelWeights::from_gguf(ct, file, device).map_err(|e| {
                LlmError::TransportFailed {
                    detail: format!("load llama gguf weights: {e}"),
                }
            })?;
            Ok(QuantizedModel::Llama(w))
        }
        "qwen2" => {
            let w = quantized_qwen2::ModelWeights::from_gguf(ct, file, device).map_err(|e| {
                LlmError::TransportFailed {
                    detail: format!("load qwen2 gguf weights: {e}"),
                }
            })?;
            Ok(QuantizedModel::Qwen2(w))
        }
        "qwen3" => {
            let w = quantized_qwen3::ModelWeights::from_gguf(ct, file, device).map_err(|e| {
                LlmError::TransportFailed {
                    detail: format!("load qwen3 gguf weights: {e}"),
                }
            })?;
            Ok(QuantizedModel::Qwen3(w))
        }
        other => Err(LlmError::TransportFailed {
            detail: format!("unsupported GGUF architecture: {other}"),
        }),
    }
}

fn prewarm_model(model: &mut QuantizedModel, device: &Device, token: u32) -> Result<(), LlmError> {
    let input = Tensor::new(&[token], device)
        .and_then(|t| t.unsqueeze(0))
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("build prewarm tensor: {e}"),
        })?;
    let out = model
        .forward(&input, 0)
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("prewarm forward failed: {e}"),
        })?;
    let flat = match out.dims() {
        [_b, _seq, _vocab] => {
            let s_len = out.dim(1).map_err(|e| LlmError::TransportFailed {
                detail: format!("read prewarm seq dim: {e}"),
            })?;
            out.get(0).and_then(|t| t.get(s_len.saturating_sub(1)))
        }
        [_b, _vocab] => out.get(0),
        [_vocab] => Ok(out),
        other => {
            return Err(LlmError::TransportFailed {
                detail: format!("unexpected prewarm logits shape {other:?}"),
            });
        }
    }
    .map_err(|e| LlmError::TransportFailed {
        detail: format!("slice prewarm logits: {e}"),
    })?;
    let _ = flat
        .to_dtype(DType::F32)
        .and_then(|t| t.to_vec1::<f32>())
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("materialize prewarm logits: {e}"),
        })?;
    model.clear_kv_cache();
    Ok(())
}

fn select_device() -> Device {
    if std::env::var("SRX_LLM_DEVICE")
        .ok()
        .is_some_and(|v| v.eq_ignore_ascii_case("cpu"))
    {
        return Device::Cpu;
    }
    #[cfg(feature = "local-infer-metal")]
    {
        Device::new_metal(0).unwrap_or(Device::Cpu)
    }
    #[cfg(not(feature = "local-infer-metal"))]
    {
        Device::Cpu
    }
}

fn gguf_meta_to_u32(v: &gguf_file::Value) -> Option<u32> {
    match v {
        gguf_file::Value::U8(x) => Some(u32::from(*x)),
        gguf_file::Value::I8(x) => u32::try_from(*x).ok(),
        gguf_file::Value::U16(x) => Some(u32::from(*x)),
        gguf_file::Value::I16(x) => u32::try_from(*x).ok(),
        gguf_file::Value::U32(x) => Some(*x),
        gguf_file::Value::I32(x) => u32::try_from(*x).ok(),
        gguf_file::Value::U64(x) => u32::try_from(*x).ok(),
        gguf_file::Value::I64(x) => u32::try_from(*x).ok(),
        _ => None,
    }
}

fn pick_argmax_masked(logits: &[f32], allow: impl Fn(u32) -> bool) -> Option<u32> {
    let mut best_id: Option<u32> = None;
    let mut best_val = f32::NEG_INFINITY;
    for (idx, &val) in logits.iter().enumerate() {
        let Ok(id) = u32::try_from(idx) else {
            break;
        };
        if !allow(id) || val.is_nan() {
            continue;
        }
        if best_id.is_none() || val > best_val {
            best_val = val;
            best_id = Some(id);
        }
    }
    best_id
}

#[cfg(test)]
mod tests {
    use super::LoadedGgufModel;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn gguf_load_rejects_control_char_path_dir_and_symlink() {
        assert!(LoadedGgufModel::load(Path::new("/tmp/bad\nmodel.gguf")).is_err());

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sx-gguf-h-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        let Ok(()) = std::fs::create_dir_all(&dir) else {
            return;
        };
        assert!(LoadedGgufModel::load(&dir).is_err());

        #[cfg(unix)]
        {
            let target = dir.join("real.gguf");
            let link = dir.join("link.gguf");
            if std::fs::write(&target, vec![0u8; 128]).is_ok()
                && std::os::unix::fs::symlink(&target, &link).is_ok()
            {
                assert!(LoadedGgufModel::load(&link).is_err());
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
