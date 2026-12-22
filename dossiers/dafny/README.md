# Dafny

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [dafny-lang/dafny](https://github.com/dafny-lang/dafny)
* **Access & License:** Open-source (`NOASSERTION` SPDX on GitHub API; repo distributes MIT-licensed toolchain with Boogie and Z3 backends)
* **Language / Stack:** C# / .NET toolchain lowering to Boogie IVL and Z3 SMT solver; compiles verified code to C#, Java, JavaScript, Python, Go, and Rust (`-t:rs`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dafny** (`dafny-lang/dafny`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dafny-lang/dafny` | SPDX `NOASSERTION` | release `v4.11.0` | stars `3,760` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `dafny` CLI (`verify`, `build`, `run`, `resolve`, `format`, `server`). |
| **TUI** | None | No dedicated terminal UI; emits line-numbered compiler diagnostics and verification summaries. |
| **Desktop GUI** | None | No standalone GUI application. |
| **IDE** | Full | Official VS Code extension backed by `dafny server` (`LSP`) with inline proof-status gutters and counterexample views. |
| **Web** | Partial | External browser playgrounds and tutorial sandboxes exist; no first-party hosted production IDE. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Target selection flags:** `-t:rs`, `-t:cs`, `-t:go`, `-t:py`, `-t:js`, and `-t:java` pick the compilation backend; `dfyconfig.toml` stores project-level verification and compiler options.
* **Solver tuning flags:** `--verification-time-limit`, `--solver-option`, `--cores`, `--resource-limit`, and `--boogie-filter` control Z3 determinism, resource accounting, and parallel VC solving.
* **Resource-count determinism:** `--resource-limit` (`rlimit`) replaces wall-clock timeouts in CI so proof stability stays independent of CPU load.
* **Packaging wrappers:** Distributed via `.NET` tools (`dotnet`), Homebrew, Nix, GitHub release archives, and `dafny_runtime` on `crates.io` for generated Rust crates.

---

## Core Concepts and Technical Mechanisms

`Dafny` (`v4.11.0`, `3,752` stars, SPDX `NOASSERTION` / `MIT` toolchain) is a verification-aware programming language for correctness-by-construction. Developers write executable code alongside mathematical specifications, and the verifier discharges proof obligations statically before code generation.

* **First-class specification clauses:** Embeds `requires` preconditions, `ensures` postconditions, `invariant` loop predicates, `decreases` termination metrics, and `reads`/`modifies` framing clauses directly in source files.
* **Ghost code separation:** Marks lemmas, helper predicates, and verification state as `ghost` so the compiler erases proof-only logic from emitted target binaries.
* **Boogie IVL lowering:** Translates typed Dafny ASTs into `Boogie`, an intermediate verification language that generates structured verification conditions (`VCs`).
* **`Z3` SMT solving:** Encodes `Boogie` `VCs` into first-order logic queries discharged by `Z3`; counterexamples map back to failing lines, assertions, or loop invariants.
* **Automated trigger inference (`:|` in `v4.11.0`):** Computes triggers automatically for quantified proof obligations produced by binding/such-that (`:|`) constructs, reducing manual annotation burden.
* **Enhanced witness guessing:** Improves heuristics in `v4.11.0` for existential witness checks inside `:|` assignment statements.
* **Expanded standard libraries:** Adds four new standard library modules in `v4.11.0` covering recurring verification patterns.
* **Rich mathematical types:** Provides unbounded mathematical integers, reals, bit-vectors, sets, sequences, multisets, maps, and inductive datatypes with pattern matching.
* **Multi-language compilation:** Compiles verified Dafny modules to `C#`, `Java`, `JavaScript`, `Python`, `Go`, and `Rust` (`-t:rs`) backed by target runtime libraries such as `dafny_runtime`.
* **Built-in `LSP` server:** Ships `dafny server` implementing the Language Server Protocol for continuous inline verification diagnostics in VS Code and other editors.
* **Incremental verification caching:** Caches unchanged verification conditions across edits to skip re-solving unaffected modules.

```mermaid
flowchart LR
  Src["Dafny Source (.dfy)"] --> FE["Parser, Resolver, Typechecker"]
  FE --> Boogie["Boogie IVL (VC Generation)"]
  Boogie --> Z3["Z3 SMT Solver"]
  Z3 --> Diag["LSP Diagnostics / Counterexamples"]
  FE --> Codegen["Target Compiler (-t:rs / -t:go / -t:cs)"]
  Codegen --> Out["Target Module + dafny_runtime"]
```

---

## Release Notes and Feature Evolution

* **`v4.11.0` (`3,752` stars, pushed `2026-12-20`):** Added automated `:|` trigger inference, enhanced witness guessing, and four new standard library modules.
* **Rust backend (`-t:rs`):** Emits generated Rust backed by `dafny_runtime` on `crates.io`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** only; keep `.dfy` modules and `dafny_runtime` in isolated leaf sub-crates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `dfyconfig.toml` | Repo config | Verification & compiler defaults | Tracked per `.dfy` leaf crate |
| `-t:rs` | CLI flag | Compiles `.dfy` to Rust + `dafny_runtime` | Leaf sub-crate only |
| `--resource-limit` (`rlimit`) | Solver flag | Deterministic proof budget in CI | Required over wall-clock timeout |
| `dafny server` | `LSP` mode | Continuous inline proof diagnostics | External `LSP` `Interop` |
| `--boogie-filter` | CLI flag | Scopes verification to named symbols | Fast local edit loop |

---

## Developer Workflow Analysis

1. **Specification authoring:** Engineer writes `.dfy` code plus `requires`/`ensures`/`invariant` clauses with inline `dafny server` `LSP` feedback.
2. **Deterministic CI proof:** CI runs `dafny verify --resource-limit` to avoid load-sensitive Z3 timeouts.
3. **Leaf-crate emission:** `dafny build -t:rs` emits Rust into a leaf crate whose `.dfy` hash, Dafny version, and Z3 result are recorded inside `VerificationEnvelope`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,752` GitHub stars, release `v4.11.0`, pushed `2026-12-20`, SPDX `NOASSERTION` on GitHub API (inspect upstream `LICENSE.txt` and bundled notices).
* **Solver backend dependency:** Every proof run invokes `Z3` over `Boogie` `VCs`; proof latency varies widely with quantifier instantiation and `rlimit` settings.
* **Benchmark note:** No Sharbh-internal runtime or compile-time benchmark compares Dafny `-t:rs` against `Verus` or `Kani` yet (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Cannot verify existing idiomatic Rust:** Requires authoring algorithms in `.dfy` rather than annotating existing Rust crates directly (unlike `Verus` or `Kani`).
* **Heavy `.NET` SDK dependency:** Installing Dafny requires the C# / `.NET` runtime alongside `Boogie` and `Z3`, adding substantial disk and memory overhead.
* **Non-idiomatic generated Rust:** Output from `-t:rs` depends on `dafny_runtime` wrapper types rather than zero-cost borrows, slices, and standard Rust enums on hot paths.
* **Quantifier instability:** `Z3` quantifier-instantiation loops cause brittle timeouts and version-sensitive proof regressions without careful triggers or `--resource-limit` tuning.
* **SPDX `NOASSERTION` metadata gap:** GitHub API reports `NOASSERTION`; downstream compliance pipelines must inspect upstream license files explicitly rather than assuming auto-classification.
* **CVE status:** `Undisclosed` in repo snapshot; monitor `.NET`, `Boogie`, and `Z3` advisories in external CI images.

---

## SWOT Analysis

* **Strengths:** Mature correctness-by-construction ergonomics; `v4.11.0` trigger inference for `:|`; multi-target compilation (`C#`, `Java`, `Go`, `Py`, `JS`, `Rust`); built-in `LSP`.
* **Weaknesses:** Heavy `.NET` SDK runtime; non-idiomatic `dafny_runtime` Rust output; cannot verify existing Rust crates directly; `Z3` quantifier instability; SPDX `NOASSERTION`.
* **Opportunities:** Generate verified reference implementations inside leaf sub-crates tracked by `VerificationEnvelope` hashes.
* **Threats:** Unverified hand-edits to generated Rust silently break proof guarantees; `Z3`/Dafny bumps cause CI proof churn.

### Strategic Takeaways

* Keep `dafny` strictly out-of-process (`Interop`) for projects choosing `.dfy` specs; prefer `Verus`, `Kani`, `proptest`, `bolero`, and `Miri` for core Sharbh Rust crates.
* Bind `.dfy` source hashes, compiler version, and `--resource-limit` outcomes inside `VerificationEnvelope` to reject stale generated code.

---

## Competitive Positioning and TCO

| Dimension | `Dafny` (`v4.11.0` `.NET` + `Z3`) | `Verus` / `Kani` (Rust-native) | `proptest` / `bolero` / `Miri` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` toolchain (`NOASSERTION` API) | Permissive OSS (`$0`) | `MIT`/`Apache-2.0` (`$0`) | Core strictly `MIT` |
| **Runtime Deps** | `.NET` SDK + `Boogie` + `Z3` | Rust + solver (`Z3`/CBMC) | Pure Rust / Cargo | Zero `.NET` in `srxd` |
| **Verifies Existing Rust** | No (`.dfy` authoring required) | Yes (annotations / harnesses) | Yes (native Rust crates) | Idiomatic zero-cost Rust |
| **Multi-Target Codegen** | Yes (6 languages incl. `-t:rs`) | Rust only | Rust only | Leaf-crate interop |
| **Sharbh Status** | Optional `Interop` leaf tool | Preferred formal Rust lane | Daily inner-loop checks | Provenance-hashed |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Formal Spec Author** | Prove spec once, emit many langs. | Manual trigger tuning slows proofs. | High; `.dfy` rewrite required. | External `LSP` + `rlimit` CI. |
| **Core Rust Engineer** | Verify hot-path Rust invariants. | `dafny_runtime` adds wrapper overhead. | Zero; stay on `Verus`/`Kani`. | Zero-cost Rust default. |
| **Release Auditor** | Confirm generated code matches proof. | Hand-edits invalidate `.dfy` proofs. | Low; hash check in CI. | `VerificationEnvelope` check. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong Dafny/`Z3` binary alters proof verdict. | Version pinning in CI. | Record tool SHA/version in envelope. |
| **Tampering** | Developer hand-edits generated `-t:rs` file. | Codegen regeneration in CI. | Fail merge if `.dfy` hash mismatches. |
| **Repudiation** | Disputed verification pass after timeout. | `--resource-limit` determinism. | Store `rlimit` log in `VerificationEnvelope`. |
| **Information Disclosure** | Spec leaks internal protocol invariants. | Local offline `Z3` solving. | Keep sensitive `.dfy` specs local. |
| **Denial of Service** | `Z3` quantifier loop stalls CI runners. | `--verification-time-limit` / `rlimit`. | Enforce hard `rlimit` caps per module. |
| **Elevation of Privilege** | Unchecked `assume` / `axiom` bypasses proof. | Manual review & linter checks. | Reject unauthorized `assume` axioms. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hand-edit breaks proof validity** | Critical | Medium | Unverified production logic | `.dfy`/output hash check | Regenerate Rust from `.dfy` source. |
| **`Z3` quantifier timeout** | Medium | High | Flaky CI verification gate | `rlimit` failure report | Add explicit triggers / lemmas. |
| **`.NET` SDK missing on host** | Low | High | Local verify fails to run | `srx doctor` probe | Run `.dfy` checks in pinned CI image. |
| **Unsound `assume` axiom slip** | Critical | Low | Vacuous proof pass | Axiom grep / lint gate | Require proof review for every `assume`. |
| **`dafny_runtime` hot-path drag** | Medium | Medium | Extra alloc/wrapper cost | Criterion/Strobe perf check | Isolate generated code in leaf crate. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Formal specification authors, protocol designers, and high-assurance systems teams who prove correctness once and emit targets across six languages. |
| **Positioning & Messaging** | Mature correctness-by-construction language (`v4.11.0`) that combines `requires`/`ensures` contracts, ghost proofs, `Boogie`/`Z3` solving, and multi-target compilation (`-t:rs`, `-t:cs`, `-t:go`, `-t:py`, `-t:js`, `-t:java`). |
| **Distribution & Acquisition Channels** | GitHub (`dafny-lang/dafny`, `3,760` stars snapshot), `.NET` `dotnet` tool installs, Homebrew, Nix, VS Code `dafny server` (`LSP`), and `dafny_runtime` on `crates.io`. |
| **Pricing, Packaging & Monetization** | Free open-source toolchain (`MIT` repo distribution; `NOASSERTION` SPDX on GitHub API) with `Boogie` and `Z3` backends; no commercial SaaS gate. |
| **Sales Motion & Adoption Loop** | Language-centric adoption: write `.dfy` modules in VS Code `LSP`, stabilize CI with `--resource-limit`, then emit target crates backed by `dafny_runtime`. |
| **Ecosystem, Partnerships & Moats** | Deep academic and industry proof corpus, `v4.11.0` automated `:|` trigger inference, four new standard library modules, and `6`-language codegen breadth. |
| **Retention, Expansion & Risks** | Heavy `.NET` SDK weight, inability to verify existing idiomatic Rust directly, `Z3` quantifier instability, and non-idiomatic `dafny_runtime` wrapper overhead. |

### Sharbh Counter-GTM Playbook

* **Optional leaf bridge:** Invoke host-installed `dafny` strictly out-of-process (`FF-VER-002`) for repositories that opt into `.dfy` modules, keeping `.NET` out of `srxd` (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in native workflow:** Isolate `-t:rs` output inside leaf sub-crates tracked by `VerificationEnvelope` hashes. Run `Verus`, `Kani`, `proptest`, `bolero`, and `Miri` in `srx-verify` for hot-path Rust (`ADR-0002`, `ADR-0004`, `ADR-0005`).
* **Optional-tool boundary:** Keep core Sharbh Rust crates idiomatic and zero-cost without mandatory `.NET` toolchains or `dafny_runtime` wrappers (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature correctness-by-construction ergonomics combining executable code, specification clauses, termination proofs, and inductive lemmas in one language.
* Release `v4.11.0` reduces manual quantifier friction through automated trigger inference and witness guessing for `:|` constructs.
* Multi-target code generation lets one verified reference specification emit matching implementations across `C#`, `Java`, `Go`, `Python`, `JavaScript`, and `Rust`.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Invokes host-installed `dafny` strictly for repositories opting into `.dfy` specification modules. Zero `.NET` runtime enters Sharbh's default installation (`ADR-0001`, `ADR-0006`, `FF-VER-002`).
* **Leaf-crate provenance envelope:** Isolates generated Rust output inside a leaf sub-crate tracked by Sharbh's `VerificationEnvelope` recording `.dfy` source hash, Dafny version, and `Z3` status to catch unverified manual edits (`ADR-0004`, `ADR-0008`).
* **Prefer native Rust verification for core crates:** Uses `Verus`, `Kani`, `proptest`, `bolero`, and `Miri` inside `srx-verify` for core Sharbh crates that must stay idiomatic zero-cost Rust without `dafny_runtime` (`ADR-0002`, `ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No mandatory `.NET` SDK runtime dependency inside a pure-Rust ADE.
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
