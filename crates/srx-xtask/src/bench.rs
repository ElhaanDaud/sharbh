//! Zero-dependency pure-Rust `cargo xtask bench local-16gb` hardware-in-the-loop soak harness.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_DURATION_SECS: u64 = 1_800;
const SOFT_UNLOAD_GRACE: Duration = Duration::from_secs(2);
const REAP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;
const ONE_MIB: f64 = 1_048_576.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchEngine {
    LlamaServer,
    MlxLm,
    SrxLlmLocal,
}

impl BenchEngine {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.to_ascii_lowercase().as_str() {
            "llama-server" | "llama_server" => Ok(Self::LlamaServer),
            "mlx-lm" | "mlx_lm" => Ok(Self::MlxLm),
            "srx-llm-local" | "srx_llm_local" => Ok(Self::SrxLlmLocal),
            other => Err(format!(
                "Unknown --engine '{other}'. Use llama-server, mlx-lm, or srx-llm-local."
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LlamaServer => "llama-server",
            Self::MlxLm => "mlx-lm",
            Self::SrxLlmLocal => "srx-llm-local",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchConfig {
    pub engine: BenchEngine,
    pub model: Option<PathBuf>,
    pub worker_bin: PathBuf,
    pub endpoint: Option<String>,
    pub duration_secs: u64,
    pub corpus: Option<PathBuf>,
    pub with_cargo_check: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorpusItem {
    pub id: String,
    pub intent: String,
    pub prompt: String,
    pub expected_json_keys: Vec<String>,
    pub expected_answer: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct IntentMetrics {
    pub ttft_ms: Vec<f64>,
    pub decode_tok_per_s: Vec<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct BenchReport {
    pub host_ram_gib: u64,
    pub duration_secs: u64,
    pub peak_rss_mib: Option<f64>,
    pub swap_in_mib_per_s_1m_mean_max: f64,
    pub oom_kills: u64,
    pub ttft_p95_ms: f64,
    pub cancel_p95_ms: Option<f64>,
    pub decode_tok_per_s: f64,
    pub soft_unload_p95_ms: Option<f64>,
    pub reap_max_ms: Option<f64>,
    pub valid_tool_json_pct: f64,
    pub semantic_accuracy_pct: f64,
    pub per_intent: BTreeMap<String, (f64, f64)>,
    pub passed: bool,
}

/// Entrypoint for `cargo xtask bench <subcommand> [flags...]`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("--help");
    match sub {
        "local-16gb" => {
            let cfg = parse_args(repo_root, &args[1..])?;
            let report = run_local_16gb(repo_root, &cfg)?;
            println!("{}", format_report_json(&report));
            if report.passed {
                Ok(())
            } else {
                Err("local-16gb parity gate breached thresholds.".to_owned())
            }
        }
        "hooks" => {
            let mut as_json = false;
            let mut skip_build = false;
            for arg in &args[1..] {
                match arg.as_str() {
                    "--json" => as_json = true,
                    "--skip-build" => skip_build = true,
                    other => {
                        return Err(format!(
                            "Unknown flag '{other}' for bench hooks. Use --json or --skip-build."
                        ));
                    }
                }
            }
            let report = run_bench_hooks(repo_root, skip_build)?;
            if as_json {
                println!("{}", format_hooks_json(&report));
            } else {
                println!(
                    "bench-hooks passed={} hello_tax_tokens={}/{} cold_start_ms={} verify_self_test={} ademark={} dbt={} adebench={}",
                    report.passed,
                    report.hello_tax_tokens,
                    report.hello_tax_limit,
                    report.cold_start_ms,
                    report.verify_self_test,
                    report.interop_ademark,
                    report.interop_ade_bench,
                    report.interop_adebench,
                );
            }
            if report.passed {
                Ok(())
            } else {
                Err("Out-of-process benchmark hook verification failed.".to_owned())
            }
        }
        "-h" | "--help" | "help" => {
            println!(
                "Usage:\n  cargo xtask bench local-16gb [--engine <llama-server|mlx-lm|srx-llm-local>] [--model <path>] [--worker-bin <path>] [--endpoint <url>] [--duration-secs <u64>] [--corpus <path>] [--with-cargo-check]\n  cargo xtask bench hooks [--json] [--skip-build]"
            );
            Ok(())
        }
        other => Err(format!(
            "Unknown bench subcommand '{other}'. Use local-16gb or hooks."
        )),
    }
}

/// Summary of out-of-process `Bucket D` benchmark hook probes (`V-TEST-26`, `V-AGT-01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchHooksReport {
    pub hello_tax_tokens: u64,
    pub hello_tax_limit: u64,
    pub cold_start_ms: u64,
    pub verify_self_test: String,
    pub interop_ademark: &'static str,
    pub interop_ade_bench: &'static str,
    pub interop_adebench: &'static str,
    pub passed: bool,
}

fn interop_status(bin: &str) -> &'static str {
    if crate::dispatch::command_exists(bin) {
        "detected"
    } else {
        "not_installed_interop"
    }
}

fn debug_bin_path(repo_root: &Path, name: &str) -> PathBuf {
    #[cfg(windows)]
    let file = format!("{name}.exe");
    #[cfg(not(windows))]
    let file = name.to_owned();
    repo_root.join("target/debug").join(file)
}

/// Runs out-of-process `V-AGT-01`, cold-start `srx doctor`, and `srx-verify --self-test` probes.
pub fn run_bench_hooks(repo_root: &Path, skip_build: bool) -> Result<BenchHooksReport, String> {
    if !skip_build {
        let cargo = crate::dispatch::resolved_cargo_program();
        let status = Command::new(cargo)
            .current_dir(repo_root)
            .args(["build", "-p", "srx", "-p", "srx-agent", "-p", "srx-verify"])
            .status()
            .map_err(|e| format!("Failed to invoke cargo build for bench hooks: {e}"))?;
        if !status.success() {
            return Err(format!("cargo build for bench hooks exited with {status}."));
        }
    }

    let srx_bin = debug_bin_path(repo_root, "srx");
    let agent_bin = debug_bin_path(repo_root, "srx-agent");
    let verify_bin = debug_bin_path(repo_root, "srx-verify");

    for bin in [&srx_bin, &agent_bin, &verify_bin] {
        if !bin.is_file() {
            return Err(format!(
                "Missing runtime binary '{}'. Re-run without --skip-build.",
                bin.display()
            ));
        }
    }

    // Probe 1: srx-agent prompt-budget --json (V-AGT-01 hello-tax < 1,000 tokens).
    let budget_out = Command::new(&agent_bin)
        .current_dir(repo_root)
        .args(["prompt-budget", "--json"])
        .output()
        .map_err(|e| format!("Failed to run {}: {e}", agent_bin.display()))?;
    if !budget_out.status.success() {
        return Err(format!(
            "srx-agent prompt-budget failed: {}",
            String::from_utf8_lossy(&budget_out.stderr).trim()
        ));
    }
    let budget_str = String::from_utf8_lossy(&budget_out.stdout);
    let budget_json = parse_json(&budget_str)
        .map_err(|e| format!("Invalid JSON from srx-agent prompt-budget: {e}"))?;
    let hello_tax_tokens = json_get_f64(&budget_json, "estimated_tokens")
        .ok_or_else(|| "srx-agent prompt-budget JSON missing 'estimated_tokens'.".to_owned())?
        as u64;
    let hello_tax_limit = json_get_f64(&budget_json, "limit")
        .ok_or_else(|| "srx-agent prompt-budget JSON missing 'limit'.".to_owned())?
        as u64;
    let hello_ok = hello_tax_limit == 1_000 && hello_tax_tokens < hello_tax_limit;

    // Probe 2: srx doctor --json cold start in isolated clean HOME.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_home =
        std::env::temp_dir().join(format!("srx-bench-hooks-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&tmp_home)
        .map_err(|e| format!("Failed to create temp HOME {}: {e}", tmp_home.display()))?;
    let start = Instant::now();
    let doctor_res = Command::new(&srx_bin)
        .current_dir(repo_root)
        .env("HOME", &tmp_home)
        .env("USERPROFILE", &tmp_home)
        .args(["doctor", "--json"])
        .output();
    let cold_start_ms = start.elapsed().as_millis() as u64;
    let _ = std::fs::remove_dir_all(&tmp_home);
    let doctor_out = doctor_res.map_err(|e| format!("Failed to run {}: {e}", srx_bin.display()))?;
    if !doctor_out.status.success() {
        return Err(format!(
            "srx doctor --json failed: {}",
            String::from_utf8_lossy(&doctor_out.stderr).trim()
        ));
    }
    let doctor_str = String::from_utf8_lossy(&doctor_out.stdout);
    let _ =
        parse_json(&doctor_str).map_err(|e| format!("Invalid JSON from srx doctor --json: {e}"))?;

    // Probe 3: srx-verify --self-test (V-TEST-26 & V-TEST-10).
    let verify_out = Command::new(&verify_bin)
        .current_dir(repo_root)
        .arg("--self-test")
        .output()
        .map_err(|e| format!("Failed to run {}: {e}", verify_bin.display()))?;
    let verify_stdout = String::from_utf8_lossy(&verify_out.stdout);
    let verify_ok =
        verify_out.status.success() && verify_stdout.contains("benchmarks=pass miri=pass");
    let verify_self_test = if verify_ok { "pass" } else { "fail" }.to_owned();

    Ok(BenchHooksReport {
        hello_tax_tokens,
        hello_tax_limit,
        cold_start_ms,
        verify_self_test,
        interop_ademark: interop_status("ademark"),
        interop_ade_bench: interop_status("dbt"),
        interop_adebench: interop_status("adebench"),
        passed: hello_ok && verify_ok,
    })
}

/// Formats a [`BenchHooksReport`] as deterministic `Bucket D` JSON.
pub fn format_hooks_json(r: &BenchHooksReport) -> String {
    format!(
        "{{\"schema\":\"sharbh.bench-hooks/v1\",\"bucket\":\"Deterministic\",\"hello_tax_tokens\":{},\"hello_tax_limit\":{},\"cold_start_ms\":{},\"verify_self_test\":{},\"interop_runners\":{{\"ademark\":{},\"ade_bench\":{},\"adebench\":{}}},\"passed\":{}}}",
        r.hello_tax_tokens,
        r.hello_tax_limit,
        r.cold_start_ms,
        json_quote(&r.verify_self_test),
        json_quote(r.interop_ademark),
        json_quote(r.interop_ade_bench),
        json_quote(r.interop_adebench),
        r.passed
    )
}

pub fn parse_args(repo_root: &Path, args: &[String]) -> Result<BenchConfig, String> {
    let mut engine = BenchEngine::LlamaServer;
    let mut model = None;
    let mut worker_bin = repo_root.join("target/local-infer/debug/srx-llm-local");
    let mut endpoint = None;
    let mut duration_secs = DEFAULT_DURATION_SECS;
    let mut corpus = None;
    let mut with_cargo_check = true;
    let mut explicit_with_cargo = false;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--with-cargo-check" => {
                with_cargo_check = true;
                explicit_with_cargo = true;
                i += 1;
            }
            "--no-cargo-check" => {
                with_cargo_check = false;
                explicit_with_cargo = true;
                i += 1;
            }
            "--engine" => {
                let val = next_val(args, i, "--engine")?;
                engine = BenchEngine::parse(val)?;
                i += 2;
            }
            "--model" => {
                model = Some(PathBuf::from(next_val(args, i, "--model")?));
                i += 2;
            }
            "--worker-bin" => {
                worker_bin = PathBuf::from(next_val(args, i, "--worker-bin")?);
                i += 2;
            }
            "--endpoint" => {
                endpoint = Some(next_val(args, i, "--endpoint")?.to_owned());
                i += 2;
            }
            "--duration-secs" => {
                let val = next_val(args, i, "--duration-secs")?;
                duration_secs = val
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --duration-secs '{val}'."))?;
                i += 2;
            }
            "--corpus" => {
                corpus = Some(PathBuf::from(next_val(args, i, "--corpus")?));
                i += 2;
            }
            other => {
                if let Some(v) = other.strip_prefix("--engine=") {
                    engine = BenchEngine::parse(v)?;
                } else if let Some(v) = other.strip_prefix("--model=") {
                    model = Some(PathBuf::from(v));
                } else if let Some(v) = other.strip_prefix("--worker-bin=") {
                    worker_bin = PathBuf::from(v);
                } else if let Some(v) = other.strip_prefix("--endpoint=") {
                    endpoint = Some(v.to_owned());
                } else if let Some(v) = other.strip_prefix("--duration-secs=") {
                    duration_secs = v
                        .parse::<u64>()
                        .map_err(|_| format!("Invalid --duration-secs '{v}'."))?;
                } else if let Some(v) = other.strip_prefix("--corpus=") {
                    corpus = Some(PathBuf::from(v));
                } else {
                    return Err(format!("Unknown flag '{other}'."));
                }
                i += 1;
            }
        }
    }
    let _ = explicit_with_cargo;

    if endpoint.is_none() && model.is_none() {
        return Err("Provide either --endpoint <url> or --model <path>.".to_owned());
    }
    Ok(BenchConfig {
        engine,
        model,
        worker_bin,
        endpoint,
        duration_secs,
        corpus,
        with_cargo_check,
    })
}

fn next_val<'a>(args: &'a [String], idx: usize, flag: &str) -> Result<&'a str, String> {
    args.get(idx + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("Missing value for {flag}."))
}

pub fn synthetic_corpus() -> Vec<CorpusItem> {
    vec![
        CorpusItem {
            id: "ep-1".to_owned(),
            intent: "EditPredict".to_owned(),
            prompt: "Return JSON {\"edit\":\"ok\"} for completing a Rust return statement."
                .to_owned(),
            expected_json_keys: vec!["edit".to_owned()],
            expected_answer: Some("ok".to_owned()),
        },
        CorpusItem {
            id: "qk-1".to_owned(),
            intent: "Quick".to_owned(),
            prompt: "Return JSON {\"tool\":\"read_file\",\"path\":\"Cargo.toml\"}.".to_owned(),
            expected_json_keys: vec!["tool".to_owned(), "path".to_owned()],
            expected_answer: Some("read_file".to_owned()),
        },
        CorpusItem {
            id: "lp-1".to_owned(),
            intent: "LocalPrivate".to_owned(),
            prompt: "Return JSON {\"status\":\"clean\",\"summary\":\"verified\"}.".to_owned(),
            expected_json_keys: vec!["status".to_owned(), "summary".to_owned()],
            expected_answer: Some("clean".to_owned()),
        },
    ]
}

/// Runs the local-16gb soak harness against either `--endpoint` or a spawned worker.
pub fn run_local_16gb(repo_root: &Path, cfg: &BenchConfig) -> Result<BenchReport, String> {
    let items = match &cfg.corpus {
        Some(path) => load_corpus(path)?,
        None => synthetic_corpus(),
    };
    if items.is_empty() {
        return Err("Corpus must contain at least one item.".to_owned());
    }

    let stop_cargo = Arc::new(AtomicBool::new(false));
    let cargo_thread = if cfg.with_cargo_check {
        let stop = Arc::clone(&stop_cargo);
        let root = repo_root.to_path_buf();
        Some(thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let _ = Command::new("cargo")
                    .current_dir(&root)
                    .args(["check", "--workspace"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                thread::sleep(Duration::from_millis(250));
            }
        }))
    } else {
        None
    };

