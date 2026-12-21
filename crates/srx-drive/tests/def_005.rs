//! Integration and unit tests for `DEF-005` (`W1`–`W4`, RSS/leak, hardware tier, `W5`, `AccessKit`).

use srx_drive::{
    DEF005_LEAK_PROBE_FRAMES, Def005GateReport, DriveRunner, FOUR_K_RSS_BONUS_BYTES, HardwareTier,
    HardwareTierMetadata, MAX_ACTIVE_RSS_BYTES, MAX_IDLE_RSS_BYTES, MAX_LEAK_BYTES_PER_1K_FRAMES,
    MAX_TYPING_P99_US, MAX_W5_FAILOVER_MS, MAX_W5_GZIP_BYTES, MAX_WARM_READY_MS, RssLeakSample,
    W5GateInput, WARN_W5_GZIP_BYTES, compute_leak_bytes_per_1k_frames, compute_p99_us,
    evaluate_forbidden_linkage, evaluate_release_exclusion, evaluate_rss_and_leak_budget,
    evaluate_w5_gate, parse_proc_status_vmrss_bytes,
};
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn hardware_tier_metadata_detect_validate_and_reject_invalid() {
    for (raw, expected) in [
        ("low", HardwareTier::Low),
        ("mid", HardwareTier::Mid),
        ("high", HardwareTier::High),
        ("ci-software", HardwareTier::CiSoftware),
    ] {
        assert_eq!(HardwareTier::parse(raw), Some(expected));
        assert_eq!(expected.as_str(), raw);
    }
    assert_eq!(HardwareTier::parse("unknown"), None);

    let meta = HardwareTierMetadata::detect_host(HardwareTier::CiSoftware, false);
    assert!(meta.validate().is_ok());
    let json = serde_json::to_string(&meta).unwrap_or_else(|e| panic!("json: {e}"));
    let parsed =
        HardwareTierMetadata::parse_json(&json).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(parsed, meta);

    let mut bad_cores = meta.clone();
    bad_cores.cpu_cores = 0;
    assert!(bad_cores.validate().is_err());

    let mut bad_backend = meta.clone();
    bad_backend.gpu_backend = "mystery-gpu".to_owned();
    assert!(bad_backend.validate().is_err());

    let mut bad_empty = meta;
    bad_empty.git_rev = "  ".to_owned();
    assert!(bad_empty.validate().is_err());
}

#[test]
fn proc_status_vmrss_parser_and_rss_leak_budget_fail_closed() {
    let status = "Name:\tsrx-ui\nVmSize:\t512000 kB\nVmRSS:\t123456 kB\nThreads:\t4\n";
    assert_eq!(parse_proc_status_vmrss_bytes(status), Some(123_456 * 1024));
    assert_eq!(parse_proc_status_vmrss_bytes("Name:\tfoo\n"), None);

    assert_eq!(
        compute_leak_bytes_per_1k_frames(100_000, 102_000, 500),
        4_000
    );
    assert_eq!(
        compute_leak_bytes_per_1k_frames(100_000, 99_000, 1_000),
        -1_000
    );
    assert_eq!(compute_leak_bytes_per_1k_frames(100, 200, 0), 0);

    let base = RssLeakSample {
        idle_rss_bytes: 150 * 1024 * 1024,
        active_rss_bytes: 220 * 1024 * 1024,
        warm_ready_ms: 800,
        typing_p99_us: 9_000,
        leak_start_rss_bytes: 150 * 1024 * 1024,
        leak_end_rss_bytes: 150 * 1024 * 1024 + 512 * 1024,
        frames_measured: 1_000,
        leaked_observers: 0,
        webviews: 0,
        is_4k_display: false,
    };
    let ok = evaluate_rss_and_leak_budget(&base);
    assert!(ok.passed, "expected pass: {ok:?}");
    assert!(ok.idle_within_target);
    assert!(ok.leak_within_gpu_target);
    assert_eq!(ok.idle_limit_bytes, MAX_IDLE_RSS_BYTES);

    // 4K allowance raises idle limit by +60 MiB.
    let mut four_k = base.clone();
    four_k.idle_rss_bytes = MAX_IDLE_RSS_BYTES + (FOUR_K_RSS_BONUS_BYTES / 2);
    assert!(!evaluate_rss_and_leak_budget(&four_k).passed);
    four_k.is_4k_display = true;
    let four_k_ok = evaluate_rss_and_leak_budget(&four_k);
    assert!(four_k_ok.passed, "expected 4K pass: {four_k_ok:?}");
    assert_eq!(
        four_k_ok.idle_limit_bytes,
        MAX_IDLE_RSS_BYTES + FOUR_K_RSS_BONUS_BYTES
    );

    // Active RSS breach.
    let mut active_breach = base.clone();
    active_breach.active_rss_bytes = MAX_ACTIVE_RSS_BYTES + 1;
    assert!(!evaluate_rss_and_leak_budget(&active_breach).passed);

    // Warm ready breach.
    let mut warm_breach = base.clone();
    warm_breach.warm_ready_ms = MAX_WARM_READY_MS + 1;
    assert!(!evaluate_rss_and_leak_budget(&warm_breach).passed);

    // Typing p99 breach.
    let mut typing_breach = base.clone();
    typing_breach.typing_p99_us = MAX_TYPING_P99_US + 1;
    assert!(!evaluate_rss_and_leak_budget(&typing_breach).passed);

    // Leak slope breach (> 5 MiB / 1,000 frames).
    let mut leak_breach = base.clone();
    leak_breach.leak_end_rss_bytes =
        leak_breach.leak_start_rss_bytes + (MAX_LEAK_BYTES_PER_1K_FRAMES as u64) + 1;
    assert!(!evaluate_rss_and_leak_budget(&leak_breach).passed);

    // Leaked observer breach.
    let mut obs_breach = base.clone();
    obs_breach.leaked_observers = 1;
    assert!(!evaluate_rss_and_leak_budget(&obs_breach).passed);

    // Webview breach.
    let mut wv_breach = base;
    wv_breach.webviews = 1;
    assert!(!evaluate_rss_and_leak_budget(&wv_breach).passed);
}

