//! Integration tests for `srx-voice` (`FF-107`, `VOC-02/03/05/07`, `P-03`).

use srx_onnx::{OnnxModelKind, compute_sha256};
use srx_proto::{
    ActionRisk, ApprovalDecision, ApprovalReceipt, ContentDigest, EgressTier, HardwareSig, LeaseId,
    ResourceGrant, SessionId, Sha256Digest, VoiceVocab,
};
use srx_voice::{
    G2pBackend, HalfDuplexLeaseGuard, IDLE_MIC_CLOSE_NS, LoquiCompatibleG2p, OfflineKokoroPipeline,
    OfflineParakeetPipeline, PcmPreRollRing, SileroCompatibleVad, SttPipeline, TtsPipeline,
    VAD_FRAME_SAMPLES, VoiceActionVerdict, VoiceError, VoiceModelArtifact, VoiceModelManifest,
    VoiceState, VoiceTranscriptDraft, VoiceVadController, ensure_offline_audio_boundary,
    evaluate_voice_action_barrier, validate_weight_license, verify_voice_manifest,
};
use std::process::Command;

#[test]
fn weight_license_allowlist_and_manifest_sha256_pinning() {
    assert!(validate_weight_license("MIT", None).is_ok());
    assert!(validate_weight_license("Apache-2.0", None).is_ok());
    assert!(validate_weight_license("CC-BY-4.0", Some("NVIDIA Parakeet")).is_ok());
    assert!(matches!(
        validate_weight_license("CC-BY-4.0", None),
        Err(VoiceError::MissingAttribution)
    ));
    for banned in ["GPL-3.0", "AGPL-3.0", "LGPL-2.1", "MPL-2.0", "CC-BY-NC-4.0"] {
        assert!(matches!(
            validate_weight_license(banned, None),
            Err(VoiceError::DisallowedWeightLicense { .. })
        ));
    }

    let dir = std::env::temp_dir().join(format!("srx-voice-manifest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod: {e}"));
    }
    let payload = b"onnx-weights-fixture";
    std::fs::write(dir.join("model.onnx"), payload).unwrap_or_else(|e| panic!("write: {e}"));
    let manifest = VoiceModelManifest {
        model_kind: OnnxModelKind::SileroVad,
        license: "MIT".to_owned(),
        attribution: None,
        artifacts: vec![VoiceModelArtifact {
            rel_path: "model.onnx".to_owned(),
            expected_sha256: compute_sha256(payload),
        }],
    };
    assert!(verify_voice_manifest(&manifest, &dir, 0o700, None).is_ok());
    assert!(verify_voice_manifest(&manifest, &dir, 0o700, Some("/tmp/evil.so")).is_err());
    assert!(verify_voice_manifest(&manifest, &dir, 0o755, None).is_err());

    let mut bad = manifest;
    bad.artifacts[0].expected_sha256[0] ^= 0xFF;
    assert!(verify_voice_manifest(&bad, &dir, 0o700, None).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn airgap_audio_upload_blocked_and_vad_barge_in_idle_close() {
    assert!(ensure_offline_audio_boundary(EgressTier::AirgapLocal, None).is_ok());
    assert!(matches!(
        ensure_offline_audio_boundary(EgressTier::AirgapLocal, Some("https://evil.example/a")),
        Err(VoiceError::AirgapAudioUploadBlocked { .. })
    ));

    let mut ring = PcmPreRollRing::new(VAD_FRAME_SAMPLES * 2);
    let mut ctrl = VoiceVadController::new(SileroCompatibleVad::default());
    assert_eq!(ctrl.state(), VoiceState::VoiceOff);
    assert_eq!(ctrl.state().glyph_id(), "mic-off");

    ctrl.enter_standby(0);
    assert_eq!(ctrl.state().glyph_id(), "ear");
    assert!(ctrl.state().is_capturing());

    let loud = vec![1_500i16; VAD_FRAME_SAMPLES];
    let st1 = ctrl.process_frame(&loud, &mut ring, 100);
    assert_eq!(st1, VoiceState::VoiceWakingModel);
    assert_eq!(st1.glyph_id(), "loader-circle");

    let st2 = ctrl.process_frame(&loud, &mut ring, 200);
    assert_eq!(st2, VoiceState::VoiceMicLive);
    assert_eq!(st2.glyph_id(), "mic");

    let mut tts_out = vec![500i16; 32];
    assert!(ctrl.apply_barge_in_zero_fill(&mut tts_out));
    assert!(tts_out.iter().all(|&s| s == 0));

    let silent = vec![0i16; VAD_FRAME_SAMPLES];
    let closed = ctrl.process_frame(&silent, &mut ring, 200 + IDLE_MIC_CLOSE_NS);
    assert_eq!(closed, VoiceState::VoiceOff);
    assert!(ring.is_empty());
}

#[test]
fn zero_gpl_g2p_half_duplex_lease_and_action_risk_barrier() {
    let g2p = LoquiCompatibleG2p::new();
    assert!(!g2p.engine_name().contains("espeak"));
    let ph = g2p
        .phonemize("sharbh cargo test passed")
        .unwrap_or_else(|e| panic!("g2p: {e}"));
    assert!(ph.contains(&"SH".to_owned()));
    assert!(g2p.phonemize("bad\x07ctrl").is_err());

    let kokoro = OfflineKokoroPipeline::new();
    let audio = kokoro
        .synthesize_offline(&ph, &std::sync::atomic::AtomicBool::new(false))
        .unwrap_or_else(|e| panic!("kokoro: {e}"));
    assert!(!audio.is_empty());

    let mut ring = PcmPreRollRing::new(VAD_FRAME_SAMPLES);
    ring.push_frame(&[42i16; VAD_FRAME_SAMPLES]);
    let mut guard = HalfDuplexLeaseGuard::new();
    let grant = ResourceGrant {
        grant_id: LeaseId([1u8; 16]),
        owner_worker: "srx-voice".to_owned(),
        cpu_mb: 256,
        vram_mb: 1024,
        priority: 2,
        expires_ns: 500,
    };
    assert!(matches!(
        guard.acquire(grant.clone(), 850, 500),
        Err(VoiceError::LeaseExpired)
    ));
    guard
        .acquire(grant.clone(), 850, 100)
        .unwrap_or_else(|e| panic!("acquire: {e}"));
    assert!(matches!(
        guard.acquire(grant, 850, 100),
        Err(VoiceError::LeaseBusy)
    ));

    let stt = OfflineParakeetPipeline::new(Some("check srx proto".to_owned()));
    let vocab = VoiceVocab {
        terms: vec!["Sharbh".to_owned()],
        aliases: vec![("srx proto".to_owned(), "srx-proto".to_owned())],
        max_terms: 64,
    };
    let text = stt
        .transcribe_offline(&[10i16; 16], &vocab)
        .unwrap_or_else(|e| panic!("stt: {e}"));
    assert_eq!(text, "check srx-proto");

    let _ = guard.terminate_and_reclaim(&mut ring);
    assert!(ring.is_empty());
    assert!(guard.active_grant().is_none());

    // ActionRisk barrier & SpeakerId ban.
    let draft = VoiceTranscriptDraft::from_transcript(
        "git push --force".to_owned(),
        9_900,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    assert!(!draft.human_approved);
    let digest = ContentDigest([0xAB; 32]);
    assert!(matches!(
        evaluate_voice_action_barrier(&draft, ActionRisk::ReadOnly, None, digest, 10, true),
        Err(VoiceError::SpeakerIdBanned)
    ));
    assert_eq!(
        evaluate_voice_action_barrier(&draft, ActionRisk::LocalStateWrite, None, digest, 10, false),
        Ok(VoiceActionVerdict::StageDraftOnly)
    );
    assert!(matches!(
        evaluate_voice_action_barrier(
            &draft,
            ActionRisk::ExternalMutation,
            None,
            digest,
            10,
            false
        ),
        Err(VoiceError::ApprovalReceiptRequired)
    ));
    let mut forged = draft.clone();
    forged.human_approved = true;
    assert!(matches!(
        evaluate_voice_action_barrier(&forged, ActionRisk::ReadOnly, None, digest, 10, false),
        Err(VoiceError::ApprovalReceiptRequired)
    ));
    let valid_receipt = ApprovalReceipt {
        receipt_id: [0x55; 16],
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
    assert_eq!(
        evaluate_voice_action_barrier(
            &draft,
            ActionRisk::DestructiveOrPrivilege,
            Some(&valid_receipt),
            digest,
            10,
            false
        ),
        Ok(VoiceActionVerdict::ApprovedWithReceipt {
            receipt_id: [0x55; 16]
        })
    );
}

#[test]
fn srx_voice_cli_self_test_passes() {
    let out = Command::new(env!("CARGO_BIN_EXE_srx-voice"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-voice: {e}"));
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("srx-voice self-test OK:"));
}
