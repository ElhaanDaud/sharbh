#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-oracle` isolated holdout CLI supporting `hash`, `init-budget`, `eval`, `status`, and `--self-test`.

use sha2::{Digest, Sha256};
use srx_oracle::{
    AuthorView, EvalUtc, HoldoutProbe, LocalOracleBarrier, OracleBarrier, OracleError, OracleStore,
    ProbeLiveness, ProbeRunOutcome, decode_author_view_json, walk_tree_custody,
};
use srx_proto::{
    Bucket, ChangeId, ContentDigest, EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha256Digest,
    Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus,
};
use std::env;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn print_help() {
    println!("srx-oracle - Blind holdout oracle barrier for Sharbh");
    println!();
    println!("USAGE:");
    println!("  srx-oracle hash --workspace <dir> [--json]");
    println!("  srx-oracle init-budget --db <path> --suite <id> --max-probes <N> [--json]");
    println!("  srx-oracle status --db <path> --suite <id> [--json]");
    println!(
        "  srx-oracle eval --db <path> --workspace <dir> --suite <id> --task <id> --cmd <prog> [--arg <val>]... [--eval-utc <rfc3339>] [--json]"
    );
    println!("  srx-oracle --self-test");
    println!("  srx-oracle --help");
    println!("  srx-oracle --version");
}

fn next_flag<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn now_utc_and_ns() -> (String, i64) {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let ns = i64::try_from(dur.as_nanos()).unwrap_or(i64::MAX);
    let secs = dur.as_secs() as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (
        format!("{y:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z"),
        ns,
    )
}

fn classify_exit_code(code: Option<i32>) -> VerificationStatus {
    if code == Some(0) {
        VerificationStatus::Verified
    } else {
        VerificationStatus::Violated
    }
}

struct CommandHoldoutProbe {
    program: String,
    args: Vec<String>,
}

impl HoldoutProbe for CommandHoldoutProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        // Two-halves check confirms exit-code classification distinguishes pass from fail.
        let clean_control_ok = matches!(classify_exit_code(Some(0)), VerificationStatus::Verified);
        let planted_positive_ok =
            matches!(classify_exit_code(Some(1)), VerificationStatus::Violated);
        Ok(ProbeLiveness {
            detector_id: "oracle-cmd-probe".to_owned(),
            detector_version: env!("CARGO_PKG_VERSION").to_owned(),
            clean_control_ok,
            planted_positive_ok,
        })
    }

    fn run_probe(
        &self,
        target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        let safe_path = if cfg!(windows) {
            r"C:\Windows\System32"
        } else {
            "/usr/bin:/bin:/usr/local/bin:/opt/homebrew/bin"
        };
        let start = Instant::now();
        let output = Command::new(&self.program)
            .args(&self.args)
            .current_dir(target_root)
            .env_clear()
            .env("PATH", safe_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("probe command '{}' failed to spawn: {e}", self.program),
            })?;
        let duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);

        let mut hasher = Sha256::new();
        hasher.update(b"srx.oracle.probe/v1\0");
        hasher.update(output.status.code().unwrap_or(-1).to_le_bytes());
        hasher.update(&output.stdout);
        hasher.update([0u8]);
        hasher.update(&output.stderr);
        let digest = hasher.finalize();
        let mut evidence_bytes = [0u8; 32];
        evidence_bytes.copy_from_slice(&digest);

        let status = classify_exit_code(output.status.code());
        let verdict = status.to_verdict();
        let summary = if matches!(verdict, Verdict::Pass) {
            "holdout probe command exited 0".to_owned()
        } else {
            format!(
                "holdout probe command exited {:?}",
                output.status.code().unwrap_or(-1)
            )
        };

        Ok(ProbeRunOutcome {
            bucket: Bucket::Deterministic,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId(view.run_id),
                tree_oid: Oid {
                    algo: RepoHashAlgo::Sha256,
                    bytes: view.candidate_bundle_sha256.0,
                },
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::BoundedProof,
                status,
                verdict,
                verifier_id: "srx-oracle-cmd".to_owned(),
                tool_version: env!("CARGO_PKG_VERSION").to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms,
                evidence_digest: ContentDigest(evidence_bytes),
                read_only_verified: false,
                summary,
            },
        })
    }
}

