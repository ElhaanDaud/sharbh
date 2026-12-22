# Blood (`anomalyco/blood`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anomalyco/blood](https://github.com/anomalyco/blood)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Self-hosting memory-safe systems language (`LLVM 18` native backend + `WebAssembly`/`WASI`), algebraic effects, refinement types, content-addressed definitions (no garbage collector, zero `unsafe`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Blood** (`anomalyco/blood`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/blood` | SPDX `MIT` | stars `2,748` | pushed `2026-12-13` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Self-hosting `Blood` compiler CLI targeting native `LLVM 18` and `WASI`/`WASM`. |
| **TUI** | None | Compiler `stdout` diagnostics only. |
| **Desktop GUI** | None | No standalone desktop ADE. |
| **IDE** | Partial | Emerging editor/`LSP` tooling far smaller than `rust-analyzer`. |
| **Web** | Partial | Emits `WASM` modules; no first-party hosted web IDE. |
| **Mobile** | None | No mobile IDE or compiler target. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dual backend targets:** Builds native executables via `LLVM 18` plus sandboxed `WASM`/`WASI` modules for `wasmtime`.
* **Effect handler discipline:** Functions calling I/O or host ops must declare or handle matching algebraic effect types.
* **Related lineage:** Earlier `jkindrix/blood` repos carry `MIT OR Apache-2.0`; Sharbh tracks `anomalyco/blood` (`MIT`).
* **Experimental lifecycle:** Compiler, stdlib, and diagnostics shift fast without Rust's stability guarantees.

---

## Core Concepts and Technical Mechanisms

`Blood` (`anomalyco/blood`, `MIT`, `2,605` stars) is a self-hosting zero-`unsafe` systems language compiling to `LLVM 18` native code and `WASM`/`WASI` with algebraic effects, refinement types, and content-addressed definitions.

* **Zero `unsafe` escape hatch:** Drops both tracing GC and `unsafe`, using value semantics and generational memory refs instead of lifetimes.
* **Typed algebraic effects:** Declares I/O, state, errors, and capabilities inside function signatures handled in user code.
* **Refinement types:** Encodes bounds and domain rules (like array ranges) inside compile-time-checked types.
* **Multiple dispatch:** Picks implementations dynamically across all argument types (`Julia`-inspired).
* **Content-addressed definitions:** Keys functions and types by cryptographic `AST`/semantic hash (`Unison`-style), ending rename drift.
* **Fast incremental re-checks:** Targets millisecond checks for tight editor and agent edit loops.
* **`LLVM 18` native backend:** Compiles optimized native machine code for CLI tools and servers.
* **`WebAssembly`/`WASI` target:** Emits effect-bounded guest modules runnable directly inside `wasmtime`.
* **Self-hosting bootstrap:** Compiles `Blood` with itself, targeting byte-identical bootstrap binaries.
* **Permissive `MIT` license:** Aligns cleanly with `WASI` guest testing and proof-cache design study.

```mermaid
flowchart LR
  Src["Blood Source (Effects + Refinements + Zero unsafe)"] --> Hash["Content-Addressed AST / Semantic Hash"]
  Hash --> Check["Type / Effect / Refinement Checker"]
  Check --> LLVM["LLVM 18 Native Machine Code"]
  Check --> WASI["WebAssembly / WASI Guest Module"]
  WASI --> Host["Sharbh srx-wasm (wasmtime + fuel Caps)"]
```

---

## Release Notes and Feature Evolution

* **Self-hosting `LLVM 18` + `WASI` language:** Paired zero-`unsafe` generational refs with algebraic effects and content-addressed hashing.
* **Snapshot (`2,605` stars, pushed `2026-12-13`):** Active `MIT` repo separate from earlier `jkindrix/blood` research lineage.
* **Sharbh intake status (verified `2026-12-20`):** Optional target language and `WASI` guest **`Interop`** inside `srx-wasm`; host stays stable `Rust`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Concept | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `LLVM 18` native target | Compiler | Builds standalone native binary | External compiler only |
| `WASM`/`WASI` target | Compiler | Emits capability-bounded guest | Runs inside `srx-wasm` |
| Algebraic effect types | Language | Forces explicit I/O capabilities | Mirrors `Cedar` grants |
| Content-hash key | Compiler | Avoids rename/whitespace rebuild | Reused in `srx-oracle.db` |
| `fuel` + memory cap | Host | Stops guest DoS / OOM | Mandatory in `srx-wasm` |

---

## Developer Workflow Analysis

