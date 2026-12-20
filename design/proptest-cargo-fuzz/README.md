# proptest / cargo-fuzz

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [proptest-rs/proptest](https://github.com/proptest-rs/proptest)
* **Access & License:** **MIT OR Apache-2.0** (`proptest-rs/proptest` and `rust-fuzz/cargo-fuzz`)
* **Language / Stack:** **Rust** (`proptest 1.12.0`, MSRV `1.88+`; `cargo-fuzz` wrapping LLVM/C++ `libFuzzer` + `arbitrary` + nightly sanitizers ASan/TSan)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`proptest` / `cargo-fuzz`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `proptest-rs/proptest` | SPDX `Apache-2.0` | release `0.9.6` | stars `2,335` | pushed `2026-10-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

These two permissive Rust verification tools cover complementary input-space exploration lanes for Sharbh's parsers, protocol decoders, and state machines:

* **`proptest` (Hypothesis-style property-based testing):** Runs on **stable `cargo test`** with no nightly compiler or C++ toolchain. Composes typed value generators (`Strategy`) and performs automatic **input shrinking** when an invariant fails, storing minimal failing seeds in regression files (`proptest-regressions/`) for deterministic CI replay. `1.x` sits in mature passive maintenance (`1.12.0` published late 2026 targeting MSRV `1.88+`).
* **`cargo-fuzz` (coverage-guided fuzzing):** Wraps LLVM's **`libFuzzer`** paired with the `arbitrary` crate and compiler sanitizers (AddressSanitizer / ThreadSanitizer). Instruments control-flow edge coverage across untrusted byte streams (OSC terminal sequences, JSON-RPC IPC frames, Git/diff parsers, `SKILL.md`/policy loaders) to uncover panics, OOB reads, integer overflows, and infinite loops that random sampling misses.

---

## Architectural Trade-offs & Limitations

* **`proptest` scope:** Mature and stable, but lacks native async property scheduling and explores generated inputs without branch-coverage feedback. Slow shrinking can happen on deeply nested AST/document strategies unless ranges are bounded.
* **`cargo-fuzz` platform & toolchain friction:** Requires **nightly Rust**, a C++ compiler/linker, and LLVM `libFuzzer`. On macOS, sanitizer builds frequently hit Apple vs. Homebrew LLVM mismatches, SIP restrictions, or architecture linker flags, making Linux CI the primary continuous-fuzzing target while macOS developers run `proptest` locally. Exact latest `cargo-fuzz` release tag as of Dec 2026 is unverified.
* **Dev-only boundary:** Neither crate belongs in Sharbh's production runtime binary; both are isolated under `[dev-dependencies]` or dedicated `fuzz/` workspaces.
* **Licensing & supply-chain posture:** Both are dual-licensed **MIT OR Apache-2.0**, fully inside Sharbh's Cargo license allowlist.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **`proptest`:** Zero-friction stable Rust property tests with human-readable shrunk counterexamples committed alongside unit tests.
* **`cargo-fuzz`:** Industry-standard LLVM coverage-guided fuzzing and sanitizer execution catching parser crashes and sanitizer violations across untrusted input surfaces.
* Both operate completely offline once dependencies and toolchains are installed.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Mandatory verification dev-dependencies for Sharbh's critical pure-Rust components:
  * **`srx-pty`:** `OSC 133`/`7501`/`7577` and VT escape-sequence parsers fuzzed with `cargo-fuzz` against malformed UTF-8, truncated CSI sequences, and memory-bomb repeat counts.
  * **`srx-kernel`:** `EventBus`, worktree DAG transitions, lease broker state machines, and `idempotency_key` deduplication verified with `proptest` invariant properties.
  * **Policy & MCP/IPC parsers:** Fuzzing `Cedar` input framing, JSON-RPC/Unix-socket envelopes, and diff hunk appliers.
* **Dual-lane execution:** Fast `proptest` regression suites run inside Tier 0/1 `cargo nextest` on macOS and Linux; `cargo-fuzz` nightly sanitizer targets execute in dedicated Linux verification lanes inside `srx-verify`.
* **Shared corpus integration:** Interesting fuzzing inputs are retained as deterministic replay tests so regressions never reappear without needing nightly toolchains locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring nightly Rust or macOS LLVM/sanitizer hacks just to run default `cargo test` suites.
* Putting `fuzz/` crate dependencies or `libFuzzer` linkage inside production daemon builds.
* Treating passing example-based unit tests as sufficient assurance for untrusted PTY, IPC, or MCP wire parsers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
