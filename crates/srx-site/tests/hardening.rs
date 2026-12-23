#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_site::cli::{validate_base_path, validate_origin};
use srx_site::validate_build_out_dir;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-site-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn validate_origin_and_base_path_block_injection() {
    assert!(validate_origin("https://sharbh.dev").is_ok());
    assert!(validate_origin("https://sharbhdev.github.io").is_ok());
    for bad in [
        "",
        "javascript:alert(1)",
        "https://",
        "https://sharbh.dev/evil\n",
        "https://sharbh.dev\u{202E}",
        "https://user@sharbh.dev",
        "https://sharbh.dev\\x",
        "https://sharbh.dev/path",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_base_path("/").is_ok());
    assert!(validate_base_path("/sharbh").is_ok());
    for bad in [
        "",
        "no-leading-slash",
        "/../escape",
        "/sharbh\\x",
        "/sharbh\u{202E}",
        "/a?b",
        "/a#b",
    ] {
        assert!(
            validate_base_path(bad).is_err(),
            "base_path must reject: {bad:?}"
        );
    }
}

#[test]
fn build_site_refuses_root_repo_bidi_and_symlink_out_dir() {
    let dir = temp_dir("outdir");
    assert!(validate_build_out_dir(&dir, Path::new("")).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/")).is_err());
    assert!(validate_build_out_dir(&dir, &dir).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/tmp/out\u{202E}dir")).is_err());

    #[cfg(unix)]
    {
        use srx_site::build_site;
        use srx_site::cli::{BuildMode, BuildOptions, SiteTarget};
        let victim = dir.join("victim");
        let sentinel = victim.join("keep.txt");
        std::fs::create_dir_all(&victim).unwrap_or_else(|e| panic!("mkdir victim: {e}"));
        std::fs::write(&sentinel, b"precious").unwrap_or_else(|e| panic!("write sentinel: {e}"));
        let sym_out = dir.join("sym-out");
        std::os::unix::fs::symlink(&victim, &sym_out)
            .unwrap_or_else(|e| panic!("symlink out: {e}"));

        let opts = BuildOptions {
            target: SiteTarget::Website,
            repo: dir.clone(),
            out: sym_out,
            origin: "https://sharbh.dev".to_owned(),
            base_path: "/".to_owned(),
            mode: BuildMode::Slim,
            release_manifest: None,
            bench_receipt: None,
            arcade_dir: None,
            pitch_media_dir: None,
        };
        assert!(build_site(&opts).is_err());
        assert!(sentinel.is_file(), "symlink target must not be deleted");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn validate_origin_authority_cli_path_and_git_sha_checks() {
    use srx_site::cli::validate_cli_path;
    use srx_site::manifest::is_valid_git_sha;

    assert!(validate_origin("https://sharbh.dev:443").is_ok());
    assert!(validate_origin("http://[::1]:8080").is_ok());
    for bad in [
        "https://sharbh.dev:0",
        "https://sharbh.dev:99999",
        "https://-sharbh.dev",
        "https://sharbh..dev",
        "https://sharbh.dev;evil",
        "https://sharbh.dev<script>",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_cli_path("--repo", Path::new("repo")).is_ok());
    assert!(validate_cli_path("--repo", Path::new("")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{202E}x")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{0085}x")).is_err());

    assert!(is_valid_git_sha("abcdef1"));
    assert!(is_valid_git_sha("0123456789abcdef0123456789abcdef01234567"));
    for bad in ["", "abc", "zzzzzzz", "abcdef1;rm -rf /", "abcdef1\n"] {
        assert!(!is_valid_git_sha(bad), "sha must reject: {bad:?}");
    }
}

#[test]
fn all_site_icons_render_from_shared_ir() {
    use srx_site::theme::{ICON_NAMES, icon};

    let fallback = icon("__unknown_icon_name__");
    assert!(fallback.contains(r#"<circle cx="12" cy="12" r="9"/>"#));

    for &name in ICON_NAMES {
        let svg = icon(name);
        assert!(
            svg.starts_with(r#"<svg class="icon"#),
            "icon {name} missing icon class: {svg}"
        );
        assert!(
            svg.contains(r#"aria-hidden="true""#),
            "icon {name} missing aria-hidden: {svg}"
        );
        assert!(
            svg.ends_with("</svg>"),
            "icon {name} missing closing svg: {svg}"
        );
        assert_ne!(
            svg, fallback,
            "icon {name} fell back instead of resolving from srx-icons IR"
        );
        if name == "arrow-right" {
            assert!(
                svg.starts_with(r#"<svg class="icon arrow-glide""#),
                "arrow-right missing arrow-glide class: {svg}"
            );
        }
    }

    for id in [
        "sharbh-mark",
        "shulni-lang",
        "git-branch",
        "palette",
        "file-rust",
        "folder-src",
    ] {
        let svg = srx_site::theme::showcase_icon(id)
            .unwrap_or_else(|| panic!("showcase_icon missing {id}"));
        assert!(
            svg.starts_with(r#"<svg class="icon icon--lg""#) && svg.ends_with("</svg>"),
            "invalid showcase_icon SVG for {id}: {svg}"
        );
    }
    assert!(srx_site::theme::showcase_icon("does-not-exist").is_none());
}

#[test]
fn markdown_and_mermaid_sanitizers_block_unknown_schemes_query_media_c1_and_bidi() {
    use srx_site::diagrams::sanitize_mermaid_block;
    use srx_site::markdown::{render_markdown, sanitize_href};
    use std::collections::BTreeMap;

    let routes = BTreeMap::new();
    assert_eq!(
        sanitize_href("custom:alert(1)", Some("docs"), "/", &routes),
        "#"
    );
    let rendered = render_markdown(
        "<img src=\"brand/assets/mark.svg?evil=1.svg\" alt=\"x\">\n\n<picture><source media=\"url(evil)\" srcset=\"brand/assets/mark.svg\"></picture>",
        "/",
    );
    assert!(!rendered.contains("?evil=1.svg"), "got {rendered}");
    assert!(!rendered.contains("url(evil)"), "got {rendered}");

    let mermaid = "flowchart TD\nA[\"ok\"] --> B[\"safe\"]\nC[\"c1\u{0085}\"] --> D\nE[\"bidi\u{202E}\"] --> F\n";
    let clean = sanitize_mermaid_block(mermaid).unwrap_or_else(|| panic!("expected Some"));
    assert!(clean.contains("A[\"ok\"]"));
    assert!(!clean.contains("c1"));
    assert!(!clean.contains("bidi"));
}

#[test]
fn release_manifest_and_verify_site_block_symlinks_traversal_and_banned_html() {
    use srx_site::cli::{BuildMode, SiteTarget};
    use srx_site::ingest::load_release_manifest;
    use srx_site::verify::verify_site;

    let dir = temp_dir("manifest-verify");
    let bad_url = r#"{"schema_version":1,"version":"0.1.0","tag":"v0.1.0","published_at":"2026-12-23","artifacts":[{"os":"linux","arch":"x86_64","filename":"srx.tar.gz","bytes":10,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","url":"https://github.com/SharbhDev/sharbh/releases/download/../../evil"}]}"#;
    let bad_url_path = dir.join("bad-url.json");
    std::fs::write(&bad_url_path, bad_url).unwrap_or_else(|e| panic!("write bad_url: {e}"));
    assert!(load_release_manifest(&bad_url_path).is_err());

    let bad_file = r#"{"schema_version":1,"version":"0.1.0","tag":"v0.1.0","published_at":"2026-12-23","artifacts":[{"os":"linux","arch":"x86_64","filename":".hidden\u202Egz","bytes":10,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","url":"https://github.com/SharbhDev/sharbh/releases/download/v0.1.0/srx.tar.gz"}]}"#;
    let bad_file_path = dir.join("bad-file.json");
    std::fs::write(&bad_file_path, bad_file).unwrap_or_else(|e| panic!("write bad_file: {e}"));
    assert!(load_release_manifest(&bad_file_path).is_err());

    #[cfg(unix)]
    {
        let sym_manifest = dir.join("sym-manifest.json");
        std::os::unix::fs::symlink(&bad_url_path, &sym_manifest)
            .unwrap_or_else(|e| panic!("symlink manifest: {e}"));
        assert!(load_release_manifest(&sym_manifest).is_err());
    }

    let make_site_out = |name: &str, body: &str| {
        let out = dir.join(name);
        std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("mkdir out: {e}"));
        std::fs::write(
            out.join("_headers"),
            "/*\n  Content-Security-Policy: default-src 'self'; script-src 'none'; frame-ancestors 'none'; form-action 'none'\n  X-Frame-Options: DENY\n  Permissions-Policy: camera=()\n",
        )
        .unwrap_or_else(|e| panic!("write _headers: {e}"));
        std::fs::write(out.join("index.html"), body).unwrap_or_else(|e| panic!("write html: {e}"));
        out
    };

    let embed_out = make_site_out(
        "embed",
        "<html><head><title>A</title></head><body><embed src=\"x\"></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &embed_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    let proto_rel_out = make_site_out(
        "proto",
        "<html><head><title>B</title></head><body><img src=\"//evil.example/a.png\" width=\"1\" height=\"1\"></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &proto_rel_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    let escape_out = make_site_out(
        "escape",
        "<html><head><title>C</title></head><body><a href=\"/../../etc/passwd\">x</a></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &escape_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    #[cfg(unix)]
    {
        let sym_out = make_site_out(
            "sym",
            "<html><head><title>D</title></head><body>ok</body></html>",
        );
        std::os::unix::fs::symlink(bad_url_path, sym_out.join("leak.json"))
            .unwrap_or_else(|e| panic!("symlink out file: {e}"));
        assert!(
            verify_site(
                &dir,
                &sym_out,
                SiteTarget::Website,
                BuildMode::Slim,
                "/",
                false
            )
            .is_err()
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bench_receipt_rejects_bad_schema_bidi_and_symlinks() {
    use srx_site::ingest::load_bench_receipt;

    let dir = temp_dir("bench-receipt-hardening");
    let bad_schema = dir.join("bad-schema.json");
    std::fs::write(
        &bad_schema,
        r#"{"schema":"sharbh.other/v1","bucket":"Deterministic","hello_tax_tokens":10,"hello_tax_limit":100,"cold_start_ms":42,"verify_self_test":true,"interop_runners":{"ademark":false,"ade_bench":false,"adebench":false},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_schema: {e}"));
    assert!(load_bench_receipt(&bad_schema).is_err());

    let bad_bucket = dir.join("bad-bucket.json");
    std::fs::write(
        &bad_bucket,
        "{\"schema\":\"sharbh.bench-hooks/v1\",\"bucket\":\"Det\u{202E}erministic\",\"hello_tax_tokens\":10,\"hello_tax_limit\":100,\"cold_start_ms\":42,\"verify_self_test\":true,\"interop_runners\":{\"ademark\":false,\"ade_bench\":false,\"adebench\":false},\"passed\":true}",
    )
    .unwrap_or_else(|e| panic!("write bad_bucket: {e}"));
    assert!(load_bench_receipt(&bad_bucket).is_err());

    let good = dir.join("good.json");
    std::fs::write(
        &good,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":10,"hello_tax_limit":100,"cold_start_ms":42,"verify_self_test":true,"interop_runners":{"ademark":true,"ade_bench":false,"adebench":false},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write good: {e}"));
    assert!(load_bench_receipt(&good).is_ok());

    let enum_good = dir.join("enum-good.json");
    std::fs::write(
        &enum_good,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"pass","interop_runners":{"ademark":"not_installed_interop","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write enum_good: {e}"));
    let decoded =
        load_bench_receipt(&enum_good).unwrap_or_else(|e| panic!("load enum_good failed: {e}"));
    assert!(decoded.verify_self_test);
    assert!(!decoded.ademark);
    assert!(!decoded.ade_bench);
    assert!(decoded.adebench);

    let bad_verify_enum = dir.join("bad-verify-enum.json");
    std::fs::write(
        &bad_verify_enum,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"maybe","interop_runners":{"ademark":"not_installed_interop","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_verify_enum: {e}"));
    assert!(load_bench_receipt(&bad_verify_enum).is_err());

    let bad_runner_enum = dir.join("bad-runner-enum.json");
    std::fs::write(
        &bad_runner_enum,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"pass","interop_runners":{"ademark":"yes","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_runner_enum: {e}"));
    assert!(load_bench_receipt(&bad_runner_enum).is_err());

    #[cfg(unix)]
    {
        let sym = dir.join("sym-bench.json");
        std::os::unix::fs::symlink(&good, &sym).unwrap_or_else(|e| panic!("symlink bench: {e}"));
        assert!(load_bench_receipt(&sym).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}
