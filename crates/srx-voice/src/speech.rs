//! Half-duplex `ResourceGrant` lease guard, offline `Parakeet`/`Kokoro` seams, and `VoiceVocab` reranker.

use crate::{PcmPreRollRing, VoiceError};
use srx_onnx::OnnxModelKind;
use srx_proto::{ResourceGrant, VoiceVocab};
use std::sync::atomic::{AtomicBool, Ordering};

/// Maximum code identifiers kept in one [`VoiceVocab`] packet.
pub const MAX_VOICE_VOCAB_TERMS: usize = 512;
/// Maximum audio duration accepted in one offline STT invocation (`60 s` at `16 kHz`).
pub const MAX_STT_AUDIO_SAMPLES: usize = 16_000 * 60;

/// Single-slot half-duplex GPU lease guard backed by `srx-proto::ResourceGrant` (`VOC-02`).
#[derive(Debug, Default)]
pub struct HalfDuplexLeaseGuard {
    active: Option<ResourceGrant>,
}

impl HalfDuplexLeaseGuard {
    /// Creates an idle guard holding zero GPU leases.
    pub const fn new() -> Self {
        Self { active: None }
    }

    /// Returns the active [`ResourceGrant`] when leased.
    pub fn active_grant(&self) -> Option<&ResourceGrant> {
        self.active.as_ref()
    }

    /// Acquires an exclusive half-duplex lease, rejecting busy, expired, or undersized grants.
    pub fn acquire(
        &mut self,
        grant: ResourceGrant,
        required_vram_mb: u32,
        now_ns: i64,
    ) -> Result<(), VoiceError> {
        if self.active.is_some() {
            return Err(VoiceError::LeaseBusy);
        }
        if grant.expires_ns <= now_ns {
            return Err(VoiceError::LeaseExpired);
        }
        if grant.vram_mb < required_vram_mb {
            return Err(VoiceError::InvalidInput {
                detail: format!(
                    "grant vram_mb={} below required {}",
                    grant.vram_mb, required_vram_mb
                ),
            });
        }
        self.active = Some(grant);
        Ok(())
    }

    /// Terminates active speech work, zeroizes PCM buffers, and drops the GPU lease (`VOC-02`).
    pub fn terminate_and_reclaim(&mut self, ring: &mut PcmPreRollRing) -> Option<ResourceGrant> {
        ring.clear_and_zeroize();
        self.active.take()
    }
}

/// Offline speech-to-text pipeline trait over `srx-onnx`.
pub trait SttPipeline: Send + Sync {
    fn model_kind(&self) -> OnnxModelKind;
    fn transcribe_offline(&self, pcm: &[i16], vocab: &VoiceVocab) -> Result<String, VoiceError>;
}

/// Offline text-to-speech pipeline trait over `srx-onnx`.
pub trait TtsPipeline: Send + Sync {
    fn model_kind(&self) -> OnnxModelKind;
    fn synthesize_offline(
        &self,
        phonemes: &[String],
        barge_in: &AtomicBool,
    ) -> Result<Vec<i16>, VoiceError>;
}

/// Deterministic offline adapter for `Parakeet TDT 0.6B INT8` (`FF-107`).
#[derive(Debug, Default, Clone)]
pub struct OfflineParakeetPipeline {
    stub_transcript: Option<String>,
}

impl OfflineParakeetPipeline {
    /// Creates an offline adapter returning `stub_transcript` for deterministic harness tests.
    pub fn new(stub_transcript: Option<String>) -> Self {
        Self { stub_transcript }
    }
}

impl SttPipeline for OfflineParakeetPipeline {
    fn model_kind(&self) -> OnnxModelKind {
        OnnxModelKind::ParakeetTdt06bInt8
    }

    fn transcribe_offline(&self, pcm: &[i16], vocab: &VoiceVocab) -> Result<String, VoiceError> {
        if pcm.is_empty() || pcm.len() > MAX_STT_AUDIO_SAMPLES {
            return Err(VoiceError::InvalidInput {
                detail: format!("PCM sample count {} out of bounds", pcm.len()),
            });
        }
        let raw = self.stub_transcript.clone().unwrap_or_default();
        Ok(rerank_transcript_with_vocab(&raw, vocab))
    }
}

/// Deterministic offline adapter for `Kokoro-82M INT8` honoring immediate barge-in cancellation.
#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineKokoroPipeline;

impl OfflineKokoroPipeline {
    /// Creates a new offline Kokoro synthesis adapter.
    pub const fn new() -> Self {
        Self
    }
}

impl TtsPipeline for OfflineKokoroPipeline {
    fn model_kind(&self) -> OnnxModelKind {
        OnnxModelKind::Kokoro82mInt8
    }

    fn synthesize_offline(
        &self,
        phonemes: &[String],
        barge_in: &AtomicBool,
    ) -> Result<Vec<i16>, VoiceError> {
        if phonemes.is_empty() {
            return Err(VoiceError::InvalidInput {
                detail: "phoneme list must not be empty".to_owned(),
            });
        }
        let mut out = Vec::with_capacity(phonemes.len().saturating_mul(64));
        for (idx, ph) in phonemes.iter().enumerate() {
            if barge_in.load(Ordering::Acquire) {
                out.fill(0);
                return Ok(out);
            }
            let base = if ph == "SP" {
                0i16
            } else {
                ((idx as i32 * 37 + ph.len() as i32 * 91) % 2_000 - 1_000) as i16
            };
            out.extend(std::iter::repeat_n(base, 64));
        }
        Ok(out)
    }
}

/// Applies bounded alias replacement and phonetic-key matching against `VoiceVocab` (`<= 512`).
pub fn rerank_transcript_with_vocab(raw: &str, vocab: &VoiceVocab) -> String {
    let mut text = raw.trim().to_owned();
    for (spoken, canonical) in vocab.aliases.iter().take(MAX_VOICE_VOCAB_TERMS) {
        if !spoken.trim().is_empty() {
            text = replace_case_insensitive(&text, spoken, canonical);
        }
    }
    let terms: Vec<&String> = vocab.terms.iter().take(MAX_VOICE_VOCAB_TERMS).collect();
    if terms.is_empty() {
        return text;
    }
    let mut tokens = Vec::new();
    for word in text.split_whitespace() {
        let key = phonetic_key(word);
        if let Some(best) = terms
            .iter()
            .find(|t| t.eq_ignore_ascii_case(word) || (!key.is_empty() && phonetic_key(t) == key))
        {
            tokens.push((*best).clone());
        } else {
            tokens.push(word.to_owned());
        }
    }
    tokens.join(" ")
}

fn replace_case_insensitive(input: &str, needle: &str, replacement: &str) -> String {
    let lower_in = input.to_ascii_lowercase();
    let lower_needle = needle.to_ascii_lowercase();
    if lower_needle.is_empty() {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < input.len() {
        if lower_in[i..].starts_with(&lower_needle) {
            out.push_str(replacement);
            i += lower_needle.len();
        } else if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn phonetic_key(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut prev = '\0';
    for ch in word.chars().filter(|c| c.is_ascii_alphanumeric()) {
        let mapped = match ch.to_ascii_lowercase() {
            'p' | 'b' | 'f' | 'v' => '1',
            'c' | 'g' | 'j' | 'k' | 'q' | 's' | 'x' | 'z' => '2',
            'd' | 't' => '3',
            'l' => '4',
            'm' | 'n' => '5',
            'r' => '6',
            other if other.is_ascii_digit() => other,
            _ => continue,
        };
        if mapped != prev {
            out.push(mapped);
            prev = mapped;
        }
    }
    out
}
