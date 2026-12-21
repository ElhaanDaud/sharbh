use srx_site::cli::{BuildMode, BuildOptions, CheckOptions, SiteTarget};
use srx_site::error::SiteError;
use srx_site::ingest::{normalize_subtrack, parse_scenario};
use srx_site::markdown::render_markdown;
use srx_site::{build_site, check_site};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-site-test-{label}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn collect_tree(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_tree(&path, base, out);
        } else if path.is_file() {
            let rel = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path).unwrap_or_default();
            out.push((rel, bytes));
        }
    }
}

#[test]
fn live_repo_dual_target_check_passes() {
    let root = repo_root();
    let report = check_site(&CheckOptions {
        repo: root,
        verify_targets: vec![SiteTarget::GhPages, SiteTarget::Website],
        mode: BuildMode::Slim,
        out: None,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("check_site failed: {e}"));

    assert_eq!(report.manifests.len(), 2);
    for m in &report.manifests {
        assert_eq!(m.js_file_count, 0);
        assert_eq!(m.wasm_file_count, 0);
        assert_eq!(m.broken_link_count, 0);
        assert_eq!(m.subtrack_count, 20);
        assert_eq!(m.scenario_round_count, 26);
        assert_eq!(m.dossier_count, m.ledger_source_count);
    }
}

#[test]
fn website_build_is_deterministic_bit_for_bit() {
    let root = repo_root();
    let dir_a = temp_dir("det-a");
    let dir_b = temp_dir("det-b");

    let m_a = build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root.clone(),
        out: dir_a.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("build A failed: {e}"));
    let m_b = build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root,
        out: dir_b.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("build B failed: {e}"));

    assert_eq!(m_a.to_json_string(), m_b.to_json_string());

    let mut tree_a = Vec::new();
    let mut tree_b = Vec::new();
    collect_tree(&dir_a, &dir_a, &mut tree_a);
    collect_tree(&dir_b, &dir_b, &mut tree_b);
    tree_a.sort_by(|x, y| x.0.cmp(&y.0));
    tree_b.sort_by(|x, y| x.0.cmp(&y.0));
    assert_eq!(tree_a.len(), tree_b.len());
    for ((ra, ba), (rb, bb)) in tree_a.iter().zip(tree_b.iter()) {
        assert_eq!(ra, rb);
        assert_eq!(ba, bb, "byte mismatch in {ra}");
    }

    let _ = fs::remove_dir_all(&dir_a);
    let _ = fs::remove_dir_all(&dir_b);
}

#[test]
fn markdown_escapes_xss_and_replaces_shields() {
    let md = "Hello <script>alert(1)</script> [bad](javascript:alert(2)) ![CI](https://img.shields.io/badge/ci-green) ![mark](brand/assets/mark.svg)";
    let html = render_markdown(md, "/sharbh");
    assert!(!html.to_ascii_lowercase().contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.to_ascii_lowercase().contains("javascript:"));
    assert!(!html.contains("img.shields.io"));
    assert!(html.contains("badge-pill"));
    assert!(html.contains("/sharbh/assets/brand/mark.svg"));
}

#[test]
fn subtrack_normalizer_maps_all_track_variants() {
    assert_eq!(normalize_subtrack("Section 8B. Rust Agent SDKs").0, "8b");
    assert_eq!(normalize_subtrack("Track 8C — Memory, QA").0, "8c");
    assert_eq!(normalize_subtrack("Section 8D. AI Languages").0, "8d");
    assert_eq!(normalize_subtrack("Section 8A. Local LLM Engines").0, "8a");
    assert_eq!(normalize_subtrack("Section 16B. CNCF").0, "16b");
    assert_eq!(normalize_subtrack("Track 16A — Collab").0, "16a");
    assert_eq!(normalize_subtrack("Section 1. Terminals").0, "1");
    assert_eq!(normalize_subtrack("Track 14 — Formal Verification").0, "14");
}

#[test]
fn scenario_parser_rejects_bad_answer_index() {
    let bad = r#"{"schema_version":1,"kind":"single_choice","game":"x","title":"T","subtitle":"S","personas":["intern"],"spec_ref":"README.md","rounds":[{"id":"r1","prompt":"P","choices":["A"],"answer_index":2,"explanation":"E"}]}"#;
    let err = parse_scenario("bad.json", bad);
    assert!(matches!(err, Err(SiteError::InvalidManifest(_))));
}