#[test]
fn w5_gate_checks_gzip_cap_dom_canvas2d_banned_tokens_and_failover() {
    let valid_html = r#"<!doctype html><html><body><header></header><main data-srx-render-fallback="canvas2d-dom"></main></body></html>"#;
    let pass = evaluate_w5_gate(&W5GateInput {
        payload_bytes: valid_html.as_bytes().to_vec(),
        bundle_text: valid_html.to_owned(),
        gpu_lost_count: 2,
        failover_elapsed_ms: 150,
    })
    .unwrap_or_else(|e| panic!("w5 eval: {e}"));
    assert!(pass.passed, "expected W5 pass: {pass:?}");
    assert!(!pass.warn_above_target);
    assert!(pass.has_dom_landmarks);
    assert!(pass.has_canvas2d_marker);
    assert_eq!(pass.final_backend, "canvas2d-fallback");

    // Reject forbidden desktop GPU/C tokens.
    let banned = evaluate_w5_gate(&W5GateInput {
        payload_bytes: valid_html.as_bytes().to_vec(),
        bundle_text: format!("{valid_html} wgpu naga"),
        gpu_lost_count: 2,
        failover_elapsed_ms: 100,
    })
    .unwrap_or_else(|e| panic!("w5 banned: {e}"));
    assert!(!banned.passed);
    assert_eq!(banned.forbidden_tokens_found, vec!["wgpu", "naga"]);

    // Reject missing DOM landmarks and Canvas2D marker.
    let missing_markers = evaluate_w5_gate(&W5GateInput {
        payload_bytes: b"<div>hello</div>".to_vec(),
        bundle_text: "<div>hello</div>".to_owned(),
        gpu_lost_count: 2,
        failover_elapsed_ms: 100,
    })
    .unwrap_or_else(|e| panic!("w5 missing: {e}"));
    assert!(!missing_markers.passed);
    assert!(!missing_markers.has_dom_landmarks);
    assert!(!missing_markers.has_canvas2d_marker);

    // Reject failover elapsed over 1,500 ms.
    let slow_failover = evaluate_w5_gate(&W5GateInput {
        payload_bytes: valid_html.as_bytes().to_vec(),
        bundle_text: valid_html.to_owned(),
        gpu_lost_count: 2,
        failover_elapsed_ms: MAX_W5_FAILOVER_MS + 1,
    })
    .unwrap_or_else(|e| panic!("w5 slow: {e}"));
    assert!(!slow_failover.passed);

    // Build an incompressible pseudo-random payload larger than 2.0 MiB to prove gzip cap failure.
    let mut state: u64 = 0x5352_5831_DEAD_BEEF;
    let mut huge = Vec::with_capacity(MAX_W5_GZIP_BYTES + 256 * 1024);
    for _ in 0..(MAX_W5_GZIP_BYTES + 256 * 1024) {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        huge.push((state >> 33) as u8);
    }
    assert!(huge.len() > WARN_W5_GZIP_BYTES);
    let oversized = evaluate_w5_gate(&W5GateInput {
        payload_bytes: huge,
        bundle_text: valid_html.to_owned(),
        gpu_lost_count: 2,
        failover_elapsed_ms: 100,
    })
    .unwrap_or_else(|e| panic!("w5 oversized: {e}"));
    assert!(!oversized.passed);
    assert!(oversized.gzip_bytes > MAX_W5_GZIP_BYTES);
}