    let swap_stop = Arc::new(AtomicBool::new(false));
    let swap_max = Arc::new(std::sync::Mutex::new(0.0f64));
    let swap_stop_bg = Arc::clone(&swap_stop);
    let swap_max_bg = Arc::clone(&swap_max);
    let swap_thread = thread::spawn(move || {
        let mut prev = sample_swap_in_bytes();
        let mut prev_t = Instant::now();
        let mut window: Vec<(Instant, f64)> = Vec::new();
        while !swap_stop_bg.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(1));
            let now = Instant::now();
            let cur = sample_swap_in_bytes();
            let dt = now.duration_since(prev_t).as_secs_f64().max(0.001);
            if let (Some(p), Some(c)) = (prev, cur) {
                let delta_mib_s = (c.saturating_sub(p) as f64 / ONE_MIB) / dt;
                window.push((now, delta_mib_s));
                window.retain(|(ts, _)| now.duration_since(*ts) <= Duration::from_secs(60));
                let mean = window.iter().map(|(_, v)| *v).sum::<f64>() / (window.len() as f64);
                if let Ok(mut g) = swap_max_bg.lock()
                    && mean > *g
                {
                    *g = mean;
                }
            }
            prev = cur;
            prev_t = now;
        }
    });

    let result = match cfg.engine {
        BenchEngine::SrxLlmLocal => run_bench_pipe(cfg, &items),
        BenchEngine::LlamaServer | BenchEngine::MlxLm => run_http_bench(cfg, &items),
    };

    stop_cargo.store(true, Ordering::Relaxed);
    swap_stop.store(true, Ordering::Relaxed);
    if let Some(t) = cargo_thread {
        let _ = t.join();
    }
    let _ = swap_thread.join();

    let mut report = result?;
    report.host_ram_gib = detect_host_ram_gib();
    report.duration_secs = cfg.duration_secs;
    report.swap_in_mib_per_s_1m_mean_max = swap_max.lock().map(|g| *g).unwrap_or(0.0);
    report.passed = evaluate_pass(&report);
    Ok(report)
}

