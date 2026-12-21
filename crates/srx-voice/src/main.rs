#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-voice` disposable worker CLI supporting `--help`, `--version`, and `--self-test`.

use srx_onnx::OnnxModelKind;
use srx_proto::{
    ActionRisk, ApprovalDecision, ApprovalReceipt, ContentDigest, EgressTier, HardwareSig, LeaseId,
    ResourceGrant, SessionId, Sha256Digest, VoiceVocab,
};
use srx_voice::{
    G2pBackend, HalfDuplexLeaseGuard, LoquiCompatibleG2p, OfflineKokoroPipeline,
    OfflineParakeetPipeline, PcmPreRollRing, SileroCompatibleVad, SttPipeline, TtsPipeline,
    VAD_FRAME_SAMPLES, VoiceActionVerdict, VoiceState, VoiceTranscriptDraft, VoiceVadController,
    ensure_offline_audio_boundary, evaluate_voice_action_barrier, validate_weight_license,
};
use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("srx-voice - Offline local voice dictation and TTS worker for Sharbh");
    println!();
    println!("USAGE:");
    println!("  srx-voice --self-test");
    println!("  srx-voice --help");
    println!("  srx-voice --version");
}

fn run_self_test() -> Result<String, String> {
    validate_weight_license("MIT", None).map_err(|e| format!("MIT license: {e}"))?;
    validate_weight_license("Apache-2.0", None).map_err(|e| format!("Apache license: {e}"))?;
    validate_weight_license("CC-BY-4.0", Some("NVIDIA Parakeet attribution"))
        .map_err(|e| format!("CC-BY-4.0 attributed: {e}"))?;
    if validate_weight_license("CC-BY-4.0", None).is_ok() {
        return Err("unattributed CC-BY-4.0 was allowed".to_owned());
    }
    if validate_weight_license("GPL-3.0", None).is_ok() {
        return Err("GPL-3.0 weight license was allowed".to_owned());
    }

    ensure_offline_audio_boundary(EgressTier::AirgapLocal, None)
        .map_err(|e| format!("airgap local none: {e}"))?;
    if ensure_offline_audio_boundary(EgressTier::AirgapLocal, Some("https://cloud.example/mic"))
        .is_ok()
    {
        return Err("airgap audio upload was allowed".to_owned());
    }

    let mut ring = PcmPreRollRing::new(VAD_FRAME_SAMPLES * 4);
    let mut ctrl = VoiceVadController::new(SileroCompatibleVad::default());
    ctrl.enter_standby(0);
    let speech_frame = vec![2_000i16; VAD_FRAME_SAMPLES];
    let _ = ctrl.process_frame(&speech_frame, &mut ring, 1);
    let st = ctrl.process_frame(&speech_frame, &mut ring, 2);
    if st != VoiceState::VoiceMicLive || st.glyph_id() != "mic" {
        return Err("VAD did not enter VoiceMicLive".to_owned());
    }
    let mut tts_buf = vec![100i16; 16];
    if !ctrl.apply_barge_in_zero_fill(&mut tts_buf) || tts_buf.iter().any(|&s| s != 0) {
        return Err("barge-in zero-fill failed".to_owned());
    }

    let g2p = LoquiCompatibleG2p::new();
    let ph = g2p
        .phonemize("sharbh build passed")
        .map_err(|e| format!("g2p: {e}"))?;
    if ph.is_empty() {
        return Err("g2p returned empty phonemes".to_owned());
    }
    let kokoro = OfflineKokoroPipeline::new();
    let synth = kokoro
        .synthesize_offline(&ph, &ctrl.barge_in)
        .map_err(|e| format!("kokoro: {e}"))?;
    if synth.iter().any(|&s| s != 0) {
        return Err("kokoro did not honor active barge-in zero-fill".to_owned());
    }

    let mut lease = HalfDuplexLeaseGuard::new();
    let grant = ResourceGrant {
        grant_id: LeaseId([1u8; 16]),
        owner_worker: "srx-voice".to_owned(),
        cpu_mb: 256,
        vram_mb: 1024,
        priority: 1,
        expires_ns: 1000,
    };
    lease
        .acquire(grant, 850, 10)
        .map_err(|e| format!("lease acquire: {e}"))?;
    let vocab = VoiceVocab {
        terms: vec!["Sharbh".to_owned()],
        aliases: vec![("sharp".to_owned(), "Sharbh".to_owned())],
        max_terms: 64,
    };
    let stt = OfflineParakeetPipeline::new(Some("check sharp".to_owned()));
    let text = stt
        .transcribe_offline(&speech_frame, &vocab)
        .map_err(|e| format!("stt: {e}"))?;
    if text != "check Sharbh" {
        return Err(format!("vocab rerank mismatch: {text}"));
    }
    let _ = lease.terminate_and_reclaim(&mut ring);
    if !ring.is_empty() || lease.active_grant().is_some() {
        return Err("lease reclaim did not clear ring".to_owned());
    }

    let draft = VoiceTranscriptDraft::from_transcript(
        text,
        9_500,
        OnnxModelKind::ParakeetTdt06bInt8.model_id(),
    );
    let digest = ContentDigest([7u8; 32]);
    if evaluate_voice_action_barrier(
        &draft,
        ActionRisk::ExternalMutation,
        None,
        digest,
        10,
        false,
    )
    .is_ok()
    {
        return Err("ExternalMutation allowed without ApprovalReceipt".to_owned());
    }
    let receipt = ApprovalReceipt {
        receipt_id: [9u8; 16],
        host_node_id: [0u8; 32],
        device_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        request_id: [3u8; 16],
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        action_digest: digest,
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: 100,
        signature: HardwareSig::Ed25519([0x11u8; 64]),
    };
    match evaluate_voice_action_barrier(
        &draft,
        ActionRisk::ExternalMutation,
        Some(&receipt),
        digest,
        10,
        false,
    ) {
        Ok(VoiceActionVerdict::ApprovedWithReceipt { .. }) => {}
        other => return Err(format!("expected ApprovedWithReceipt, got {other:?}")),
    }

    Ok(
        "srx-voice self-test OK: license=pass airgap=pass vad=pass g2p=pass lease=pass safety=pass"
            .to_owned(),
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        [] | ["--help" | "-h"] => {
            print_help();
            ExitCode::SUCCESS
        }
        ["--version" | "-V"] => {
            println!("srx-voice {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--self-test"] => match run_self_test() {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("ERROR: invalid arguments: {}", args.join(" "));
            ExitCode::FAILURE
        }
    }
}
