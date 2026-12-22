# proptest / cargo-fuzz

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [proptest-rs/proptest](https://github.com/proptest-rs/proptest)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (`proptest-rs/proptest` and `rust-fuzz/cargo-fuzz`; GitHub API reports `Apache-2.0` on `proptest`)
* **Language / Stack:** Rust (`proptest` `1.x` stable property-based testing; `cargo-fuzz` wrapping LLVM `libFuzzer`, `arbitrary`, and nightly ASan/TSan sanitizers)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`proptest` / `cargo-fuzz`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `proptest-rs/proptest` | SPDX `Apache-2.0` | release `0.9.6` | stars `2,335` | pushed `2026-10-10` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`0.9.6` tag / `1.x` crates (verified `2026-10-10`, `2,335` stars):** Sustains stable `proptest` property testing under `Apache-2.0` / `MIT OR Apache-2.0` alongside `rust-fuzz/cargo-fuzz`.
* **Regression persistence (`proptest-regressions/`):** Saves minimal shrunk failing seeds automatically so future `cargo test` runs replay known bugs first.
* **Composable strategy macros:** Expands `prop_compose!`, `prop_oneof!`, `string_regex`, and `prop_flat_map()` without newtype wrapper boilerplate.
* **Dual-lane CI split:** Pairs stable macOS/Linux `proptest` with nightly Linux `cargo-fuzz` (`ASan`/`TSan`) for edge-coverage parser fuzzing.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `PROPTEST_CASES` | Environment | Sets randomized iterations per property test | Scaled higher inside CI nightlies |
| `PROPTEST_MAX_SHRINK_ITERS` | Environment | Caps counterexample shrinking work | Prevents stalls on recursive AST strategies |
| `PROPTEST_DISABLE_FAILURE_PERSISTENCE=1` | Environment | Blocks writes to `proptest-regressions/` | Set on read-only CI containers |
| `cargo fuzz run --sanitizer=address\|thread` | CLI (nightly) | Runs LLVM `libFuzzer` with `ASan` or `TSan` | Nightly Linux `srx-verify` fuzz lane |
| `[dev-dependencies]` / `fuzz/` | Cargo layout | Keeps test/fuzz crates out of release binaries | Strictly isolated from production `srxd` |

---

## Developer Workflow Analysis

1. **Fast local property checks:** Developers run `cargo nextest` on stable macOS/Linux with `proptest` verifying VT, IPC, and state-machine invariants in milliseconds.
2. **Shrunk regression commit:** When a property fails, `proptest` writes a minimal seed into `proptest-regressions/` that replays on every future PR.
3. **Nightly coverage fuzzing:** Dedicated Linux CI runs `cargo-fuzz` (`ASan`/`TSan`) against `srx-pty`, `Cedar`, and diff hunk decoders.
4. **Corpus graduation:** Every discovered fuzz crash becomes a permanent deterministic unit test runnable on stable Rust.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-nightly stable `proptest` (`2,335` stars) with automatic shrinking and committed regression seeds; `cargo-fuzz` adds LLVM edge coverage with `ASan`/`TSan`; `MIT OR Apache-2.0` offline tooling. |
| **Weaknesses** | `proptest` lacks edge-coverage feedback; no native async scheduler; macOS LLVM/linker friction on `cargo-fuzz`; GitHub release tag (`0.9.6`) lags `crates.io` `1.x`. |
| **Opportunities** | Hammers `srx-pty` VT/OSC parsers, `srx-kernel` DAG/lease invariants, `Cedar` inputs, and diff hunk appliers before production release. |
| **Threats** | Unbounded recursive strategies stalling CI shrinking; fuzz crates leaking into default binary features; missing multi-core concurrency bugs. |

### Strategic Takeaways

* **SO:** Run stable `proptest` in Tier 0/1 `cargo nextest` and nightly `cargo-fuzz` on Linux CI for complementary coverage.
* **WO:** Pair `proptest` with `turmoil` and `loom` to cover async fault schedules and multi-core races separately.
* **ST:** Keep all fuzz targets in `[dev-dependencies]` or isolated `fuzz/` workspaces with zero bytes in `srxd`.
* **WT:** Cap recursive collection sizes and `PROPTEST_MAX_SHRINK_ITERS` so CI never times out during minimization.

---

## Competitive Positioning and TCO

| Dimension | `proptest` / `cargo-fuzz` | Alternatives (`quickcheck`, `bolero`/`turmoil`, manual unit tests) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | Unit tests cheap upfront, expensive bug escapes | Low CI cost; high parser reliability |
| **Idle Footprint** | `0 MB` in production (`dev-dependencies` only) | Same dev-only isolation | Zero bytes in release `srxd` |
| **Offline / Air-Gap** | `100%` offline after toolchain install | Same local execution | Offline CI + committed seeds |
| **Extensibility** | Composable `Strategy` + `arbitrary` + `ASan`/`TSan` | `quickcheck` 1-to-1 trait; `turmoil` async DST | Dual lane: `proptest` + `cargo-fuzz` |
| **Governance / License** | Permissive `MIT OR Apache-2.0` | `bolero-kani` adds external `BSD-4-Clause` CBMC | `MIT` core (`Cargo.lock` pinned) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parser Engineer (`srx-pty`)** | Catch malformed UTF-8 and CSI/OSC bombs | Example unit tests miss edge inputs | Low; standard `#[test]` + `fuzz/` | Shrunk seeds + `ASan` coverage |
| **Core Kernel Developer** | Verify DAG, lease, and dedup invariants | `quickcheck` requires newtype wrappers | Low; composable `Strategy` objects | `proptest-regressions/` replay |
| **CI Platform Engineer** | Run reliable checks on macOS and Linux | `libFuzzer` breaks on Apple LLVM | Low; split nightly Linux fuzz lane | Stable `cargo nextest` default |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | N/A (local dev-only verification tools) | `Cargo.lock` pins crate versions | Compromised registry crate update |
| **Tampering** | Malicious seed file triggers huge alloc in test | Size bounds on `Strategy` and fuzz harness | Slow CI run from crafted seed |
| **Repudiation** | Unrecorded failing fuzz seed lost on ephemeral CI | Commit minimized crash seeds into Git | Dropped unarchived nightly artifacts |
| **Information Disclosure** | Unsanitized crash logs dump sensitive repo text | Synthetic generated inputs only | Developer pastes prod data as seed |
| **Denial of Service** | Infinite shrink loop or memory bomb hangs CI | `PROPTEST_MAX_SHRINK_ITERS` + fuzz timeout | Long nightly CPU burn |
| **Elevation of Privilege** | Fuzz/sanitizer binaries leak into release builds | Isolated `[dev-dependencies]` and `fuzz/` crates | Misconfigured Cargo workspace feature |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Nightly `libFuzzer` breaks on macOS** | Low | High | Local fuzz run | OS check in `srx-verify` | Run `proptest` locally; `cargo-fuzz` on Linux |
| **Recursive shrink stalls CI** | Medium | Medium | Slow PR pipeline | CI job timeout | Cap depth + `PROPTEST_MAX_SHRINK_ITERS` |
| **Unseen magic-byte parser branch** | High | Medium | Runtime panic on wire input | Nightly coverage report | Add targeted `cargo-fuzz` dictionary |
| **Regression seed dirtying read-only CI** | Low | Medium | Failed CI filesystem write | Read-only check | Export `PROPTEST_DISABLE_FAILURE_PERSISTENCE=1` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems programmers, parser engineers (`srx-pty`), kernel/DAG developers (`srx-kernel`), and CI platform teams who harden untrusted wire decoders. |
| **Positioning & Messaging** | Complementary permissive Rust verification stack pairing stable Hypothesis-style shrinking (`proptest`) with nightly LLVM `libFuzzer` + `ASan`/`TSan` edge coverage (`cargo-fuzz`). |
| **Distribution & Acquisition Channels** | `crates.io` (`1.x` releases), `proptest-rs/proptest` (`2,335` stars, GitHub release `0.9.6`), `rust-fuzz/cargo-fuzz`, and standard `cargo test` / `cargo nextest` guides. |
| **Pricing, Packaging & Monetization** | `$0` community-maintained open-source Rust tooling under `MIT OR Apache-2.0` (GitHub API reports `Apache-2.0` on `proptest`) with zero commercial tier or monetization. |
| **Sales Motion & Adoption Loop** | Zero-config `[dev-dependencies]` drop-in inside existing `#[test]` suites; committed `proptest-regressions/` seeds and minimized crash corpora lock in long-term CI usage. |
| **Ecosystem, Partnerships & Moats** | `rust-fuzz` ecosystem integration with `arbitrary`, `cargo-nextest`, and `rust-analyzer` test gutters forms the de facto Rust parser-hardening standard. |
| **Retention, Expansion & Risks** | Nightly/LLVM friction on macOS for `cargo-fuzz`, unbounded recursive shrink stalls, and missing async schedules push teams to pair `turmoil` and `loom`. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Adopt `proptest` and `cargo-fuzz` as audited `Foundation` `[dev-dependencies]` and `fuzz/` targets under `MIT OR Apache-2.0` within Sharbh's Cargo license allowlist (`ADR-0006`).
* **Fork/fallback hedge:** Pin exact crate versions in `Cargo.lock`, isolate all harnesses from production `srxd` release binaries, and graduate `cargo-fuzz` corpora into stable `proptest-regressions/` unit tests.
* **Boundary messaging:** Wrap property and fuzz lanes behind `srx-verify` rather than forking prematurely, while pairing `turmoil` and `loom` for async fault schedules and concurrency invariants.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* `proptest` runs zero-friction property tests inside stable `cargo test` with committed shrunk regression files.
* `cargo-fuzz` provides standard LLVM edge-coverage fuzzing with `ASan`/`TSan` across untrusted byte parsers.
* Both operate completely offline with permissive `MIT`/`Apache-2.0` licensing inside Sharbh's Cargo allowlist.

### How Sharbh Outperforms or Uses It
* **Mandatory `Foundation` in `srx-verify` and core crates (`ADR-0006`):**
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
