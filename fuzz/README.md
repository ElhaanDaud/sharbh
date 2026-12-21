# Sharbh Fuzz and Miri Harnesses (`t-v10-fuzz-miri-suite`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This excluded package holds the four `cargo-fuzz` targets for the `v1.0.0` GA gate.
Normal `cargo test --workspace` excludes this package so offline builds never fetch `libfuzzer-sys`.

## Targets

* `frame_codec`: tests frame header, full frame, worker frame, and extension TLV decoding.
* `osc_parser`: tests bounded `OSC 133`, `7501`, `7577`, and `8` sequence parsing.
* `policy_eval`: tests `CedarPolicyEngine`, policy parsing, protected paths, and secret redaction.
* `cas_ref`: tests `ContentDigest`, canonical `Oid` decoding, and root-confined CAS reads.

## Run Commands

Run each target for the `10M`-run GA gate on nightly Rust:

```sh
cargo +nightly fuzz run --fuzz-dir fuzz frame_codec -- -runs=10000000
cargo +nightly fuzz run --fuzz-dir fuzz osc_parser -- -runs=10000000
cargo +nightly fuzz run --fuzz-dir fuzz policy_eval -- -runs=10000000
cargo +nightly fuzz run --fuzz-dir fuzz cas_ref -- -runs=10000000
```

Run deterministic offline corpus and `proptest` suites on stable Rust:

```sh
cargo test -p srx-proto --test fuzz_wire
cargo test -p srx-policy --test fuzz_policy
cargo test -p srx-store --test fuzz_cas
```

Run pure-logic Miri checks on nightly Rust:

```sh
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test -p srx-proto --no-default-features --lib
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test -p srx-index-sys --lib
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test -p srx-icons --lib
```
