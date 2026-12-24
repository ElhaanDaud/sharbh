# Rattle (`anthropics/rattle` + AnTT)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anthropics/rattle](https://github.com/anthropics/rattle)
* **Access & License:** Open-source, **Apache-2.0** (folder-specific license exceptions; unmaintained December 2026 research preview)
* **Language / Stack:** Rust-like dependently-typed systems language (`rattle/`), Cartesian cubical proof assistant (`antt/`), and formal x86-64/Linux model (`x86-model/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rattle** (`anthropics/rattle` + **AnTT**)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/rattle` | SPDX `Apache-2.0` | stars `27,769` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Rattle (`anthropics/rattle`, released December 17, 2026) is an unmaintained research-preview monorepo built to test end-to-end mathematical verification for AI-authored x86-64 Linux executables.

* **Coupled monorepo (`rattle/`):** Implements a Rust-like systems language featuring Polonius-style borrow checking, dependent types, and first-class `requires`/`ensures` contracts.
* **Cubical proof assistant (`antt/`):** Implements a predicative Cartesian cubical type theory checker designed for predictable verification of AI-authored proof terms.
* **Formal machine model (`x86-model/`):** Encodes x86-64-v3 instruction semantics and a Linux process model in Lean and AnTT to ground emitted binary behavior.
* **End-to-end contract-to-byte goal:** Targets proof preservation from high-level `requires`/`ensures` specifications through to emitted x86-64 machine code bytes rather than stopping at IR.
* **Static bounds-check elimination:** Proven caller preconditions allow safe `unsafe`-style indexed pointer access without redundant runtime bounds checks.
* **Built-in agent context:** Bundles `AGENTS.md` and `SKILL.md` operational guidance so LLMs construct Rattle programs and AnTT proofs systematically.
* **Unmaintained preview status:** Upstream explicitly frames the repository as an unmaintained research preview without security audits or external contribution intake.
* **Explicit ownership and lifetimes:** Reuses Rust-inspired borrowing rules with Polonius-style region inference so dependent-type signatures reason about mutable references and aliasing without garbage collection.
* **Predictable proof checking:** Targets deterministic elaboration and checking inside `antt/` instead of opaque heuristic tactic search so LLM agents receive stable, reproducible error diagnostics.
* **Verified lowering intent:** Links surface AST contracts, intermediate representations, and `x86-model/` instruction semantics so optimizer bugs cannot silently invalidate proven safety claims.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Command-line compiler and proof-checker toolchain across `rattle/`, `antt/`, and `x86-model/`. |
| TUI | None | Standard terminal proof diagnostics and compiler errors; no TUI app. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | No official IDE extension; agent interaction relies on CLI plus bundled `AGENTS.md`/`SKILL.md`. |
| Web | None | No hosted web playground. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Monorepo layout:** Separate subdirectories isolate `rattle/` (compiler), `antt/` (proof checker), `x86-model/` (formal semantics), and agent skill files.
* **Lean cross-model boundary:** Portions of `x86-model/` are authored in Lean alongside AnTT representations, requiring Lean tooling only when checking those models.
* **Known soundness caveats:** Release notes explicitly warn of known proof holes, parser edge cases, and absence of third-party security audits.
* **Target lock-in:** Emits Linux x86-64 binaries exclusively; macOS Apple Silicon (ARM64) native output is absent.
* **Bundled agent files:** `AGENTS.md` and `SKILL.md` sit directly in the repository root to teach external coding agents syntax rules, proof idioms, and build commands.
* **No external solver runtime:** Unlike SMT-heavy verifiers (`Z3` or `cvc5`), `antt/` checks explicit proof terms directly through cubical type theory rules rather than calling an external SMT solver.
* **Audit scope warning:** Repository documentation warns users not to deploy generated binaries into security-critical or production environments.

---

## Architecture

```mermaid
flowchart LR
  WS["Optional Rattle Workspace"] --> Verify["srx-verify (Out-of-Process)"]
  Verify --> T0["rattle/ Compiler (requires and ensures)"]
  T0 --> AnTT["antt/ Cubical Proof Checker"]
  AnTT --> X86["x86-model/ (Linux x86-64-v3)"]
  T0 --> Cache["srx-oracle.db (ast_hash and spec_hash)"]
  Cache --> Env["VerificationEnvelope"]
```

* Keeping Rattle strictly outside Sharbh's core preserves stable Rust (`Edition 2024`, Rust `1.100.x`, rolling MSRV `1.92.0+`) and macOS ARM64 portability.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`pushed 2026-12-17`):** Upstream `anthropics/rattle` holds `22,496` GitHub stars under `Apache-2.0` (folder-specific license exceptions) as an unmaintained research preview.
* **Coupled language and prover:** Ships `rattle/` (Polonius-style borrow-checked dependent types with `requires`/`ensures`) alongside `antt/` (Cartesian cubical proof checker).
* **Formal machine model (`x86-model/`):** Encodes x86-64-v3 instruction semantics and a Linux process model in Lean and AnTT targeting contract-to-byte verification.
* **Agent-guided authoring:** Bundles root `AGENTS.md` and `SKILL.md` files teaching coding agents syntax rules, proof idioms, and build commands.
* **Preview limitations:** Explicitly documents known proof holes, parser edge cases, zero third-party audits, no external PR intake, and Linux x86-64-only output.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `rattle/` compiler | Toolchain | Compiles dependent-type Rust-like code to Linux x86-64. | Invoked out-of-process inside `srx-sandbox` only. |
| `antt/` proof checker | Verifier | Checks explicit cubical proof terms without external SMT. | Cached by `(ast_hash, spec_hash, solver_version, flags)`. |
| `x86-model/` | Semantics | Models x86-64-v3 and Linux process behavior (Lean + AnTT). | Optional external check; Lean not bundled inside `srxd`. |
| `AGENTS.md` / `SKILL.md` | Agent docs | Teaches LLMs Rattle syntax and proof construction rules. | Pattern reference only; zero un-audited code vendored. |
| `srx-oracle.db` tag | Provenance | Upstream warns against production/security-critical use. | Tagged strictly as research-preview signal in envelope. |

---

## Developer Workflow Analysis

1. **Author contracts and code:** In an optional Linux x86-64 Rattle workspace, developers or agents write `requires`/`ensures` contracts guided by `AGENTS.md`/`SKILL.md`.
2. **Check proofs in `antt/`:** Run the cubical checker out-of-process inside `srx-sandbox` with deterministic term-checking diagnostics.
3. **Cache result hash:** `srx-verify` caches pass/fail outputs in `srx-oracle.db` keyed by `(ast_hash, spec_hash, solver_version, flags)`.
4. **Preserve stable Rust core:** Sharbh tags Rattle outputs as research-preview signals and keeps all ADE runtime crates on stable Rust (`Edition 2024`, macOS ARM64 + Linux).

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,496` GitHub stars, pushed `2026-12-17`, SPDX license `Apache-2.0` (`anthropics/rattle`).
* **Maintenance state:** Unmaintained research preview released December 17, 2026; external pull requests are not accepted.
* **Benchmark note:** Sharbh contains no measured incremental proof-check latency benchmark between Rattle/AnTT and `Verus` or `Kani` on equivalent contracts.
* **Ecosystem isolation:** Lacks crates.io interoperability, package registry tooling, and mature standard-library bindings for async I/O, TLS, or GUI rendering.
* **Comparison baseline:** Production Rust projects continue targeting `Verus`, `Kani`, `Miri`, and `cargo-fuzz` rather than migrating away from `rustc` and `LLVM`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Unmaintained preview risk:** Known proof holes, parser edge cases, and zero security audits disqualify Rattle as a production host language.
* **Platform restriction:** Linux x86-64 target limitation blocks native macOS Apple Silicon (ARM64) desktop ADE builds.
* **Folder-specific license exceptions:** While repository metadata shows `Apache-2.0`, individual folders contain exceptions requiring manual audit before vendoring.
* **High proof-authoring friction:** Complex systems data structures and OS FFI boundaries demand substantial dependent-type proof effort beyond routine Rust.
* **Misplaced trust hazard:** Treating un-audited research-preview proof outputs as production security guarantees creates false assurance.

---

## SWOT Analysis

* **Strengths:** Bold end-to-end contract-to-x86-64 verification architecture (`22,496` stars), deterministic `antt/` checker avoiding SMT timeouts, and practical bundled `AGENTS.md`/`SKILL.md` authoring patterns.
* **Weaknesses:** Unmaintained research preview, known proof holes, zero security audits, Linux x86-64-only output, folder-specific license exceptions, and no crates.io ecosystem.
* **Opportunities:** Gives Sharbh researchers a concrete reference for deterministic proof diagnostics and contract-guided agent prompting.
* **Threats:** Misinterpreting un-audited research-preview passes as production guarantees creates severe false assurance; folder exceptions risk `MIT` contamination.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Research-preview pass badges mistaken for audited formal guarantees. | Tag Rattle results explicitly as research-preview in `VerificationEnvelope`. |
| Tampering | Known proof holes or parser edge cases allow unsound proofs through. | Keep Rattle strictly advisory; rely on `Verus`/`Kani`/`Miri` for prod. |
| Repudiation | External CLI checks detach from workspace revision provenance. | Cache `(ast_hash, spec_hash, solver_version, flags)` in `srx-oracle.db`. |
| Information Disclosure | External Lean/tooling setups outside sandbox could touch host files. | Run user-installed Rattle strictly inside `srx-sandbox`. |
| Denial of Service | Slow proof elaboration stalls interactive editor rendering loops. | Keep proof checks async out-of-process off the `<16 ms` UI path. |
| Elevation of Privilege | Un-audited emitted binaries run unsandboxed on Linux hosts. | Never run preview output in production or privileged host contexts. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Rattle / AnTT (preview) | Production Rust (`Verus`/`Miri`) | Sharbh (`srx-verify` Out-of-Process) |
| --- | --- | --- | --- |
| License | `Apache-2.0` + folder exceptions | `MIT` / `Apache-2.0` | Core `MIT` (zero Rattle/Lean bundled) |
| Maintenance status | Unmaintained Dec 2026 preview | Active production toolchains | Stable Rust `1.100.x` (MSRV `1.92.0+`) |
| Target OS / arch | Linux x86-64 only | Linux + macOS ARM64/x86_64 | Native macOS ARM64 + Linux |
| Proof trust level | Known holes; un-audited | Industrial systems use (`Verus`) | Tags preview signals clearly |
| Ecosystem / crates.io | None | Full Cargo / crates.io | Full Cargo / crates.io |
| Operating cost / TCO | Extreme proof effort; high risk | Focused leaf-crate investment | Zero host-language migration cost |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Formal-methods researcher:** Needs an inspectable monorepo pairing borrow-checked dependent types, cubical checking, and x86-64 semantics.
* **Production Rust engineer:** Needs audited verification (`Verus`, `Kani`, `Miri`, `cargo-fuzz`) working on macOS ARM64 and crates.io today.
* **Security auditor:** Needs un-audited preview outputs separated visibly from production verification claims in `VerificationEnvelope`.
* **Switching friction and migration:** Keeping Rattle optional and out-of-process avoids any rewrite cost for stable Rust workspaces.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| False security assurance | Treating preview proof output as audited guarantee | Unsound binary deployed to prod | Critical | Tag Rattle envelopes strictly as un-audited research-preview signals. |
| macOS ARM64 build break | Toolchain emits Linux x86-64 binaries only | Apple Silicon users blocked | High | Keep Sharbh ADE core on stable Rust supporting ARM64 + Linux. |
| License exception leak | Vendoring folders with custom exception terms | Compliance violation in `MIT` core | High | Zero bundling or vendoring of Rattle, AnTT, or Lean files. |
| UI frame budget stall | Running slow proofs synchronously in editor loop | Editor drops below `<16 ms` target | Medium | Execute all proof checks asynchronously out-of-process in `srx-verify`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Formal-methods researchers and systems-verification engineers who study dependent types, cubical proof assistants, and x86-64 machine models. |
| **Positioning & Messaging** | Research preview that pairs a Polonius borrow-checked language (`rattle/`), Cartesian cubical checker (`antt/`), and formal Linux `x86-model/`. |
| **Distribution & Acquisition Channels** | Organic viral reach on GitHub (`27,769` stars under `anthropics/rattle`) plus bundled root `AGENTS.md` and `SKILL.md` agent guides. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` source monorepo with folder-specific license exceptions; unmaintained December 2026 preview with zero commercial SaaS tiers. |
| **Sales Motion & Adoption Loop** | Zero sales motion; developers clone the monorepo, run `rattle/` and `antt/` via CLI, and test AI-authored proofs on Linux x86-64. |
| **Ecosystem, Partnerships & Moats** | Anthropic research brand authority, deterministic non-SMT cubical checks, and Lean cross-models, offset by zero crates.io interoperability. |
| **Retention, Expansion & Risks** | Unmaintained preview status, known proof holes, zero third-party audits, and Linux x86-64 lock-in block macOS ARM64 and production retention. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position Rattle as an optional `Interop` oracle inside `srx-verify`. Run user-installed tools out-of-process inside `srx-sandbox` only when a workspace opts in.
* **Zero-lock-in path to native workflows:** Cache `(ast_hash, spec_hash, solver_version, flags)` in `srx-oracle.db` and tag `VerificationEnvelope` outputs as research-preview signals. Route production Rust verification to `Verus`, `Kani`, `Miri`, and `cargo-fuzz`.
* **Clear boundary messaging:** Keep Sharbh's `Apache-2.0` core on stable Rust (`Edition 2024`, rolling MSRV `1.92.0+`) for macOS ARM64 and Linux (`ADR-0007`, `ADR-0009`). Never vendor un-audited Rattle, AnTT, or Lean files.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates a concrete monorepo pairing a Rust-like borrow-checked language, a cubical proof checker (`antt/`), and a formal x86-64/Linux model (`x86-model/`).
* Provides bundled `AGENTS.md`/`SKILL.md` patterns showing how formal contracts guide iterative AI code generation.

### How Sharbh Outperforms or Uses It
* **External target and oracle (`Interop` only):** Inside workspaces explicitly using Rattle, `srx-verify` invokes user-installed tooling out-of-process inside `srx-sandbox`, caching results by `(ast_hash, spec_hash, solver_version, flags)` in `srx-oracle.db`.
* **Stable pure-Rust core:** Sharbh remains written in stable Rust (`1.100.x`, rolling MSRV `1.92.0+`) with native macOS ARM64 and Linux support.
* **Clear envelope reporting:** Maps verified and failed `requires`/`ensures` obligations into `VerificationEnvelope` while tagging Rattle outputs as research-preview signals rather than audited guarantees.

### Structural Weaknesses Sharbh Refuses to Inherit
* No core ADE runtime, daemon, or UI dependency on an unmaintained x86-64 Linux research preview.
* No bundling of Rattle, AnTT, or Lean artifacts with un-audited folder-level license exceptions inside Sharbh's `Apache-2.0` core.
* No blocking of interactive editor rendering (`<16 ms` budget) by slow proof checks.

---

## Primary Sources

* [anthropics/rattle GitHub repository](https://github.com/anthropics/rattle)
* [Rattle announcement and research-preview notes](https://github.com/anthropics/rattle#readme)
* [AnTT cubical proof checker directory](https://github.com/anthropics/rattle/tree/main/antt)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8D, 14, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [ADR-0009: Two-Track Architecture](../../adr/0009-shulini.md)
