//! Integration tests for [`srx_telemetry::distill`] (`P-13`, `specs/proto.md` §4.1 rules 12 & 14).

use srx_proto::{ChangeId, ContentDigest, Oid, ProtoVersion, RepoHashAlgo, UnknownReason, Verdict};
use srx_telemetry::{
    DistillationRecord, ScrubStatus, SourceModelMeta, TelemetryError,
    export_clean_distillation_jsonl, is_allowed_distillation_license, validate_distillation_record,
};

fn clean_record() -> DistillationRecord {
    DistillationRecord {
        schema_version: ProtoVersion::CURRENT,
        export_id: [1u8; 16],
        trace_id: [2u8; 16],
        span_ids: vec![[3u8; 8]],
        change_id: ChangeId([4u8; 16]),
        repo_id: "sharbh-dev/sample".to_owned(),
        base_commit_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [5u8; 32],
        },
        task_format: "patch-verify-v1".to_owned(),
        payload_digest: ContentDigest([6u8; 32]),
        outcome: Verdict::Pass,
        verifier_evidence: vec![ContentDigest([7u8; 32])],
        source_model: SourceModelMeta {
            provider: "local".to_owned(),
            model_id: "qwen2.5-coder-7b-q4".to_owned(),
            weights_license: "Apache-2.0".to_owned(),
            distillation_permitted: true,
        },
        repo_license_spdx: "MIT".to_owned(),
        taint_labels: vec!["local-only".to_owned()],
        scrub_pipeline_version: "1.0.0".to_owned(),
        scrub_status: ScrubStatus::Clean,
        human_consent_actor: Some("operator-local".to_owned()),
    }
}

#[test]
fn clean_record_passes_and_exports_jsonl() -> Result<(), TelemetryError> {
    let ok = clean_record();
    validate_distillation_record(&ok)?;
    assert!(is_allowed_distillation_license("MIT"));
    assert!(is_allowed_distillation_license(
        "Apache-2.0 WITH LLVM-exception"
    ));
    assert!(is_allowed_distillation_license("CC-BY-4.0"));
    assert!(!is_allowed_distillation_license("GPL-3.0"));

    let mut bad_status = clean_record();
    bad_status.scrub_status = ScrubStatus::SecretDetected;
    let mut bad_license = clean_record();
    bad_license.repo_license_spdx = "AGPL-3.0".to_owned();

    let (jsonl, dropped) = export_clean_distillation_jsonl(&[ok.clone(), bad_status, bad_license])?;
    assert_eq!(dropped, 2);
    let lines: Vec<&str> = jsonl.lines().collect();
    assert_eq!(lines.len(), 1);
    let round_trip: DistillationRecord =
        serde_json::from_str(lines[0]).map_err(|e| TelemetryError::Serialization(e.to_string()))?;
    assert_eq!(round_trip, ok);
    Ok(())
}

#[test]
fn rejects_unscrubbed_unlicensed_unconsented_and_holdout_records() {
    for status in [
        ScrubStatus::SecretDetected,
        ScrubStatus::PiiDetected,
        ScrubStatus::HoldoutDerived,
    ] {
        let mut r = clean_record();
        r.scrub_status = status;
        assert!(matches!(
            validate_distillation_record(&r),
            Err(TelemetryError::DistillationRejected(_))
        ));
    }

    for spdx in ["GPL-3.0", "AGPL-3.0", "BSL-1.1", ""] {
        let mut r = clean_record();
        r.repo_license_spdx = spdx.to_owned();
        assert!(validate_distillation_record(&r).is_err());
    }

    let mut bad_weights = clean_record();
    bad_weights.source_model.weights_license = "OpenMDW-1.1".to_owned();
    assert!(validate_distillation_record(&bad_weights).is_err());

    let mut disallowed_model = clean_record();
    disallowed_model.source_model.distillation_permitted = false;
    assert!(validate_distillation_record(&disallowed_model).is_err());

    let mut no_consent = clean_record();
    no_consent.human_consent_actor = None;
    assert!(validate_distillation_record(&no_consent).is_err());

    for verdict in [
        Verdict::Unknown {
            reason: UnknownReason::TimedOut,
        },
        Verdict::Fail,
    ] {
        let mut r = clean_record();
        r.outcome = verdict;
        assert!(validate_distillation_record(&r).is_err());
    }

    let mut no_evidence = clean_record();
    no_evidence.verifier_evidence.clear();
    assert!(validate_distillation_record(&no_evidence).is_err());

    let mut non_canonical_oid = clean_record();
    let mut bytes = [0u8; 32];
    bytes[25] = 0x01;
    non_canonical_oid.base_commit_oid = Oid {
        algo: RepoHashAlgo::Sha1,
        bytes,
    };
    assert!(validate_distillation_record(&non_canonical_oid).is_err());

    let mut holdout_label = clean_record();
    holdout_label.taint_labels.push("oracle-Holdout".to_owned());
    assert!(validate_distillation_record(&holdout_label).is_err());

    let mut leaked_secret = clean_record();
    leaked_secret.repo_id = "org/ghp_1234567890abcdefghijklmnop".to_owned();
    assert!(validate_distillation_record(&leaked_secret).is_err());

    let mut leaked_email = clean_record();
    leaked_email.human_consent_actor = Some("alice@example.com".to_owned());
    assert!(validate_distillation_record(&leaked_email).is_err());
}
