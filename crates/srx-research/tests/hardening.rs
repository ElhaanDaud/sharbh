#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_research::fetch::{
    MAX_FETCH_URL_BYTES, fetch_paper, validate_domain_slug, validate_fetch_url,
};
use srx_research::model::{
    Adjudication, CACHE_DIR_REL_PATH, GradeConfidence, Liveness, PaperRecord, SharbhRelation,
    SourceChannel, TrustTier,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-research-harden-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

fn sample_paper(domain: &str, pdf_url: &str) -> PaperRecord {
    PaperRecord {
        canonical_id: "arxiv:2401.00001".to_owned(),
        pinned_id: "2401.00001v1".to_owned(),
        channel: SourceChannel::Arxiv,
        title: "Sample".to_owned(),
        authors: vec!["Author".to_owned()],
        published: "2024-01-01".to_owned(),
        venue: "arXiv".to_owned(),
        peer_reviewed: false,
        primary_category: "cs.CR".to_owned(),
        abs_url: "https://arxiv.org/abs/2401.00001v1".to_owned(),
        pdf_url: Some(pdf_url.to_owned()),
        doi: None,
        code_url: None,
        domain: domain.to_owned(),
        subdomain: "hardening".to_owned(),
        sharbh_components: vec!["srx-research".to_owned()],
        target_artifacts: vec!["specs/verify.md".to_owned()],
        relation: SharbhRelation::Validate,
        trust_tier: TrustTier::T2,
        adjudication: Adjudication::Preprint,
        liveness: Liveness::Active,
        grade_confidence: GradeConfidence::Moderate,
        confidence_domains: vec!["security".to_owned()],
        summary: "Test paper".to_owned(),
        claims: Vec::new(),
        limitations: "None".to_owned(),
        cache_pdf_sha256: None,
        cache_text_sha256: None,
        admitted_on: "2024-01-02".to_owned(),
    }
}

#[test]
fn validate_fetch_url_enforces_https_public_host_and_bounds() {
    assert!(validate_fetch_url("https://arxiv.org/pdf/2401.00001.pdf").is_ok());

    let oversized = format!("https://arxiv.org/{}", "a".repeat(MAX_FETCH_URL_BYTES));
    for bad in [
        "",
        "http://arxiv.org/pdf/2401.00001.pdf",
        "file:///etc/passwd",
        "-K/etc/passwd",
        "https://127.0.0.1/x",
        "https://169.254.169.254/latest",
        "https://10.0.0.1/x",
        "https://100.64.0.1/x",
        "https://[::1]/x",
        "https://[::ffff:127.0.0.1]/x",
        "https://[fc00::1]/x",
        "https://[fe80::1]/x",
        "https://localhost/x",
        "https://foo.local/x",
        "https://user@arxiv.org/x",
        "https://arxiv.org/a\u{202E}pdf",
        "https://arxiv.org/a\u{0085}pdf",
        "https://arxiv.org/a\\b",
        &oversized,
    ] {
        assert!(
            validate_fetch_url(bad).is_err(),
            "expected reject for: {bad}"
        );
    }
}

#[test]
fn validate_domain_slug_enforces_single_segment_lowercase_ascii() {
    assert!(validate_domain_slug("agent-security").is_ok());
    assert!(validate_domain_slug("dom_1").is_ok());
    for bad in ["", "../escape", "a/b", "a\\b", "Agent", "a..b"] {
        assert!(
            validate_domain_slug(bad).is_err(),
            "expected reject for domain: {bad}"
        );
    }
}

#[test]
fn fetch_paper_rejects_bad_domain_ssrf_and_symlink_cache_without_curl() {
    let dir = temp_dir("fetch");
    assert!(
        fetch_paper(
            &dir,
            &sample_paper("../escape", "https://arxiv.org/pdf/2401.00001.pdf")
        )
        .is_err()
    );
    assert!(
        fetch_paper(
            &dir,
            &sample_paper("agent-security", "http://arxiv.org/pdf/2401.00001.pdf")
        )
        .is_err()
    );
    assert!(
        fetch_paper(
            &dir,
            &sample_paper("agent-security", "https://127.0.0.1/evil.pdf")
        )
        .is_err()
    );

    #[cfg(unix)]
    {
        let outside = dir.join("outside");
        std::fs::create_dir_all(&outside).unwrap_or_else(|e| panic!("mkdir outside: {e}"));
        let cache_root = dir.join(CACHE_DIR_REL_PATH);
        std::fs::create_dir_all(cache_root.parent().unwrap_or(&dir))
            .unwrap_or_else(|e| panic!("mkdir .srx: {e}"));
        std::os::unix::fs::symlink(&outside, &cache_root)
            .unwrap_or_else(|e| panic!("symlink cache_root: {e}"));
        assert!(
            fetch_paper(
                &dir,
                &sample_paper("agent-security", "https://arxiv.org/pdf/2401.00001.pdf")
            )
            .is_err()
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}
