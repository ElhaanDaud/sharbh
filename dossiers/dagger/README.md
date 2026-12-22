# Dagger

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/dagger](https://github.com/dagger/dagger)
* **Access & License:** Open-source, **Apache-2.0** *(optional Dagger Cloud SaaS tracing and shared caching sold separately)*
* **Language / Stack:** Go engine atop custom `BuildKit` container DAG runner exposing a `GraphQL` API; native SDKs in `Rust` (`dagger-sdk`), Go, Python, TypeScript, PHP, Java, `.NET`, and Elixir
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Dagger`** (`dagger/dagger`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/dagger` | SPDX `Apache-2.0` | release `v0.21.12` | stars `16,725` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dagger` (`call`, `run`, `develop`, `init`, `functions`, `shell`, `mcp`). |
| **TUI** | Partial | Live expandable hierarchical progress tree and logs in terminals. |
| **Desktop GUI** | None | No desktop app; traces render in CLI or `Dagger Cloud` web UI. |
| **IDE** | Partial | Works via typed language `LSP`s, SDKs, and `dagger mcp`. |
| **Web** | Partial | Optional proprietary `Dagger Cloud` UI for traces and cache metrics. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **LLM provider env vars:** Native `dag.LLM()` reads standard host provider keys before container loops.
* **Engine endpoint:** `_EXPERIMENTAL_DAGGER_RUNNER_HOST` points CLI runs at remote/persistent `BuildKit` engines.
* **Built-in `MCP` server:** `dagger mcp` exposes module functions directly to `MCP` clients.
* **SDK schema drift:** Minor engine bumps regenerate `dagger-sdk` `GraphQL` bindings, coupling embedded callers.

---

## Core Concepts and Technical Mechanisms

`Dagger` (`v0.21.12`, `Apache-2.0`, `16,714` stars) is a programmable CI/CD engine on custom `BuildKit` replacing `YAML` pipelines with typed container DAGs (`GraphQL`) across `Rust`, `Go`, `Python`, `TS`, and more.

* **Typed programmable modules:** Authors pipelines in `Go`, `Python`, `TS`, `Java`, `PHP`, or `Rust` (`dagger-sdk`) lowered to `GraphQL`.
* **Custom `BuildKit` DAG engine:** Runs steps inside isolated `OCI` containers with content-addressed layer caching.
* **Local-to-CI parity:** Eliminates drift because laptops and CI execute identical containerized graphs.
* **Native `dag.LLM().WithEnv(...)`:** Absorbed archived `dagger/container-use` into core engine primitives for LLM sandboxes.
* **`MCP` exposure (`dagger mcp`):** Publishes typed module functions as `MCP` tools for coding agents.
* **Explicit secret/env handles:** `.withEnv()` and `.withEnvVariable()` isolate mounts and secrets per step.
* **Cross-language composition:** Calls `Go`/`Python` modules from `Rust`/`TS` pipelines via shared `GraphQL` schema.
* **Optional `Dagger Cloud`:** Adds paid hosted traces, DAG views, and shared remote layer caches.
* **Active `v0.21.x` line:** Supersedes archived `dagger/container-use` with steady commits (`2026-12-20`).
* **`Docker`/`BuildKit` VM tax:** Needs a Linux VM (`Docker`/`BuildKit`) on `macOS` even for small local builds.

```mermaid
flowchart LR
  Caller["CI / Sharbh srx-verify Leaf Node"] --> CLI["dagger CLI / SDK (Rust / Go / TS / Python)"]
  CLI --> GQL["GraphQL API"]
  GQL --> Eng["Dagger Engine (Go + Custom BuildKit)"]
  Eng --> Cache["Content-Addressed Layer Cache"]
  Eng --> Cont["Isolated OCI Step Containers"]
  Eng --> Opt["Optional Dagger Cloud Traces"]
```

---

## Release Notes and Feature Evolution

* **`container-use` absorption:** Folded archived `dagger/container-use` concepts into `dag.LLM().WithEnv(...)` and `dagger mcp`.
* **`v0.21.12` (`16,714` stars, pushed `2026-12-20`):** Active `Apache-2.0` release with typed SDKs and custom `BuildKit` caching.
* **Sharbh intake status (verified `2026-12-20`):** Opaque leaf CLI **`Interop`** node inside `srx-verify`/`Refinery`; zero `dagger-sdk` in `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `dagger call` / `mcp` | CLI cmd | Executes module DAG / `MCP` | Opaque leaf `Interop` |
| `_EXPERIMENTAL_DAGGER_RUNNER_HOST` | Env var | Targets remote `BuildKit` host | Optional CI burst only |
| `dag.LLM().WithEnv(...)` | Engine API | Nested container agent loop | Bypassed in favor of `srx-kernel` |
| `dagger-sdk` (`GraphQL`) | Binding | Regenerates per minor bump | Excluded from `srxd` |
| `Dagger Cloud` | SaaS | Paid traces & shared cache | Optional external UI |

---

## Developer Workflow Analysis

1. **Invoke as opaque leaf:** Repos with `Dagger` pipelines run `dagger` out-of-process from `srx-verify` or `Refinery`.
2. **Keep local work native:** Daily editing uses APFS `clonefile`/`FICLONE` CoW worktrees and `Landlock`/microVMs—no Docker VM.
3. **Avoid nested `dag.LLM()` loops:** Keep agent orchestration, budgets, and `Cedar` policies single-plane inside `srx-kernel`.
4. **Scope container secrets:** Pass credentials only via explicit handles, never broad host env mounts.
5. **Isolate `GraphQL` churn:** Never link `dagger-sdk` into `srxd` so core releases stay decoupled.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `16,714` GitHub stars, release `v0.21.12`, pushed `2026-12-20`, license `Apache-2.0`.
* **macOS VM overhead:** Persistent Linux VM (`Docker`/`BuildKit`) spends RAM, disk, and bind-mount overhead disproportionate to fast native Rust edits.
* **Benchmark note:** Sharbh holds no build-latency comparison between `Dagger v0.21.12` and native `cargo` + `sccache` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Container VM weight:** `Docker`/`BuildKit` eats gigabytes of RAM/disk for routine laptop loops.
* **Nested agent loop risk:** Running `dag.LLM()` inside an orchestrated ADE bypasses `Cedar`, budgets, and egress proxies.
* **`GraphQL` schema churn:** Linking `dagger-sdk` couples `srxd` builds to minor engine updates.
* **Optional SaaS split:** Shared caches and web traces live in commercial `Dagger Cloud`.
* **Secret leak surface:** Sloppy env mounts pass host secrets into untrusted build steps.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.21.12` as of `2026-12-20`; nested `dag.LLM()` bypasses and secret mounts dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Apache-2.0` (`16,714` stars, `v0.21.12`); typed `BuildKit` DAGs; local-to-CI parity; polyglot SDKs incl. `Rust`. |
| **Weaknesses** | Mandatory `Docker`/`BuildKit` VM tax; `GraphQL` SDK churn; nested `dag.LLM()` conflict; paid `Dagger Cloud` extras. |
| **Opportunities** | Run existing `Dagger` pipelines and Linux release builds as opaque leaf nodes from `Refinery` (`FF-BLD-004`). |
| **Threats** | Opaque nested `dag.LLM()` loops bypassing `Cedar`/egress/budgets and host secrets leaking via container mounts. |

### Strategic Takeaways

* **SO:** Invoke `dagger` out-of-process as an opaque leaf node from `srx-verify` or `Refinery` (`FF-BLD-004`).
* **WO:** Use APFS `clonefile`/`FICLONE` CoW worktrees and `Landlock`/microVMs locally instead of a persistent Docker VM (`ADR-0001`, `ADR-0002`).
* **ST:** Keep all agent loops, budgets, egress proxies, and `Cedar` policies single-plane inside `srx-kernel` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never link `dagger-sdk` or delegate to nested `dag.LLM()` loops inside `srxd` (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Dagger` (`Apache-2.0` `Interop`) | `Turborepo` / `Nx` | Native `cargo` + `sccache` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`Cloud` SaaS paid) | `MIT` (SaaS optional) | Built-in / `Apache-2.0` (`$0`) | Zero VM tax |
| **Idle Footprint** | Multi-GB `BuildKit` VM | Lightweight CLI / daemon | Small `sccache` daemon | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs local cached images | `--cache=local:` offline | Full offline default | Local-first |
| **Policy Plane** | Nested `dag.LLM()` risk | Plain task runner | Single `srx-kernel` plane | Unified `Cedar` |
| **Sharbh Status** | Opaque leaf CLI `Interop` | Companion `JS`/`TS` | Built-in Rust path | Zero SDK link |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Release Engineer** | Run identical `OCI` builds. | CI `YAML` drifts from laptops. | Zero; call `dagger` leaf. | `srx-verify` integration. |
| **Security Architect** | Keep one policy/egress plane. | `dag.LLM()` bypasses `Cedar`. | Zero; disable nested LLMs. | Single `srx-kernel` gate. |
| **Solo Rust Dev** | Edit/test fast with low RAM. | `BuildKit` VM eats gigabytes. | Zero; native `cargo`. | Zero Docker required. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `_EXPERIMENTAL_DAGGER_RUNNER_HOST`. | Explicit host config. | Pin approved runner endpoint. |
| **Tampering** | Poisoned remote layer cache. | Content-addressed digests. | Verify output checksums on pull. |
| **Repudiation** | Disputed release artifact origin. | `BuildKit` DAG logs. | Record artifact hash in envelope. |
| **Information Disclosure** | Host secret mounted into step. | Explicit secret handles. | Strip raw keys from worker env. |
| **Denial of Service** | `BuildKit` cache fills laptop SSD. | Manual prune commands. | Enforce disk caps / run CI-side. |
| **Elevation of Privilege** | Nested `dag.LLM()` bypasses `Cedar`. | Disabled in Sharbh leaf mode. | Never hand LLM keys to `dagger`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Nested `dag.LLM()` bypasses policy** | Critical | Medium | Unmonitored spend/egress | Key/flag audit | Block LLM keys in leaf `dagger`. |
| **`BuildKit` VM drains laptop RAM** | High | High | Slow IDE / builds | `srx diag top` | Use native `cargo` locally. |
| **SDK `GraphQL` skew breaks build** | Medium | High | Broken core compile | Policy ban | Keep `dagger-sdk` outside `srxd`. |
| **Host secret leaked in mount** | Critical | Low | Credential exposure | Mount audit | Use scoped secret handles only. |
| **Missing Docker VM offline** | Low | High | Local leaf run fails | `srx doctor` probe | Run `Dagger` lanes in CI runners. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, release, and DevOps engineers who replace brittle `YAML` CI scripts with typed container DAGs across `Go`, `Python`, `TypeScript`, and `Rust`. |
| **Positioning & Messaging** | Programmable `BuildKit` engine (`v0.21.12`) that executes identical local-to-CI containers over `GraphQL`, native `dagger mcp`, and `dag.LLM().WithEnv(env)`. |
| **Distribution & Acquisition Channels** | High-reach GitHub OSS (`16,725` stars snapshot), Homebrew/CLI binaries, polyglot SDKs (`dagger-sdk`), and `Dagger Cloud` trace links. |
| **Pricing, Packaging & Monetization** | Core engine and SDKs are free `Apache-2.0`; commercial `Dagger Cloud` sells hosted traces, DAG visualizations, and shared remote caching (pricing `Undisclosed` in dossier). |
| **Sales Motion & Adoption Loop** | Open-core land-and-expand: adopt `dagger call` locally for CI parity, publish typed modules or `dagger mcp` tools, then upgrade teams to `Dagger Cloud` shared caches. |
| **Ecosystem, Partnerships & Moats** | Custom `BuildKit` content-addressed caching, `8` language SDKs, and absorption of archived `dagger/container-use` primitives into core `v0.21.x`. |
| **Retention, Expansion & Risks** | Mandatory `Docker`/`BuildKit` Linux VM overhead on `macOS`, `GraphQL` `dagger-sdk` schema churn on minor bumps, and nested `dag.LLM()` policy-bypass conflicts. |

### Sharbh Counter-GTM Playbook

* **Optional CI leaf bridge:** Invoke `dagger` out-of-process from `srx-verify` or `Refinery` (`FF-BLD-004`) strictly for repositories with existing `Dagger` release pipelines (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in native workflow:** Keep daily laptop edits on APFS `clonefile`/`FICLONE` CoW worktrees and `Landlock`/microVMs (`ADR-0002`, `ADR-0003`). Enforce budgets and `Cedar` inside `srx-kernel` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Optional-tool boundary:** Never link `dagger-sdk` inside `srxd` or delegate agent loops to nested `dag.LLM()` calls (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` programmable CI/CD replacing brittle `YAML` with typed container DAGs and `BuildKit` caching.
* Multi-language SDKs (including `Rust`) with local-to-CI parity.
* Absorbed `container-use` primitives into active `v0.21.x` engine releases.

### How Sharbh Outperforms or Uses It

* **Opaque leaf DAG `Interop` node:** Calls `dagger` out-of-process from `srx-verify` or `Refinery` for repos with `Dagger` pipelines or Linux packaging—zero `Docker`/`BuildKit` or `dagger-sdk` inside `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-004`).
* **Lighter local isolation default:** Uses APFS `clonefile`/Linux `FICLONE` CoW worktrees plus `Landlock`/microVMs instead of a persistent Docker VM (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Single orchestration/policy plane:** Keeps agent loops, LLM routing, budgets, and `Cedar` inside `srx-kernel` rather than nested `dag.LLM()` loops (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No mandatory `Docker`/`BuildKit` VM overhead for local-first Rust editing and testing.
* No version-coupled `GraphQL` SDK linked inside core `srxd`.
* No nested opaque `dag.LLM()` loops bypassing Sharbh's egress proxy and `VerificationEnvelope`.

---

## Primary Sources

* [dagger/dagger GitHub repository](https://github.com/dagger/dagger)
* [Dagger official documentation](https://docs.dagger.io/)
* [dagger/dagger releases (v0.21.12)](https://github.com/dagger/dagger/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