#[test]
fn release_exclusion_and_forbidden_ui_linkage_scan_workspace() {
    assert!(evaluate_forbidden_linkage("srx-ui = \"0.0.1\"").is_ok());
    assert!(evaluate_forbidden_linkage("libwebkit2gtk-4.1.so").is_err());
    assert!(evaluate_forbidden_linkage("WebView2Loader.dll").is_err());

    let bad = evaluate_release_exclusion(&[(
        "srx-ui",
        "[dependencies]\nsrx-drive = { workspace = true }\n",
    )]);
    assert_eq!(bad, Err(vec!["srx-ui".to_owned()]));

    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut manifests = Vec::new();
    for entry in fs::read_dir(&crates_dir).unwrap_or_else(|e| panic!("read crates/: {e}")) {
        let path = entry.unwrap_or_else(|e| panic!("dir entry: {e}")).path();
        let cargo_toml = path.join("Cargo.toml");
        if !cargo_toml.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let content = fs::read_to_string(&cargo_toml)
            .unwrap_or_else(|e| panic!("read {}: {e}", cargo_toml.display()));
        manifests.push((name.to_owned(), content));
    }
    let refs: Vec<(&str, &str)> = manifests
        .iter()
        .map(|(n, c)| (n.as_str(), c.as_str()))
        .collect();
    assert_eq!(evaluate_release_exclusion(&refs), Ok(()));

    let ui_manifest = manifests
        .iter()
        .find(|(n, _)| n == "srx-ui")
        .map(|(_, c)| c.as_str())
        .unwrap_or_else(|| panic!("missing crates/srx-ui/Cargo.toml"));
    assert_eq!(evaluate_forbidden_linkage(ui_manifest), Ok(()));
}

#[test]
fn runner_def005_gate_and_cli_json_end_to_end() {
    assert_eq!(DEF005_LEAK_PROBE_FRAMES, 1_000);
    let runner = DriveRunner::new();
    let meta = HardwareTierMetadata::detect_host(HardwareTier::CiSoftware, false);
    let report = runner
        .run_def_005_gate(meta.clone())
        .unwrap_or_else(|e| panic!("run_def_005_gate: {e}"));
    assert_eq!(report.metadata, meta);
    assert!(report.w1.passed && report.w2.passed && report.w3.passed && report.w4.passed);
    assert!(report.a11y.passed);
    assert!(report.w5.passed);

    // Measure process-wide VmRSS and 1,000-frame leak slope inside an isolated process
    // so concurrent test threads cannot inflate the sample.
    let output = Command::new(env!("CARGO_BIN_EXE_srx-drive"))
        .args(["def005", "--json", "--hardware-tier", "ci-software"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-drive def005: {e}"));
    assert!(
        output.status.success(),
        "cli failed: {} | {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let decoded: Def005GateReport = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("decode def005 json: {e}"));
    assert!(decoded.all_passed, "expected DEF-005 pass: {decoded:?}");
    assert!(decoded.rss_leak.passed);
    assert!(decoded.w1.passed && decoded.w2.passed && decoded.w3.passed && decoded.w4.passed);
    assert!(decoded.a11y.passed);
    assert!(decoded.w5.passed);
    assert_eq!(decoded.metadata.tier, HardwareTier::CiSoftware);
}

#[test]
fn typing_p99_uses_nearest_rank_over_all_frames() {
    assert_eq!(compute_p99_us(&[]), 0);
    assert_eq!(compute_p99_us(&[42]), 42);

    let seq_100: Vec<u64> = (1..=100).collect();
    assert_eq!(compute_p99_us(&seq_100), 99);

    let seq_1000: Vec<u64> = (1..=1_000).collect();
    assert_eq!(compute_p99_us(&seq_1000), 990);

    // 990 fast frames and 10 extreme scheduler outliers (unsorted) stay within budget.
    let mut with_ten_outliers = vec![200u64; 990];
    with_ten_outliers.extend_from_slice(&[50_000u64; 10]);
    with_ten_outliers.swap(0, 999);
    with_ten_outliers.swap(100, 995);
    assert_eq!(compute_p99_us(&with_ten_outliers), 200);
    assert!(compute_p99_us(&with_ten_outliers) <= MAX_TYPING_P99_US);

    // 989 fast frames and 11 slow frames exceed the p99 budget.
    let mut with_eleven_slow = vec![200u64; 989];
    with_eleven_slow.extend_from_slice(&[20_000u64; 11]);
    assert_eq!(compute_p99_us(&with_eleven_slow), 20_000);
    assert!(compute_p99_us(&with_eleven_slow) > MAX_TYPING_P99_US);
}