fn run_http_bench(cfg: &BenchConfig, items: &[CorpusItem]) -> Result<BenchReport, String> {
    let mut spawned: Option<(Child, Option<PathBuf>, String)> = None;
    let base_url = if let Some(ref ep) = cfg.endpoint {
        ep.trim_end_matches('/').to_owned()
    } else {
        let model = cfg
            .model
            .as_ref()
            .ok_or_else(|| "Missing --model for spawned worker.".to_owned())?;
        let (child, time_file, url) = spawn_http_worker(cfg.engine, model)?;
        spawned = Some((child, time_file, url.clone()));
        url
    };
    let (host, port) = parse_loopback_url(&base_url)?;

    let mut all_ttft = Vec::new();
    let mut all_decode = Vec::new();
    let mut all_unload = Vec::new();
    let mut by_intent: BTreeMap<String, IntentMetrics> = BTreeMap::new();
    let mut total_calls = 0usize;
    let mut valid_json_calls = 0usize;
    let mut semantic_hits = 0usize;

    let deadline = Instant::now() + Duration::from_secs(cfg.duration_secs);
    let mut idx = 0usize;
    loop {
        let item = &items[idx % items.len()];
        idx = idx.saturating_add(1);
        total_calls += 1;

        let (ttft_ms, decode_tps, text) = http_chat_completion(&host, port, &item.prompt)?;
        all_ttft.push(ttft_ms);
        all_decode.push(decode_tps);
        let entry = by_intent.entry(item.intent.clone()).or_default();
        entry.ttft_ms.push(ttft_ms);
        entry.decode_tok_per_s.push(decode_tps);

        if check_tool_json(&text, &item.expected_json_keys) {
            valid_json_calls += 1;
        }
        if check_semantic_answer(&text, item.expected_answer.as_deref()) {
            semantic_hits += 1;
        }

        if cfg.engine == BenchEngine::LlamaServer && spawned.is_some() {
            let t0 = Instant::now();
            if http_post(&host, port, "/slots/0?action=erase", "{}").is_ok() {
                all_unload.push(t0.elapsed().as_secs_f64() * 1_000.0);
            }
        }

        if cfg.duration_secs == 0 || Instant::now() >= deadline {
            break;
        }
    }

    let (peak_rss_mib, reap_max_ms, oom_kills) = if let Some((child, time_file, _)) = spawned {
        let (reap_ms, linux_rss, oom) = terminate_and_reap(child);
        let rss = if cfg!(target_os = "macos") {
            time_file
                .as_deref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .and_then(|s| parse_macos_time_peak_rss_mib(&s))
        } else {
            linux_rss
        };
        if let Some(p) = time_file {
            let _ = std::fs::remove_file(p);
        }
        (rss, Some(reap_ms), oom)
    } else {
        (None, None, 0)
    };

    let mut per_intent = BTreeMap::new();
    for (k, v) in by_intent {
        per_intent.insert(k, (percentile_95(&v.ttft_ms), mean(&v.decode_tok_per_s)));
    }

    let valid_tool_json_pct = pct(valid_json_calls, total_calls);
    let semantic_accuracy_pct = pct(semantic_hits, total_calls);
    let soft_unload_p95_ms = (!all_unload.is_empty()).then(|| percentile_95(&all_unload));

    Ok(BenchReport {
        host_ram_gib: 0,
        duration_secs: cfg.duration_secs,
        peak_rss_mib,
        swap_in_mib_per_s_1m_mean_max: 0.0,
        oom_kills,
        ttft_p95_ms: percentile_95(&all_ttft),
        cancel_p95_ms: None,
        decode_tok_per_s: mean(&all_decode),
        soft_unload_p95_ms,
        reap_max_ms,
        valid_tool_json_pct,
        semantic_accuracy_pct,
        per_intent,
        passed: false,
    })
}

