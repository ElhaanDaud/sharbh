//! Wave 0 conformance tests for `srx-sn` (`specs/sn.md` §8).

use srx_sn::c11::{emit_c11, write_artifacts};
use srx_sn::cas::{
    MAX_CACHE_BYTES, PatchOp, apply_batch_patch, build_sidecar, enforce_cache_cap,
    format_diagnostic_jsonl, write_sidecar,
};
use srx_sn::check_source;
use srx_sn::frontend::{Diagnostic, FixKind, Span, format_module, parse_module};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-sn-{label}-{nanos}"));
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn canonical_formatter_sorts_effects_and_round_trips() -> Result<(), String> {
    let src = "pub fn ping(x: U32) -> U32 ! {Timer, Io} {\nlet y = x\ny\n}\n";
    let ast = parse_module("test.sn", src).map_err(|e| format!("{e:?}"))?;
    let once = format_module(&ast);
    assert!(once.contains("! {Io, Timer}"), "effects not sorted: {once}");
    let ast2 = parse_module("test.sn", &once).map_err(|e| format!("{e:?}"))?;
    let twice = format_module(&ast2);
    assert_eq!(once, twice);
    Ok(())
}

#[test]
fn forbidden_keywords_rejected() {
    for kw in ["async", "await", "unsafe", "macro", "dyn", "yield", "goto", "setjmp"] {
        let src = format!("pub fn bad() -> Unit ! {{}} {{ {kw} }}");
        let res = parse_module("bad.sn", &src);
        assert!(res.is_err(), "expected keyword '{kw}' to be rejected");
    }
}

#[test]
fn effectful_recursion_rejected_sn_ir_02() {
    let mutual = "\
extern fn tick() -> Unit ! {Timer}
pub fn a() -> Unit ! {Timer} {
    b()
}
pub fn b() -> Unit ! {Timer} {
    tick()
    a()
}
";
    let res = check_source("mutual.sn", mutual);
    let Err(errs) = res else {
        panic!("expected mutual effectful recursion error");
    };
    assert!(errs.iter().any(|d| d.code == "SN_IR_02"));
}

#[test]
fn lock_held_across_yielding_call_rejected_sn_ir_03() {
    let src = "\
extern fn io_flush() -> Unit ! {Io}
pub fn bad() -> Unit ! {Io} {
    let my_lock = 1
    io_flush()
}
";
    let Err(errs) = check_source("lock.sn", src) else {
        panic!("expected SN_IR_03 error");
    };
    assert!(errs.iter().any(|d| d.code == "SN_IR_03"));
}

#[test]
fn secret_opacity_enforced_sn_inv_01() {
    let bad = "\
pub fn leak(k: Secret<Bytes>) -> Bool ! {} {
    k.clone()
    k == k
}
";
    let Err(errs) = check_source("sec.sn", bad) else {
        panic!("expected SN_INV_01 errors");
    };
    assert!(errs.iter().filter(|d| d.code == "SN_INV_01").count() >= 2);

    let ok = "\
pub fn verify_tag(a: Secret<Bytes>, b: Secret<Bytes>) -> Bool ! {} {
    ct_eq(a, b)
}
";
    assert!(check_source("sec_ok.sn", ok).is_ok());
}

#[test]
fn crypto_leaf_rejected_by_stage1_c11() -> Result<(), String> {
    let src = "@crypto_leaf\npub fn kem() -> U64 ! {} { 0 }\n";
    let module = check_source("crypto.sn", src).map_err(|e| format!("{e:?}"))?;
    let Err(errs) = emit_c11(&module, "crypto") else {
        panic!("expected C11_NO_CRYPTO error");
    };
    assert!(errs.iter().any(|d| d.code == "C11_NO_CRYPTO"));
    Ok(())
}

#[test]
fn emitted_c11_compiles_with_strict_iso_c11() -> Result<(), String> {
    let src = "\
pub struct Header {
    magic: U32,
    count: U32,
    payload: U64,
}
extern fn wait_tick() -> Unit ! {Timer}
pub fn step(x: U32) -> U32 ! {Timer} {
    wait_tick()
    x
}
";
    let module = check_source("sample.sn", src).map_err(|e| format!("{e:?}"))?;
    let artifacts = emit_c11(&module, "sample").map_err(|e| format!("{e:?}"))?;
    assert!(!artifacts.c_source.contains("setjmp"));
    assert!(!artifacts.c_source.contains("&&label"));
    assert!(artifacts.header_source.contains("#define SRX_ABI_VERSION 1u"));
    assert!(artifacts.header_source.contains("_Static_assert"));

    let dir = temp_dir("c11");
    let out_dir = dir.join("out");
    let abi_dir = dir.join("abi");
    write_artifacts(&artifacts, &out_dir, &abi_dir, "sample")?;

    let c_path = out_dir.join("sample.c");
    let obj_path = out_dir.join("sample.o");
    let cc = if Command::new("clang").arg("--version").output().is_ok() {
        "clang"
    } else {
        "cc"
    };
    let status = Command::new(cc)
        .args([
            "-std=c11",
            "-pedantic-errors",
            "-Werror",
            "-ffp-contract=off",
            "-I",
        ])
        .arg(&abi_dir)
        .args(["-c"])
        .arg(&c_path)
        .args(["-o"])
        .arg(&obj_path)
        .status()
        .map_err(|e| format!("failed spawning {cc}: {e}"))?;
    let _ = fs::remove_dir_all(&dir);
    assert!(status.success(), "{cc} failed strict ISO C11 compile");
    Ok(())
}

