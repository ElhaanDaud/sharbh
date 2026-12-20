# cargo-nextest

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nextest-rs/nextest](https://github.com/nextest-rs/nextest)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** Cargo subcommand binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cargo-nextest`** (`nextest-rs/nextest`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nextest-rs/nextest` | SPDX `Apache-2.0` | release `cargo-nextest-0.9.154` | stars `3,471` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`cargo-nextest` is a dual-licensed `MIT OR Apache-2.0` Rust test runner that executes every unit and integration test in its own isolated OS process with concurrent scheduling across binaries and crates.

* **Process-per-Test Isolation:** Spawning each test in a separate OS process eliminates cross-test global/static state corruption, contains segfaults and aborts cleanly, and surfaces hidden ordering dependencies.
* **Retries, Timeouts & Determinism:** Supports per-test slow-test timeouts, automatic flaky-test retry policies, test-group concurrency caps, and filtersets (`cargo nextest run -E ...`).
* **Machine-Readable JUnit XML:** Emits structured **JUnit XML** reports containing test IDs, durations, retry counts, and stdout/stderr diagnostics directly parseable by coding agents and CI gates.
* **Build-Once Archive Reuse (`cargo nextest archive`):** Packages compiled test binaries and metadata into a portable archive so Refinery or remote runners can execute tests without recompiling.
* **Doctest Caveat:** **`cargo-nextest` does NOT execute Rust doctests** (`///` documentation code examples). Any complete Rust verification lane must still invoke `cargo test --doc` separately.

---

## Architectural Trade-offs & Limitations

* **Missing Doctest Coverage:** Relying solely on `cargo nextest run` silently skips broken doctests, missing API example regressions and doc compilation errors unless explicitly paired with `cargo test --doc`.
* **OS Spawn Overhead:** Fork/exec overhead per test adds measurable cost on suites containing tens of thousands of tiny micro-tests.
* **Exposed Test Assumptions:** Process-per-test execution exposes legacy test suites that rely on shared in-process static singletons, hardcoded TCP ports, or shared temp paths.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual-licensed `MIT OR Apache-2.0`, native Rust binary requiring zero external runtimes on macOS and Linux.
* True process-per-test isolation, deterministic retries/timeouts, structured JUnit XML output, and `cargo nextest archive` reuse make it well suited for parallel agent verification loops.

### How Sharbh Outperforms or Uses It
* **Default external `Interop` runner in Tier 0/1 lanes & Refinery:** Sharbh invokes `cargo-nextest` out-of-process across `srx-verify` and Refinery lanes without linking its crate internals into `srxd`.
* **Mandatory doctest pairing:** Sharbh's default Rust verification pipeline automatically executes **`cargo nextest run`** followed by **`cargo test --doc`** (and reports both inside `VerificationEnvelope`), closing the doctest blind spot so agents never claim green verification while doctests fail.
* **Structured JUnit XML ingestion:** Instead of stuffing raw compiler/test terminal logs into LLM context windows, Sharbh parses `nextest` JUnit XML into compact failure records, duration regressions, and retry flags attached directly to the task diff.
* **Archive handoff between build & test lanes:** Tier 1 workers can produce a `cargo nextest archive` once and replay filtered suites across sandboxed verification lanes or cluster runners without redundant rebuilds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Treating `cargo nextest run` alone as 100% Rust test coverage while silently omitting `cargo test --doc`.
* Dumping megabytes of raw ANSI test stdout into agent prompts instead of structured JUnit XML failure summaries.
* Linking test-runner CLI dependencies into Sharbh's `<50 MB` idle control plane.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
