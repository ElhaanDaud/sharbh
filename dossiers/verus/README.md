# Verus

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [verus-lang/verus](https://github.com/verus-lang/verus)
* **Access & License:** Open-source, **MIT** (`verus-lang/verus` and `Z3` SMT backend **MIT**; project logos separately `CC-BY-4.0`)
* **Language / Stack:** Rust customized `rustc` verifier driver (`VIR`), `Z3` SMT solver, `vstd` standard library, `verus-analyzer` LSP, `verusfmt` (Linux primary; macOS Intel and Apple Silicon)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Verus** (`verus-lang/verus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `verus-lang/verus` | SPDX `MIT` | release `release/0.2026.12.20.7c69201` | stars `4,422` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Verus (`release/0.2026.12.13.c2ee748`) is an `MIT`-licensed deductive verifier for low-level safe and `unsafe` Rust code. Instead of forcing engineers to rewrite algorithms in an external modeling language, developers embed mathematical specifications right inside `verus! { ... }` blocks and prove full functional correctness statically with zero runtime overhead.

* **In-place `verus!` contracts:** Annotates real Rust functions with `requires` preconditions, `ensures` postconditions, loop invariants, and termination measures.
* **Three-mode erasure (`spec`, `proof`, `exec`):** Separates pure math (`spec`) and proof steps (`proof`) from executable machine code (`exec`); both `spec` and `proof` erase completely at compile time.
* **Linear ownership for verification:** Uses Rust's borrow checker and linear type system to reason about mutation and aliasing instead of pushing heavy separation-logic framing onto SMT solvers.
* **Linear ghost variables:** Tracks proof-only permissions, protocols, locks, and concurrency state with zero production memory overhead.
* **`VIR` lowering to `Z3`:** Compiles annotated Rust via a customized `rustc` driver into Verification Intermediate Representation (`VIR`), discharging obligations via Microsoft's `Z3` SMT solver (`MIT`).
* **Zero runtime overhead:** Emits normal compiled Rust binaries with no extra runtime assertions or GC wrappers (unlike `dafny_runtime`).
* **Verified standard library (`vstd`):** Provides SMT-friendly mathematical `Map`, `Set`, `Seq`, and helper lemmas out of the box.
* **IDE and formatting tools:** Ships `verus-analyzer` (fork of `rust-analyzer`) for inline diagnostics and `verusfmt` for Verus-aware formatting.
* **Industrial production adoption:** Used on critical systems code including AWS Nitro Isolation Engine components, page tables, concurrent allocators, and crash-safe storage.
* **No OCaml/`Why3` copyleft:** Entire `Verus` + `Z3` stack is `MIT`, avoiding `Creusot`'s `LGPL-2.1` `Why3`/OCaml dependency chain.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `verus` verifier driver binary with `--rlimit`, `--verify-module`, `--verify-function`, and JSON diagnostics. |
| TUI | None | Compiler-style stdout/JSON error diagnostics only. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Full | `verus-analyzer` LSP extension for VS Code and compatible editors with inline verification errors. |
| Web | Partial | Browser playground/tutorial exists externally; production verification runs locally/CI. |
| Mobile | None | Targets systems Rust crates; no mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Pinned toolchain rule:** Verus hooks into private `rustc` internals and requires an isolated `rust-toolchain.toml` pinned strictly to each Verus release.
* **Resource-limit determinism:** `--rlimit` replaces wall-clock timeouts in CI so proof checks stay reproducible across varying CPU speeds.
* **Selective verification:** `--verify-module <mod>` and `--verify-function <fn>` speed local edit-verify loops on large leaf crates.
* **Trigger annotations:** Complex quantified proofs require explicit `#[trigger]` annotations and lemma factoring to prevent `Z3` matching loops.

---

## Architecture

```mermaid
flowchart LR
  Src["Rust Leaf Crate (verus! spec / proof / exec)"] --> Drv["Verus Driver (Pinned rustc Fork)"]
  Drv --> Erase["Erase spec and proof Modes (exec Only)"]
  Drv --> VIR["VIR (Borrow-Checked Linear Invariants)"]
  VIR --> Z3["Z3 SMT Solver (MIT, --rlimit)"]
  Z3 --> Out["Proof Pass / Counterexample / Timeout"]
  Out --> Env["Sharbh VerificationEnvelope"]
```

* Keeping Verus in isolated synchronous leaf-crate directories lets Sharbh prove critical invariants without pinning the entire async workspace to a forked `rustc`.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`release/0.2026.12.13.c2ee748`, pushed `2026-12-20`):** Upstream maintains `4,393` GitHub stars under `MIT` (`Z3` backend `MIT`; logos `CC-BY-4.0`).
* **In-place `verus!` verification:** Embeds `requires`, `ensures`, loop invariants, and termination measures inside real Rust modules with `spec`, `proof`, and `exec` erasure.
* **Linear ownership model:** Uses Rust's borrow checker and ghost variables to reason about mutation, locks, and aliasing without heavy separation-logic framing.
* **Ecosystem tooling:** Ships `vstd` (`Map`, `Set`, `Seq`), `verus-analyzer` LSP, and `verusfmt` across Linux and macOS (Intel and Apple Silicon).
* **Industrial validation:** Proven on AWS Nitro Isolation Engine components, page tables, concurrent allocators, and crash-safe storage ([arXiv:2303.05491](https://arxiv.org/abs/2303.05491)).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `rust-toolchain.toml` | Crate dir | Pins exact `rustc` version matching each Verus release. | Isolated strictly to synchronous leaf-crate directories. |
| `--rlimit` | CI flag | Replaces flaky wall-clock timeouts with deterministic solver limits. | Required in `srx-verify` Tier 2 runs; timeouts stay distinct from pass. |
| `--verify-module` / `--verify-function` | Dev CLI | Targets specific leaf modules or functions for faster iteration. | Invoked out-of-process inside `srx-verify`. |
| `#[trigger]` | Proof code | Controls SMT quantifier instantiation to stop `Z3` loops. | Reviewed explicitly so solver upgrades avoid silent regressions. |
| `verus-analyzer` / `verusfmt` | IDE / fmt | Forked `rust-analyzer` LSP and Verus-aware code formatter. | Scoped to leaf proof crates; main workspace uses stable Rust. |

---

## Developer Workflow Analysis

1. **Isolate leaf crate:** The engineer places high-assurance synchronous code (allocators, ring buffers, framing, lease state) in a dedicated crate with pinned `rust-toolchain.toml`.
2. **Author `verus!` contracts:** Write `spec` functions, `proof` lemmas, and `requires`/`ensures` clauses alongside executable `exec` Rust code.
3. **Discharge with `Z3`:** Run `verus --rlimit <N>` to erase `spec`/`proof` items and verify invariants across all inputs with zero runtime overhead.
4. **Emit envelope in Sharbh:** `srx-verify` runs Verus out-of-process and records explicit `verified`, `timeout`, or `counterexample` states inside `VerificationEnvelope`, leaving async Tokio code to `turmoil`/`tear` and `Miri`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,393` GitHub stars, rolling release `release/0.2026.12.13.c2ee748`, pushed `2026-12-20`, license `MIT` (logos separately `CC-BY-4.0`).
* **Runtime cost:** Zero production binary overhead because `spec` and `proof` items erase completely before LLVM codegen.
* **Authoring cost:** Proof-to-code ratio is materially higher than unit or property tests, concentrating Verus on high-assurance synchronous leaf modules (allocators, ring buffers, framing, lease transitions).

---

## Architectural Trade-offs, Security & User Pain Points

* **Async and trait-object gaps:** `async fn`, `async` traits, and `Pin`-based async state machines lack native support; `FnMut`, `dyn Trait`, and opaque types remain limited.
* **Pinned `rustc` lock-in:** Cannot follow Sharbh's rolling stable Rust toolchain directly, risking `rust-analyzer` friction if mixed into main workspace roots.
* **`Z3` matching-loop fragility:** Quantified invariants suffer timeouts and solver regressions across `Z3` upgrades without careful `#[trigger]` tuning.
* **High specification effort:** Impractical for rapid UI, PTY rendering, or daemon glue crates better verified by `proptest`, `turmoil`, `tear`, and `Miri`.
* **Timeout vs pass confusion:** Naive CI wrappers that ignore solver timeouts can falsely treat unproven modules as verified.

---

## SWOT Analysis

* **Strengths:** Permissive `MIT` stack (`Verus` + `Z3`, `4,393` stars), zero runtime overhead after erasure, unbounded proofs on real Rust, and zero OCaml/`Why3`/`.NET` copyleft.
* **Weaknesses:** Pinned forked `rustc` toolchain, limited `async`/`Pin`/`dyn Trait` support, `Z3` quantifier matching-loop fragility, and high proof authoring effort.
* **Opportunities:** Gives Sharbh Tier 2 unbounded correctness proofs on synchronous kernel leaf crates (`ring buffers`, `framing`, `lease transitions`).
* **Threats:** CI wrappers ignoring solver timeouts misreport unproven code as verified, and mixing pinned toolchains breaks workspace-wide `rust-analyzer` ergonomics.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | False pass badges when scripts treat solver timeouts as skipped success. | Record distinct `verified`/`timeout`/`counterexample` states in envelope. |
| Tampering | Weakened `requires`/`ensures` specs or `assume` axioms silently bypass proofs. | Gate proof diffs and ban unreviewed `assume` blocks in `srx-verify`. |
| Repudiation | Ad-hoc local `verus` runs detach from commit and toolchain provenance. | Hash tool versions, `--rlimit`, and results inside `VerificationEnvelope`. |
| Information Disclosure | External CI farms handling private crates expose proprietary leaf modules. | Run `verus` locally or inside isolated self-hosted `srx-verify` workers. |
| Denial of Service | `Z3` quantifier matching loops stall CI builds indefinitely. | Require deterministic `--rlimit` caps on every verification job. |
| Elevation of Privilege | Forked `rustc` driver must not embed inside core `srxd` runtime. | Run strictly as an out-of-process Tier 2 CLI tool in `srx-verify`. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Verus (`MIT` + `Z3`) | Bounded Fuzzing / `Kani` | Sharbh (`srx-verify` Tiered Stack) |
| --- | --- | --- | --- |
| License | `MIT` (logos `CC-BY-4.0`) | `MIT` / `Apache-2.0` | Core `MIT` (out-of-process `Interop`) |
| Proof strength | Unbounded deductive proofs | Bounded model checking / fuzz | Right tool per layer (Tier 0–2) |
| Runtime overhead | Zero (`spec`/`proof` erased) | Zero in release builds | Zero in `srxd` release binaries |
| Async / Tokio support | Weak (`async`/`Pin` gaps) | Partial / harness-heavy | `turmoil`/`tear` DST + `Miri` |
| Air-gap / offline mode | Fully offline CLI | Fully offline CLI | Fully offline Tier 2 verification |
| Operating cost / TCO | High proof-authoring effort | Lower authoring effort | Targeted strictly at critical leaf crates |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kernel / systems engineer:** Needs unbounded mathematical proofs for ring buffers, allocators, and lease state machines with zero runtime cost.
* **Async / daemon developer:** Needs stable Rust toolchains and fast `rust-analyzer` responses without pinned `rustc` fork friction.
* **Auditor / reviewer:** Needs tamper-evident `VerificationEnvelope` records separating `verified` proofs from `timeout` or `counterexample` exits.
* **Switching friction and migration:** Scoping Verus strictly to isolated leaf-crate directories preserves normal stable Rust workflows everywhere else.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Silent timeout-as-pass | CI ignores `Z3` timeout exit state | Unproven critical code ships as verified | Critical | Fail closed on `timeout`; record explicit status in `VerificationEnvelope`. |
| Quantifier matching loop | Missing `#[trigger]` or `Z3` upgrade regression | Stalled CI verification jobs | Medium | Enforce deterministic `--rlimit` caps and factor lemmas cleanly. |
| Workspace toolchain drift | Verus pinned `rustc` applied to repo root | Broken async builds and `rust-analyzer` | High | Confine pinned `rust-toolchain.toml` to isolated leaf-crate dirs. |
| Unverified `assume` leak | Author bypasses hard obligation with axiom | Soundness hole breaks proof guarantees | Critical | Scan for unapproved `assume`/escape attributes during `srx-verify` review. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Systems programmers, kernel engineers, and high-assurance teams who prove functional correctness of safe and `unsafe` Rust leaf modules. |
| **Positioning & Messaging** | Permissive `MIT` deductive Rust verifier (`verus!` macro contracts, `VIR`, `Z3`) that erases `spec` and `proof` items at compile time for zero runtime cost. |
| **Distribution & Acquisition Channels** | GitHub rolling releases (`verus-lang/verus`, `4,422` stars, `release/0.2026.12.20.7c69201`), [arXiv:2303.05491](https://arxiv.org/abs/2303.05491), `vstd` docs, and `verus-analyzer` LSP. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open-source toolchain and `MIT` `Z3` SMT backend (`$0` license; logos `CC-BY-4.0`) that avoids `Creusot`'s `LGPL-2.1` `Why3`/OCaml chain. |
| **Sales Motion & Adoption Loop** | Engineering adoption driven by industrial wins on AWS Nitro Isolation Engine, page tables, concurrent allocators, and crash-safe storage. |
| **Ecosystem, Partnerships & Moats** | Rust borrow-checker linear ownership model, `vstd` (`Map`, `Set`, `Seq`), `verusfmt`, and native Linux/macOS binaries with zero `.NET` or OCaml runtime. |
| **Retention, Expansion & Risks** | Deep proof asset lock-in meets pinned forked `rustc` (`rust-toolchain.toml`), `async`/`Pin`/`dyn Trait` gaps, `Z3` matching loops, and high proof effort. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run `verus` strictly as an optional out-of-process Tier 2 CLI `Interop` verifier inside `srx-verify` (`specs/verify.md`, `ADR-0007`, `ADR-0009`). Scope it to isolated synchronous leaf crates (ring buffers, allocators, framing, lease state machines).
* **Zero-lock-in land-and-expand path:** Confine Verus's pinned `rust-toolchain.toml` to leaf proof folders so `srxd` stays on stable Rust with fast `rust-analyzer`. Enforce `--rlimit` caps and record `verified`, `timeout`, or `counterexample` in `VerificationEnvelope` (`specs/kernel.md`) beside `turmoil`/`tear`, `Miri`, and `cargo-fuzz`.
* **Boundary messaging:** Keep Verus's forked `rustc` internals out of `srxd`. Apply deductive proofs selectively where unbounded guarantees pay off, and leave async Tokio orchestration to simulation tests.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Verifies real safe and `unsafe` Rust in-place under permissive `MIT` licensing with zero runtime overhead.
* Proves unbounded correctness across all inputs—far stronger than bounded fuzzing or example tests for critical algorithms.
* Runs natively on Linux and macOS (Intel and Apple Silicon) with zero `.NET` or `OCaml`/`OPAM` runtime.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs as an external Tier 2 CLI verifier inside `srx-verify` against isolated synchronous Rust leaf crates—never linking Verus's pinned `rustc` driver inside `srxd`.
* **Isolated `rust-toolchain.toml` boundary:** Keeps Verus crates inside dedicated directories with pinned toolchains so the main Sharbh workspace stays on stable Rust with clean `rust-analyzer` UX.
* **Explicit `VerificationEnvelope` states:** Enforces `--rlimit` budgets and distinguishes `verified` from `timeout` or `counterexample` inside envelope provenance.
* **Right tool per layer:** Leaves async orchestration to `turmoil`/`tear` DST and dynamic `unsafe`/FFI checks to `Miri` and `cargo-fuzz`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No workspace-wide pinning of Sharbh's async Tokio crates onto a forked `rustc` toolchain.
* No silent conversion of `Z3` quantifier timeouts into pass/skip states.
* No `rustc` fork internals embedded inside `srxd`.

---

## Primary Sources

* [verus-lang/verus GitHub repository](https://github.com/verus-lang/verus)
* [Verus official tutorial and guide](https://verus-lang.github.io/verus/guide/)
* [Verus systems verification paper on arXiv](https://arxiv.org/abs/2303.05491)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Shulini ADR](../../adr/0009-shulini.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