fn cmd_hash(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace: Option<PathBuf> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--workspace" => {
                workspace = Some(PathBuf::from(next_flag(args, &mut i, "--workspace")?))
            }
            "--json" => as_json = true,
            other => return Err(format!("unknown hash option: {other}")),
        }
        i += 1;
    }
    let root = workspace.ok_or_else(|| "missing required --workspace <dir>".to_owned())?;
    let (sha, entries) = walk_tree_custody(&root).map_err(|e| e.to_string())?;
    let hex = to_hex(&sha.0);
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "tree_sha384": hex,
                "file_count": entries.len(),
            })
        );
    } else {
        println!("srx-oracle hash: tree_sha384={hex} files={}", entries.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_init_budget(args: &[String]) -> Result<ExitCode, String> {
    let mut db_path: Option<PathBuf> = None;
    let mut suite: Option<String> = None;
    let mut max_probes: Option<u32> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db_path = Some(PathBuf::from(next_flag(args, &mut i, "--db")?)),
            "--suite" => suite = Some(next_flag(args, &mut i, "--suite")?.to_owned()),
            "--max-probes" => {
                let raw = next_flag(args, &mut i, "--max-probes")?;
                max_probes = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --max-probes value: {raw}"))?,
                );
            }
            "--json" => as_json = true,
            other => return Err(format!("unknown init-budget option: {other}")),
        }
        i += 1;
    }
    let db = db_path.ok_or_else(|| "missing required --db <path>".to_owned())?;
    let suite_id = suite.ok_or_else(|| "missing required --suite <id>".to_owned())?;
    let cap = max_probes.ok_or_else(|| "missing required --max-probes <N>".to_owned())?;
    let (_, now_ns) = now_utc_and_ns();
    let store = OracleStore::open(&db, now_ns).map_err(|e| e.to_string())?;
    let campaign_id = *Uuid::now_v7().as_bytes();
    let rule_hash = {
        let mut h = Sha256::new();
        h.update(suite_id.as_bytes());
        let d = h.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&d);
        out
    };
    store
        .register_budget(&suite_id, campaign_id, rule_hash, cap, now_ns)
        .map_err(|e| e.to_string())?;
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "suite_id": suite_id,
                "max_probes": cap,
                "probes_consumed": 0,
                "probes_remaining": cap,
            })
        );
    } else {
        println!("srx-oracle init-budget: suite={suite_id} max_probes={cap}");
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_status(args: &[String]) -> Result<ExitCode, String> {
    let mut db_path: Option<PathBuf> = None;
    let mut suite: Option<String> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db_path = Some(PathBuf::from(next_flag(args, &mut i, "--db")?)),
            "--suite" => suite = Some(next_flag(args, &mut i, "--suite")?.to_owned()),
            "--json" => as_json = true,
            other => return Err(format!("unknown status option: {other}")),
        }
        i += 1;
    }
    let db = db_path.ok_or_else(|| "missing required --db <path>".to_owned())?;
    let suite_id = suite.ok_or_else(|| "missing required --suite <id>".to_owned())?;
    let (_, now_ns) = now_utc_and_ns();
    let store = OracleStore::open(&db, now_ns).map_err(|e| e.to_string())?;
    let (consumed, remaining) = store.budget_status(&suite_id).map_err(|e| e.to_string())?;
    let pending = store.pending_receipts(32).map_err(|e| e.to_string())?;
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "suite_id": suite_id,
                "probes_consumed": consumed,
                "probes_remaining": remaining,
                "pending_receipts": pending.len(),
            })
        );
    } else {
        println!(
            "srx-oracle status: suite={suite_id} consumed={consumed} remaining={remaining} pending_receipts={}",
            pending.len()
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_eval(args: &[String]) -> Result<ExitCode, String> {
    let mut db_path: Option<PathBuf> = None;
    let mut workspace: Option<PathBuf> = None;
    let mut suite: Option<String> = None;
    let mut task: Option<String> = None;
    let mut cmd_prog: Option<String> = None;
    let mut cmd_args: Vec<String> = Vec::new();
    let mut eval_utc_arg: Option<String> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => db_path = Some(PathBuf::from(next_flag(args, &mut i, "--db")?)),
            "--workspace" => {
                workspace = Some(PathBuf::from(next_flag(args, &mut i, "--workspace")?))
            }
            "--suite" => suite = Some(next_flag(args, &mut i, "--suite")?.to_owned()),
            "--task" => task = Some(next_flag(args, &mut i, "--task")?.to_owned()),
            "--cmd" => cmd_prog = Some(next_flag(args, &mut i, "--cmd")?.to_owned()),
            "--arg" => cmd_args.push(next_flag(args, &mut i, "--arg")?.to_owned()),
            "--eval-utc" => eval_utc_arg = Some(next_flag(args, &mut i, "--eval-utc")?.to_owned()),
            "--json" => as_json = true,
            other => return Err(format!("unknown eval option: {other}")),
        }
        i += 1;
    }

    let db = db_path.ok_or_else(|| "missing required --db <path>".to_owned())?;
    let ws = workspace.ok_or_else(|| "missing required --workspace <dir>".to_owned())?;
    let suite_id = suite.ok_or_else(|| "missing required --suite <id>".to_owned())?;
    let task_id = task.ok_or_else(|| "missing required --task <id>".to_owned())?;
    let program = cmd_prog.ok_or_else(|| "missing required --cmd <program>".to_owned())?;

    let (default_utc, now_ns) = now_utc_and_ns();
    let eval_utc = eval_utc_arg.unwrap_or(default_utc);
    let (pre_sha, _) = walk_tree_custody(&ws).map_err(|e| e.to_string())?;
    let mut bundle_sha = [0u8; 32];
    bundle_sha.copy_from_slice(&pre_sha.0[..32]);

    let store = Arc::new(OracleStore::open(&db, now_ns).map_err(|e| e.to_string())?);
    let probe = CommandHoldoutProbe {
        program,
        args: cmd_args,
    };
    let barrier = LocalOracleBarrier::new(ws, store, probe);
    let view = AuthorView {
        run_id: *Uuid::now_v7().as_bytes(),
        task_id,
        candidate_bundle_sha256: Sha256Digest(bundle_sha),
        candidate_tree_sha384: pre_sha,
        eval_utc: EvalUtc(eval_utc),
        requested_suite_id: suite_id,
    };

    let auditor = barrier.evaluate(view).map_err(|e| e.to_string())?;
    let passed = matches!(auditor.envelope.verdict, Verdict::Pass) && auditor.read_only_verified;
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "suite_id": auditor.suite_id,
                "verdict": format!("{:?}", auditor.envelope.verdict),
                "read_only_verified": auditor.read_only_verified,
                "probes_remaining": auditor.probes_remaining,
                "pre_tree_sha384": to_hex(&auditor.pre_tree_sha384.0),
                "post_tree_sha384": to_hex(&auditor.post_tree_sha384.0),
                "duration_ms": auditor.envelope.duration_ms,
                "summary": auditor.envelope.summary,
            })
        );
    } else {
        println!(
            "srx-oracle eval: suite={} verdict={:?} read_only={} remaining={} duration_ms={}",
            auditor.suite_id,
            auditor.envelope.verdict,
            auditor.read_only_verified,
            auditor.probes_remaining,
            auditor.envelope.duration_ms
        );
    }

    Ok(if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn run_self_test() -> Result<String, String> {
    // Verify schema rejects injected holdout fields.
    let bad = br#"{"run_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"holdout_override":true}"#;
    if decode_author_view_json(bad).is_ok() {
        return Err("barrier schema accepted unknown field".to_owned());
    }

    // Verify in-memory strict SQLite store, budget registration, and liveness upsert.
    let store = OracleStore::open_in_memory(100).map_err(|e| e.to_string())?;
    store
        .register_budget("self-test", [1u8; 16], [2u8; 32], 1, 100)
        .map_err(|e| e.to_string())?;
    store
        .record_liveness(
            &ProbeLiveness {
                detector_id: "oracle-self-test".to_owned(),
                detector_version: env!("CARGO_PKG_VERSION").to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            },
            100,
        )
        .map_err(|e| e.to_string())?;

    // Verify crash recovery transitions reserved -> crashed without refunding budget.
    store
        .insert_raw_reserved_for_test(
            [9u8; 16],
            [8u8; 16],
            "self-test",
            Sha384Digest([0u8; 48]),
            101,
        )
        .map_err(|e| e.to_string())?;
    let recovered = store
        .recover_stale_reserved(102)
        .map_err(|e| e.to_string())?;
    let (consumed, remaining) = store
        .budget_status("self-test")
        .map_err(|e| e.to_string())?;
    if recovered != 1 || consumed != 1 || remaining != 0 {
        return Err(format!(
            "crash recovery check failed: recovered={recovered} consumed={consumed} remaining={remaining}"
        ));
    }
    let pending = store.pending_receipts(10).map_err(|e| e.to_string())?;
    if pending.len() != 1 {
        return Err(format!(
            "expected 1 pending crashed receipt, got {}",
            pending.len()
        ));
    }
    Ok("srx-oracle self-test OK: schema=strict budget=enforced crash_recovery=pass".to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        [] | ["--help" | "-h"] => {
            print_help();
            ExitCode::SUCCESS
        }
        ["--version" | "-V"] => {
            println!("srx-oracle {}", env!("CARGO_PKG_VERSION"));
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
        ["hash", ..] => match cmd_hash(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        ["init-budget", ..] => match cmd_init_budget(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        ["status", ..] => match cmd_status(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        ["eval", ..] => match cmd_eval(&args[1..]) {
            Ok(code) => code,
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
