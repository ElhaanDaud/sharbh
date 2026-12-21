<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-abae-761b-9d59-70703df865ee"
key = "t-crate-srx-lint"
kind = "task"
title = "Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint"
status = "done"
priority = "p1"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["checkpoint-0c", "lint"]

[ext]
checkpoint = "0C"
crates = ["srx-lint"]
freeze = ["FF-057"]
milestone = "v0.1.0-alpha.3"
spec = "specs/verify.md"
```

# Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint

## Scope

Implement `FF-057` inside `crates/srx-lint`.
Add no new external Cargo dependencies.
Ship zero copyrighted dictionary files for ASD-STE100 (`V-INV-09`).
Keep `#![forbid(unsafe_code)]`, `#![deny(rust_2018_idioms)]`, and zero `unwrap` or `expect` calls.

## Summary of Changes

* Split `crates/srx-lint/src/` into `lib.rs`, `dict.rs`, `mask.rs`, `rules.rs`, `selftest.rs`, `sarif.rs`, and `main.rs`.
* Add `STE_RULE_CATALOG` for rules `STE-001` through `STE-008` with a multi-word phrase trie.
* Support multi-word `technical_names` and `banned_terms`, plus single-word `technical_verbs`, from `.srx/ste-glossary.toml`.
* Apply replacement precedence (`external dict > glossary > built-in`).
* Add `load_external_dict`, `load_glossary_file`, and `read_bounded_regular_file` with `srx-sys` confined reads (Unix `O_NOFOLLOW | O_NONBLOCK`).
* Add `resolve_external_dict_policy` and `resolve_policy_with_repo_toml` to reject dictionary paths from repository configuration (`V-TEST-05`).
* Add `mask_markdown_document` to mask Markdown syntax and keep exact UTF-8 byte offsets.
* Add `run_two_halves_self_test` covering all eight rules (`V-INV-04`).
* Add `to_sarif_json` and `to_sarif_json_with_sources` for `SARIF 2.1.0` output.
* Add strict checks for CLI flags, `--sarif`, `--self-test`, and bounded reads in `src/main.rs`.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation boundaries valid.
* Preserve existing public symbols, `srx-verify` compatibility, and existing tests.

## Verification

* `cargo test -p srx-lint`
* `cargo test -p srx-verify`
* `cargo clippy -p srx-lint --all-targets -- -D warnings`
* `cargo tree -p srx-lint --depth 1`
* CLI smoke tests: `crates/srx-lint/tests/cli.rs`.
