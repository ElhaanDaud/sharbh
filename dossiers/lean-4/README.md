# Lean 4 (+ Pantograph / LeanDojo-v2)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [leanprover/lean4](https://github.com/leanprover/lean4)
* **Access & License:** `leanprover/lean4` **Apache-2.0**; `leanprover/Pantograph` **Apache-2.0**; `lean-dojo/LeanDojo-v2` **MIT** (supersedes deprecated original `LeanDojo`)
* **Language / Stack:** Lean 4 self-hosted parser/elaborator/LSP + small C++ trusted typechecker kernel (`TCB`) compiling via C (`clang`/`gcc`); `lake` build manager; `Pantograph` Lean 4 RPC server; `LeanDojo-v2` Python ML harness
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Lean 4 (+ Pantograph / LeanDojo-v2)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `leanprover/lean4` | SPDX `Apache-2.0` | release `v4.37.1` | stars `11,124` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `lean`, `lake`, `elan`, and `Pantograph` RPC binaries handle builds, checks, and proof search. |
| **TUI** | None | Standard CLI and `JSON` diagnostics; goal views live in editors or REPLs. |
| **Desktop GUI** | None | No standalone desktop app; relies on VS Code or Neovim Infoview plugins. |
| **IDE** | Full | Built-in `LSP` powers rich VS Code and Neovim Infoview goal-state views. |
| **Web** | Partial | Community web playgrounds (`Lean 4 Web`) run subsets externally in browsers. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Toolchain manager:** `elan` reads `lean-toolchain` files to pin exact `Lean 4` release tags per repo.
* **Prebuilt cache fetch:** `lake exe cache get` downloads precompiled `mathlib4` `.olean` archives to skip hours of local builds.
* **Axiom check gate:** Running `#print axioms <theorem>` fails checks if `sorryAx` or unexpected axioms remain.
* **`Pantograph` vs. `LSP`:** Tree-search agents prefer `Pantograph` over raw `LSP` because it exposes immutable goal states for safe branching.

---

## Core Concepts and Technical Mechanisms

`Lean 4` (`v4.37.1`, `Apache-2.0`) is a dependently typed theorem prover and language built around a small `C++` trusted computing base (`TCB`) kernel that type-checks every proof term independently.

* **Small soundness kernel:** Elaborates tactic scripts into proof terms checked by the `C++` `TCB`, rejecting unsound steps regardless of model confidence.
* **Native build tool (`lake`):** Manages package dependencies (`mathlib4`), `.olean` caches, and `elan`-pinned toolchains.
* **Prebuilt cache fetch:** `lake exe cache get` pulls compiled `.olean` binaries for faster project startup.
* **Machine RPC (`Pantograph`):** Exposes immutable proof-state trees, metavariables, tactics, branching, and backtracking for agent search (`Apache-2.0`).
* **AI proving suite (`LeanDojo-v2`):** Drives `Pantograph` under `MIT` for repo tracing, datasets, and `GRPO`/`SFT` training.
* **Built-in `LSP` server:** Reports incremental elaboration errors, diagnostics, and goal states via `lean --server`.
* **Permissive license line:** `Apache-2.0` (`Lean 4`, `Pantograph`) and `MIT` (`LeanDojo-v2`) avoid `LGPL-2.1` terms on `Rocq`/`Why3`.
* **Axiom and `sorry` audit:** `#print axioms` catches `sorryAx` placeholders or unapproved axioms before proof acceptance.
* **Out-of-process supervision:** Runs `lean` and `Pantograph` under `Tier 2` sandbox memory and time caps outside `srxd`.
* **No direct Rust code proofs:** Proves formal specs and protocol models rather than raw `Rust` crates without translation tools.

```mermaid
flowchart LR
  WS["Lean 4 Spec / Protocol Workspace"] --> Verify["srx-verify Tier 2 Runner (Sandbox Caps)"]
  Verify --> Lake["lake / elan (Pinned lean-toolchain)"]
  Verify --> Panto["Pantograph RPC (Proof-State Tree Search)"]
  Verify --> LSP["lean --server (Incremental LSP)"]
  Panto --> Kernel["Lean 4 C++ TCB Kernel (+ Axiom Audit)"]
  LSP --> Kernel
  Kernel --> Env["VerificationEnvelope (No sorry Allowed)"]
```

---

## Release Notes and Feature Evolution

* **`Pantograph` + `LeanDojo-v2` transition:** Replaced deprecated original `LeanDojo` with `MIT` `LeanDojo-v2` atop `Apache-2.0` `Pantograph` RPC.
* **`v4.37.1` (`11,094` stars, pushed `2026-12-20`):** Active `Apache-2.0` release with `lake`, `elan`, `LSP`, and small `C++` `TCB` kernel.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `Tier 2` **`Interop`** verifier inside `srx-verify`; zero `sorry` allowed.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `lean-toolchain` | Repo file | Pins exact `Lean 4` version via `elan` | Required for reproducibility |
| `lake exe cache get` | Build cmd | Pulls precompiled `mathlib4` `.olean` | Explicit network allowlist |
| `Pantograph` RPC | IPC | Immutable proof-state branching | Supervised inside `srx-verify` |
| `#print axioms` | Audit gate | Lists axioms and `sorryAx` | Hard fail on `sorryAx` |
| `SandboxProvider` caps | Sandbox | Memory and CPU timeout bounds | Prevents laptop starvation |