fn run_bench_pipe(cfg: &BenchConfig, items: &[CorpusItem]) -> Result<BenchReport, String> {
    let model = cfg
        .model
        .as_ref()
        .ok_or_else(|| "Missing --model for srx-llm-local bench-pipe.".to_owned())?;
    let mut child = Command::new("srx-llm")
        .arg("bench-pipe")
        .arg("--model")
        .arg(model)
        .arg("--worker-bin")
        .arg(&cfg.worker_bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn `srx-llm bench-pipe`: {e}"))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Missing stdin on bench-pipe child.".to_owned())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Missing stdout on bench-pipe child.".to_owned())?;
    let mut reader = BufReader::new(stdout);

    writeln!(stdin, r#"{{"op":"load"}}"#).map_err(|e| e.to_string())?;
    stdin.flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    let _ = reader.read_line(&mut line).map_err(|e| e.to_string())?;

    let mut all_ttft = Vec::new();
    let mut all_decode = Vec::new();
    let mut all_cancel = Vec::new();
    let mut all_unload = Vec::new();
    let mut by_intent: BTreeMap<String, IntentMetrics> = BTreeMap::new();
    let mut total_calls = 0usize;
    let mut valid_json_calls = 0usize;
    let mut semantic_hits = 0usize;

    let deadline = Instant::now() + Duration::from_secs(cfg.duration_secs);
    let mut id = 1u64;
    loop {
        let item = &items[((id - 1) as usize) % items.len()];
        total_calls += 1;
        let intent_slug = match item.intent.as_str() {
            "EditPredict" => "edit-predict",
            "LocalPrivate" => "local-private",
            _ => "quick",
        };
        let req = format!(
            "{{\"op\":\"infer\",\"id\":{id},\"prompt\":{},\"max_tokens\":256,\"intent\":\"{intent_slug}\",\"model_label\":\"local\",\"grammar_json\":null,\"cancel_after_ms\":null}}",
            json_quote(&item.prompt)
        );
        writeln!(stdin, "{req}").map_err(|e| e.to_string())?;
        stdin.flush().map_err(|e| e.to_string())?;
        line.clear();
        let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        let parsed = parse_json(&line)?;
        let ttft = json_get_f64(&parsed, "ttft_ms").unwrap_or(0.0);
        let decode = json_get_f64(&parsed, "decode_tok_per_s").unwrap_or(0.0);
        if let Some(cancel_ms) = json_get_f64(&parsed, "cancel_ms") {
            all_cancel.push(cancel_ms);
        }
        let text = json_get_str(&parsed, "text").unwrap_or("");
        all_ttft.push(ttft);
        all_decode.push(decode);
        let entry = by_intent.entry(item.intent.clone()).or_default();
        entry.ttft_ms.push(ttft);
        entry.decode_tok_per_s.push(decode);

        if check_tool_json(text, &item.expected_json_keys) {
            valid_json_calls += 1;
        }
        if check_semantic_answer(text, item.expected_answer.as_deref()) {
            semantic_hits += 1;
        }

        id = id.saturating_add(1);
        if cfg.duration_secs == 0 || Instant::now() >= deadline {
            break;
        }
    }

    let _ = writeln!(stdin, r#"{{"op":"soft_unload"}}"#);
    let _ = stdin.flush();
    line.clear();
    if reader.read_line(&mut line).is_ok()
        && let Ok(v) = parse_json(&line)
        && let Some(ms) = json_get_f64(&v, "soft_unload_ms")
    {
        all_unload.push(ms);
    }
    let _ = writeln!(stdin, r#"{{"op":"quit"}}"#);
    let _ = stdin.flush();
    drop(stdin);
    let (reap_ms, linux_rss, oom_kills) = terminate_and_reap(child);

    let mut per_intent = BTreeMap::new();
    for (k, v) in by_intent {
        per_intent.insert(k, (percentile_95(&v.ttft_ms), mean(&v.decode_tok_per_s)));
    }
    Ok(BenchReport {
        host_ram_gib: 0,
        duration_secs: cfg.duration_secs,
        peak_rss_mib: linux_rss,
        swap_in_mib_per_s_1m_mean_max: 0.0,
        oom_kills,
        ttft_p95_ms: percentile_95(&all_ttft),
        cancel_p95_ms: (!all_cancel.is_empty()).then(|| percentile_95(&all_cancel)),
        decode_tok_per_s: mean(&all_decode),
        soft_unload_p95_ms: (!all_unload.is_empty()).then(|| percentile_95(&all_unload)),
        reap_max_ms: Some(reap_ms),
        valid_tool_json_pct: pct(valid_json_calls, total_calls),
        semantic_accuracy_pct: pct(semantic_hits, total_calls),
        per_intent,
        passed: false,
    })
}

fn spawn_http_worker(
    engine: BenchEngine,
    model: &Path,
) -> Result<(Child, Option<PathBuf>, String), String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let time_file = if cfg!(target_os = "macos") {
        Some(std::env::temp_dir().join(format!("srx-bench-time-{nanos}.txt")))
    } else {
        None
    };

    let mut cmd = if let Some(ref tf) = time_file {
        let mut c = Command::new("/usr/bin/time");
        c.arg("-l").arg("-o").arg(tf);
        c
    } else {
        Command::new(match engine {
            BenchEngine::MlxLm => "mlx_lm.server",
            _ => "llama-server",
        })
    };

    let port = if engine == BenchEngine::MlxLm {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        listener.local_addr().map_err(|e| e.to_string())?.port()
    } else {
        0
    };

    if time_file.is_some() {
        cmd.arg(match engine {
            BenchEngine::MlxLm => "mlx_lm.server",
            _ => "llama-server",
        });
    }
    match engine {
        BenchEngine::MlxLm => {
            cmd.arg("--model")
                .arg(model)
                .arg("--port")
                .arg(port.to_string());
        }
        _ => {
            cmd.arg("--model")
                .arg(model)
                .args(["--host", "127.0.0.1", "--port", "0", "--lookup"]);
        }
    }
    cmd.stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {e}", engine.as_str()))?;

    let url = if engine == BenchEngine::MlxLm {
        let deadline = Instant::now() + Duration::from_secs(30);
        let target = format!("http://127.0.0.1:{port}");
        while Instant::now() < deadline {
            if http_get("127.0.0.1", port, "/v1/models").is_ok() {
                return Ok((child, time_file, target));
            }
            thread::sleep(Duration::from_millis(100));
        }
        let _ = terminate_and_reap(child);
        return Err("mlx_lm.server did not expose /v1/models within 30 s.".to_owned());
    } else {
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "Missing stderr on llama-server child.".to_owned())?;
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut found_url = None;
        while Instant::now() < deadline {
            line.clear();
            let Ok(n) = reader.read_line(&mut line) else {
                break;
            };
            if n == 0 {
                break;
            }
            if let Some(pos) = line.find("listening on http://127.0.0.1:") {
                let tail = &line[pos + "listening on ".len()..];
                let url = tail.split_whitespace().next().unwrap_or(tail).trim();
                found_url = Some(url.to_owned());
                break;
            }
        }
        let Some(url) = found_url else {
            let _ = terminate_and_reap(child);
            return Err("llama-server did not report listening port within 30 s.".to_owned());
        };
        url
    };
    Ok((child, time_file, url))
}

fn terminate_and_reap(mut child: Child) -> (f64, Option<f64>, u64) {
    let start = Instant::now();
    let pid = child.id();
    let target_pid = find_child_pid_macos(pid).unwrap_or(pid);
    let linux_rss = if cfg!(target_os = "linux") {
        std::fs::read_to_string(format!("/proc/{target_pid}/status"))
            .ok()
            .and_then(|s| parse_proc_status_vmhwm_mib(&s))
    } else {
        None
    };
    #[cfg(unix)]
    {
        let kill_bin = if Path::new("/bin/kill").is_file() {
            "/bin/kill"
        } else {
            "kill"
        };
        let _ = Command::new(kill_bin)
            .args(["-TERM", &target_pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let grace_deadline = Instant::now() + SOFT_UNLOAD_GRACE;
    let mut oom_kills = 0u64;
    while Instant::now() < grace_deadline {
        if let Ok(Some(status)) = child.try_wait() {
            if is_sigkill(status) {
                oom_kills = 1;
            }
            return (
                start.elapsed().as_secs_f64() * 1_000.0,
                linux_rss,
                oom_kills,
            );
        }
        thread::sleep(Duration::from_millis(25));
    }
    let _ = child.kill();
    let reap_deadline = Instant::now() + REAP_TIMEOUT;
    while Instant::now() < reap_deadline {
        if let Ok(Some(_)) = child.try_wait() {
            return (start.elapsed().as_secs_f64() * 1_000.0, linux_rss, 1);
        }
        thread::sleep(Duration::from_millis(25));
    }
    let _ = child.wait();
    (start.elapsed().as_secs_f64() * 1_000.0, linux_rss, 1)
}

#[cfg(unix)]
fn is_sigkill(status: std::process::ExitStatus) -> bool {
    use std::os::unix::process::ExitStatusExt;
    status.signal() == Some(9)
}

#[cfg(not(unix))]
fn is_sigkill(_status: std::process::ExitStatus) -> bool {
    false
}

fn find_child_pid_macos(parent_pid: u32) -> Option<u32> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let out = Command::new("pgrep")
        .args(["-P", &parent_pid.to_string()])
        .output()
        .ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    txt.lines().next()?.trim().parse::<u32>().ok()
}

fn parse_loopback_url(url: &str) -> Result<(String, u16), String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("Only http:// loopback URLs are supported: '{url}'."))?;
    let host_port = rest.split('/').next().unwrap_or(rest);
    let (host, port_str) = if let Some(inner) = host_port.strip_prefix('[') {
        let (h, p) = inner
            .split_once("]:")
            .ok_or_else(|| format!("Invalid IPv6 URL '{url}'."))?;
        (h, p)
    } else {
        host_port
            .rsplit_once(':')
            .ok_or_else(|| format!("Missing port in URL '{url}'."))?
    };
    if host != "127.0.0.1" && host != "::1" && host != "localhost" {
        return Err(format!("Refusing non-loopback endpoint '{host}'."));
    }
    let port = port_str
        .parse::<u16>()
        .map_err(|_| format!("Invalid port '{port_str}' in '{url}'."))?;
    Ok((host.to_owned(), port))
}

fn http_get(host: &str, port: u16, path: &str) -> Result<String, String> {
    let addr = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let mut stream = TcpStream::connect(&addr).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_http_body(stream)
}

fn http_post(host: &str, port: u16, path: &str, body: &str) -> Result<String, String> {
    let addr = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let mut stream = TcpStream::connect(&addr).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_http_body(stream)
}

fn http_chat_completion(host: &str, port: u16, prompt: &str) -> Result<(f64, f64, String), String> {
    let body = format!(
        "{{\"model\":\"local\",\"messages\":[{{\"role\":\"user\",\"content\":{}}}],\"max_tokens\":128,\"stream\":false}}",
        json_quote(prompt)
    );
    let t0 = Instant::now();
    let resp = http_post(host, port, "/v1/chat/completions", &body)?;
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let parsed = parse_json(&resp)?;
    let text = json_path_str(&parsed, &["choices", "0", "message", "content"])
        .unwrap_or(&resp)
        .to_owned();
    let completion_tokens = json_path_f64(&parsed, &["usage", "completion_tokens"]).unwrap_or(1.0);
    let decode_tps = if elapsed_ms > 0.0 {
        completion_tokens / (elapsed_ms / 1_000.0)
    } else {
        0.0
    };
    Ok((elapsed_ms, decode_tps, text))
}

fn read_http_body(mut stream: TcpStream) -> Result<String, String> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if raw.len().saturating_add(n) > MAX_HTTP_BODY_BYTES {
            return Err("HTTP response exceeded 4 MiB cap.".to_owned());
        }
        raw.extend_from_slice(&buf[..n]);
    }
    let text = String::from_utf8_lossy(&raw).into_owned();
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return Err("Malformed HTTP response.".to_owned());
    };
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| "Missing HTTP status code.".to_owned())?;
    if !(200..300).contains(&status) {
        return Err(format!("Unexpected HTTP status {status}."));
    }
    Ok(body.to_owned())
}

