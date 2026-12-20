# Dagger

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/dagger](https://github.com/dagger/dagger)
* **Access & License:** Open-source, **Apache-2.0** *(optional Dagger Cloud SaaS tracing and shared caching sold separately)*
* **Language / Stack:** Go engine atop custom `BuildKit` container DAG runner exposing a `GraphQL` API; native SDKs in `Rust` (`dagger-sdk`), Go, Python, TypeScript, PHP, Java, `.NET`, and Elixir
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dagger** (`dagger/dagger`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/dagger` | SPDX `Apache-2.0` | release `v0.21.12` | stars `16,714` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dagger (`v0.21.12`) is an `Apache-2.0` programmable CI/CD engine built on custom `BuildKit`. It replaces brittle YAML pipelines and shell scripts with strongly typed container DAGs authored in real languages that run identically on laptops and remote CI runners.

* **Programmable typed modules:** Authors pipelines in `Go`, `Python`, `TypeScript`, `Java`, `PHP`, or `Rust` (`dagger-sdk`) compiling down to `GraphQL` queries against the Dagger Engine.
* **Custom `BuildKit` DAG engine:** Executes steps inside isolated OCI containers with parallel scheduling, content-addressed layer caching, and reproducible outputs.
* **Local-to-CI parity:** Eliminates "works on my machine vs CI YAML" drift because laptop runs and CI runners execute identical containerized graphs.
* **Native LLM primitives (`dag.LLM().WithEnv(...)`):** Absorbed the workflow from archived `dagger/container-use`, exposing sandboxed container environments directly to tool-using LLMs.
* **`MCP` tool exposure:** Exposes typed Dagger module functions straight as `MCP` tools so external coding agents run builds, tests, or reviews inside clean containers.
* **Explicit environment and secret APIs:** Methods like `.withEnv()`, `.withEnvVariable()`, and secret handles isolate filesystem mounts and credentials per container step.
* **Cross-language module composition:** Calls a Dagger module written in Go or Python seamlessly from a TypeScript or Rust pipeline via the shared `GraphQL` schema.
* **Optional Dagger Cloud:** Adds hosted execution traces, DAG visualizations, and shared remote layer caching on top of the open-source engine.
* **Active `v0.21.x` release line:** Steady development through `2026-12-20` (`16,714` stars), superseding archived `dagger/container-use`.
* **Docker/VM dependency:** Requires a local container runtime (`Docker`/`BuildKit` Linux VM on macOS) even for small local builds.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `dagger` CLI (`call`, `run`, `develop`, `init`, `functions`, `shell`, `mcp`) driving the Engine. |
| TUI | Partial | Live expandable hierarchical progress tree and log output inside terminals. |
| Desktop GUI | None | No desktop app; traces render in terminal or optional Dagger Cloud web UI. |
| IDE | Partial | Integrates with typed language LSPs via generated SDK bindings and `dagger mcp`. |
| Web | Partial | Optional proprietary Dagger Cloud UI for trace inspection and cache metrics. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **LLM provider env vars:** Native `dag.LLM()` calls inspect standard provider keys configured on the host before executing container loops.
* **Engine endpoint:** `_EXPERIMENTAL_DAGGER_RUNNER_HOST` redirects CLI runs to remote/persistent `BuildKit` engine hosts.
* **Built-in `MCP` server:** `dagger mcp` exposes installed module functions directly to `MCP` clients without manual glue code.
* **SDK schema drift:** Updating Dagger Engine minor versions regenerates `dagger-sdk` GraphQL bindings, creating version-coupling friction for embedded callers.

---

## Architecture

```mermaid
flowchart LR
  Caller["CI / Sharbh srx-verify Leaf Node"] --> CLI["dagger CLI / SDK (Rust / Go / TS / Python)"]
  CLI --> GQL["GraphQL API"]
  GQL --> Eng["Dagger Engine (Go + Custom BuildKit)"]
  Eng --> Cache["Content-Addressed Layer Cache"]
  Eng --> Cont["Isolated OCI Step Containers"]
  Eng --> Opt["Optional Dagger Cloud Traces"]
```

* Treating Dagger strictly as an opaque CLI leaf node keeps `BuildKit` VMs and evolving `GraphQL` schemas cleanly isolated outside `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `16,714` GitHub stars, release `v0.21.12`, pushed `2026-12-20`, license `Apache-2.0`.
* **macOS VM overhead:** Requires a persistent Linux VM (`Docker`/`BuildKit`) with RAM, disk, and bind-mount latency disproportionate to fast native Rust edits.
* **Benchmark note:** Sharbh contains no measured build-latency comparison between Dagger `v0.21.12` and native `cargo` + `sccache`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Container VM weight on laptops:** Mandating `Docker`/`BuildKit` consumes gigabytes of RAM and disk for routine local edit-test loops.
* **Nested agent loop risk:** Delegating tasks to Dagger's `dag.LLM()` inside an already orchestrated ADE creates duplicate uncoordinated agent loops bypassing `Cedar` policy, token budgets, and host egress proxies.
* **GraphQL schema version churn:** Linking `dagger-sdk` into `srxd` couples core binary releases to Dagger Engine schema changes.
* **Optional SaaS split:** Shared cloud caching and web trace histories live behind commercial Dagger Cloud.
* **Secret leak surface:** Misconfigured container env mounts risk passing host secrets into untrusted build steps without strict secret-handle scoping.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `Apache-2.0` programmable CI/CD replacing brittle YAML with typed container DAGs and `BuildKit` caching.
* First-class multi-language SDKs (including Rust) plus reproducible local-to-CI parity.
* Absorbed `container-use` concepts directly into active `v0.21.x` engine primitives.

### How Sharbh Outperforms or Uses It
* **Opaque leaf DAG `Interop` node:** Invokes `dagger` strictly out-of-process from `srx-verify` or Refinery for repos that already define Dagger pipelines or need Linux release packaging—zero `Docker`/`BuildKit` or `dagger-sdk` inside `srxd`.
* **Lighter local isolation default:** Uses native APFS `clonefile`/Linux `FICLONE` CoW worktrees plus `Landlock`/microVM sandboxing instead of mandating a persistent Docker VM for daily coding.
* **Single orchestration and policy plane:** Keeps agent loops, LLM routing, budgets, and `Cedar` enforcement inside `srx-kernel` rather than delegating to opaque nested `dag.LLM()` loops.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory `Docker`/`BuildKit` VM overhead for local-first Rust editing and testing.
* No version-coupled `GraphQL` SDK linked inside core `srxd`.
* No nested opaque `dag.LLM()` agent loops bypassing Sharbh's egress proxy and `VerificationEnvelope`.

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
