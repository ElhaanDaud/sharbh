#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `DEF-004`: deterministic SMT-LIB2 `Cedar` proofs,
//! live `CedarPolicyEngine` witnesses, and `Q4`-pinned `cvc5` `Interop` execution.

#[cfg(unix)]
use sha2::{Digest, Sha256};
use srx_policy::{CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine};
#[cfg(unix)]
use srx_proto::{AssuranceRank, EvidenceTier};
use srx_proto::{
    ChangeId, Disposition, Oid, RepoHashAlgo, Sha384Digest, UnknownReason, VerificationStatus,
};
use srx_verify::{
    BASELINE_FORBID_INVARIANT_IDS, CedarSmtError, Cvc5BinaryPin, Cvc5RunnerConfig,
    emit_cedar_invariants_smt2, run_cedar_invariant_witness_checks, run_cvc5_formal_proof,
    verify_cvc5_binary_pin,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(unix)]
fn hex_32(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut out = String::with_capacity(64);
    for b in d {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "srx-cedar-smt-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(unix)]
fn write_exec_stub(
    dir: &std::path::Path,
    name: &str,
    body: &str,
    mode: u32,
) -> Result<(PathBuf, String), Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    let bytes = body.as_bytes();
    std::fs::write(&path, bytes)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
    Ok((path, hex_32(bytes)))
}

fn sample_oid() -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [0x11; 32],
    }
}

#[test]
fn smt2_emission_is_deterministic_and_covers_all_baseline_invariants()
-> Result<(), Box<dyn std::error::Error>> {
    let a = emit_cedar_invariants_smt2(CEDAR_BASELINE_POLICIES_SRC)?;
    let b = emit_cedar_invariants_smt2(CEDAR_BASELINE_POLICIES_SRC)?;
    assert_eq!(a.script, b.script);
    assert_eq!(a.smt2_sha256, b.smt2_sha256);
    assert_eq!(a.policy_sha256, b.policy_sha256);
    assert!(a.missing_invariants.is_empty());
    assert_eq!(
        a.obligation_ids.len(),
        BASELINE_FORBID_INVARIANT_IDS.len() + 1
    );
    assert!(a.script.contains("(set-logic QF_LIA)"));
    assert!(a.script.contains("(define-fun baseline_forbids () Bool"));
    assert!(a.script.contains("(define-fun candidate_forbids () Bool"));
    Ok(())
}