pub fn evaluate_pass(r: &BenchReport) -> bool {
    if r.oom_kills > 0 || r.swap_in_mib_per_s_1m_mean_max >= 10.0 {
        return false;
    }
    if r.valid_tool_json_pct < 99.5 || r.semantic_accuracy_pct < 95.0 {
        return false;
    }
    if r.soft_unload_p95_ms.is_some_and(|ms| ms > 2_000.0) {
        return false;
    }
    if r.reap_max_ms.is_some_and(|ms| ms > 5_000.0) {
        return false;
    }
    if let Some((ttft, decode)) = r.per_intent.get("EditPredict")
        && (*ttft > 250.0 || *decode < 30.0)
    {
        return false;
    }
    for intent in ["Quick", "LocalPrivate"] {
        if let Some((ttft, decode)) = r.per_intent.get(intent)
            && (*ttft > 1_500.0 || *decode < 20.0)
        {
            return false;
        }
    }
    true
}

pub fn parse_macos_time_peak_rss_mib(text: &str) -> Option<f64> {
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.contains("maximum resident set size") {
            let bytes = line
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u64>().ok())?;
            return Some(bytes as f64 / ONE_MIB);
        }
    }
    None
}

pub fn parse_vm_stat_swap_in_bytes(text: &str) -> Option<u64> {
    let mut page_size = 4_096u64;
    let mut swapins = None;
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("page size of ") {
            let tail = &lower[pos + "page size of ".len()..];
            if let Some(ps) = tail
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u64>().ok())
            {
                page_size = ps;
            }
        } else if lower.starts_with("swapins:") {
            let val = line
                .split(':')
                .nth(1)?
                .trim()
                .trim_end_matches('.')
                .parse::<u64>()
                .ok()?;
            swapins = Some(val);
        }
    }
    swapins.map(|pages| pages.saturating_mul(page_size))
}

