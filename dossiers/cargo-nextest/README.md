# cargo-nextest

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nextest-rs/nextest](https://github.com/nextest-rs/nextest)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (GitHub SPDX `Apache-2.0`)
* **Language / Stack:** Rust Cargo subcommand binary (`cargo-nextest`, `nextest.toml`, `nextest-filtering` DSL)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cargo-nextest`** (`nextest-rs/nextest`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nextest-rs/nextest` | SPDX `Apache-2.0` | release `cargo-nextest-0.9.154` | stars `3,471` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`cargo-nextest` (`cargo-nextest-0.9.154`) executes every Rust unit and integration test inside its own isolated OS process with concurrent cross-binary scheduling, structured reporting, and archive reuse.

* **Process-per-test isolation:** Spawns one OS process per test, eliminating shared static-state leaks, containing segfaults/aborts, and exposing hidden test-ordering bugs.
* **Filterset DSL (`-E`):** `nextest-filtering` supports boolean expressions such as `-E 'package(my-crate) and not test(slow_)'` instead of flat substring matching.
* **Retries and flaky detection:** Supports configurable `retries = 2`, backoff delays, slow-test timeouts, test-group concurrency caps, and stress-testing loops in `nextest.toml`.
* **Machine-readable JUnit XML:** Writes `[profile.default.junit] path = "junit.xml"` with `<flakyFailure>`, `<flakyError>`, and `<rerunFailure>` tags alongside durations and failure diagnostics.
* **Build-once archive reuse:** `cargo nextest archive --archive-file target/nextest/archive.tar.zst` bundles compiled test binaries plus `archive.include` assets for replay across runners without recompiling.
* **Mandatory doctest blind spot:** `cargo-nextest` **does not run Rust doctests** (`///` examples); complete Rust CI lanes must also execute `cargo test --doc`.
* **Cross-platform pure-Rust binary:** Runs natively on macOS and Linux via Cargo with zero external runtimes.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `cargo nextest run`, `cargo nextest list`, `cargo nextest archive`, `cargo nextest show-config`. |
| TUI | Partial | Live ANSI progress bar and streaming test summary output; no full-screen interactive TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | Partial | Integrates indirectly through IDE test runners and CI JUnit XML viewers. |
| Web | None | Emits JUnit XML consumed by external CI dashboards. |
| Mobile | None | Runs on host/CI build machines targeting mobile cross-tests when configured. |
| Tablet | None | No tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Profile selection:** `--profile ci` activates retry, timeout, fail-fast, and JUnit XML settings declared inside `.config/nextest.toml`.
* **Archive replay flag:** `cargo nextest run --archive-file <path.tar.zst>` runs precompiled tests on sandboxed or remote workers without a Rust compiler present.
* **Include assets:** `archive.include` packs config fixtures or snapshot files alongside test binaries inside `.tar.zst` archives.
* **Doctest pairing command:** Pair `cargo nextest run --all-features` with `cargo test --doc --all-features` to close the doctest gap.

---

## Architecture

```mermaid
flowchart LR
  Worker["Tier 0 / Tier 1 / Refinery Lane (srx-verify)"] --> Run["cargo nextest run (Process-per-Test)"]
  Worker --> Doc["cargo test --doc (Mandatory Doctest Pairing)"]
  Run --> JUnit["JUnit XML (flakyFailure / rerunFailure)"]
  Run --> Arch["archive.tar.zst (Build-Once Replay)"]
  JUnit --> Env["VerificationEnvelope (Compact Failure Summary)"]
  Doc --> Env
```

* Pairing `cargo nextest run` with `cargo test --doc` and ingesting compact JUnit XML keeps `VerificationEnvelope` fast, accurate, and token-lean.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,471` GitHub stars, release `cargo-nextest-0.9.154`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`nextest-rs/nextest`).
* **Isolation trade-off:** Fork/exec per test eliminates cross-test pollution yet adds spawn overhead on suites with tens of thousands of tiny micro-tests.
* **Benchmark note:** Sharbh contains no measured wall-clock comparison between `cargo nextest run` and `cargo test` across the full workspace crate graph.

---

## Architectural Trade-offs, Security & User Pain Points

* **Skipped doctests:** Running `cargo nextest run` alone silently ignores broken `///` doc examples and doc compile regressions.
* **Per-test spawn overhead:** Tiny unit tests pay OS process-creation latency repeatedly compared with in-process threads.
* **Exposed hidden coupling:** Legacy suites assuming shared global singletons, fixed TCP ports, or shared temp paths fail under parallel isolated processes.
* **Flaky retry masking:** Aggressive `retries` settings can hide real concurrency bugs unless `<flakyFailure>` counts surface in verification reports.
* **No native crate embedding:** Invoking `cargo-nextest` externally keeps CLI dependencies out of `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual `MIT` / `Apache-2.0` native Rust test runner with zero external runtime requirements on macOS and Linux.
* True process-per-test isolation, `-E` filtersets, structured JUnit XML flaky tracking, and `archive.tar.zst` build-once reuse.

### How Sharbh Outperforms or Uses It
* **Default out-of-process `Interop` runner:** `srx-verify` and Refinery execute `cargo-nextest` externally — zero test-runner crates linked into `srxd`.
* **Mandatory doctest pairing:** Automatically runs `cargo nextest run` alongside `cargo test --doc` and reports both inside `VerificationEnvelope`.
* **Token-lean JUnit XML ingestion:** Parses JUnit XML directly into compact failure records, durations, and retry counts instead of flooding agent context with raw ANSI logs.
* **Build-once archive handoff:** Passes `archive.tar.zst` across sandboxed verification lanes or cluster runners without recompiling.

### Structural Weaknesses Sharbh Refuses to Inherit
* No claiming green Rust verification from `cargo nextest run` without running `cargo test --doc`.
* No megabyte-scale raw ANSI test logs dumped directly into LLM prompts.
* No test-runner CLI internals linked into `<50 MB` idle `srxd`.

---

## Primary Sources

* [nextest-rs/nextest GitHub repository](https://github.com/nextest-rs/nextest)
* [cargo-nextest official documentation](https://nexte.st/)
* [cargo-nextest archive guide](https://nexte.st/docs/features/archiving/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
