# Meta Infer

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [meta/infer](https://github.com/meta/infer)
* **Access & License:** Open-source, **MIT** (formerly `facebook/infer`; no commercial use restrictions)
* **Language / Stack:** OCaml (`opam` build stack) + SIL intermediate representation; mature frontends for C, C++, Java, Objective-C; experimental Python, Swift, Erlang, Hack, and Rust (`Charon`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Meta Infer** (`meta/infer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/infer` | SPDX `MIT` | release `v1.3.0` | stars `15,799` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.3.0`, pushed `2026-12-18`):** Upstream `meta/infer` (formerly `facebook/infer`) holds `15,797` GitHub stars under the permissive `MIT` license.
* **`Pulse` consolidation (`v1.2.0+`):** Replaced legacy `Biabduction` and retired `Quandary` taint checking with `Pulse` over-approximate joins and value-origin diagnostics.
* **`v1.3.0` frontend refresh:** Added Clang/LLVM 21 updates alongside `folly`/atomics support for C, C++, Java, and Objective-C plus experimental Swift/Python/Rust (`Charon`) frontends.
* **Multi-checker suite:** Ships `RacerD` (data races/lock order), Starvation (UI-thread deadlocks), and `TOPL` (custom temporal API state machines) over shared `SIL`.
* **Differential PR CI:** Compares base and head summary reports via `infer reportdiff` exporting JSON and `SARIF` findings.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `--pulse-only` / `--racerd-only` | CLI checker | Selects individual compositional `SIL` analysis engines. | Invoked out-of-process in `srx-verify` for C/C++/Java/Obj-C repos. |
| `--starvation-only` / `--topl` | CLI checker | Enables deadlock and custom state-machine rules. | Optional CI checks on companion FFI or mobile subdirs. |
| `--sarif` | Output flag | Emits `SARIF` diagnostics for code-scanning tools. | Ingested cleanly into Sharbh triage panes and audit DB. |
| `--compilation-database` | Capture | Reads `compile_commands.json` or wraps `make`/`cmake`/`bazel`. | Keep capture flags accurate so recall never drops silently. |
| `infer reportdiff` | PR CI mode | Diffs current vs. previous summary reports. | Reports only newly introduced PR defects without backlog noise. |

---

## Developer Workflow Analysis

1. **Discover prebuilt binary:** `srx doctor` detects a user-installed prebuilt `infer` tarball or Homebrew package (zero OCaml/`opam` bundled in Sharbh).
2. **Capture companion build:** For C, C++, Java, or Objective-C targets (or FFI subdirs), run `infer capture` against `compile_commands.json` or build wrappers.
3. **Analyze differentially:** Execute `infer analyze` (`--pulse-only`, `--racerd-only`, `--sarif`) and `infer reportdiff` against the base branch summary.
4. **Keep Rust native in Sharbh:** Rust crates run `clippy`, `Miri`, `proptest`, `cargo-fuzz`, `bolero`/`turmoil`, and optional `Verus` instead of Infer's experimental `Charon` frontend.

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

## SWOT Analysis

* **Strengths:** Permissive `MIT` license (`15,797` stars at `v1.3.0`), mature compositional scaling (`Pulse`, `RacerD`, Starvation) on large C/C++/Java/Obj-C repos, and PR `reportdiff`.
* **Weaknesses:** Experimental Rust `Charon` frontend hits missing `models.sil` crashes in `v1.3.0`, heavy OCaml/`opam`/LLVM 21 source build, and build-capture sensitivity.
* **Opportunities:** Complements Sharbh's Rust verification stack cleanly when inspecting companion C/C++ FFI subdirectories or mobile Java/Obj-C repos.
* **Threats:** Migrating legacy `Biabduction`/`Quandary` configs silently breaks CI, and relying on experimental `Charon` creates unstable Rust safety gates.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unverified third-party prebuilt tarballs risk binary substitution. | Discover trusted Homebrew or pinned official binaries via `srx doctor`. |
| Tampering | Missed compiler flags in `compile_commands.json` degrade defect recall. | Verify capture completeness and log exact flags in `srx-audit.db`. |
| Repudiation | Standalone CI report files detach from base/head commit hashes. | Bind `infer reportdiff` `SARIF` outputs to immutable `ChangeId`s. |
| Information Disclosure | External CI farms analyzing C/C++ sources expose private code. | Run `infer` locally offline inside self-hosted `srx-verify` workers. |
| Denial of Service | Unbounded inter-procedural capture slows large monorepo CI runs. | Use differential `reportdiff` and checker flags (`--pulse-only`). |
| Elevation of Privilege | Build-wrapper capture invokes arbitrary repo `Makefile`/`cmake` code. | Confine `infer capture` inside scoped `srx-sandbox` profiles. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Meta Infer (`v1.3.0`) | Commercial `CodeQL` / SAST | Sharbh (`srx-verify` + `Infer` `Interop`) |
| --- | --- | --- | --- |
| License | `MIT` (zero commercial limits) | Proprietary CLI / SaaS terms | Core `MIT` (external binary `Interop`) |
| Target languages | C / C++ / Java / Obj-C mature | Broad polyglot | Rust native + `Infer` for C/C++/Java |
| Scaling model | Compositional `SIL` summaries | Whole-DB query evaluation | Fast PR `reportdiff` + cached Rust checks |
| Build / local footprint | Prebuilt tarball (OCaml source) | Large DB + CLI install | Zero OCaml/`opam`/LLVM bundled in `srxd` |
| Air-gap / offline mode | Fully offline CLI | Offline with downloaded packs | Fully offline local CI |
| Operating cost / TCO | Free OSS; capture maintenance | Enterprise seat/CI pricing | Low cost; right checker per language |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **C/C++/FFI engineer:** Needs scalable null-deref, leak, and data-race detection across companion native code without commercial license locks.
* **Mobile Java / Obj-C team:** Needs differential PR reporting (`reportdiff`) isolating newly introduced bugs from legacy backlogs.
* **Rust systems developer:** Needs stable `Miri`/`clippy`/`Verus` gates instead of wrestling experimental `Charon` `models.sil` failures.
* **Switching friction and migration:** Reusing existing `compile_commands.json` and `--sarif` outputs connects Infer cleanly with zero build-system rewrite.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Unstable Rust gate | Using experimental `Charon` on `v1.3.0` | `models.sil` crash blocks CI | High | Route Rust crates to `Miri`/`clippy`/`Verus`; restrict Infer to C/C++/Java. |
| Silent recall drop | Incomplete `compile_commands.json` flags | Memory or race bugs go unreported | High | Validate capture logs and track file coverage inside `srx-verify`. |
| Legacy config breakage | CI still invokes removed `Biabduction`/`Quandary` | Failed or skipped security checks | Medium | Pin `v1.3.0` checker flags (`--pulse-only`, `--racerd-only`). |
| Build archive bloat | Bundling OCaml/`opam`/LLVM 21 in desktop zip | Huge downloads and maintenance cost | Medium | Discover user-installed `infer` externally via `srx doctor`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Systems, C/C++, Java, and iOS/Android mobile engineering teams that need compositional CI bug detection without commercial SAST seat licenses. |
| **Positioning & Messaging** | Permissive `MIT` static analyzer (`meta/infer`, `v1.3.0`) that runs `Pulse`, `RacerD`, Starvation, and `TOPL` over `SIL` with differential PR `reportdiff`. |
| **Distribution & Acquisition Channels** | GitHub (`15,799` stars), `fbinfer.com`, prebuilt Linux/macOS release tarballs, Homebrew (`brew install infer`), and CI `SARIF` code-scanning feeds. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`) with zero commercial-use restrictions, backed by Meta engineering investment (`Undisclosed` internal budget). |
| **Sales Motion & Adoption Loop** | Teams adopt the zero-cost CLI (`infer run` against `compile_commands.json`), then roll out CI `infer reportdiff --sarif` to block newly introduced PR defects. |
| **Ecosystem, Partnerships & Moats** | Separation-logic compositional summaries scale to multi-million-line C/C++/Java/Obj-C repos (`folly`, Clang/LLVM 21) without whole-program SMT blowup. |
| **Retention, Expansion & Risks** | Heavy OCaml/`opam`/LLVM builds, `compile_commands.json` capture sensitivity, and unstable Rust `Charon` (`models.sil` crashes in `v1.3.0`) limit Rust adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Wire prebuilt `infer` as an out-of-process `srx-verify` `Interop` target (`specs/verify.md`) strictly for companion C, C++, Java, Objective-C, and FFI subdirectories.
* **Zero-lock-in land-and-expand:** Discover Homebrew or tarball `infer` binaries via `srx doctor` inside `srx-sandbox` (`ADR-0007`), and bind `SARIF` diffs to `ChangeId` in `srx-audit.db`. Verify Rust crates natively with `clippy`, `Miri`, `proptest`, `cargo-fuzz`, and optional `Verus`.
* **Boundary messaging:** Keep OCaml/`opam` and LLVM 21 outside `srxd` release binaries while native Rust gates replace experimental `Charon` workflows.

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
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