1. **Keep host in stable `Rust`:** `srxd` stays on `Rust 1.100.x` (MSRV `1.92.0+`) for crate ecosystem and ABI stability.
2. **Author `Blood` externally:** Developers run the external `Blood` compiler/`LSP` inside Sharbh worktrees.
3. **Run `WASI` guests safely:** Execute compiled `WASM` in `srx-wasm` (`wasmtime 48.0.x` LTS) with `fuel` and linear-memory caps.
4. **Reuse content-hash cache:** `srx-oracle.db` keys proofs by `(ast_hash, spec_hash, solver_version, flags)` skipping rename rebuilds.
5. **Gate effects via `Cedar`:** Outer OS/`WASI` sandboxing still enforces every external capability regardless of guest safety.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,605` GitHub stars, pushed `2026-12-13`, license `MIT`.
* **Ecosystem gap:** Library, debugger, profiler, and IDE tooling lag stable `Rust` (`1.100.x`, rolling MSRV `1.92.0+`).
* **Benchmark note:** Sharbh holds no measured compile-speed or runtime comparison between `Blood` (`LLVM 18`) and stable `Rust` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Immature library ecosystem:** Cannot replace `tokio`, `rustls`, `wasmtime`, `tree-sitter`, `cedar-policy`, `rusqlite`, `iroh`, or `wgpu`.
* **Tooling/debugger gap:** Fewer profilers, fuzzers, IDE tools, and ABI guarantees than stable `Rust`.
* **Runtime check cost:** Generational refs add runtime checks vs. `Rust`'s zero-cost static borrow checks.
* **Compiler packaging burden:** Embedding an experimental self-hosting compiler stalls cross-platform builds.
* **Language safety != sandbox:** Safe guest code still needs `wasmtime`/`srx-sandbox` caps against DoS and host-call abuse.
* **CVEs and advisories:** No specific NVD CVE identifier is verified as of `2026-12-20`; experimental maturity and unmetered guests dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero `unsafe` + algebraic effects + refinements + content hashing in `MIT` (`2,605` stars); clean `WASI` guest target. |
| **Weaknesses** | Immature ecosystem; smaller debugger/LSP suite; runtime generational checks; experimental ABI churn. |
| **Opportunities** | Reuse content-addressed hashing in `srx-oracle.db` and run `Blood` `WASM` guests inside `srx-wasm` (`FF-FRM-003`). |
| **Threats** | Premature rewrite off stable `Rust` losing audited crates, or trusting language safety without OS/`WASI` sandboxes. |

### Strategic Takeaways

* **SO:** Run `Blood`-compiled `WASM` inside `srx-wasm` (`wasmtime 48.0.x` LTS, `fuel` + memory caps) (`FF-FRM-003`).
* **WO:** Apply content-addressed hashing in `srx-oracle.db` keyed by `(ast_hash, spec_hash, solver_version, flags)` (`ADR-0001`, `ADR-0002`).
* **ST:** Keep outer `Cedar`/`AgentPolicyGate` and OS/`WASI` sandboxes mandatory (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never replace stable `Rust` as host language or link an experimental compiler inside `srxd` (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Blood` (`MIT` `Interop`) | `Fire` (`MIT` `Interop`) | Stable `Rust` (`1.100.x`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS) | `MIT` (`$0` OSS) | `MIT`/`Apache-2.0` (`$0`) | Stable `MIT` core |
| **Idle Footprint** | External `LLVM 18` compiler | External `Zig`-linked CLI | Native binary `<50 MB` | Low idle RSS |
| **Offline / Air-Gap** | Full offline post-install | Full offline post-fetch | Full `AirgapLocal` | Local-first |
| **Crate Ecosystem** | Early experimental | Tiny pre-`1.0` | Production-grade audited | Zero rewrite risk |
| **Sharbh Status** | Optional `WASI` guest `Interop` | Optional `WASI` guest | Host ADE language | Proof-hash lesson |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Language Researcher** | Run effect-typed `WASI` plugins. | Needs safe `fuel`-capped host. | Zero; drop into `srx-wasm`. | `wasmtime 48.0.x` LTS. |
| **ADE Architect** | Skip redundant proof checks. | Renames bust naive caches. | Zero; hash-keyed cache. | `srx-oracle.db` keys. |
| **Systems Engineer** | Ship reliable production ADE. | Experimental stdlib churns. | Zero; stay on stable `Rust`. | Audited crate graph. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Confused repo (`jkindrix` vs `anomalyco`). | Explicit repo pin. | Verify `anomalyco/blood` origin. |
| **Tampering** | Altered bootstrap compiler binary. | Self-host reproducibility. | Pin compiler release digests. |
| **Repudiation** | Disputed cached proof hit. | Content-hash key tuple. | Store full key inside receipt. |
| **Information Disclosure** | Guest reads ungranted host file. | Effect types + `wasmtime`. | Zero ambient FS grants. |
| **Denial of Service** | Guest loop / memory exhaustion. | `srx-wasm` `fuel` + mem cap. | Abort guest on limit hit. |
| **Elevation of Privilege** | Unsafe native binary runs bare. | `WASM` target preferred. | Confine native in `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Guest language safety trusted alone** | High | Medium | Host DoS / call abuse | Sandbox policy check | Enforce `wasmtime` `fuel` + `Cedar`. |
| **Compiler ABI churn breaks builds** | Medium | High | Broken plugin compile | Version check | Keep compiler external to `srxd`. |
| **Generational check hot-loop drag** | Low | Medium | Slower micro-kernel | Bench compare | Use native `Rust` on hot paths. |
| **Missing `LLVM 18` toolchain** | Low | High | Native build fails | `srx doctor` probe | Target `WASI` or skip native. |
| **Premature host language rewrite** | Critical | Low | Lost audited crates | Architecture ADR | Keep Track A on stable `Rust`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Programming-language researchers, formal-methods developers, and `WASM`/`WASI` plugin authors seeking zero-`unsafe` memory safety with algebraic effects and refinement types. |
| **Positioning & Messaging** | Self-hosting `MIT` systems language (`LLVM 18` + `WASM`/`WASI`) replacing manual lifetimes and `unsafe` blocks with generational refs, effect handlers, and content-addressed `AST` definitions. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`anomalyco/blood`, `2,748` stars, pushed `2026-12-13`), self-hosting compiler binaries, and `WASI` guest target workflows (`jkindrix/blood` earlier lineage tracked separately). |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` compiler and language specification with zero commercial SaaS or enterprise licensing tiers (`Undisclosed` commercial plans). |
| **Sales Motion & Adoption Loop** | Language adopters test experimental `Blood` toolchains on `WASI` guest modules or content-addressed incremental builds while tracking rapid compiler and stdlib iteration. |
| **Ecosystem, Partnerships & Moats** | Novel combination of zero-`unsafe` generational refs, typed algebraic effects, refinement bounds, and `Unison`-style content hashing inside an `MIT` codebase. |
| **Retention, Expansion & Risks** | Immature stdlib, debugger, and `LSP` ecosystem compared with stable `Rust` (`1.100.x`, rolling MSRV `1.92.0+`), generational runtime check costs, and experimental ABI churn. |

