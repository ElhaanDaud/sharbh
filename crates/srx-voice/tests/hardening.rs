#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening integration tests for `srx-voice` bounds, manifest integrity, safety, and VAD guards.

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use srx_onnx::{OnnxModelKind, compute_sha256};
use srx_proto::{
    ActionRisk, ApprovalDecision, ApprovalReceipt, ContentDigest, HardwareSig, LeaseId,
    ResourceGrant, SessionId, Sha256Digest, VoiceVocab,
};
use srx_voice::{
    HalfDuplexLeaseGuard, MAX_TRANSCRIPT_BYTES, MAX_TTS_PHONEMES, MAX_VOICE_MANIFEST_ARTIFACTS,
    OfflineKokoroPipeline, PcmPreRollRing, SileroCompatibleVad, TtsPipeline, VAD_FRAME_SAMPLES,
    VadEngine, VoiceActionVerdict, VoiceError, VoiceModelArtifact, VoiceModelManifest,
    VoiceTranscriptDraft, evaluate_voice_action_barrier, rerank_transcript_with_vocab,
    verify_voice_manifest,
};
use std::fmt;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
struct TestDeError(String);

impl fmt::Display for TestDeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TestDeError {}

impl de::Error for TestDeError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

struct UnknownFieldMapDeserializer {
    key: &'static str,
}

impl<'de> Deserializer<'de> for UnknownFieldMapDeserializer {
    type Error = TestDeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(SingleUnknownFieldMap {
            key: Some(self.key),
        })
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

struct SingleUnknownFieldMap {
    key: Option<&'static str>,
}

impl<'de> MapAccess<'de> for SingleUnknownFieldMap {
    type Error = TestDeError;

    fn next_key_seed<K: de::DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        match self.key.take() {
            Some(k) => seed
                .deserialize(de::value::StrDeserializer::new(k))
                .map(Some),
            None => Ok(None),
        }
    }

    fn next_value_seed<V: de::DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        seed.deserialize(de::value::BoolDeserializer::new(true))
    }
}

