# Fire (`justrach/firelang`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [justrach/firelang](https://github.com/justrach/firelang)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** AI-agent-native language compiling to native binaries (via `Zig` linker) and `WebAssembly` (`WASM` + `.d.ts`/JS wrappers), `requires`/`ensures` contracts, built-in `fire pkg` / `fire add` (`SHA-256`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fire** (`justrach/firelang`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `justrach/firelang` | SPDX `MIT` | release `v0.0.3.12` | stars `114` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fire` compiler and package CLI (`build`, `check`, `pkg`, `add`) for native and `WASM`. |
| **TUI** | None | Compiler stdout diagnostics only. |
| **Desktop GUI** | None | No standalone desktop ADE. |
| **IDE** | Partial | Early editor syntax tooling; far smaller than `rust-analyzer`. |
| **Web** | Full | Browser playground (`firelang.si`) running compiled `WASM` modules. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cross-platform linker:** Native builds call `Zig` for `Linux`, `macOS`, and `Windows` (`x64`/`arm64`).
* **Digest-verified packages:** `fire add` checks fetched packages against local `SHA-256` hashes before linking.
* **External solver hooks:** Formal checks call external `Z3` or `Lean 4` binaries (kept out-of-process).
* **Pre-`1.0` churn:** `v0.0.3.9` signals fast-moving grammar and stdlib changes unfit for core ADE crates.

---

## Core Concepts and Technical Mechanisms

`Fire` (`v0.0.3.9`, `MIT`, `113` stars) is an experimental agent-native language pairing `requires`/`ensures` contracts with `Zig`-linked native binaries, `WASM` modules, and `SHA-256`-checked packages.

* **Design-by-Contract clauses:** Embeds `requires` preconditions and `ensures` postconditions beside function signatures for automated checking.
* **Automated prover hooks:** Targets `Z3` and `Lean 4` workflows to prove behavioral equivalence before promoting optimizations.
* **Native + `WASM` targets:** Emits standalone binaries via `Zig` (`x64`/`arm64`) plus `WASM` modules with `.d.ts` and `JS` wrappers.
* **Zero heavy runtime:** Compiled artifacts run standalone with no `Python` or `JS` VM needed.
* **Built-in package tool (`fire pkg`):** `fire add` fetches small units (`ringkit`, `bytekit`, `debounce`) checked by `SHA-256` digests.
* **Agent-ready diagnostics:** Emits unambiguous compiler errors built for automated generate-check-refine loops.
* **Contract-locked optimization:** Structures tiny units so agents swap faster code while holding contract signatures fixed.
* **Interactive browser sandbox:** Runs compiled `WASM` modules live inside `firelang.si`.
* **Early prototype velocity:** `v0.0.3.9` (`113` stars, pushed `2026-12-20`) reflects active experimental churn.
* **Permissive `MIT` license:** Clean fit for optional `WASI` guest execution inside `srx-wasm`.

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Src["Fire Source (requires / ensures Contracts)"]
  Src --> Comp["fire Compiler + fire pkg (SHA-256)"]
  Comp --> Verify["Z3 / Lean 4 Verification (Tier 2 External)"]
  Comp --> Native["Native Binary (via Zig Linker)"]
  Comp --> WASM["WASM Module (+ .d.ts / JS Wrapper)"]
  WASM --> Host["Sharbh srx-wasm (wasmtime + fuel Caps)"]
