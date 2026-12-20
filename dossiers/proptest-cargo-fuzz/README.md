# proptest / cargo-fuzz

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [proptest-rs/proptest](https://github.com/proptest-rs/proptest)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (`proptest-rs/proptest` and `rust-fuzz/cargo-fuzz`; GitHub API reports `Apache-2.0` on `proptest`)
* **Language / Stack:** Rust (`proptest` `1.x` stable property-based testing; `cargo-fuzz` wrapping LLVM `libFuzzer`, `arbitrary`, and nightly ASan/TSan sanitizers)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`proptest` / `cargo-fuzz`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `proptest-rs/proptest` | SPDX `Apache-2.0` | release `0.9.6` | stars `2,335` | pushed `2026-10-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`proptest` and `cargo-fuzz` provide complementary input-space verification lanes for Sharbh's parsers, protocol decoders, and pure-Rust state machines.

* **Strategy-based generation (`proptest`):** Unlike `quickcheck`'s 1-to-1 type trait mapping, `proptest` defines composable `Strategy` objects so one Rust type supports multiple independent generators without newtype wrappers.
* **Automatic Hypothesis-style shrinking:** Minimizes failing randomized inputs (vectors, ASTs, UTF-8 strings, indices) down to minimal human-readable counterexamples automatically.
* **Ergonomic macros:** Ships `proptest!`, `prop_assert!`, `prop_assert_eq!`, `prop_assume!`, `prop_oneof!`, and `prop_compose!` directly inside native `cargo test` runs.
* **Regex and dependent strategies:** Generates arbitrary strings matching regexes (`string_regex`) and dependent nested structures via `prop_flat_map()`.
* **Regression seed persistence:** Saves minimal failing seeds to `proptest-regressions/` so subsequent `cargo test` runs replay known bugs before generating new inputs.
* **Stable Rust execution:** `proptest` requires zero nightly compiler flags, LLVM plugins, or C++ toolchains—running smoothly on both macOS and Linux under `cargo nextest`.
* **Coverage-guided fuzzing (`cargo-fuzz`):** Wraps LLVM `libFuzzer` plus `arbitrary` and compiler sanitizers (`ASan`/`TSan`) to explore deep parser branches guided by edge coverage.
* **Untrusted wire-input focus:** Targets `OSC 133`/`7501`/`7577` VT escape parsers, `JSON-RPC`/UDS IPC frames, `Cedar` inputs, Git/diff hunk appliers, and `SKILL.md` loaders.
* **Crash and UB discovery:** Catches panics, out-of-bounds reads, integer overflows, pathological backtracking, and memory-bomb repeat counts missed by hand-written unit tests.
* **Dual-lane synergy:** `cargo-fuzz` discovers crash corpora on Linux nightly CI; interesting corpora replay deterministically inside stable unit tests.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `proptest` runs inside `cargo test` / `cargo nextest`; `cargo-fuzz` adds `cargo fuzz run/list/fmt`. |
| TUI | None | Standard terminal progress and failing counterexample printouts. |
| Desktop GUI | None | Headless verification libraries/CLI only. |
| IDE | Partial | Integrates with `rust-analyzer` and native test-gutter runners via `#[test]`. |
| Web | None | No hosted web dashboard. |
| Mobile | None | Targets core Rust libraries and parsers. |
| Tablet | None | No tablet surface. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Regression and case count env vars:** `PROPTEST_CASES` scales iteration count in CI; `PROPTEST_MAX_SHRINK_ITERS` bounds shrinking time on deep nested strategies; `PROPTEST_DISABLE_FAILURE_PERSISTENCE=1` avoids dirtying read-only CI trees.
* **Nightly sanitizer flags:** `cargo fuzz run --sanitizer=address|thread` selects `ASan` or `TSan` on nightly Linux toolchains.
* **Release tag discrepancy note:** GitHub API reports tag `0.9.6` on `proptest-rs/proptest` while newer `1.x` crate versions (`1.12.0` noted on crates.io) publish without matching GitHub Release objects; pin versions via `Cargo.lock`.
* **Dev-only isolation:** Both tools stay strictly under `[dev-dependencies]` or dedicated `fuzz/` workspaces—never linked into production `srxd` binaries.

---

## Architecture

```mermaid
flowchart LR
  Code["Pure-Rust Parsers & State Machines"] --> Prop["proptest (Stable cargo nextest)"]
  Code --> Fuzz["cargo-fuzz + libFuzzer (Nightly Linux CI)"]
  Prop --> Reg["proptest-regressions/ (Committed Seeds)"]
  Fuzz --> Corp["Minimized Crash Corpus"]
  Reg --> CI["Deterministic CI Replay Gate"]
  Corp --> CI
```

* Pairing stable `proptest` regression suites with nightly Linux `cargo-fuzz` keeps local developer runs fast while continuously hammering untrusted parser boundaries.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,335` GitHub stars, latest GitHub Release `0.9.6`, pushed `2026-10-10`, SPDX `Apache-2.0` (`proptest-rs/proptest`).
* **Local test cost:** Default `proptest` runs execute hundreds of cases per property in milliseconds on pure in-memory data; deeply nested strategies benefit from bounded collection lengths.
* **Benchmark note:** Sharbh contains no internal mutation-score comparison between `proptest`, `cargo-fuzz`, and `bolero`.

---

## Architectural Trade-offs, Security & User Pain Points

* **No coverage feedback in `proptest`:** Random generation misses narrow magic-byte branches inside binary/protocol parsers that edge-guided `libFuzzer` discovers quickly.
* **No native async property scheduler:** Stateful concurrent Tokio protocols belong in `turmoil` or `tear` rather than raw `proptest`.
* **Nightly/LLVM friction on macOS:** `cargo-fuzz` sanitizer builds hit Apple vs Homebrew LLVM mismatches and linker quirks on macOS, concentrating continuous fuzzing on Linux CI.
* **Slow shrinking on nested trees:** Unbounded recursive strategies can stall CI during counterexample minimization without explicit size caps.
* **Strict dev-only discipline:** Letting `arbitrary` or fuzz harnesses creep into default feature builds bloats release artifacts needlessly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* `proptest` runs zero-friction property tests inside stable `cargo test` with committed shrunk regression files.
* `cargo-fuzz` provides standard LLVM edge-coverage fuzzing with `ASan`/`TSan` across untrusted byte parsers.
* Both operate completely offline with permissive `MIT`/`Apache-2.0` licensing inside Sharbh's Cargo allowlist.

### How Sharbh Outperforms or Uses It
* **Mandatory `Foundation` in `srx-verify` and core crates:**
  * **`srx-pty`:** Fuzzes `OSC 133`/`7501`/`7577` and VT escape parsers against malformed UTF-8, truncated CSI sequences, and repeat-count bombs.
  * **`srx-kernel`:** Checks `EventBus`, worktree DAG transitions, lease broker state machines, and `idempotency_key` deduplication with `proptest` invariants.
  * **Policy/IPC parsers:** Fuzzes `Cedar` inputs, `JSON-RPC`/UDS envelopes, and diff hunk appliers.
* **Dual-lane execution:** Stable `proptest` runs inside Tier 0/1 `cargo nextest` on macOS and Linux; nightly `cargo-fuzz` runs inside dedicated Linux `srx-verify` lanes.
* **Committed crash replay:** Converts discovered fuzz crashes into permanent deterministic unit tests playable on stable Rust.

### Structural Weaknesses Sharbh Refuses to Inherit
* No nightly Rust or macOS LLVM requirement for standard `cargo test` runs.
* No `fuzz/` or `libFuzzer` linkage inside production daemon binaries.
* No reliance solely on example-based tests for untrusted PTY, IPC, or MCP wire decoders.

---

## Primary Sources

* [proptest-rs/proptest GitHub repository](https://github.com/proptest-rs/proptest)
* [proptest book and documentation](https://proptest-rs.github.io/proptest/)
* [rust-fuzz/cargo-fuzz GitHub repository](https://github.com/rust-fuzz/cargo-fuzz)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
