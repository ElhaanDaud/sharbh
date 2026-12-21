# t-crate-srx-lint

Author: Sarvex ☠ Jatasra
Version: 0.1.0-alpha.2
Status: Done
Standard: ASD-STE100 Issue 9

## Changes

* Split `crates/srx-lint/src/` into `dict.rs`, `mask.rs`, `rules.rs`, `selftest.rs`, `sarif.rs`, `lib.rs`, and `main.rs` (`FF-057`).
* Add rules `STE-006` (noun clusters), `STE-007` (passive voice), and `STE-008` (style) plus multi-word glossary matching.
* Add `srx-sys` confined reads (Unix `O_NOFOLLOW | O_NONBLOCK`), XOR-loop SHA-256 comparison, and strict rejection of dictionary paths from repository configuration (`V-TEST-05`, `V-TEST-06`).
* Replace Markdown link masking so it stops backward scans at `]` and keeps exact UTF-8 byte offsets.
* Add paired `two-halves` self-test fixtures for `STE-001` through `STE-008` (`V-INV-04`).
* Add `SARIF 2.1.0` output with `columnKind`, `--self-test`, `--sarif`, and strict checks for CLI flags.
