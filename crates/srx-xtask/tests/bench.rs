use srx_xtask::bench::{
    BenchEngine, BenchReport, evaluate_parity, evaluate_pass, format_parity_json,
    format_report_json, parse_args, parse_bench_report_json, parse_json,
    parse_macos_time_peak_rss_mib, parse_proc_status_vmhwm_mib, parse_proc_vmstat_swap_in_bytes,
    parse_vm_stat_swap_in_bytes, run_local_16gb, synthesize_json_schema,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::thread;

#[test]
fn parses_bench_args_defaults_and_overrides() {
    let root = Path::new("/tmp/repo");
    let cfg = parse_args(
        root,
        &[
            "--endpoint".to_owned(),
            "http://127.0.0.1:8080".to_owned(),
            "--engine".to_owned(),
            "mlx-lm".to_owned(),
            "--duration-secs".to_owned(),
            "60".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    )
    .unwrap_or_else(|e| panic!("parse_args: {e}"));
    assert_eq!(cfg.engine, BenchEngine::MlxLm);
    assert_eq!(cfg.duration_secs, 60);
    assert!(!cfg.with_cargo_check);
    assert_eq!(cfg.endpoint.as_deref(), Some("http://127.0.0.1:8080"));
    assert!(cfg.srx_llm_bin.is_none());

    let cfg2 = parse_args(
        root,
        &[
            "--model".to_owned(),
            "model.gguf".to_owned(),
            "--engine".to_owned(),
            "srx-llm-local".to_owned(),
            "--srx-llm-bin=/opt/bin/srx-llm".to_owned(),
        ],
    )
    .unwrap_or_else(|e| panic!("parse_args srx-llm-bin: {e}"));
    assert_eq!(
        cfg2.srx_llm_bin.as_deref(),
        Some(Path::new("/opt/bin/srx-llm"))
    );
    assert!(cfg2.calibration_file.is_none());

    let cfg3 = parse_args(
        root,
        &[
            "--model".to_owned(),
            "model.gguf".to_owned(),
            "--calibration-file".to_owned(),
            "/tmp/cal.json".to_owned(),
        ],
    )
    .unwrap_or_else(|e| panic!("parse_args calibration-file: {e}"));
    assert_eq!(
        cfg3.calibration_file.as_deref(),
        Some(Path::new("/tmp/cal.json"))
    );

    let cfg4 = parse_args(
        root,
        &[
            "--model".to_owned(),
            "model.gguf".to_owned(),
            "--calibration-file=/tmp/cal2.json".to_owned(),
        ],
    )
    .unwrap_or_else(|e| panic!("parse_args calibration-file=: {e}"));
    assert_eq!(
        cfg4.calibration_file.as_deref(),
        Some(Path::new("/tmp/cal2.json"))
    );
}

#[test]
fn parses_vm_stat_proc_vmstat_and_macos_time() {
    let vm_stat = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nSwapins: 100.\n";
    assert_eq!(parse_vm_stat_swap_in_bytes(vm_stat), Some(1_638_400));

    let proc_vm = "pgpgin 123\npswpin 50\npswpout 0\n";
    assert_eq!(parse_proc_vmstat_swap_in_bytes(proc_vm), Some(204_800));

    let mac_time = "  1.23 real\n  1048576000  maximum resident set size\n";
    let rss = parse_macos_time_peak_rss_mib(mac_time).unwrap_or(0.0);
    assert!((rss - 1_000.0).abs() < 0.01);

    let proc_status = "Name:\tllama-server\nVmHWM:\t  524288 kB\nVmRSS:\t  123456 kB\n";
    let linux_rss = parse_proc_status_vmhwm_mib(proc_status).unwrap_or(0.0);
    assert!((linux_rss - 512.0).abs() < 0.01);
}

#[test]
fn evaluates_thresholds_and_formats_json_keys() {
    let mut per_intent = BTreeMap::new();
    per_intent.insert("EditPredict".to_owned(), (120.0, 40.0));
    per_intent.insert("Quick".to_owned(), (800.0, 25.0));
    let mut report = BenchReport {
        host_ram_gib: 16,
        duration_secs: 1800,
        peak_rss_mib: Some(4096.0),
        swap_in_mib_per_s_1m_mean_max: 0.5,
        oom_kills: 0,
        ttft_p95_ms: 800.0,
        cancel_p95_ms: None,
        decode_tok_per_s: 32.0,
        soft_unload_p95_ms: Some(900.0),
        reap_max_ms: Some(1200.0),
        valid_tool_json_pct: 100.0,
        semantic_accuracy_pct: 100.0,
        per_intent,
        passed: false,
    };
    assert!(evaluate_pass(&report));
    report.passed = true;

    let json = format_report_json(&report);
    for key in [
        "host_ram_gib",
        "duration_secs",
        "peak_rss_mib",
        "swap_in_mib_per_s_1m_mean_max",
        "oom_kills",
        "ttft_p95_ms",
        "cancel_p95_ms",
        "decode_tok_per_s",
        "soft_unload_p95_ms",
        "reap_max_ms",
        "valid_tool_json_pct",
        "semantic_accuracy_pct",
        "per_intent",
        "passed",
    ] {
        assert!(json.contains(key), "missing key {key}");
    }
    assert!(parse_json(&json).is_ok());

    report.oom_kills = 1;
    assert!(!evaluate_pass(&report));
}

#[test]
fn runs_mock_loopback_endpoint_smoke() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();
    let srv = thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let body = r#"{"choices":[{"message":{"content":"{\"edit\":\"ok\"}"}}],"usage":{"completion_tokens":32}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
        }
    });

    let cfg = parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    )
    .unwrap_or_else(|e| panic!("parse_args: {e}"));
    let report = run_local_16gb(Path::new("."), &cfg).unwrap_or_else(|e| panic!("run: {e}"));
    let _ = srv.join();
    assert_eq!(report.valid_tool_json_pct, 100.0);
    assert_eq!(report.semantic_accuracy_pct, 100.0);
    assert!(report.peak_rss_mib.is_none());
    assert!(report.reap_max_ms.is_none());
}