#[test]
fn release_manifest_activates_downloads_page() {
    let root = repo_root();
    let dir = temp_dir("release");
    let manifest_path = dir.join("release.json");
    let _ = fs::create_dir_all(&dir);
    let sample = r#"{"schema_version":1,"version":"0.1.0","tag":"v0.1.0","published_at":"2026-12-20","artifacts":[{"os":"Linux","arch":"x86_64","filename":"sharbh-linux.tar.gz","bytes":1024,"sha256":"abc123","url":"https://github.com/SharbhDev/sharbh/releases/download/v0.1.0/sharbh-linux.tar.gz"}]}"#;
    fs::write(&manifest_path, sample).unwrap_or_else(|e| panic!("write failed: {e}"));

    let out = dir.join("site");
    let m = build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root,
        out: out.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: Some(manifest_path),
    })
    .unwrap_or_else(|e| panic!("build with manifest failed: {e}"));

    assert!(m.release_manifest_sha256.is_some());
    let dl_html = fs::read_to_string(out.join("downloads/index.html"))
        .unwrap_or_else(|e| panic!("read downloads failed: {e}"));
    assert!(dl_html.contains("sharbh-linux.tar.gz"));
    assert!(dl_html.contains("cli-card"));
    assert!(dl_html.contains(".srx/allowed_signers"));
    assert!(dl_html.contains("ssh-keygen -Y verify"));
    let home_html = fs::read_to_string(out.join("index.html"))
        .unwrap_or_else(|e| panic!("read home failed: {e}"));
    assert!(home_html.contains("Signed Release Active"));
    assert!(!home_html.contains("Target Budget · Pre-Code"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gh_pages_404_uses_rooted_base_path_assets() {
    let root = repo_root();
    let out = temp_dir("gh404");
    build_site(&BuildOptions {
        target: SiteTarget::GhPages,
        repo: root,
        out: out.clone(),
        origin: "https://sarvex.github.io".to_owned(),
        base_path: "/sharbh".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("gh-pages build failed: {e}"));

    let html =
        fs::read_to_string(out.join("404.html")).unwrap_or_else(|e| panic!("read 404 failed: {e}"));
    assert!(html.contains("/sharbh/assets/site.css"));
    assert!(out.join(".nojekyll").is_file());
    assert!(out.join("llms.txt").is_file());

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn drill_score_banner_follows_round_cards_in_dom() {
    let root = repo_root();
    let out = temp_dir("score-order");
    build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root,
        out: out.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("website build failed: {e}"));

    let html = fs::read_to_string(out.join("learn/play/cedar/index.html"))
        .unwrap_or_else(|e| panic!("read cedar drill failed: {e}"));
    let last_round = html
        .rfind("class=\"round-card\"")
        .unwrap_or_else(|| panic!("missing .round-card in cedar drill"));
    let banner = html
        .find("class=\"score-banner\"")
        .unwrap_or_else(|| panic!("missing .score-banner in cedar drill"));
    assert!(
        banner > last_round,
        "score-banner ({banner}) must follow last round-card ({last_round}) for CSS counter"
    );
    assert!(html.contains("<span class=\"nowrap\">0 B JS</span>"));
    assert!(html.contains("<span class=\"nowrap\">0 B WASM</span>"));

    let css = fs::read_to_string(out.join("assets/site.css"))
        .unwrap_or_else(|e| panic!("read site.css failed: {e}"));
    assert!(css.contains("order: -1"));
    assert!(css.contains(".nowrap"));
    assert!(css.contains(".hud-pip"));

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn both_targets_render_full_docs_games_and_obsidian_theme() {
    let root = repo_root();
    let web_out = temp_dir("redesign-web");
    let gh_out = temp_dir("redesign-gh");

    build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root.clone(),
        out: web_out.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("website build failed: {e}"));

    build_site(&BuildOptions {
        target: SiteTarget::GhPages,
        repo: root,
        out: gh_out.clone(),
        origin: "https://sarvex.github.io".to_owned(),
        base_path: "/sharbh".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("gh-pages build failed: {e}"));

    let web_home = fs::read_to_string(web_out.join("index.html"))
        .unwrap_or_else(|e| panic!("read web home failed: {e}"));
    assert!(!web_home.contains("Sharbh — Sharbh"));
    assert!(web_home.contains("id=\"theme-auto\" checked"));
    assert!(!web_home.contains("id=\"theme-obsidian\" checked"));
    assert!(web_home.contains("class=\"mode-switch\""));
    assert!(web_home.contains("for=\"theme-light\""));
    assert!(web_home.contains("for=\"theme-auto\""));
    assert!(web_home.contains("for=\"theme-obsidian\""));
    assert!(web_home.contains("theme-obsidian"));
    assert!(web_home.contains("theme-parchment"));
    assert!(web_home.contains("ade-pane-1"));
    assert!(!web_home.contains("style=\""));

    for rel in [
        "docs/index.html",
        "docs/specs/sandbox/index.html",
        "docs/adr/0001-ui/index.html",
        "games/index.html",
        "games/cedar/index.html",
    ] {
        let html = fs::read_to_string(web_out.join(rel))
            .unwrap_or_else(|e| panic!("missing website page {rel}: {e}"));
        assert!(!html.contains("style=\""), "inline style found in {rel}");
    }
    let web_spec = fs::read_to_string(web_out.join("docs/specs/sandbox/index.html"))
        .unwrap_or_else(|e| panic!("read web sandbox spec failed: {e}"));
    assert!(web_spec.contains("doc-toc"));

    let gh_home = fs::read_to_string(gh_out.join("index.html"))
        .unwrap_or_else(|e| panic!("read gh home failed: {e}"));
    assert!(gh_home.contains("verdict-bar-svg"));
    assert!(gh_home.contains("id=\"theme-auto\" checked"));
    assert!(!gh_home.contains("id=\"theme-obsidian\" checked"));
    assert!(gh_home.contains("class=\"mode-switch\""));
    assert!(gh_home.contains("for=\"theme-light\""));
    assert!(gh_home.contains("for=\"theme-auto\""));
    assert!(gh_home.contains("for=\"theme-obsidian\""));
    assert!(gh_home.contains("theme-obsidian"));

    for rel in [
        "docs/index.html",
        "specs/sandbox/index.html",
        "adr/0001-ui/index.html",
        "games/index.html",
        "games/cedar/index.html",
    ] {
        let html = fs::read_to_string(gh_out.join(rel))
            .unwrap_or_else(|e| panic!("missing gh-pages page {rel}: {e}"));
        assert!(!html.contains("style=\""), "inline style found in {rel}");
    }
    let gh_game = fs::read_to_string(gh_out.join("games/cedar/index.html"))
        .unwrap_or_else(|e| panic!("read gh cedar game failed: {e}"));
    assert!(gh_game.contains("hud-pip"));
    assert!(gh_game.contains("cedar-shield-svg"));
    assert!(
        gh_game.find("class=\"score-banner\"").unwrap_or(0)
            > gh_game.rfind("class=\"round-card\"").unwrap_or(usize::MAX)
    );

    let _ = fs::remove_dir_all(&web_out);
    let _ = fs::remove_dir_all(&gh_out);
}

#[test]
fn nextgen_motion_syntax_mermaid_popovers_and_consoles_present() {
    let root = repo_root();
    let web_out = temp_dir("nextgen-web");
    let gh_out = temp_dir("nextgen-gh");

    build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root.clone(),
        out: web_out.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("website build failed: {e}"));

    build_site(&BuildOptions {
        target: SiteTarget::GhPages,
        repo: root,
        out: gh_out.clone(),
        origin: "https://sarvex.github.io".to_owned(),
        base_path: "/sharbh".to_owned(),
        mode: BuildMode::Slim,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("gh-pages build failed: {e}"));

    let css = fs::read_to_string(web_out.join("assets/site.css"))
        .unwrap_or_else(|e| panic!("read site.css failed: {e}"));
    for needle in [
        "@view-transition",
        "@property --srx-beam",
        "--srx-info-ink",
        "@counter-style srx-cedar-rank",
        "srx-tok",
        "--srx-syn-kw",
        "cvd-safe",
        "@media (prefers-color-scheme: light)",
        ":root:has(#theme-auto:checked)",
        ":root:not(:has(.theme-radio))",
        ".mode-switch",
        ":root:has(#fam-shulni:checked)",
        ":root:has(#fam-shulni:checked):has(#theme-light:checked)",
        ":root:has(#fam-prangri:checked)",
    ] {
        assert!(css.contains(needle), "site.css missing '{needle}'");
    }
    let auto_pos = css
        .rfind("@media (prefers-color-scheme: light)")
        .unwrap_or_else(|| panic!("missing auto-light @media block in site.css"));
    let auto_slice = &css[auto_pos..];
    assert!(
        auto_slice.contains("--srx-syn-kw:"),
        "auto-light @media block missing sharbh-light syntax tokens"
    );

    let web_home = fs::read_to_string(web_out.join("index.html"))
        .unwrap_or_else(|e| panic!("read web home failed: {e}"));
    for needle in [
        "surface-flagship",
        "apple-hero",
        "manifesto-line",
        "stack-sticky",
        "cinema-img",
        "mega-stat",
        "id=\"quick-jump\"",
        "id=\"theme-drawer\"",
        "forge-beam",
        "micro-pg",
        "stack-stage",
        "topo-svg",
    ] {
        assert!(web_home.contains(needle), "web home missing '{needle}'");
    }
    assert!(web_home.contains("social-banner.jpg?v="));
    assert!(web_home.contains("trinity-banner.jpg?v="));
    assert!(web_home.contains("emblem.jpg?v="));
    assert!(web_home.contains("containment.jpg?v="));
    assert!(web_home.contains("hero.jpg?v="));
    let headers = fs::read_to_string(web_out.join("_headers"))
        .unwrap_or_else(|e| panic!("read _headers failed: {e}"));
    assert!(headers.contains("must-revalidate"));
    assert!(!headers.contains("immutable"));
    for needle in [
        "id=\"fam-sharbh\" checked",
        "id=\"fam-shulni\"",
        "id=\"fam-prangri\"",
        "id=\"fam-hc\"",
    ] {
        assert!(web_home.contains(needle), "web home missing '{needle}'");
    }
    let web_brand = fs::read_to_string(web_out.join("brand/index.html"))
        .unwrap_or_else(|e| panic!("read web brand failed: {e}"));
    for asset in [
        "trinity-banner.jpg",
        "social-banner.jpg",
        "social-preview.png",
        "hero.jpg",
        "emblem.jpg",
        "mark.svg",
    ] {
        assert!(web_brand.contains(asset), "brand page missing '{asset}'");
    }

    assert!(css.contains("#F5F5F7"));
    assert!(css.contains("#000000"));

    let tok_game = fs::read_to_string(web_out.join("games/tokens/index.html"))
        .unwrap_or_else(|e| panic!("read tokens game failed: {e}"));
    assert!(tok_game.contains("tok-sim"));
    assert!(tok_game.contains("stage-6"));

    let lat_game = fs::read_to_string(web_out.join("games/lattice/index.html"))
        .unwrap_or_else(|e| panic!("read lattice game failed: {e}"));
    assert!(lat_game.contains("trishula-svg"));
    assert!(lat_game.contains("cedar-alarm"));

    let undo_game = fs::read_to_string(web_out.join("games/undo/index.html"))
        .unwrap_or_else(|e| panic!("read undo game failed: {e}"));
    assert!(undo_game.contains("dag-svg"));

    let sandbox_doc = fs::read_to_string(web_out.join("docs/specs/sandbox/index.html"))
        .unwrap_or_else(|e| panic!("read sandbox spec failed: {e}"));
    assert!(sandbox_doc.contains("nav-group"));
    assert!(
        sandbox_doc.contains("syn-kw")
            || sandbox_doc.contains("syn-prop")
            || sandbox_doc.contains("code-frame")
    );

    let gh_home = fs::read_to_string(gh_out.join("index.html"))
        .unwrap_or_else(|e| panic!("read gh home failed: {e}"));
    assert!(gh_home.contains("surface-telemetry"));
    assert!(gh_home.contains("heatmap-svg"));
    assert!(gh_home.contains("social-banner.jpg"));
    assert!(gh_home.contains("trinity-banner.jpg"));
    assert!(gh_home.contains("containment.jpg"));
    assert!(gh_home.contains("emblem.jpg"));
    assert!(gh_home.contains("hero.jpg"));
    for needle in [
        "id=\"fam-sharbh\" checked",
        "id=\"fam-shulni\"",
        "id=\"fam-prangri\"",
        "id=\"fam-hc\"",
    ] {
        assert!(gh_home.contains(needle), "gh home missing '{needle}'");
    }

    // Assert zero nested <svg> tags across generated HTML.
    let mut tree = Vec::new();
    collect_tree(&web_out, &web_out, &mut tree);
    for (rel, bytes) in tree {
        if rel.ends_with(".html") {
            let text = String::from_utf8_lossy(&bytes);
            let mut depth = 0i32;
            let mut rest = text.as_ref();
            while let Some(pos) = rest.find('<') {
                rest = &rest[pos + 1..];
                if rest.starts_with("svg")
                    && rest
                        .chars()
                        .nth(3)
                        .is_some_and(|c| c.is_whitespace() || c == '>')
                {
                    depth += 1;
                    assert!(depth <= 1, "nested <svg> detected in {rel}");
                } else if rest.starts_with("/svg>") {
                    depth -= 1;
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&web_out);
    let _ = fs::remove_dir_all(&gh_out);
}

#[test]
fn full_mode_emits_handbooks_dossiers_llms_full_and_rss() {
    let root = repo_root();
    let gh_a = temp_dir("full-gh-a");
    let gh_b = temp_dir("full-gh-b");
    let web_out = temp_dir("full-web");

    let m_gh_a = build_site(&BuildOptions {
        target: SiteTarget::GhPages,
        repo: root.clone(),
        out: gh_a.clone(),
        origin: "https://sarvex.github.io".to_owned(),
        base_path: "/sharbh".to_owned(),
        mode: BuildMode::Full,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("gh-pages full build A failed: {e}"));

    let m_gh_b = build_site(&BuildOptions {
        target: SiteTarget::GhPages,
        repo: root.clone(),
        out: gh_b.clone(),
        origin: "https://sarvex.github.io".to_owned(),
        base_path: "/sharbh".to_owned(),
        mode: BuildMode::Full,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("gh-pages full build B failed: {e}"));

    let m_web = build_site(&BuildOptions {
        target: SiteTarget::Website,
        repo: root,
        out: web_out.clone(),
        origin: "https://sharbh.dev".to_owned(),
        base_path: "/".to_owned(),
        mode: BuildMode::Full,
        release_manifest: None,
    })
    .unwrap_or_else(|e| panic!("website full build failed: {e}"));

    assert_eq!(m_gh_a.to_json_string(), m_gh_b.to_json_string());
    assert_eq!(m_gh_a.js_file_count, 0);
    assert_eq!(m_gh_a.wasm_file_count, 0);
    assert_eq!(m_gh_a.broken_link_count, 0);
    assert!(
        m_gh_a.total_bytes < 32 * 1024 * 1024,
        "gh-pages full size {} exceeded 32 MB target",
        m_gh_a.total_bytes
    );

    // Every dossier emits /audit/<slug>/index.html.
    let audit_dir = gh_a.join("audit");
    let mut dossier_pages = 0usize;
    for entry in fs::read_dir(&audit_dir)
        .unwrap_or_else(|e| panic!("read audit dir failed: {e}"))
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.path().is_dir() && name != "verdict" && name != "track" {
            assert!(
                entry.path().join("index.html").is_file(),
                "missing dossier index.html for {name}"
            );
            dossier_pages += 1;
        }
    }
    assert_eq!(dossier_pages, m_gh_a.dossier_count);

    // /llms-full.txt includes normative corpus and excludes competitor dossiers.
    let llms_full = fs::read_to_string(gh_a.join("llms-full.txt"))
        .unwrap_or_else(|e| panic!("read llms-full.txt failed: {e}"));
    assert!(llms_full.contains("<!-- source: specs/sandbox.md -->"));
    assert!(llms_full.contains("<!-- source: learn/developer.md -->"));
    assert!(
        !llms_full.contains("<!-- source: features/unified.md -->"),
        "llms-full.txt must exclude auto-generated features/unified.md"
    );
    assert!(
        !llms_full.contains("/README.md -->"),
        "llms-full.txt must exclude competitor dossier README files"
    );

    // /rss.xml is valid RSS 2.0 derived from CHANGELOG.md.
    let rss = fs::read_to_string(gh_a.join("rss.xml"))
        .unwrap_or_else(|e| panic!("read rss.xml failed: {e}"));
    assert!(rss.contains("<rss version=\"2.0\">"));
    assert!(rss.contains("<item>"));
    assert!(rss.contains("Sharbh Changelog"));

    // All 4 persona handbooks render inline on website /learn/<slug>/.
    assert_eq!(m_web.js_file_count, 0);
    assert_eq!(m_web.wasm_file_count, 0);
    assert_eq!(m_web.broken_link_count, 0);
    for slug in ["intern", "developer", "architect", "manager"] {
        let html = fs::read_to_string(web_out.join(format!("learn/{slug}/index.html")))
            .unwrap_or_else(|e| panic!("missing learn/{slug}: {e}"));
        assert!(html.contains("doc-article"), "{slug} missing doc-article");
        assert!(html.contains("doc-toc"), "{slug} missing doc-toc");
        assert!(
            html.contains("COMPLETE PERSONA HANDBOOK"),
            "{slug} missing handbook heading"
        );
    }

    // /tools/ links to canonical gh-pages /audit/<slug>/ dossiers in full mode.
    let tools_html = fs::read_to_string(web_out.join("tools/index.html"))
        .unwrap_or_else(|e| panic!("read tools/index.html failed: {e}"));
    assert!(tools_html.contains("https://sharbhdev.github.io/sharbh/audit/"));

    let _ = fs::remove_dir_all(&gh_a);
    let _ = fs::remove_dir_all(&gh_b);
    let _ = fs::remove_dir_all(&web_out);
}

fn extract_mermaid_blocks(md: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut in_mermaid = false;
    let mut cur = String::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !in_mermaid && trimmed.starts_with("```mermaid") {
            in_mermaid = true;
            cur.clear();
        } else if in_mermaid && trimmed.starts_with("```") {
            in_mermaid = false;
            if !cur.trim().is_empty() {
                blocks.push(cur.clone());
            }
        } else if in_mermaid {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    blocks
}

#[test]
fn mermaid_sugiyama_compiles_all_repo_flowcharts_with_zero_overlap() {
    use srx_site::diagrams::{compile_mermaid_layout, rects_overlap};

    let root = repo_root();
    let mut total = 0usize;
    let mut failures = Vec::new();
    for subdir in ["design", "specs", "adr", "features", "learn", "research"] {
        let dir = root.join(subdir);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md"))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            for (idx, block) in extract_mermaid_blocks(&text).iter().enumerate() {
                total += 1;
                let Some((rects, svg)) = compile_mermaid_layout(block) else {
                    failures.push(format!("{}:block#{idx} failed to compile", path.display()));
                    continue;
                };
                assert!(
                    !rects.is_empty(),
                    "{}:block#{idx} empty rects",
                    path.display()
                );
                for i in 0..rects.len() {
                    for j in (i + 1)..rects.len() {
                        assert!(
                            !rects_overlap(rects[i], rects[j]),
                            "{}:block#{idx} overlap between node {i} ({:?}) and {j} ({:?})",
                            path.display(),
                            rects[i],
                            rects[j]
                        );
                    }
                }
                assert!(!svg.contains("<script"));
                assert!(!svg.contains("style=\""));
                assert!(!svg.contains("<defs"));
            }
        }
    }
    // Shulni and Prangri docs live in ./shulni and ./prangri submodules (Trinity split).
    assert!(
        total >= 60,
        "expected >= 60 Mermaid flowcharts, found {total}"
    );
    assert!(
        failures.is_empty(),
        "Mermaid compile failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn mermaid_sanitizer_strips_dangerous_directives_ver_surf_60() {
    use srx_site::diagrams::compile_mermaid_layout;

    let hostile = "\
flowchart LR
%%{init: {'theme':'dark'}}%%
A[\"Safe Input\"] --> B[\"Safe Output\"]
click A \"javascript:alert(1)\"
href \"https://evil.example\"
C[\"<script>alert(1)</script>\"] --> B
style A fill:url(http://evil.example/x.svg)
";
    let (rects, svg) = compile_mermaid_layout(hostile)
        .unwrap_or_else(|| panic!("expected sanitized Mermaid flowchart to compile"));
    assert_eq!(rects.len(), 2);
    assert!(svg.contains("Safe Input"));
    assert!(svg.contains("Safe Output"));
    let lower = svg.to_ascii_lowercase();
    assert!(!lower.contains("javascript:"));
    assert!(!lower.contains("<script"));
    assert!(!lower.contains("click"));
    assert!(!lower.contains("evil.example"));
    assert!(!lower.contains("href"));
}