pub fn parse_proc_vmstat_swap_in_bytes(text: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("pswpin ") {
            let pages = rest.trim().parse::<u64>().ok()?;
            return Some(pages.saturating_mul(4_096));
        }
    }
    None
}

pub fn parse_proc_status_vmhwm_mib(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kib = rest.split_whitespace().next()?.parse::<u64>().ok()?;
            return Some(kib as f64 / 1_024.0);
        }
    }
    None
}

fn sample_swap_in_bytes() -> Option<u64> {
    if cfg!(target_os = "macos") {
        let out = Command::new("vm_stat").output().ok()?;
        parse_vm_stat_swap_in_bytes(&String::from_utf8_lossy(&out.stdout))
    } else {
        let text = std::fs::read_to_string("/proc/vmstat").ok()?;
        parse_proc_vmstat_swap_in_bytes(&text)
    }
}

fn detect_host_ram_gib() -> u64 {
    if cfg!(target_os = "macos") {
        let out = Command::new("sysctl").args(["-n", "hw.memsize"]).output();
        if let Ok(o) = out
            && let Ok(bytes) = String::from_utf8_lossy(&o.stdout).trim().parse::<u64>()
        {
            return bytes / 1_073_741_824;
        }
    } else if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:")
                && let Some(kib) = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<u64>().ok())
            {
                return kib / (1024 * 1024);
            }
        }
    }
    0
}