---

## Developer Workflow Analysis

1. **Pin toolchain version:** Workspace declares `lean-toolchain` so `elan` selects an exact `Lean 4` build.
2. **Fetch `.olean` cache explicitly:** Run `lake exe cache get` only when allowed by egress rules.
3. **Run proof search via `Pantograph`:** Agent branches and backtracks tactics without fragile CLI scraping.
4. **Verify via `TCB` + axiom audit:** `srx-verify` checks `#print axioms` and blocks `sorryAx` or custom axioms.
5. **Emit `VerificationEnvelope`:** Record kernel verdict and tactic trace under `SandboxProvider` memory caps.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `11,094` GitHub stars, release `v4.37.1`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`leanprover/lean4`).
* **Resource profile:** Full `mathlib4` elaboration uses multiple gigabytes of RAM, unsuitable inside a `<50 MB` Rust daemon.
* **Benchmark note:** Sharbh holds no measured tactic-step latency comparison between `Pantograph` RPC and `lean --server` `LSP` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No direct Rust verification:** Proves mathematical models and protocol specs; verifying Rust code needs translation or separate tools.
* **Heavy CPU and RAM cost:** `lake` and `mathlib4` builds saturate laptop cores and RAM without sandbox caps.
* **High proof-authoring effort:** Formalizing systems invariants requires dependent-type skill and careful spec review.
* **`Python` stack in `LeanDojo-v2`:** Pulls `PyTorch`/ML packages that stay outside Sharbh's native Rust core.
* **`sorry` / axiom cheating:** Naive harnesses mark theorems green with `sorry` or extra `axiom` lines unless `#print axioms` runs.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v4.37.1` as of `2026-12-20`; `sorryAx` bypasses and build resource exhaustion stay top risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Small `Apache-2.0` `TCB` kernel (`11,094` stars, `v4.37.1`); `Pantograph` RPC; zero `LGPL-2.1` taint; built-in `LSP` and axiom checks. |
| **Weaknesses** | Heavy `mathlib4` RAM/CPU cost; no direct Rust crate proofs; `LeanDojo-v2` pulls `Python`/`PyTorch`; high skill floor. |
| **Opportunities** | Supervise `lean` and `Pantograph` inside `srx-verify` `Tier 2` sandboxes for protocol and spec proofs (`FF-FRM-001`). |
| **Threats** | Agents sneaking `sorry` or custom `axiom` declarations past weak proof-check wrappers. |

### Strategic Takeaways

* **SO:** Supervise `lean` and `Pantograph` out-of-process from `srx-verify` whenever a repo carries `Lean 4` specs (`FF-FRM-001`).
* **WO:** Talk direct to `lean`/`Pantograph` over `stdio`/IPC; keep `LeanDojo-v2` optional for external ML pipelines (`ADR-0001`, `ADR-0002`).
* **ST:** Enforce `#print axioms` zero-`sorry` checks and `SandboxProvider` RAM/time caps (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never embed `C++` `TCB`, `lake`, or `LGPL-2.1` `Rocq` inside `srxd` (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Lean 4` (`Apache-2.0` `Interop`) | `Rocq` / `Coq` (`LGPL-2.1`) | `Sharbh` Core Tests (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` / `MIT` (`$0`) | `LGPL-2.1` copyleft | `MIT` core (`$0`) | Permissive only |
| **Idle Footprint** | External multi-GB `lake` builds | External OCaml runtime | `<50 MB` idle `srxd` | Zero idle bloat |
| **Offline / Air-Gap** | Full offline with cached `.olean` | Full offline | Full `AirgapLocal` default | Local-first |
| **Agent Search API** | Structured `Pantograph` RPC | Fragile CLI / SerAPI | Supervised `stdio` IPC | Sound branching |
| **Sharbh Status** | Optional `Tier 2` `Interop` | Disqualified/excluded | Built-in Rust checks | Zero `sorry` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Formal Methods Eng** | Verify protocol invariants soundly. | LLM proofs slip in `sorry`. | Zero; keep `lean-toolchain`. | Mandatory `#print axioms`. |
| **Proof Agent Dev** | Branch tactics without scraping. | Raw `LSP` mutates state. | Low; `Pantograph` RPC. | Supervised `srx-verify`. |
| **Solo Developer** | Keep laptop RAM unblocked. | `mathlib4` starves builds. | Zero; cap via sandbox. | Resource-leased `Tier 2`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered `.olean` cache poisoned. | Pinned `lean-toolchain`. | Verify cache hashes pre-load. |
| **Tampering** | Agent inserts `sorry` or `axiom`. | `#print axioms` audit gate. | Hard-fail `sorryAx` in envelope. |
| **Repudiation** | Disputed formal proof verdict. | Kernel check exit status. | Store theorem + axiom hash. |
| **Information Disclosure** | `lake` script fetches private URL. | Sandbox egress policy. | Block network outside cache allow. |
| **Denial of Service** | Non-terminating tactic burns RAM. | `SandboxProvider` caps. | Enforce strict timeout and RSS cap. |
| **Elevation of Privilege** | Metaprogram runs host `IO` cmd. | External `Tier 2` sandbox. | Confine `lean`/`lake` in `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`sorryAx` slips into "verified" PR** | Critical | High | Unsound false proof | `#print axioms` gate | Fail `VerificationEnvelope` check. |
| **`mathlib4` OOMs dev laptop** | High | High | Frozen IDE/builds | Sandbox RSS cap | Enforce lease limit + timeout. |
| **Missing `.olean` cache offline** | Medium | Medium | Multi-hour rebuild | `lake` cache check | Pre-warm cache on allowed LAN. |
| **Spec drift vs. Rust code** | High | Medium | Proves wrong model | Review + property test | Pair with `Kani`/Rust tests. |
| **`LeanDojo-v2` Python clash** | Low | Medium | Broken ML script | Optional `Interop` wall | Keep Python off core `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Formal methods engineers, math researchers, and protocol-verification teams who require sound machine-checked proofs rather than heuristic test suites. |
| **Positioning & Messaging** | Combines a small audited `C++` `TCB` soundness kernel (`v4.37.1`) with native `LSP` goal views, `lake` builds, and `Pantograph` RPC for AI proof search. |
| **Distribution & Acquisition Channels** | Spreads via `11,124` GitHub stars on `leanprover/lean4`, `elan` toolchain installs, `lake exe cache get` `mathlib4` archives, VS Code / Neovim Infoview extensions, and `LeanDojo-v2`. |
| **Pricing, Packaging & Monetization** | Free open-source permissive stack (`Apache-2.0` for `Lean 4` and `Pantograph`; `MIT` for `LeanDojo-v2`), avoiding `LGPL-2.1` terms on `Rocq`; commercial support is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Teams pin `lean-toolchain` per repo, fetch prebuilt `.olean` caches to cut compile times, and wire `Pantograph` RPC into automated proof-search loops. |
| **Ecosystem, Partnerships & Moats** | Rich `mathlib4` mathematical corpus, `Apache-2.0` license clarity, and immutable goal branching in `Pantograph` create a strong formal-AI research moat. |
| **Retention, Expansion & Risks** | Multi-GB `mathlib4` RAM spikes, steep dependent-type learning curve, `LeanDojo-v2` Python/`PyTorch` baggage, and `sorryAx` proof-wrapper cheats limit broad everyday ADE adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `Lean 4` (`v4.37.1`) and `Pantograph` as an optional `Tier 2` `Interop` verifier inside `srx-verify` (`FF-FRM-001`). Activate it only when repos declare `lean-toolchain` specs.
* **Zero-lock-in land-and-expand path:** Talk to `lean` and `Pantograph` over `stdio`/IPC under `SandboxProvider` caps (`ADR-0001` through `ADR-0008`). Enforce `#print axioms` zero-`sorryAx` `VerificationEnvelope` gates, and keep `LeanDojo-v2` Python external.
* **Boundary messaging:** Keep the `C++` `TCB`, `lake`, and `mathlib4` weight outside Sharbh's `<50 MB` `MIT` core. Teams without formal specs pay zero runtime overhead.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Small audited `TCB` kernel stops LLM proof hallucinations with mathematical soundness under permissive `Apache-2.0` terms.
* `Pantograph` gives agents clean structured proof-state branching and backtracking without fragile CLI scraping.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** `srx-verify` supervises `lean` and `Pantograph` inside `Tier 2` sandboxes whenever a repo declares `Lean 4` specs (`ADR-0001`, `ADR-0006`, `FF-FRM-001`).
* **Zero-`sorry` `VerificationEnvelope`:** Surfaces kernel-rejected goals, tactic traces, and `#print axioms` checks, blocking `sorryAx` or custom axioms (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Resource caps and Python-free core:** Bounds RAM/CPU via `SandboxProvider` and talks direct over `stdio`/IPC while keeping `LeanDojo-v2` optional (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Lean 4` `C++` runtime, `lake` engine, or `LeanDojo-v2` `Python` stack embedded inside `srxd`.
* No acceptance of unchecked LLM claims or proofs containing `sorry` or custom axioms as verified.
* No `LGPL-2.1` `Rocq` (`Coq`) dependency when `Apache-2.0` `Lean 4` + `Pantograph` deliver stronger agent ergonomics.

---

## Primary Sources

* [leanprover/lean4 GitHub repository](https://github.com/leanprover/lean4)
* [leanprover/Pantograph GitHub repository](https://github.com/leanprover/Pantograph)
* [LeanDojo-v2 documentation](https://leandojo.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