### Sharbh Counter-GTM Playbook

* Position `Blood` as an optional external target language and `WASI` guest `Interop` inside `srx-wasm`. Apply `wasmtime 48.0.x` LTS `fuel` and linear-memory caps (`ADR-0001`, `ADR-0006`, `FF-FRM-003`).
* Study `Blood`'s content-addressed hashing to key `srx-oracle.db` proofs by `(ast_hash, spec_hash, solver_version, flags)`. Keep developers anchored on stable `Rust` for host systems (`ADR-0002`, `ADR-0004`, `ADR-0009`).
* Enforce clear boundaries: never link an experimental self-hosting compiler into `<50 MB` `srxd`. Always wrap `WASI` guests in `Cedar`/`AgentPolicyGate` and `srx-sandbox` (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines zero `unsafe`, typed algebraic effects, refinement types, and content-addressed hashing in one `MIT` systems language.
* Fits auditable, effect-bounded `WASI` guest plugins cleanly.
* Fast incremental re-checks support tight coding-agent edit loops.

### How Sharbh Outperforms or Uses It

* **Optional target language and `WASI` guest (`Interop`):** External `Blood` compiler/`LSP` runs inside worktrees; emitted `WASM` runs inside `srx-wasm` (`wasmtime 48.0.x` LTS) with `fuel` and linear-memory caps (`ADR-0001`, `ADR-0006`, `FF-FRM-003`).
* **Proof-cache architecture reuse:** Content-addressed hashing directly informs `srx-oracle.db` cache keys—`(ast_hash, spec_hash, solver_version, flags)`—skipping re-checks on whitespace or rename edits (`ADR-0002`, `ADR-0004`).
* **Capability alignment:** Mirrors `srx-sandbox` capability passing (`psychoscript` removed per `ADR-0007`), requiring explicit `Cedar` / `AgentPolicyGate` grants (`ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No replacement of stable `Rust` (`1.100.x`, MSRV `1.92.0+`) as Sharbh's host language (`ADR-0003`, `ADR-0008`).
* No external self-hosting compiler linked inside `srxd`.
* No assumption that guest memory safety removes the need for OS or `WASI` sandboxing.

---

## Primary Sources

* [anomalyco/blood GitHub repository](https://github.com/anomalyco/blood)
* [MIT License text](https://opensource.org/license/mit)
* [LLVM Project documentation (LLVM 18)](https://llvm.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
* [ADR-0009: Two-Track Architecture](../../adr/0009-shulini.md)