fn check_tool_json(text: &str, required_keys: &[String]) -> bool {
    let Ok(val) = parse_json(text.trim()) else {
        return false;
    };
    let JsonVal::Obj(map) = val else {
        return false;
    };
    required_keys.iter().all(|k| map.contains_key(k))
}

fn check_semantic_answer(text: &str, expected: Option<&str>) -> bool {
    match expected {
        Some(needle) => text
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        None => true,
    }
}

fn percentile_95(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((sorted.len() * 95).div_ceil(100)).saturating_sub(1);
    sorted[idx.min(sorted.len() - 1)]
}

fn mean(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.iter().sum::<f64>() / (samples.len() as f64)
}

fn pct(num: usize, den: usize) -> f64 {
    if den == 0 {
        0.0
    } else {
        (num as f64) * 100.0 / (den as f64)
    }
}

fn load_corpus(path: &Path) -> Result<Vec<CorpusItem>, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Read corpus {}: {e}", path.display()))?;
    let val = parse_json(&raw)?;
    let JsonVal::Arr(arr) = val else {
        return Err("Corpus root must be a JSON array.".to_owned());
    };
    let mut items = Vec::with_capacity(arr.len());
    for entry in arr {
        let id = json_get_str(&entry, "id")
            .ok_or_else(|| "Corpus item missing 'id'.".to_owned())?
            .to_owned();
        let intent = json_get_str(&entry, "intent")
            .ok_or_else(|| "Corpus item missing 'intent'.".to_owned())?
            .to_owned();
        let prompt = json_get_str(&entry, "prompt")
            .ok_or_else(|| "Corpus item missing 'prompt'.".to_owned())?
            .to_owned();
        let mut expected_json_keys = Vec::new();
        if let JsonVal::Obj(map) = &entry
            && let Some(JsonVal::Arr(keys)) = map.get("expected_json_keys")
        {
            for k in keys {
                if let JsonVal::Str(s) = k {
                    expected_json_keys.push(s.clone());
                }
            }
        }
        let expected_answer = json_get_str(&entry, "expected_answer").map(str::to_owned);
        items.push(CorpusItem {
            id,
            intent,
            prompt,
            expected_json_keys,
            expected_answer,
        });
    }
    Ok(items)
}