#[test]
fn cas_sidecar_stale_rollback_eviction_and_hash_free_jsonl() -> Result<(), String> {
    let dir = temp_dir("cas");
    let src_path = dir.join("m.sn");
    let src = "pub fn one(x: U32) -> U32 ! {} { x }\n";
    fs::write(&src_path, src).map_err(|e| e.to_string())?;
    let module = check_source(&src_path.display().to_string(), src).map_err(|e| format!("{e:?}"))?;
    let sidecar = build_sidecar(&module, 3);
    let cache_dir = dir.join("cache");
    let saved = write_sidecar(&cache_dir, &sidecar, MAX_CACHE_BYTES)?;
    assert!(saved.is_file());

    // Stale lease fails closed.
    let stale_op = PatchOp {
        target_file: src_path.clone(),
        handle: "@fn:0".to_owned(),
        expect_body_hash: "deadbeef".to_owned(),
        expect_sig_hash: sidecar.functions[0].sig_hash.clone(),
        expect_file_hash: sidecar.file_hash.clone(),
        new_content: "changed".to_owned(),
    };
    assert!(matches!(
        apply_batch_patch(&sidecar, &[stale_op]),
        Err(srx_sn::cas::CasError::StaleHandle(_))
    ));

    // K > 4 batch rejected.
    let five: Vec<PatchOp> = (0..5)
        .map(|_| PatchOp {
            target_file: src_path.clone(),
            handle: "@fn:0".to_owned(),
            expect_body_hash: sidecar.functions[0].body_hash.clone(),
            expect_sig_hash: sidecar.functions[0].sig_hash.clone(),
            expect_file_hash: sidecar.file_hash.clone(),
            new_content: "changed".to_owned(),
        })
        .collect();
    assert!(matches!(
        apply_batch_patch(&sidecar, &five),
        Err(srx_sn::cas::CasError::SplitRequired(_))
    ));

    // Eviction enforces cap.
    let evicted = enforce_cache_cap(&cache_dir, 1)?;
    assert_eq!(evicted, 1);

    // JSONL omits raw 64-hex hashes and marks pqc_unsafe non-auto-fixable.
    let d = Diagnostic {
        code: "SN_INV_01".to_owned(),
        file: "m.sn".to_owned(),
        span: Span::single(1, 1),
        fn_name: "one".to_owned(),
        message: "Secret opacity violation.".to_owned(),
        fix_kind: FixKind::PqcUnsafe,
        delta: String::new(),
    };
    let line = format_diagnostic_jsonl(&d, 3, "@fn:0", 12);
    assert!(line.contains("\"auto_fixable\":false"));
    assert!(line.contains("\"requires_human_approval\":true"));
    assert!(!line.contains(&sidecar.file_hash));
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn phase3_probes_check_emit_c11_and_fit_sbc_loc_budget() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let sbc_c = fs::read_to_string(manifest_dir.join("probes/sbc/main.c"))
        .map_err(|e| format!("failed reading sbc probe C: {e}"))?;
    assert!(
        sbc_c.lines().count() <= 300,
        "sbc/main.c exceeds 300 LOC budget: {}",
        sbc_c.lines().count()
    );

    let cc = if Command::new("clang").arg("--version").output().is_ok() {
        "clang"
    } else {
        "cc"
    };

    for probe in ["blood", "sbc", "rp2350"] {
        let sn_path = manifest_dir.join(format!("probes/{probe}/main.sn"));
        let src = fs::read_to_string(&sn_path)
            .map_err(|e| format!("failed reading {}: {e}", sn_path.display()))?;
        let ast1 = parse_module(&sn_path.display().to_string(), &src)
            .map_err(|e| format!("{probe} parse failed: {e:?}"))?;
        let once = format_module(&ast1);
        let ast2 = parse_module(&sn_path.display().to_string(), &once)
            .map_err(|e| format!("{probe} re-parse failed: {e:?}"))?;
        let twice = format_module(&ast2);
        assert_eq!(once, twice, "{probe} formatter is not idempotent");

        let module = check_source(&sn_path.display().to_string(), &src)
            .map_err(|e| format!("{probe} check failed: {e:?}"))?;
        let artifacts = emit_c11(&module, probe)
            .map_err(|e| format!("{probe} emit_c11 failed: {e:?}"))?;
        assert!(!artifacts.c_source.contains("setjmp"));
        assert!(artifacts.header_source.contains("#define SRX_ABI_VERSION 1u"));

        let dir = temp_dir(&format!("probe-{probe}"));
        let out_dir = dir.join("out");
        let abi_dir = dir.join("abi");
        write_artifacts(&artifacts, &out_dir, &abi_dir, probe)?;
        let status = Command::new(cc)
            .args([
                "-std=c11",
                "-pedantic-errors",
                "-Werror",
                "-ffp-contract=off",
                "-I",
            ])
            .arg(&abi_dir)
            .args(["-c"])
            .arg(out_dir.join(format!("{probe}.c")))
            .args(["-o"])
            .arg(out_dir.join(format!("{probe}.o")))
            .status()
            .map_err(|e| format!("failed spawning {cc}: {e}"))?;
        let _ = fs::remove_dir_all(&dir);
        assert!(status.success(), "{cc} failed strict ISO C11 compile for probe '{probe}'");
    }
    Ok(())
}

