# Meta Infer

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [meta/infer](https://github.com/meta/infer)
* **Access & License:** Open-source, **MIT** (formerly `facebook/infer`; no commercial use restrictions)
* **Language / Stack:** OCaml (`opam` build stack) + SIL intermediate representation; mature frontends for C, C++, Java, Objective-C; experimental Python, Swift, Erlang, Hack, and Rust (`Charon`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Meta Infer** (`meta/infer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/infer` | SPDX `MIT` | release `v1.3.0` | stars `15,797` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Meta Infer (`v1.3.0`) is a compositional, inter-procedural static analyzer written in OCaml. Built on separation logic and abstract interpretation, it computes per-procedure summaries so analysis scales to multi-million-line C, C++, Java, and Objective-C repositories inside CI.

* **`Pulse` flagship engine:** Replaced legacy Biabduction and retired `Quandary` taint checking starting in `v1.2.0`. Tracks heap layouts, stacks, attributes, and path conditions to find null dereferences, use-after-free, memory leaks, resource leaks, and taint flaws.
* **Over-approximate join and value-origin tracking:** Modern `Pulse` combines over- and under-approximation summaries and emits richer diagnostics such as `COMPARED_TO_NULL_AND_DEREFERENCED`.
* **`RacerD` concurrency checker:** Detects data races and thread-safety violations across call chains by tracking object ownership, `@ThreadSafe`/`@UIThread` annotations, and lock acquisition.
* **Starvation checker:** Flags potential deadlocks and blocking lock calls held on UI threads.
* **`TOPL` temporal property checker:** Lets engineers express custom state-machine rules verifying correct API call ordering and resource lifecycle.
* **SIL intermediate representation:** Lowers heterogeneous language ASTs into a shared small intermediate language before running analysis checkers.
* **Differential CI mode:** Compares base and head summaries so pull-request checks report only newly introduced defects rather than legacy backlog noise.
* **Mature mobile/systems frontends:** Deepest production coverage targets C, C++, Java, and Objective-C (including `folly`, atomics, and Clang/LLVM 21 updates in `v1.3.0`).
* **Experimental polyglot frontends:** Adds evolving frontends for Swift (retain cycles), Python (unawaited coroutines), Erlang, Hack, and Rust via `Charon` MIR capture.
* **Compositional summary scaling:** Analyzes procedures independently and reuses summaries across callers, avoiding whole-program SMT blowup.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `infer run`, `infer capture`, `infer analyze`, `infer report`, `infer reportdiff` with JSON/SARIF output. |
| TUI | None | Terminal progress logs and summary tables only; no interactive TUI browser. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Exports JSON/SARIF diagnostics consumable by CI code-scanning UIs and editor integrations. |
| Web | None | No built-in web server. |
| Mobile | None | Targets mobile codebases (iOS/Android) during CI analysis; no mobile client app. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Checker selection flags:** `--pulse-only`, `--racerd-only`, `--starvation-only`, and `--topl` toggle individual engines; `--sarif` emits SARIF output for code-scanning tools.
* **Build capture hooks:** Wraps `make`, `cmake`, `clang`, `gradle`, `bazel`, `buck2`, or `compile_commands.json` (`--compilation-database`).
* **Differential workflow:** `infer reportdiff --report-current ... --report-previous ...` isolates PR-introduced issues cleanly.
* **Packaging:** Distributed as prebuilt Linux/macOS release tarballs and Homebrew (`brew install infer`); source builds require OCaml/`opam` plus Clang/LLVM.

---

## Architecture

```mermaid
flowchart LR
  Build["Build / compile_commands.json"] --> Capture["infer capture (Clang / Java / Charon)"]
  Capture --> SIL["SIL Intermediate Representation"]
  SIL --> Pulse["Pulse (Memory / Leaks / Taint)"]
  SIL --> RacerD["RacerD (Data Races / Locks)"]
  SIL --> Extra["Starvation + TOPL Checkers"]
  Pulse --> Diff["infer reportdiff (JSON / SARIF)"]
  RacerD --> Diff
  Extra --> Diff
```

* Compositional summary generation keeps PR-level differential analysis fast on huge C/C++/Java monorepos while isolating language frontends from core checkers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `15,797` GitHub stars, release `v1.3.0`, pushed `2026-12-18`, license `MIT`.
* **Rust frontend status:** Upstream `v1.3.0` release builds hit missing `models.sil` crashes during experimental Rust `Charon` capture without manual workarounds.
* **Benchmark note:** No Sharbh-internal defect-recall benchmark compares Meta Infer against `clang-tidy`, `Miri`, or `Verus`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Experimental Rust frontend:** Academic/community `Charon` capture is unstable and unsuitable as a primary Rust verification gate.
* **Heavy OCaml/OPAM build chain:** Source builds pull OCaml, `opam`, and full LLVM/Clang 21 toolchains outside Rust's Cargo graph.
* **Bounded abstract summaries:** `Pulse` excels at scalable bug finding rather than proving complete functional `requires`/`ensures` specifications like `Verus` or `Dafny`.
* **Build-system coupling:** Accurate C/C++ capture requires intercepting compiler flags cleanly via `compile_commands.json` or build wrappers; missed flags degrade recall silently.
* **Legacy checker migrations:** Pipelines referencing removed `Biabduction` or `Quandary` flags must update configurations for `Pulse`-based releases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` license with zero commercial restrictions (unlike proprietary `CodeQL` CLI terms).
* Mature compositional defect detection (`Pulse`, `RacerD`, Starvation) across large C, C++, Java, and Objective-C codebases.
* Differential PR reporting keeps CI signal-to-noise high on legacy repositories.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Wired inside `srx-verify` strictly for companion C/C++/Java/Objective-C repositories or C/C++ FFI subdirectories—never as Sharbh's primary Rust checker.
* **Zero OCaml bundling:** Discovers user-installed prebuilt `infer` binaries or Homebrew installs externally via `srx doctor`.
* **Native Rust verification first:** Checks Rust crates with `rustc`/`clippy`, `Miri`, `proptest`, `cargo-fuzz`, `bolero`/`turmoil`, and optional `Verus` rather than Infer's experimental `Charon` path.

### Structural Weaknesses Sharbh Refuses to Inherit
* No reliance on an experimental `models.sil`-sensitive Rust frontend for core ADE safety gates.
* No OCaml/`opam` or LLVM 21 toolchain bundled inside Sharbh release artifacts.

---

## Primary Sources

* [meta/infer GitHub repository](https://github.com/meta/infer)
* [Infer official documentation (Pulse and RacerD)](https://fbinfer.com/)
* [meta/infer releases (v1.3.0)](https://github.com/meta/infer/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