```

---

## Release Notes and Feature Evolution

* **Contract-preserving optimization loop:** Built `requires`/`ensures` syntax, `Z3`/`Lean 4` hooks, and `SHA-256` `fire pkg` adds.
* **`v0.0.3.9` (`113` stars, pushed `2026-12-20`):** Active `MIT` pre-`1.0` release with `Zig` native and `WASM` backends.
* **Sharbh intake status (verified `2026-12-20`):** Optional target and `WASI` guest **`Interop`** inside `srx-wasm` (`fuel` + memory caps).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `fire build` / `check` | CLI cmd | Compiles native (`Zig`) or `WASM` | Discovered via `srx doctor` |
| `fire add` (`SHA-256`) | Pkg cmd | Verifies package digest locally | Supply-chain hygiene |
| `requires` / `ensures` | Syntax | Function contract clauses | Cached in `srx-verify` Tier 2 |
| `srx-wasm` `fuel` cap | Runtime | Stops infinite loops / OOM | Mandatory for guest `WASM` |
| Prover cache key | Sharbh | `(ast_hash, spec_hash, solver, flags)` | Skips repeat `Z3`/`Lean` runs |

---

## Developer Workflow Analysis

1. **Discover compiler optionally:** `srx doctor` detects external `fire` and `Zig` installs; nothing is bundled in `srxd`.
2. **Cache prover checks:** `srx-verify` Tier 2 runs `Z3`/`Lean 4` keyed by `(ast_hash, spec_hash, solver_version, flags)`.
3. **Run `WASM` safely:** Execute emitted `WASM` inside `srx-wasm` (`wasmtime 48.0.x` LTS) with strict `fuel` and memory caps.
4. **Generalize to mainstream code:** Apply the same propose-verify-bench-promote loop to `Rust`, `C`, `Python`, and `TS` via `srx-oracle` and `hyperfine`.
5. **Avoid forced rewrites:** Existing repos keep primary languages without porting into pre-`1.0` `Fire`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `113` GitHub stars, release `v0.0.3.9`, pushed `2026-12-20`, license `MIT`.
* **Adoption stage:** Very early experimental (`v0.0.3.9`, `113` stars) with limited library and debugger coverage.
* **Benchmark note:** Sharbh holds no measured execution-speed or proof-time comparison of `Fire` vs. `Rust` + `Verus` or `Kani` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Early-stage ecosystem:** Tiny library catalog, sparse debuggers, and unstable `0.0.x` grammar block core ADE use.
* **Heavy prover latency:** `Z3`/`Lean 4` calls add compile spikes and non-Cargo binary deps.
* **Narrow kernel sweet spot:** Fits small contract kernels better than large GUI, PTY, or daemon apps.
* **Unmetered `WASM` DoS risk:** Emitted `WASM` still needs `wasmtime` `fuel` and linear-memory caps to block loops or OOM.
* **`Zig` toolchain weight:** Native linking pulls an external `Zig` install outside `Cargo`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.0.3.9` as of `2026-12-20`; pre-`1.0` churn and unmetered guests dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` contract-first design (`113` stars, `v0.0.3.9`); `SHA-256` `fire pkg`; dual `Zig` native + `WASM` targets; zero heavy VM. |
| **Weaknesses** | Pre-`1.0` unstable grammar; tiny ecosystem; external `Zig`/`Z3`/`Lean 4` deps; narrow kernel scope. |
| **Opportunities** | Run `WASM` outputs in `srx-wasm` and port the propose-verify-bench loop to `Rust`/`C`/`Python`/`TS` (`FF-FRM-002`). |
| **Threats** | Rewriting stable services onto unstable `0.0.x` tooling and unmetered guest `WASM` causing hangs or OOM. |

### Strategic Takeaways

* **SO:** Discover `fire` via `srx doctor` and execute emitted `WASM` inside `srx-wasm` with `fuel` and memory caps (`FF-FRM-002`).
* **WO:** Apply the propose-verify-bench-promote loop to `Rust`, `C`, `Python`, and `TS` via `srx-oracle`, `bolero`/`proptest`, and `hyperfine` (`ADR-0001`, `ADR-0002`).
* **ST:** Cache `Z3`/`Lean 4` checks in `srx-verify` Tier 2 keyed by `(ast_hash, spec_hash, solver_version, flags)` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle experimental compilers or `Lean 4` toolchains inside `srxd` (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Fire` (`MIT` `Interop`) | `Rust` + `Kani`/`Verus` | `Sharbh srx-wasm` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS) | `MIT`/`Apache-2.0` (`$0`) | `MIT` core (`$0`) | Clean `MIT` core |
| **Idle Footprint** | External `fire` + `Zig` CLI | External `cargo` tools | `wasmtime 48.0.x` LTS | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline post-fetch | Full offline | Full `AirgapLocal` | Local-first |
| **Ecosystem Maturity** | Pre-`1.0` (`113` stars) | Mature production stack | LTS sandbox host | Low churn risk |
| **Sharbh Status** | Optional `WASI` guest `Interop` | Companion verifiers | Built-in `fuel` host | Zero rewrite tax |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Algorithm Optimizer** | Loop agents over proven kernels. | Unchecked edits break specs. | High to rewrite app; low in `Rust`. | Mainstream `srx-oracle` loop. |
| **Language Researcher** | Test `WASM` contract compilers. | Needs safe `WASM` runner. | Zero; run in `srx-wasm`. | `fuel` + memory caps. |
| **Rust Maintainer** | Avoid unstable `0.0.x` deps. | `fire` grammar shifts fast. | Zero; external only. | Zero compiler in `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered package in `fire add`. | Local `SHA-256` hash check. | Pin lock hashes in repo. |
| **Tampering** | Optimization breaks hidden spec. | `requires`/`ensures` checks. | Pair with blind `srx-oracle`. |
| **Repudiation** | Disputed prover pass result. | Cached prover key tuple. | Record proof digest in receipt. |
| **Information Disclosure** | Guest `WASM` reads host files. | `wasmtime` capability wall. | Grant zero unrequested dirs. |
| **Denial of Service** | Infinite loop inside guest `WASM`. | `srx-wasm` `fuel` + mem cap. | Abort cleanly on fuel exhaustion. |
| **Elevation of Privilege** | Native binary runs unconfined. | `WASM` target preferred. | Sandbox native runs in `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unmetered `WASM` hang/OOM** | High | Medium | Worker stall | `srx-wasm` `fuel` trap | Kill guest and report limit hit. |
| **Pre-`1.0` grammar breaks build** | Medium | High | Failed compile | Version pin check | Keep out of core ADE paths. |
| **Slow `Z3`/`Lean 4` verify spike** | Medium | High | Long agent wait | Tier 2 timeout | Cache by `(ast, spec, solver)`. |
| **Missing `Zig` linker locally** | Low | High | Native build fails | `srx doctor` probe | Target `WASM` or skip native. |
| **Spec gap passes bad speedup** | High | Medium | Wrong kernel promoted | Differential `proptest` | Pair with blind holdout tests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Language researchers, formal-verification engineers, and agent runtime builders who test `requires` and `ensures` contract loops on small algorithmic kernels. |
| **Positioning & Messaging** | Frames `Fire` (`justrach/firelang`, `MIT`) as an agent-native compiled language where `Zig` native builds and `WASM` modules hold fixed specs during optimization. |
| **Distribution & Acquisition Channels** | Distributes open source via GitHub (`114` stars, `v0.0.3.12`), the `firelang.si` browser `WASM` playground, and `fire pkg` / `fire add` (`SHA-256` verified units). |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` open-source software (`fire` CLI plus `.d.ts` and `JS` wrappers); commercial tiers or paid hosting remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses developer self-serve discovery: test kernels in `firelang.si`, install `fire` with external `Zig`, `Z3`, or `Lean 4`, and run generate-check-refine loops. |
| **Ecosystem, Partnerships & Moats** | Builds on external `Zig` cross-linking, `Z3`/`Lean 4` equivalence checks, and `SHA-256` digests in `fire pkg`; limited library breadth narrows its ecosystem moat. |
| **Retention, Expansion & Risks** | Pre-`1.0` grammar churn (`v0.0.3.9`–`v0.0.3.12`), sparse debuggers, external `Z3`/`Lean 4` compile latency, and unmetered `WASM` loop risks cap retention. |

### Sharbh Counter-GTM Playbook

* **Optional `WASI` guest compatibility:** Position `Fire` strictly as an optional `Interop` guest discovered by `srx doctor`. Execute emitted `WASM` inside `srx-wasm` (`wasmtime 48.0.x` LTS) with `fuel` and memory caps (`FF-FRM-002`).
* **Zero-lock-in path to mainstream code:** Apply the same propose-verify-bench-promote workflow to existing `Rust`, `C`, `Python`, and `TS` repositories through `srx-oracle`, `srx-verify` Tier 2 prover caching, `bolero`/`proptest`, and `hyperfine` (`ADR-0001`, `ADR-0002`, `ADR-0004`).
* **External boundary discipline:** Keep pre-`1.0` experimental compilers, `Zig`, `Z3`, and `Lean 4` outside `MIT` `srxd` archives so unstable grammar churn never stalls core ADE users (`ADR-0003`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Makes contract-preserving iterative optimization by chained AI agents a first-class primitive.
* `SHA-256`-verified package adds and dual native/`WASM` targets fit reproducible guest sandboxing.
* Permissive `MIT` license enables transparent evaluation and guest experiments.

### How Sharbh Outperforms or Uses It

* **Optional target and `WASI` guest (`Interop`):** Discovers `fire` via `srx doctor` without bundling it in Sharbh's `MIT` archives; runs `WASM` inside `srx-wasm` (`wasmtime 48.0.x` LTS, `fuel` + memory caps) and caches `Z3`/`Lean` inside `srx-verify` Tier 2 keyed by `(ast_hash, spec_hash, solver_version, flags)` (`ADR-0001`, `ADR-0006`, `FF-FRM-002`).
* **Generalized optimization for mainstream languages:** Applies the propose-verify-bench-promote loop to `Rust`, `C`, `Python`, and `TS` via `srx-oracle` blind holdouts, `bolero`/`proptest`, and `hyperfine`—no language rewrite needed (`ADR-0002`, `ADR-0004`, `ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No experimental compilers or heavy `Lean 4` toolchains linked into `srxd` (`ADR-0003`, `ADR-0008`).
* No forcing repos off `Rust`, `Python`, `TypeScript`, or `Go` for contract-checked optimization loops.
* No unmetered `WASM` guest runs lacking `fuel` and memory caps (`ADR-0007`).

---

## Primary Sources

* [justrach/firelang GitHub repository](https://github.com/justrach/firelang)
* [Fire language site and WASM playground](https://firelang.si/)
* [justrach/firelang releases (v0.0.3.9)](https://github.com/justrach/firelang/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 14, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
