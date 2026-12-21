# Fuzz and Miri Harnesses (`t-v10-fuzz-miri-suite`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Summary

* Added excluded `fuzz/` `cargo-fuzz` package with `frame_codec`, `osc_parser`, `policy_eval`, and `cas_ref` targets for the `10M`-run GA gate.
* Added deterministic seed-corpus replay tests in `crates/srx-proto/tests/fuzz_wire.rs`.
* Added deterministic corpus and `proptest` suites in `crates/srx-policy/tests/fuzz_policy.rs` and `crates/srx-store/tests/fuzz_cas.rs`.
* Expanded `.github/workflows/miri.yml` to run Miri on pure-logic crates `srx-proto`, `srx-index-sys`, and `srx-icons`.
* Kept `fuzz/` excluded from the default Cargo workspace so offline builds never fetch `libfuzzer-sys`.