#[test]
fn synthesizes_strict_json_schema() {
    let schema = synthesize_json_schema(&["tool".to_owned(), "path".to_owned()]);
    assert!(parse_json(&schema).is_ok(), "invalid schema JSON: {schema}");
    assert!(schema.contains("\"type\":\"object\""));
    assert!(schema.contains("\"additionalProperties\":false"));
    assert!(schema.contains("\"required\":[\"tool\",\"path\"]"));
}

#[test]
fn round_trips_report_json_and_evaluates_parity_thresholds() {
    let baseline = BenchReport {
        host_ram_gib: 16,
        duration_secs: 1800,
        peak_rss_mib: Some(4000.0),
        swap_in_mib_per_s_1m_mean_max: 0.2,
        oom_kills: 0,
        ttft_p95_ms: 150.0,
        cancel_p95_ms: Some(40.0),
        decode_tok_per_s: 40.0,
        soft_unload_p95_ms: Some(500.0),
        reap_max_ms: Some(800.0),
        valid_tool_json_pct: 100.0,
        semantic_accuracy_pct: 98.0,
        per_intent: BTreeMap::from([("Quick".to_owned(), (150.0, 40.0))]),
        passed: true,
    };
    let encoded = format_report_json(&baseline);
    let decoded = parse_bench_report_json(&encoded).unwrap_or_else(|e| panic!("parse report: {e}"));
    assert_eq!(decoded.peak_rss_mib, Some(4000.0));
    assert_eq!(decoded.decode_tok_per_s, 40.0);
    assert_eq!(decoded.valid_tool_json_pct, 100.0);
    assert_eq!(decoded.semantic_accuracy_pct, 98.0);
    assert!(decoded.passed);

    let mut cand = baseline.clone();
    cand.decode_tok_per_s = 34.0; // 0.85x
    cand.peak_rss_mib = Some(4200.0); // 1.05x
    let ok = evaluate_parity(&cand, &baseline);
    assert!(ok.passed, "expected parity pass, got {:?}", ok.failures);
    let p_json = format_parity_json(&ok);
    assert!(parse_json(&p_json).is_ok(), "invalid parity JSON: {p_json}");
    assert!(p_json.contains("\"passed\":true"));

    // Decode ratio < 0.85 fails.
    let mut bad = cand.clone();
    bad.decode_tok_per_s = 33.9;
    assert!(!evaluate_parity(&bad, &baseline).passed);

    // RSS ratio > 1.05 fails.
    let mut bad = cand.clone();
    bad.peak_rss_mib = Some(4201.0);
    assert!(!evaluate_parity(&bad, &baseline).passed);

    // Missing peak_rss_mib fails closed.
    let mut bad = cand.clone();
    bad.peak_rss_mib = None;
    assert!(!evaluate_parity(&bad, &baseline).passed);

    // valid_tool_json_pct < 99.5 fails.
    let mut bad = cand.clone();
    bad.valid_tool_json_pct = 99.4;
    assert!(!evaluate_parity(&bad, &baseline).passed);

    // semantic_accuracy_pct < 95.0 fails.
    let mut bad = cand.clone();
    bad.semantic_accuracy_pct = 94.9;
    assert!(!evaluate_parity(&bad, &baseline).passed);

    // oom_kills > 0 fails.
    let mut bad = cand;
    bad.oom_kills = 1;
    assert!(!evaluate_parity(&bad, &baseline).passed);
}
