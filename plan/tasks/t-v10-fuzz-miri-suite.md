<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-3001-7000-8000-000000001011"
key = "t-v10-fuzz-miri-suite"
kind = "task"
title = "Add fuzz harnesses for frame_codec, osc_parser, policy_eval, cas_ref and Miri checks"
status = "todo"
priority = "p1"
epic = "e-v10-ga-graduation"
depends_on = ["t-cp0a-foundation", "t-crate-srx-verify-index"]
labels = ["v1.0.0", "fuzz", "miri"]

[ext]
checkpoint = "10A"
crates = ["srx-proto", "srx-policy", "srx-store"]
milestone = "v1.0.0"
spec = "specs/verify.md"
```

# Add fuzz harnesses for frame_codec, osc_parser, policy_eval, cas_ref and Miri checks

## Scope

Add deterministic fuzz targets and `Miri` verification for the `v1.0.0` graduation gate.

* Define fuzz harnesses and seed corpora for `frame_codec`, `osc_parser`, `policy_eval`, and `cas_ref` (`10M`-run target).
* Verify `cargo +nightly miri test` coverage across pure-logic and mocked-FFI test suites.

## Acceptance Criteria

* Keep all fuzz targets offline-safe with bounded input lengths and zero panics on malformed bytes.
* Document exact `cargo fuzz run` and `cargo +nightly miri test` CI invocations.

## Extensive Verification Plan

* Run deterministic corpus replay tests in standard `cargo test`.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
