# Dagger

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagger/dagger](https://github.com/dagger/dagger)
* **Access & License:** **Apache-2.0** *(active v0.21.x releases through late 2026; optional Dagger Cloud SaaS tracing/cache exists separately)*
* **Language / Stack:** **Go** engine (BuildKit-based container DAG execution) exposing a GraphQL API; native SDKs including **Rust** (`dagger-sdk`), Go, Python, TypeScript, PHP, Java, .NET, Elixir
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dagger** (`dagger/dagger`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagger/dagger` | SPDX `Apache-2.0` | release `v0.21.12` | stars `16,714` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dagger turns YAML CI pipelines into programmable container DAGs executed locally or remotely atop a BuildKit-powered engine with content-addressed layer caching.

* **Programmable Typed Pipelines:** Pipelines are authored in real programming languages (including Rust via `dagger-sdk`) and compiled down to GraphQL calls against the Dagger Engine.
* **Content-Addressed Container Caching:** BuildKit layer caching guarantees identical pipeline execution between a developer laptop and remote CI runners without re-uploading redundant image layers.
* **Native LLM Agent Primitives:** Recent releases (through late 2026) added native `dag.LLM().WithEnv(...).WithPrompt(...).Loop()` primitives to execute tool-using agents inside isolated containers — absorbing the workflow previously split into the now-archived `dagger/container-use`.

---

## Architectural Trade-offs & Limitations

* **Container Runtime & VM Overhead:** Requires a local Docker/BuildKit daemon on macOS and Linux. On macOS this pulls in a Linux VM with memory, disk, and bind-mount overhead disproportionate to fast native Rust edits.
* **SDK / GraphQL Schema Coupling:** The `dagger-sdk` Rust crate tracks the Dagger Engine's evolving GraphQL schema, creating version-coupling friction if embedded directly in `srxd`.
* **Optional Cloud SaaS Surface:** While the engine is `Apache-2.0` and runs locally, tracing and shared cloud cache features route through optional Dagger Cloud SaaS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* `Apache-2.0` programmable CI engine unifying local and remote execution over BuildKit content-addressed caching.
* First-class multi-language SDKs (including Rust) plus isolated container execution for reproducible polyglot builds and release packaging.

### How Sharbh Outperforms or Uses It
* **Optional opaque leaf DAG `Interop` node:** Sharbh invokes Dagger strictly as an out-of-process CLI/leaf node inside `srx-verify` or Refinery when a project already defines Dagger pipelines or needs Linux container packaging — never embedding Docker/BuildKit or tracking `dagger-sdk` GraphQL versions inside `srxd`.
* **Lighter local isolation by default:** For routine coding, testing, and verification loops on macOS/Linux, Sharbh relies on native APFS/Linux CoW worktrees + `Landlock`/microVM sandboxing instead of mandating a persistent Docker/BuildKit VM.
* **Unified orchestration & policy plane:** Sharbh keeps agent orchestration, LLM routing, and `Cedar` policy checks inside `srx-kernel` rather than delegating agent loops to Dagger's `dag.LLM()` primitive — avoiding duplicate nested agent loops and bypassing Sharbh's host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory Docker/BuildKit VM overhead for local-first Rust editing and testing.
* Version-coupled GraphQL SDK dependencies inside Sharbh's core `srxd`.
* Nested opaque `dag.LLM()` agent loops running outside Sharbh's unified `Cedar` policy, budget, and `VerificationEnvelope` control plane.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
