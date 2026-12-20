# Dafny

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [dafny-lang/dafny](https://github.com/dafny-lang/dafny)
* **Access & License:** Open-source (`NOASSERTION` SPDX on GitHub API; repo distributes MIT-licensed toolchain with Boogie and Z3 backends)
* **Language / Stack:** C# / .NET toolchain lowering to Boogie IVL and Z3 SMT solver; compiles verified code to C#, Java, JavaScript, Python, Go, and Rust (`-t:rs`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dafny** (`dafny-lang/dafny`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dafny-lang/dafny` | SPDX `NOASSERTION` | release `v4.11.0` | stars `3,752` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dafny is a verification-aware programming language built for correctness-by-construction. Developers write executable code alongside mathematical specifications, and the verifier discharges proof obligations statically before code generation.

* **First-class specification clauses:** Embeds `requires` preconditions, `ensures` postconditions, `invariant` loop predicates, `decreases` termination metrics, and `reads`/`modifies` framing clauses directly in source files.
* **Ghost code separation:** Marks lemmas, helper predicates, and verification state as `ghost` so the compiler erases proof-only logic from emitted target binaries.
* **Boogie IVL lowering:** Translates typed Dafny ASTs into Boogie, an intermediate verification language that generates structured verification conditions (VCs).
* **Z3 SMT solving:** Encodes Boogie VCs into first-order logic queries discharged by Z3. Counterexamples map back to failing lines, assertions, or loop invariants.
* **Automated trigger inference (`:|` in v4.11):** Version `v4.11.0` computes triggers automatically for quantified proof obligations produced by binding/such-that (`:|`) constructs, reducing manual annotation burden.
* **Enhanced witness guessing:** Improves heuristics in `v4.11.0` for existential witness checks inside `:|` assignment statements.
* **Expanded standard libraries:** Adds four new standard library modules in `v4.11.0` covering recurring verification patterns.
* **Rich mathematical types:** Provides unbounded mathematical integers, reals, bit-vectors, sets, sequences, multisets, maps, and inductive datatypes with pattern matching.
* **Multi-language compilation:** Compiles verified Dafny modules to C#, Java, JavaScript, Python, Go, and Rust (`-t:rs`) backed by target runtime libraries such as `dafny_runtime`.
* **Built-in LSP server:** Ships `dafny server` implementing the Language Server Protocol for continuous inline verification diagnostics in VS Code and other editors.
* **Incremental verification caching:** Caches unchanged verification conditions across edits to avoid re-solving unaffected modules.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `dafny` CLI (`verify`, `build`, `run`, `resolve`, `format`, `server`). |
| TUI | None | No dedicated terminal UI; emits line-numbered compiler diagnostics and verification summaries. |
| Desktop GUI | None | No standalone GUI application. |
| IDE | Full | Official VS Code extension backed by `dafny server` (LSP) with inline proof-status gutters and counterexample views. |
| Web | Community | Browser playgrounds and tutorial sandboxes exist externally; no first-party hosted production IDE. |
| Mobile | None | No iOS or Android client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Target selection flags:** `-t:rs`, `-t:cs`, `-t:go`, `-t:py`, `-t:js`, and `-t:java` pick the compilation backend; `dfyconfig.toml` stores project-level verification and compiler options.
* **Solver tuning flags:** `--verification-time-limit`, `--solver-option`, `--cores`, `--resource-limit`, and `--boogie-filter` control Z3 determinism, resource accounting, and parallel VC solving.
* **Resource-count determinism:** `--resource-limit` (`rlimit`) replaces wall-clock timeouts in CI so proof stability does not depend on CPU load.
* **Packaging wrappers:** Distributed via .NET tools (`dotnet`), Homebrew, Nix, GitHub release archives, and `dafny_runtime` on crates.io for generated Rust crates.

---

## Architecture

```mermaid
flowchart LR
  Src["Dafny Source (.dfy)"] --> FE["Parser, Resolver, Typechecker"]
  FE --> Boogie["Boogie IVL (VC Generation)"]
  Boogie --> Z3["Z3 SMT Solver"]
  Z3 --> Diag["LSP Diagnostics / Counterexamples"]
  FE --> Codegen["Target Compiler (-t:rs / -t:go / -t:cs)"]
  Codegen --> Out["Target Module + dafny_runtime"]
```

* Proof obligations exit through Boogie and Z3 at compile time, while ghost code is erased before emitting target source files.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,752` GitHub stars, release `v4.11.0`, pushed `2026-12-20`, SPDX `NOASSERTION` on GitHub API (check upstream `LICENSE.txt` and bundled notices when packaging externally).
* **Solver backend dependency:** Every proof run invokes Z3 over Boogie VCs; proof latency varies widely with quantifier instantiation and solver resource limits.
* **Benchmark note:** No Sharbh-internal runtime or compile-time benchmark compares Dafny `-t:rs` against `Verus` or `Kani` yet.

---

## Architectural Trade-offs, Security & User Pain Points

* **Cannot verify existing idiomatic Rust:** Requires authoring algorithms in `.dfy` rather than annotating existing Rust crates directly (unlike `Verus` or `Kani`).
* **Heavy .NET SDK dependency:** Installing Dafny requires the C# / .NET runtime alongside Boogie and Z3, adding substantial disk and memory overhead.
* **Non-idiomatic generated Rust:** Output from `-t:rs` depends on `dafny_runtime` wrapper types rather than zero-cost borrows, slices, and standard Rust enums on hot paths.
* **Quantifier instability:** Z3 quantifier-instantiation loops cause brittle timeouts and version-sensitive proof regressions without careful manual triggers or `--resource-limit` tuning.
* **SPDX `NOASSERTION` metadata gap:** GitHub API reports `NOASSERTION`; downstream compliance pipelines must inspect upstream license files explicitly rather than assuming auto-classification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides mature correctness-by-construction ergonomics combining executable code, specification clauses, termination proofs, and inductive lemmas in one language.
* Release `v4.11.0` reduces manual quantifier friction through automated trigger inference and witness guessing for `:|` constructs.
* Multi-target code generation enables one verified reference specification to emit matching implementations across C#, Java, Go, Python, JavaScript, and Rust.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invokes host-installed `dafny` strictly for repositories that opt into `.dfy` specification modules. Zero .NET runtime enters Sharbh's default installation.
* **Leaf-crate provenance envelope:** Isolates generated Rust output inside a leaf sub-crate tracked by Sharbh's `VerificationEnvelope` recording `.dfy` source hash, Dafny version, and Z3 status to catch unverified manual edits.
* **Prefer native Rust verification for core crates:** Uses `Verus`, `Kani`, `proptest`, `bolero`, and `Miri` for core Sharbh crates that must stay idiomatic zero-cost Rust without `dafny_runtime`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory .NET SDK runtime dependency inside a pure-Rust ADE.
* No `dafny_runtime` wrapper types leaking across `srxd`, PTY, or editor-buffer hot paths.
* No unverified hand-edits to generated Rust files accepted as formally verified.

---

## Primary Sources

* [dafny-lang/dafny GitHub repository](https://github.com/dafny-lang/dafny)
* [Dafny v4.11.0 release notes](https://github.com/dafny-lang/dafny/releases)
* [Dafny official documentation](https://dafny.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
