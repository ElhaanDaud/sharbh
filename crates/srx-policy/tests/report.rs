use srx_policy::{
    EgressTier, LinearSecretMatcher, ReportDraft, ReportKind, ReportPolicyError, ReportSymptomKind,
    Sha256Digest, SurfaceKind, authorize_report_submission, validate_report_draft,
};
use srx_proto::ProtoVersion;

fn sample_bug_draft() -> ReportDraft {
    ReportDraft {
        schema_version: ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::WrongResult),
        title: "[bug]: sample parser mismatch".to_owned(),
        rendered_body: "### Steps\n1. Run command\n\n### Expected\nok\n\n### Actual\nfail\n"
            .to_owned(),
        crate_scope: Some("srx-policy".to_owned()),
        labels: vec!["bug".to_owned()],
    }
}

fn sample_feature_draft() -> ReportDraft {
    ReportDraft {
        schema_version: ProtoVersion::CURRENT,
        kind: ReportKind::Feature,
        surface: SurfaceKind::DesktopGui,
        symptom_kind: None,
        title: "[feature]: add report preview pane".to_owned(),
        rendered_body: "### Proposal\nRender sanitized report preview before filing.\n".to_owned(),
        crate_scope: Some("srx-ui".to_owned()),
        labels: vec!["enhancement".to_owned()],
    }
}

#[test]
fn valid_bug_and_feature_drafts_authorize_online() {
    let matcher = LinearSecretMatcher::new();

    for draft in [sample_bug_draft(), sample_feature_draft()] {
        let sha = draft.body_sha256();
        let validated = match validate_report_draft(&draft, &matcher) {
            Ok(v) => v,
            Err(e) => panic!("expected valid draft, got {e}"),
        };
        assert_eq!(validated.scrub_status, srx_proto::ScrubStatus::Clean);
        assert_eq!(validated.body_sha256, sha);
        assert!(validated.warnings.is_empty());

        let authorized =
            authorize_report_submission(&draft, &sha, EgressTier::InternetRelay, &matcher);
        assert_eq!(authorized, Ok(validated));
    }
}

#[test]
fn secret_canaries_fail_closed() {
    let matcher = LinearSecretMatcher::new();
    for canary in [
        "ghp_1234567890abcdef123456",
        "sk-ant-api03-1234567890abcdef",
        "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----",
    ] {
        let mut draft = sample_bug_draft();
        draft.rendered_body = format!("trace: {canary}");
        let err = validate_report_draft(&draft, &matcher);
        assert!(matches!(
            err,
            Err(ReportPolicyError::SecretDetected { match_count }) if match_count >= 1
        ));
    }
}

#[test]
fn tv_kiosk_digest_mismatch_airgap_and_security_policy_gates() {
    let matcher = LinearSecretMatcher::new();

    // INV-SURF-10: TV kiosk denied.
    let mut kiosk = sample_bug_draft();
    kiosk.surface = SurfaceKind::TvKiosk;
    assert_eq!(
        validate_report_draft(&kiosk, &matcher),
        Err(ReportPolicyError::TvKioskDenied)
    );

    // INV-SURF-25: stale body_sha256 denied.
    let bug = sample_bug_draft();
    let stale = Sha256Digest([0xAA; 32]);
    assert_eq!(
        authorize_report_submission(&bug, &stale, EgressTier::InternetRelay, &matcher),
        Err(ReportPolicyError::DigestMismatch)
    );

    // AirgapLocal allows local validation (for offline bundle export) but blocks online filing.
    let sha = bug.body_sha256();
    assert!(validate_report_draft(&bug, &matcher).is_ok());
    assert_eq!(
        authorize_report_submission(&bug, &sha, EgressTier::AirgapLocal, &matcher),
        Err(ReportPolicyError::AirgapEgressBlocked)
    );

    // SecurityPolicy warns during validation and blocks public online filing.
    let mut sec = sample_bug_draft();
    sec.symptom_kind = Some(ReportSymptomKind::SecurityPolicy);
    let sec_sha = sec.body_sha256();
    let validated = match validate_report_draft(&sec, &matcher) {
        Ok(v) => v,
        Err(e) => panic!("expected warning result for security-policy, got {e}"),
    };
    assert_eq!(validated.warnings.len(), 1);
    assert_eq!(
        authorize_report_submission(&sec, &sec_sha, EgressTier::InternetRelay, &matcher),
        Err(ReportPolicyError::SecurityVulnerabilityPublicBlocked)
    );
}