#[test]
fn manifest_rejects_unknown_fields_duplicates_bge_slot_and_license_mismatch() {
    let unknown_manifest =
        VoiceModelManifest::deserialize(UnknownFieldMapDeserializer { key: "extra" });
    assert!(unknown_manifest.is_err());

    let unknown_artifact =
        VoiceModelArtifact::deserialize(UnknownFieldMapDeserializer { key: "extra" });
    assert!(unknown_artifact.is_err());

    let dir = std::env::temp_dir().join(format!("srx-voice-hardening-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod: {e}"));
    }
    let payload = b"voice-hardening-fixture";
    let digest = compute_sha256(payload);
    std::fs::write(dir.join("model.onnx"), payload).unwrap_or_else(|e| panic!("write: {e}"));

    let bge_manifest = VoiceModelManifest {
        model_kind: OnnxModelKind::BgeSmallEnV15,
        license: "MIT".to_owned(),
        attribution: None,
        artifacts: vec![VoiceModelArtifact {
            rel_path: "model.onnx".to_owned(),
            expected_sha256: digest,
        }],
    };
    assert!(matches!(
        verify_voice_manifest(&bge_manifest, &dir, 0o700, None),
        Err(VoiceError::InvalidInput { .. })
    ));

    let spoofed_parakeet = VoiceModelManifest {
        model_kind: OnnxModelKind::ParakeetTdt06bInt8,
        license: "MIT".to_owned(),
        attribution: None,
        artifacts: vec![VoiceModelArtifact {
            rel_path: "model.onnx".to_owned(),
            expected_sha256: digest,
        }],
    };
    assert!(matches!(
        verify_voice_manifest(&spoofed_parakeet, &dir, 0o700, None),
        Err(VoiceError::InvalidInput { .. })
    ));

    let dup_manifest = VoiceModelManifest {
        model_kind: OnnxModelKind::SileroVad,
        license: "MIT".to_owned(),
        attribution: None,
        artifacts: vec![
            VoiceModelArtifact {
                rel_path: "model.onnx".to_owned(),
                expected_sha256: digest,
            },
            VoiceModelArtifact {
                rel_path: "model.onnx".to_owned(),
                expected_sha256: digest,
            },
        ],
    };
    assert!(matches!(
        verify_voice_manifest(&dup_manifest, &dir, 0o700, None),
        Err(VoiceError::InvalidInput { .. })
    ));

    let too_many_artifacts = (0..=MAX_VOICE_MANIFEST_ARTIFACTS)
        .map(|i| VoiceModelArtifact {
            rel_path: format!("part-{i}.onnx"),
            expected_sha256: digest,
        })
        .collect();
    let oversized_manifest = VoiceModelManifest {
        model_kind: OnnxModelKind::SileroVad,
        license: "MIT".to_owned(),
        attribution: None,
        artifacts: too_many_artifacts,
    };
    assert!(matches!(
        verify_voice_manifest(&oversized_manifest, &dir, 0o700, None),
        Err(VoiceError::InvalidInput { .. })
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn speech_bounds_alias_expansion_tts_phonemes_vocab_cap_and_lease_expiry() {
    let bomb_vocab = VoiceVocab {
        terms: Vec::new(),
        aliases: vec![("a".to_owned(), "aa".to_owned()); 30],
        max_terms: 64,
    };
    let expanded = rerank_transcript_with_vocab("a", &bomb_vocab);
    assert!(!expanded.is_empty());
    assert!(expanded.len() <= MAX_TRANSCRIPT_BYTES);

    let utf8_raw = "é".repeat(MAX_TRANSCRIPT_BYTES);
    let empty_vocab = VoiceVocab {
        terms: Vec::new(),
        aliases: Vec::new(),
        max_terms: 0,
    };
    let truncated = rerank_transcript_with_vocab(&utf8_raw, &empty_vocab);
    assert!(truncated.len() <= MAX_TRANSCRIPT_BYTES);
    assert!(truncated.len().is_multiple_of('é'.len_utf8()));

    let capped_vocab = VoiceVocab {
        terms: vec!["Alpha".to_owned(), "Beta".to_owned()],
        aliases: vec![
            ("one".to_owned(), "first".to_owned()),
            ("two".to_owned(), "second".to_owned()),
        ],
        max_terms: 1,
    };
    let capped = rerank_transcript_with_vocab("one two alpha beta", &capped_vocab);
    assert_eq!(capped, "first two Alpha beta");

    let kokoro = OfflineKokoroPipeline::new();
    let huge_phonemes = vec!["AA".to_owned(); MAX_TTS_PHONEMES + 1];
    assert!(matches!(
        kokoro.synthesize_offline(&huge_phonemes, &AtomicBool::new(false)),
        Err(VoiceError::InvalidInput { .. })
    ));

    let mut guard = HalfDuplexLeaseGuard::new();
    assert!(matches!(
        guard.ensure_active(10),
        Err(VoiceError::LeaseRequired)
    ));
    let grant = ResourceGrant {
        grant_id: LeaseId([7u8; 16]),
        owner_worker: "srx-voice".to_owned(),
        cpu_mb: 128,
        vram_mb: 1024,
        priority: 1,
        expires_ns: 500,
    };
    guard
        .acquire(grant, 512, 10)
        .unwrap_or_else(|e| panic!("acquire: {e}"));
    assert!(guard.ensure_active(499).is_ok());
    assert!(matches!(
        guard.ensure_active(500),
        Err(VoiceError::LeaseExpired)
    ));
}

#[test]
fn safety_and_vad_reject_control_chars_zero_receipt_id_and_non_finite_thresholds() {
    let digest = ContentDigest([0xCD; 32]);
    let ctrl_draft = VoiceTranscriptDraft::from_transcript(
        "run\x07cmd".to_owned(),
        9_000,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    assert!(matches!(
        evaluate_voice_action_barrier(&ctrl_draft, ActionRisk::ReadOnly, None, digest, 10, false),
        Err(VoiceError::InvalidInput { .. })
    ));

    let esc_draft = VoiceTranscriptDraft::from_transcript(
        "run\x1b[31mcmd".to_owned(),
        9_000,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    assert!(matches!(
        evaluate_voice_action_barrier(&esc_draft, ActionRisk::ReadOnly, None, digest, 10, false),
        Err(VoiceError::InvalidInput { .. })
    ));

    let oversized_draft = VoiceTranscriptDraft::from_transcript(
        "x".repeat(MAX_TRANSCRIPT_BYTES + 1),
        9_000,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    assert!(matches!(
        evaluate_voice_action_barrier(
            &oversized_draft,
            ActionRisk::ReadOnly,
            None,
            digest,
            10,
            false
        ),
        Err(VoiceError::InvalidInput { .. })
    ));

    let multiline_draft = VoiceTranscriptDraft::from_transcript(
        "line one\n\tline two".to_owned(),
        9_000,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    assert_eq!(
        evaluate_voice_action_barrier(
            &multiline_draft,
            ActionRisk::ReadOnly,
            None,
            digest,
            10,
            false
        ),
        Ok(VoiceActionVerdict::StageDraftOnly)
    );

    let zero_id_receipt = ApprovalReceipt {
        receipt_id: [0u8; 16],
        host_node_id: [0u8; 32],
        device_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        request_id: [3u8; 16],
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        action_digest: digest,
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: 100,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    assert!(matches!(
        evaluate_voice_action_barrier(
            &multiline_draft,
            ActionRisk::ExternalMutation,
            Some(&zero_id_receipt),
            digest,
            10,
            false
        ),
        Err(VoiceError::ApprovalReceiptInvalid)
    ));

    let mut vad = SileroCompatibleVad::new(f64::INFINITY, f64::NAN);
    let loud = vec![1_500i16; VAD_FRAME_SAMPLES];
    assert!(vad.detect_speech_frame(&loud));

    let mut ring = PcmPreRollRing::new(4);
    ring.push_frame(&[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(ring.drain_zeroized(), vec![5, 6, 7, 8]);
}
