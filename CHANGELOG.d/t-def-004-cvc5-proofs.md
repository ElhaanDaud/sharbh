# Changelog Fragment: `t-def-004-cvc5-proofs`

Author: Sarvex ☠ Jatasra
Version: 0.0.1
Status: Draft
Standard: ASD-STE100 Issue 9

## Summary

* Exposed `CEDAR_SCHEMA_SRC`, `CEDAR_BASELINE_POLICIES_SRC`, `ParsedCedarPolicyMeta`, and `inspect_cedar_policies` in `crates/srx-policy/src/engine.rs` and `crates/srx-policy/src/lib.rs`.
* Added `crates/srx-verify/src/cedar_smt.rs` with deterministic `QF_LIA` SMT-LIB2 emission (`21` baseline `forbid` checks plus `1` global non-weakening check), `23` live `CedarPolicyEngine` witnesses, and a `Q4` SHA-256-pinned external `cvc5` `Interop` runner.
* Failed closed to `UnknownReason::AvailabilityHold` (`Disposition::Hold`) when `cvc5` is absent, mismatched, symlinked, world-writable, truncated, inconclusive, or timed out.
* Failed closed to `Violated` (`Disposition::Block`) for invalid `Cedar` syntax or missing baseline invariants, and to `CounterexampleFound` (`Disposition::Block`) on `sat`.
* Re-exported `cedar_smt` items from `crates/srx-verify/src/lib.rs`, added `srx-verify cedar-proof` CLI and `cedar_smt=pass` self-test checks in `crates/srx-verify/src/main.rs`.
* Added unit, process-runner, and CLI integration tests in `crates/srx-verify/tests/cedar_smt.rs`.
* Closed `DEF-004` in `DEFERRED.md` (`open=1 closed=5 total=6`).
