<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ad3a-70be-9a6b-acb97f4ccc89"
key = "t-crate-srx-verify-index"
kind = "task"
title = "Implement srx-index, srx-verify, and srx-oracle GA lanes"
status = "done"
priority = "p1"
epic = "e-cp0f-verify"
depends_on = ["t-crate-srx-agent", "t-crate-srx-vcs"]
labels = ["checkpoint-0f", "verify", "index"]

[ext]
checkpoint = "0F"
crates = ["srx-index", "srx-index-sys", "srx-onnx", "srx-verify", "srx-oracle"]
freeze = ["FF-017", "FF-040"]
milestone = "v0.1.0"
spec = "specs/verify.md"
```

# Implement srx-index, srx-verify, and srx-oracle GA lanes

## Scope

Close remaining GA hardening gaps across `srx-index` and `srx-verify`, and verify `srx-index-sys`, `srx-onnx`, and `srx-oracle` isolation and self-tests.

* Enforce `.gitignore` rules, mandatory credential/build path exclusions, overlay caps, and `LinearSecretMatcher` filtering in `srx-index`.
* Enforce UTF-8 SQL and Lean 4 scanners, bounded `SqliteVerifyCache` with LRU eviction, `base_report` custody checks, `assert_ne!` tautology and widened-timeout detection, and DSSE JSON size/secret caps in `srx-verify`.
* Keep `srx-verify` isolated from `srx-oracle` (`V-INV-08`), and keep `srx-index`, `srx-verify`, and `srx-oracle` out of `srxd`.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Verification

* Passed `cargo test -p srx-index-sys -p srx-onnx -p srx-index -p srx-oracle -p srx-verify`.
* Passed `cargo clippy -p srx-index-sys -p srx-onnx -p srx-index -p srx-oracle -p srx-verify --all-targets -- -D warnings`.
* Passed `cargo build -p srx-index -p srx-verify -p srx-relay -p srxd --no-default-features` and `cargo test -p srxd --test worker_ipc`.
* Passed `srx-index smoke`, `srx-verify --self-test`, and `srx-oracle --self-test`.