#[test]
fn weakened_or_invalid_policy_fails_closed_with_block() -> Result<(), Box<dyn std::error::Error>> {
    let weakened = CEDAR_BASELINE_POLICIES_SRC.replace(
        "@id(\"inv-1-force-push-non-human\")",
        "@id(\"removed-inv-1\")",
    );
    let art = emit_cedar_invariants_smt2(&weakened)?;
    assert!(
        art.missing_invariants
            .iter()
            .any(|id| id == "inv-1-force-push-non-human")
    );
    let cand_line = art
        .script
        .lines()
        .find(|l| l.starts_with("(define-fun candidate_forbids"))
        .ok_or("missing candidate_forbids")?;
    assert!(!cand_line.contains("inv_1_force_push_non_human"));

    let outcome = run_cvc5_formal_proof(
        &Cvc5RunnerConfig::default(),
        &weakened,
        ChangeId([1u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        10,
    )?;
    assert_eq!(outcome.report.envelope.status, VerificationStatus::Violated);
    assert_eq!(outcome.report.disposition, Disposition::Block);
    assert!(
        outcome
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "CEDAR-INVARIANT-MISSING")
    );

    let invalid = run_cvc5_formal_proof(
        &Cvc5RunnerConfig::default(),
        "forbid ( broken syntax",
        ChangeId([2u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        11,
    )?;
    assert_eq!(invalid.report.envelope.status, VerificationStatus::Violated);
    assert_eq!(invalid.report.disposition, Disposition::Block);
    assert!(
        invalid
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "CEDAR-SCHEMA-INVALID")
    );
    Ok(())
}

#[test]
fn live_cedar_engine_witnesses_cover_invariants_1_to_10() -> Result<(), Box<dyn std::error::Error>>
{
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let passed = run_cedar_invariant_witness_checks(&engine)?;
    assert_eq!(passed, BASELINE_FORBID_INVARIANT_IDS.len() + 2);
    Ok(())
}

#[test]
fn q4_pin_missing_mismatch_symlink_and_invalid_hex_hold() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("pin-guards")?;

    // Missing binary.
    let missing = Cvc5BinaryPin {
        binary_path: dir.join("does-not-exist"),
        expected_sha256_hex: "a".repeat(64),
    };
    assert!(matches!(
        verify_cvc5_binary_pin(&missing),
        Err(CedarSmtError::BinaryMissing(_))
    ));
    let hold_missing = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(missing),
            ..Cvc5RunnerConfig::default()
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([3u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        12,
    )?;
    assert_eq!(
        hold_missing.report.envelope.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::AvailabilityHold
        }
    );
    assert_eq!(hold_missing.report.disposition, Disposition::Hold);

    // Invalid hex (uppercase and wrong length).
    for bad_hex in ["A".repeat(64), "deadbeef".to_owned()] {
        let pin = Cvc5BinaryPin {
            binary_path: dir.join("x"),
            expected_sha256_hex: bad_hex,
        };
        assert!(matches!(
            verify_cvc5_binary_pin(&pin),
            Err(CedarSmtError::InvalidConfig(_))
        ));
    }

    // Mismatched hash on real file.
    let real = dir.join("fake-cvc5");
    std::fs::write(&real, b"not-cvc5")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o700))?;
    }
    let bad_pin = Cvc5BinaryPin {
        binary_path: real.clone(),
        expected_sha256_hex: "0".repeat(64),
    };
    assert!(matches!(
        verify_cvc5_binary_pin(&bad_pin),
        Err(CedarSmtError::PinMismatch { .. })
    ));

    // Symlink binary rejected.
    #[cfg(unix)]
    {
        let link = dir.join("link-cvc5");
        std::os::unix::fs::symlink(&real, &link)?;
        let link_pin = Cvc5BinaryPin {
            binary_path: link,
            expected_sha256_hex: hex_32(b"not-cvc5"),
        };
        assert!(matches!(
            verify_cvc5_binary_pin(&link_pin),
            Err(CedarSmtError::UnsafeBinaryPath(_))
        ));
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn pinned_cvc5_process_runner_handles_unsat_sat_truncated_unknown_timeout_and_mode()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("runner")?;
    let total = BASELINE_FORBID_INVARIANT_IDS.len() + 1;

    // 1. All unsat -> Verified / ShipEligible / FormalProof.
    let mut unsat_body = String::from("#!/bin/sh\ncat >/dev/null\n");
    for _ in 0..total {
        unsat_body.push_str("echo unsat\n");
    }
    let (unsat_bin, unsat_sha) = write_exec_stub(&dir, "cvc5-unsat", &unsat_body, 0o700)?;
    let ok = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: unsat_bin,
                expected_sha256_hex: unsat_sha,
            }),
            timeout_ms: 2_000,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([4u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        20,
    )?;
    assert_eq!(ok.report.envelope.status, VerificationStatus::Verified);
    assert_eq!(ok.report.disposition, Disposition::ShipEligible);
    assert_eq!(ok.report.envelope.tier, EvidenceTier::FormalProof);
    assert_eq!(ok.report.assurance_rank, AssuranceRank::DeterministicProof);
    assert!(ok.solver_used);
    assert_eq!(ok.obligations_unsat, total);

    // 2. Counterexample (sat) -> CounterexampleFound / Block.
    let (sat_bin, sat_sha) = write_exec_stub(
        &dir,
        "cvc5-sat",
        "#!/bin/sh\ncat >/dev/null\necho unsat\necho sat\n",
        0o700,
    )?;
    let sat = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: sat_bin,
                expected_sha256_hex: sat_sha,
            }),
            timeout_ms: 2_000,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([5u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        21,
    )?;
    assert_eq!(
        sat.report.envelope.status,
        VerificationStatus::CounterexampleFound
    );
    assert_eq!(sat.report.disposition, Disposition::Block);

    // 3. Truncated output (1 unsat line) -> AvailabilityHold / Hold.
    let (trunc_bin, trunc_sha) = write_exec_stub(
        &dir,
        "cvc5-trunc",
        "#!/bin/sh\ncat >/dev/null\necho unsat\n",
        0o700,
    )?;
    let trunc = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: trunc_bin,
                expected_sha256_hex: trunc_sha,
            }),
            timeout_ms: 2_000,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([6u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        22,
    )?;
    assert_eq!(trunc.report.disposition, Disposition::Hold);

    // 4. Unknown output -> AvailabilityHold / Hold.
    let (unk_bin, unk_sha) = write_exec_stub(
        &dir,
        "cvc5-unk",
        "#!/bin/sh\ncat >/dev/null\necho unknown\n",
        0o700,
    )?;
    let unk = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: unk_bin,
                expected_sha256_hex: unk_sha,
            }),
            timeout_ms: 2_000,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([7u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        23,
    )?;
    assert_eq!(unk.report.disposition, Disposition::Hold);

    // 5. Timeout -> AvailabilityHold / Hold with CVC5-TIMEOUT.
    let (slow_bin, slow_sha) = write_exec_stub(&dir, "cvc5-slow", "#!/bin/sh\nsleep 2\n", 0o700)?;
    let slow = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: slow_bin,
                expected_sha256_hex: slow_sha,
            }),
            timeout_ms: 150,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([8u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        24,
    )?;
    assert_eq!(slow.report.disposition, Disposition::Hold);
    assert!(
        slow.report
            .findings
            .iter()
            .any(|f| f.rule_id == "CVC5-TIMEOUT")
    );

    // 6. World-writable binary (0o777) -> UnsafeBinaryPath -> AvailabilityHold / Hold.
    let (ww_bin, ww_sha) = write_exec_stub(&dir, "cvc5-ww", "#!/bin/sh\necho unsat\n", 0o777)?;
    assert!(matches!(
        verify_cvc5_binary_pin(&Cvc5BinaryPin {
            binary_path: ww_bin,
            expected_sha256_hex: ww_sha,
        }),
        Err(CedarSmtError::UnsafeBinaryPath(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn cli_cedar_proof_subcommand_and_self_test() -> Result<(), Box<dyn std::error::Error>> {
    let self_out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
        .arg("--self-test")
        .output()?;
    assert!(self_out.status.success());
    let self_stdout = String::from_utf8_lossy(&self_out.stdout);
    assert!(self_stdout.contains("cedar_smt=pass"));

    let hold_out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
        .args(["cedar-proof", "--json"])
        .output()?;
    assert!(!hold_out.status.success());
    let hold_val: serde_json::Value = serde_json::from_slice(&hold_out.stdout)?;
    assert_eq!(
        hold_val["report"]["disposition"],
        serde_json::to_value(Disposition::Hold)?
    );
    assert_eq!(
        hold_val["report"]["envelope"]["status"]["Unknown"]["reason"],
        serde_json::to_value(UnknownReason::AvailabilityHold)?
    );
    assert_eq!(hold_val["solver_used"], serde_json::Value::Bool(false));

    #[cfg(unix)]
    {
        let dir = temp_dir("cli")?;
        let total = BASELINE_FORBID_INVARIANT_IDS.len() + 1;
        let mut body = String::from("#!/bin/sh\ncat >/dev/null\n");
        for _ in 0..total {
            body.push_str("echo unsat\n");
        }
        let (stub, sha) = write_exec_stub(&dir, "cvc5-cli", &body, 0o700)?;
        let ok_out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
            .args(["cedar-proof", "--cvc5"])
            .arg(&stub)
            .args(["--cvc5-sha256", &sha, "--json"])
            .output()?;
        assert!(
            ok_out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&ok_out.stderr)
        );
        let ok_val: serde_json::Value = serde_json::from_slice(&ok_out.stdout)?;
        assert_eq!(
            ok_val["report"]["disposition"],
            serde_json::to_value(Disposition::ShipEligible)?
        );
        assert_eq!(ok_val["solver_used"], serde_json::Value::Bool(true));
        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn cvc5_runner_enforces_exec_bit_arg_cap_and_clean_env() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("hardening")?;

    // 1. Non-executable binary (0o600) rejected.
    let (noexec_bin, noexec_sha) =
        write_exec_stub(&dir, "cvc5-noexec", "#!/bin/sh\necho unsat\n", 0o600)?;
    assert!(matches!(
        verify_cvc5_binary_pin(&Cvc5BinaryPin {
            binary_path: noexec_bin,
            expected_sha256_hex: noexec_sha,
        }),
        Err(CedarSmtError::UnsafeBinaryPath(_))
    ));

    // 2. Oversized extra_args entry (> 256 bytes) rejected.
    let oversized_arg = "a".repeat(257);
    assert!(
        run_cvc5_formal_proof(
            &Cvc5RunnerConfig {
                pin: None,
                timeout_ms: 1_000,
                extra_args: vec![oversized_arg],
            },
            CEDAR_BASELINE_POLICIES_SRC,
            ChangeId([9u8; 16]),
            sample_oid(),
            Sha384Digest([0u8; 48]),
            "2026-12-21T00:00:00Z",
            25,
        )
        .is_err()
    );

    // 3. Pinned child runs with cleared environment (HOME and LD_PRELOAD absent).
    let total = BASELINE_FORBID_INVARIANT_IDS.len() + 1;
    let mut body = String::from(
        "#!/bin/sh\ncat >/dev/null\nif [ -n \"${HOME:-}\" ] || [ -n \"${LD_PRELOAD:-}\" ]; then exit 42; fi\n",
    );
    for _ in 0..total {
        body.push_str("echo unsat\n");
    }
    let (env_bin, env_sha) = write_exec_stub(&dir, "cvc5-cleanenv", &body, 0o700)?;
    let out = run_cvc5_formal_proof(
        &Cvc5RunnerConfig {
            pin: Some(Cvc5BinaryPin {
                binary_path: env_bin,
                expected_sha256_hex: env_sha,
            }),
            timeout_ms: 2_000,
            extra_args: Vec::new(),
        },
        CEDAR_BASELINE_POLICIES_SRC,
        ChangeId([10u8; 16]),
        sample_oid(),
        Sha384Digest([0u8; 48]),
        "2026-12-21T00:00:00Z",
        26,
    )?;
    assert_eq!(out.report.disposition, Disposition::ShipEligible);
    assert!(out.solver_used);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn weakening_plugin_inv_11a_or_11b_fails_closed() -> Result<(), Box<dyn std::error::Error>> {
    let baseline = emit_cedar_invariants_smt2(CEDAR_BASELINE_POLICIES_SRC)?;
    for sym in [
        "inv_11a_plugin_revoked_or_quarantined_forbid",
        "inv_11b_plugin_approve_human_only",
        "inv_11c_plugin_voice_approve_forbid",
        "inv_11d_plugin_stale_crl_privileged_forbid",
    ] {
        assert!(
            baseline.script.contains(sym),
            "missing SMT-LIB2 definition for {sym}"
        );
    }
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let witness_count = run_cedar_invariant_witness_checks(&engine)?;
    assert_eq!(witness_count, BASELINE_FORBID_INVARIANT_IDS.len() + 2);

    let weakened = CEDAR_BASELINE_POLICIES_SRC.replace(
        "@id(\"inv-11b-plugin-approve-human-only\")",
        "@id(\"removed-inv-11b\")",
    );
    let art = emit_cedar_invariants_smt2(&weakened)?;
    assert!(
        art.missing_invariants
            .iter()
            .any(|id| id == "inv-11b-plugin-approve-human-only")
    );
    Ok(())
}