pub fn format_report_json(r: &BenchReport) -> String {
    let mut intents = String::from("{");
    for (i, (k, (ttft, decode))) in r.per_intent.iter().enumerate() {
        if i > 0 {
            intents.push(',');
        }
        intents.push_str(&format!(
            "{}:{{\"ttft_p95_ms\":{ttft:.2},\"decode_tok_per_s\":{decode:.2}}}",
            json_quote(k)
        ));
    }
    intents.push('}');

    format!(
        "{{\"host_ram_gib\":{},\"duration_secs\":{},\"peak_rss_mib\":{},\"swap_in_mib_per_s_1m_mean_max\":{:.4},\"oom_kills\":{},\"ttft_p95_ms\":{:.2},\"cancel_p95_ms\":{},\"decode_tok_per_s\":{:.2},\"soft_unload_p95_ms\":{},\"reap_max_ms\":{},\"valid_tool_json_pct\":{:.2},\"semantic_accuracy_pct\":{:.2},\"per_intent\":{},\"passed\":{}}}",
        r.host_ram_gib,
        r.duration_secs,
        opt_f64_json(r.peak_rss_mib),
        r.swap_in_mib_per_s_1m_mean_max,
        r.oom_kills,
        r.ttft_p95_ms,
        opt_f64_json(r.cancel_p95_ms),
        r.decode_tok_per_s,
        opt_f64_json(r.soft_unload_p95_ms),
        opt_f64_json(r.reap_max_ms),
        r.valid_tool_json_pct,
        r.semantic_accuracy_pct,
        intents,
        r.passed
    )
}

fn opt_f64_json(v: Option<f64>) -> String {
    match v {
        Some(n) => format!("{n:.2}"),
        None => "null".to_owned(),
    }
}

fn json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ---------------------------------------------------------------------------
// Minimal zero-dependency JSON parser for corpus, HTTP, and bench-pipe lines
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

pub fn parse_json(input: &str) -> Result<JsonVal, String> {
    let mut p = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let v = p.parse_val(0)?;
    p.skip_ws();
    Ok(v)
}

fn json_get_str<'a>(val: &'a JsonVal, key: &str) -> Option<&'a str> {
    let JsonVal::Obj(map) = val else {
        return None;
    };
    match map.get(key)? {
        JsonVal::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn json_get_f64(val: &JsonVal, key: &str) -> Option<f64> {
    let JsonVal::Obj(map) = val else {
        return None;
    };
    match map.get(key)? {
        JsonVal::Num(n) => Some(*n),
        _ => None,
    }
}

fn json_path_str<'a>(val: &'a JsonVal, path: &[&str]) -> Option<&'a str> {
    let mut cur = val;
    for seg in path {
        cur = match cur {
            JsonVal::Obj(m) => m.get(*seg)?,
            JsonVal::Arr(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    match cur {
        JsonVal::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn json_path_f64(val: &JsonVal, path: &[&str]) -> Option<f64> {
    let mut cur = val;
    for seg in path {
        cur = match cur {
            JsonVal::Obj(m) => m.get(*seg)?,
            JsonVal::Arr(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    match cur {
        JsonVal::Num(n) => Some(*n),
        _ => None,
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_val(&mut self, depth: usize) -> Result<JsonVal, String> {
        if depth > 32 {
            return Err("JSON nesting too deep.".to_owned());
        }
        self.skip_ws();
        let Some(&b) = self.bytes.get(self.pos) else {
            return Err("Unexpected end of JSON.".to_owned());
        };
        match b {
            b'{' => self.parse_obj(depth + 1),
            b'[' => self.parse_arr(depth + 1),
            b'"' => self.parse_str().map(JsonVal::Str),
            b't' => self.expect_lit(b"true", JsonVal::Bool(true)),
            b'f' => self.expect_lit(b"false", JsonVal::Bool(false)),
            b'n' => self.expect_lit(b"null", JsonVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num().map(JsonVal::Num),
            _ => Err(format!("Unexpected byte '{}' in JSON.", b as char)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err("Invalid JSON literal.".to_owned())
        }
    }

    fn parse_num(&mut self) -> Result<f64, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| format!("Invalid UTF-8 number: {e}"))?;
        s.parse::<f64>()
            .map_err(|_| format!("Invalid JSON number '{s}'."))
    }

    fn parse_str(&mut self) -> Result<String, String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err("Expected '\"'.".to_owned());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if b == b'"' {
                return Ok(out);
            }
            if b == b'\\' {
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "Truncated JSON escape.".to_owned())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let slice = self
                            .bytes
                            .get(self.pos..self.pos + 4)
                            .ok_or_else(|| "Truncated \\u escape.".to_owned())?;
                        let hex = std::str::from_utf8(slice).map_err(|e| e.to_string())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "Invalid \\u hex.".to_owned())?;
                        self.pos += 4;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                    _ => return Err("Unsupported JSON escape.".to_owned()),
                }
            } else if b < 0x80 {
                out.push(b as char);
            } else {
                let start = self.pos - 1;
                while self.pos < self.bytes.len() && self.bytes[self.pos] >= 0x80 {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|e| format!("Invalid UTF-8 in JSON string: {e}"))?;
                out.push_str(s);
            }
        }
        Err("Unterminated JSON string.".to_owned())
    }

    fn parse_arr(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1;
        let mut out = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(out));
        }
        loop {
            out.push(self.parse_val(depth)?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(out));
                }
                _ => return Err("Expected ',' or ']' in JSON array.".to_owned()),
            }
        }
    }

    fn parse_obj(&mut self, depth: usize) -> Result<JsonVal, String> {
        self.pos += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let k = self.parse_str()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err("Expected ':' in JSON object.".to_owned());
            }
            self.pos += 1;
            let v = self.parse_val(depth)?;
            map.insert(k, v);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("Expected ',' or '}' in JSON object.".to_owned()),
            }
        }
    }
}