#[test]
fn phase3_bench_manifest_defines_30_three_arm_tasks() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let yaml = fs::read_to_string(manifest_dir.join("bench/llm/tasks.yaml"))
        .map_err(|e| format!("failed reading tasks.yaml: {e}"))?;
    assert!(yaml.contains("min_runs: 3"));
    assert!(yaml.contains("stdlib_index_max_tokens: 2000"));
    assert!(yaml.contains("turn_prompt_max_tokens: 4000"));
    for arm in ["raw_rust", "constrained_rust", "shulini_minimal"] {
        assert!(yaml.contains(arm), "tasks.yaml missing arm '{arm}'");
    }
    let task_count = yaml
        .lines()
        .filter(|line| line.trim_start().starts_with("- id: \"T-"))
        .count();
    assert!(task_count >= 30, "expected >= 30 tasks, got {task_count}");
    Ok(())
}

#[test]
fn v_sn_03_ten_thousand_loc_check_runs_without_smt() -> Result<(), String> {
    let mut src = String::with_capacity(200_000);
    for i in 0..2_500usize {
        src.push_str(&format!(
            "fn f{i}(x: U32) -> U32 ! {{}} {{\n    let y = x + 1\n    y\n}}\n"
        ));
    }
    assert_eq!(src.lines().count(), 10_000);

    // Warm-up run.
    let warm = check_source("bench10k.sn", &src).map_err(|e| format!("{e:?}"))?;
    assert_eq!(warm.functions.len(), 2_500);

    let start = std::time::Instant::now();
    let module = check_source("bench10k.sn", &src).map_err(|e| format!("{e:?}"))?;
    let elapsed_ms = start.elapsed().as_millis();
    assert_eq!(module.functions.len(), 2_500);

    let budget_ms: u128 = if cfg!(debug_assertions) { 5_000 } else { 100 };
    assert!(
        elapsed_ms <= budget_ms,
        "V-SN-03 10k LOC check took {elapsed_ms} ms (budget {budget_ms} ms)"
    );
    Ok(())
}

#[test]
fn v_sn_04_emitted_c11_passes_ubsan_and_has_zero_setjmp_symbols() -> Result<(), String> {
    let src = "\
extern fn tick() -> Unit ! {Timer}
pub fn step(x: U32) -> U32 ! {Timer} {
    tick()
    x
}
";
    let module = check_source("ubsan.sn", src).map_err(|e| format!("{e:?}"))?;
    let artifacts = emit_c11(&module, "ubsan").map_err(|e| format!("{e:?}"))?;

    let dir = temp_dir("ubsan");
    let out_dir = dir.join("out");
    let abi_dir = dir.join("abi");
    write_artifacts(&artifacts, &out_dir, &abi_dir, "ubsan")?;
    let c_path = out_dir.join("ubsan.c");
    let o_path = out_dir.join("ubsan.o");

    let cc = if Command::new("clang").arg("--version").output().is_ok() {
        "clang"
    } else {
        "cc"
    };
    let status = Command::new(cc)
        .args([
            "-std=c11",
            "-pedantic-errors",
            "-Werror",
            "-ffp-contract=off",
            "-fsanitize=undefined",
            "-I",
        ])
        .arg(&abi_dir)
        .args(["-c"])
        .arg(&c_path)
        .args(["-o"])
        .arg(&o_path)
        .status()
        .map_err(|e| format!("failed spawning {cc}: {e}"))?;
    if !status.success() {
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("{cc} failed UBSan strict ISO C11 compile"));
    }

    let sym_out = Command::new("nm")
        .arg(&o_path)
        .output()
        .or_else(|_| Command::new("llvm-objdump").args(["-t"]).arg(&o_path).output())
        .map_err(|e| format!("failed inspecting object symbols: {e}"))?;
    let _ = fs::remove_dir_all(&dir);
    if !sym_out.status.success() {
        return Err("symbol inspector failed on ubsan.o".to_owned());
    }
    let text = String::from_utf8_lossy(&sym_out.stdout);
    for forbidden in ["setjmp", "longjmp", "_setjmp", "_longjmp"] {
        let hit = text
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|tok| tok == forbidden);
        assert!(!hit, "forbidden symbol '{forbidden}' found in ubsan.o");
    }
    Ok(())
}
