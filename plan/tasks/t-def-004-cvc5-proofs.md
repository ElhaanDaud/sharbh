<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4b8d-7761-9571-c795ed691271"
key = "t-def-004-cvc5-proofs"
kind = "task"
title = "Close DEF-004 with optional cvc5 Cedar formal policy proofs"
status = "done"
priority = "p1"
epic = "e-def-gates"
depends_on = ["t-crate-srx-verify-index"]
labels = ["deferred", "verify", "policy"]

[ext]
checkpoint = "0F"
crates = ["srx-verify", "srx-policy"]
freeze = ["FF-040"]
milestone = "v0.1.0"
spec = "specs/verify.md"
```

# Close DEF-004 with optional cvc5 Cedar formal policy proofs

## Scope

Close `DEF-004` in `DEFERRED.md`. Add optional `cvc5` `Interop` formal proofs for `Cedar` policy invariants.

* Add an optional `cvc5` solver runner behind explicit `Interop` execution.
* Emit deterministic SMT-LIB2 proofs for `Cedar` Invariants 1–9 equivalence checks.
* Pin the optional `cvc5` binary with `Q4` SHA-256 manifest checks.
* Return fail-closed `AvailabilityHold` when `cvc5` is absent.
* Update row `DEF-004` in `DEFERRED.md` with its live test paths.

## Acceptance Criteria

* Zero mandatory runtime dependency on `cvc5`; Track A stays pure Rust.
* Deterministic SMT-LIB2 inputs yield reproducible proof verdicts.
* Missing, tampered, or timed-out `cvc5` binaries fail closed to `AvailabilityHold`.

## Verification

* Passed `cargo test -p srx-policy -p srx-verify` (including `cedar_smt` 6/6 tests).
* Passed `cargo clippy -p srx-policy -p srx-verify --all-targets -- -D warnings`.
* Passed `cargo run -p srx-verify -- --self-test` (`formal=pass cedar_smt=pass`).
* Verified zero new external crates and zero `srx-oracle` edge via `cargo tree --no-default-features --depth 1`.
* Passed `cargo xtask docs deferred-check` with `open=1 closed=5 total=6`.
