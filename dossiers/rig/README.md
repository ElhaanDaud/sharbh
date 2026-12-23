# Rig (`0xPlaygrounds/rig`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig) | [Rig Official Site](https://rig.rs)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** (`tokio` async, `20+` LLM provider adapters, vector-store traits, optional `wasm32` targets)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rig** (`0xPlaygrounds/rig`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `0xPlaygrounds/rig` | SPDX `MIT` | release `v0.47.2` | stars `9,510` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library crate workspace with runnable examples; no standalone ADE CLI ships. |
| **TUI** | None | Embedders build custom terminal or server UX. |
| **Desktop GUI** | None | Library only. |
| **IDE** | None | No integrated editor, LSP, or diff viewer ships. |
| **Web** | Library | Supports selective `wasm32` targets for edge and browser-side HTTP API calls. |
| **Mobile** | Library | Pure-Rust async crates cross-compile cleanly without Python/Node runtimes. |
| **Tablet** | Library | Same embedded library path. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified Rust gateway (`20+` providers):** Abstracts OpenAI, Anthropic, Cohere, Gemini, Ollama, and custom OpenAI-compatible servers behind common Rust traits (`CompletionModel`, `EmbeddingModel`).
* **Compile-time typed tools:** Converts native Rust structs and `serde`/`schemars` definitions into LLM tool schemas and multi-turn execution loops caught by `rustc`.
* **Pluggable RAG vector adapters:** Integrates external vector-store crates (`Qdrant`, `MongoDB`, `Neo4j`, `LanceDB`, in-memory) via trait extensions.
* **Fast-moving `0.x` cadence:** `v0.47.2` (`9,496` stars, pushed `2026-12-20`) ships frequent minor breaking trait changes.

---

## Core Concepts and Technical Mechanisms

* **Core workspace crate:** Packages agent traits, provider clients, and runtime orchestration inside `rig-core` on `tokio` async I/O.
* **Type-safe agent composition:** Defines each `Agent` struct with a `CompletionModel`, a preamble, context documents, and typed Rust tools.
* **Unified model traits:** Abstracts `OpenAI`, `Anthropic`, `Cohere`, `Gemini`, `Ollama`, and custom HTTP endpoints under `CompletionModel` and `EmbeddingModel`.
* **Compile-time tool schemas:** Derives JSON tool schemas from Rust structs via `serde` and `schemars` so `rustc` catches mismatches early.
* **Multi-turn tool loop:** Automates completion requests, JSON tool-call deserialization, local Rust handler dispatch, and follow-up response streaming.
* **Pluggable RAG storage:** Connects external vector stores such as `Qdrant`, `MongoDB`, `Neo4j`, and `LanceDB` through the `VectorStoreIndex` trait.
* **In-memory fallback index:** Ships an in-process vector index option for local prototypes without external database daemons.
* **Portable binary compilation:** Compiles into static native binaries or selective `wasm32` targets without Python or `GIL` runtime dependencies.
* **Feature-gated dependencies:** Exposes provider and database integrations as `Cargo.toml` feature flags that expand `Cargo.lock` when enabled.
* **Host-environment credentials:** Reads provider bearer keys directly from `std::env` variables inside the same process that runs tool handlers.
* **Unsandboxed host execution:** Runs compiled tool handlers directly in the caller process without built-in OS isolation or `Cedar` policy gates.
* **Rapid `0.x` trait cadence:** Ships frequent minor releases (`v0.47.2`) that change core trait signatures across downstream `Rust` callers.

```mermaid
flowchart LR
    App["Rust Caller"] --> Rig["rig-core (v0.47.2, MIT, tokio)"]
    Rig --> Tools["Typed Rust Tools (serde / schemars)"]
    Rig --> Vec["VectorStoreIndex Trait (RAG)"]
    Rig --> Prov["20+ Providers (OpenAI / Anthropic / Ollama / ...)"]
    Rig --> Loop["Multi-Turn Tool Execution Loop"]
```

---

## Release Notes and Feature Evolution

* **`v0.47.2` (`pushed 2026-12-20`, `9,496` stars, `MIT`):** Maintains `tokio` async traits across `20+` LLM providers (`CompletionModel`, `EmbeddingModel`), compile-time typed `serde`/`schemars` tool loops, pluggable `VectorStoreIndex` crates (`Qdrant`, `MongoDB`, `Neo4j`, `LanceDB`), and selective `wasm32` compilation.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Trait / Crate / Pattern | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Model traits** | `CompletionModel`, `EmbeddingModel` | Abstracts `20+` providers over `tokio` | Purpose-built `srx-llm` traits |
| **Typed tools** | `serde` + `schemars` tool structs | Compile-time validated tool schemas | `llguidance` + `Cedar`-gated tools |
| **Vector RAG** | `VectorStoreIndex` adapters | Connects `Qdrant`, `MongoDB`, `Neo4j`, `LanceDB` | Embedded `SQLite FTS5` + `sqlite-vec` |
| **Credentials** | `std::env` provider keys in process | Shared process with tool execution | Host-only proxy injection (`ADR-0007`) |
| **Portability** | Native Rust + selective `wasm32` | Zero Python/GIL runtime needed | Pure-Rust `srx-agent` core |

---

## Developer Workflow Analysis

1. **Compose agent:** Rust developer wires a provider adapter, preamble, context source, and `serde`/`schemars` tools via `rig-core`.
2. **Attach RAG store:** Caller enables optional `VectorStoreIndex` feature crates (`Qdrant`, `LanceDB`, or in-memory).
3. **Run tool loop:** `tokio` streams completions, deserializes tool calls, executes Rust handlers, and sends follow-up prompts.
4. **Upgrade friction:** Tracking fast `0.x` releases (`v0.47.2`) forces recurring trait migrations across downstream callers.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `9,496` GitHub stars (`0xPlaygrounds/rig`, release `v0.47.2`, pushed `2026-12-20`).
* **Compile-time and binary overhead:** Enabling broad provider/vector crate features enlarges `Cargo.lock` and incremental compile times (`Unmeasured` exact delta vs. Sharbh's zero-bloat `srx-llm`).
* **Idle RSS vs. `srx-agent`:** Native Rust footprint stays close to `srx-agent` (`<40 MB` target; `Unmeasured` head-to-head).

---

## Security Posture, CVEs, and User Pain Points

* **Zero built-in OS sandbox or `Cedar` gate:** Tool handlers execute inside the caller process with full host permissions unless wrapped externally by the application.
* **No host credential-injecting proxy:** Provider API keys commonly sit inside `std::env` variables inside the same process running agent tool loops.
* **Rapid pre-1.0 API churn:** Jumping through `0.x` releases (`v0.47.2`) forces repeated refactors of core internal traits if depended on directly.
* **No ADE security model:** Lacks `TrustRank x ActionRisk` prompt-injection non-amplification and SQLite spend circuit breakers.

---

## Architectural Trade-offs and Limitations

* **Library-only scope:** Missing CoW Git worktrees, `ChangeId` provenance, `HolisticCheckpoint` manifests, `srx-pty` daemons, and Refinery merge queues.
* **No cache-affinity auth pool:** Lacks sticky prefix pinning, single-flight OAuth refresh, and automatic `429`/`529` multi-account failover (`srx-llm`).
* **External vector-store orientation:** Favors remote RAG connectors over Sharbh's embedded `SQLite FTS5` + `sqlite-vec` + `SCIP` graph.

---

## SWOT Analysis

* **Strengths**
  * Idiomatic `MIT` Rust agent SDK (`v0.47.2`, `9,496` stars) with `20+` LLM provider adapters.
  * Compile-time typed `serde`/`schemars` tool definitions caught by `rustc`.
  * Zero-Python portability including selective `wasm32` edge and browser targets.
* **Weaknesses**
  * Zero built-in OS sandbox, `Cedar` policy gate, or `TrustRank` taint enforcement.
  * Provider keys commonly sit in `std::env` inside the same process as tool handlers.
  * Rapid `0.x` trait churn forces repeated caller refactors; enlarges `Cargo.lock` with RAG features.
* **Opportunities**
  * Sharbh owns minimal, stable `srx-llm` and `srx-agent` traits tuned for ADE workloads.
  * Adds sticky KV-cache pooling, single-flight OAuth, `5` SQLite circuit breakers, and `llguidance`.
* **Threats**
  * External `VectorStoreIndex` focus pushes teams toward separate DB daemons instead of SQLite.
  * Unwrapped tool handlers expose full host permissions to prompt-injected tool calls.

---

## STRIDE Threat Model

| Category | Threat in `Rig` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised provider endpoint mimics OpenAI API | Intercepts prompts and tool schemas | Pinned TLS allowlist inside `srx-llm` (`ADR-0011`) |
| **Tampering** | Prompt injection alters typed tool argument values | Destructive file or DB handler call | `TrustRank` + `Cedar` policy gates (`ADR-0007`) |
| **Repudiation** | Library loop drops durable commit/action provenance | Hard to trace autonomous changes | `srx-audit.db` tied to `ChangeId` (`specs/kernel.md`) |
| **Information Disclosure** | Tool handler reads `std::env` API keys directly | Secret leaks via tool stdout or prompt | Zero-secret worker env + host proxy (`ADR-0007`) |
| **Denial of Service** | Unbounded multi-turn loop drains API credits | Sudden invoice spike or hung task | 5 SQLite circuit breakers (`$50` default cap) |
| **Elevation of Privilege** | In-process Rust tool runs with full host rights | Host compromise on malicious input | Default-deny `srx-sandbox` isolation |

---

## Competitive Positioning and TCO

| Dimension | `Rig` (`v0.47.2`) | Sharbh (`srx-llm` + `srx-agent`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` Rust library SDK | `MIT` pure-Rust full ADE core | Auditable `MIT` |
| **Pricing / TCO** | Free crate; high `0.x` refactor maintenance | Free core; stable internal traits | Zero churn tax |
| **Idle RSS / Footprint** | Minimal Rust crate (`Unmeasured` w/ RAG) | Pure-Rust `srx-agent` worker | `<40 MB` idle RSS |
| **Offline / Air-Gap** | Needs local HTTP server adapter | Native local `srx-llm` + `SQLite` | `AirgapLocal` default |
| **Secret Isolation** | `std::env` keys inside tool process | Host-only proxy credential injection | Zero key exposure |
| **ADE Completeness** | Library only (no worktrees / queue) | Task DAG, CoW, `Refinery`, `srx-index` | Full runtime |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust ADE engineer:** Avoids Python/GIL runtimes; using internal `srx-llm` traits avoids `0.47.x` breaking-change friction.
* **Security engineer:** Keeps API keys out of tool processes; moving to host proxy injection removes `std::env` leak friction.
* **Solo developer:** Skips running `Qdrant`/`Neo4j`/`MongoDB`; embedded `SQLite FTS5` + `sqlite-vec` eliminates DB-ops lock-in.
* **Platform team:** Adds KV-cache affinity and `429`/`529` failover; switching to `srx-llm` removes custom wrapper friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **In-process API key leak** | Tool reads `std::env` key inside same proc | Live provider key exfiltrated | Critical | Zero-secret worker + host egress proxy (`ADR-0007`) |
| **Trait-churn build break** | `0.x` minor bump changes core signatures | Workspace upgrades stall | Medium | Owned stable internal traits in `srx-llm` |
| **Unbounded tool loop** | Missing step/cost circuit breakers | Runaway token bill | High | 5 persistent SQLite circuit breakers (`specs/kernel.md`) |
| **Heavy feature bloat** | Broad RAG/provider crates enabled | Slow builds and large `Cargo.lock` | Low | Minimal feature set + `SQLite` `srx-index` (`ADR-0003`) |
| **Unsandboxed tool action** | Host-level Rust handler lacks confinement | File loss from prompt injection | Critical | Default-deny `srx-sandbox` + `Cedar` gates |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust backend and AI library developers who build custom multi-provider agents, typed `serde` tool loops, and RAG pipelines without Python/GIL runtimes. |
| **Positioning & Messaging** | Idiomatic `MIT` Rust agent SDK (`rig-core`) with `20+` LLM provider adapters, `VectorStoreIndex` RAG crates, and selective `wasm32` edge targets. |
| **Distribution & Acquisition Channels** | `crates.io` downloads, `0xPlaygrounds/rig` GitHub (`9,510` stars, `v0.47.2`), `rig.rs` docs, and runnable Cargo workspace examples. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source Rust crate ecosystem with zero commercial SaaS control plane or per-seat fees. |
| **Sales Motion & Adoption Loop** | Pure OSS developer adoption: Rust teams add `rig-core` to `Cargo.toml`, wire `CompletionModel` + `serde`/`schemars` tools, and attach external vector DBs. |
| **Ecosystem, Partnerships & Moats** | Early Rust community mindshare (`9,510` stars) and `20+` provider plus `Qdrant`/`LanceDB`/`Neo4j`/`MongoDB` integrations, weakened by thin ADE runtime depth. |
| **Retention, Expansion & Risks** | Frequent `0.x` trait churn (`v0.47.2`), `std::env` API keys in tool processes, missing OS sandbox/`Cedar` gates, and large feature graphs push teams to custom wrappers. |

### Sharbh Counter-GTM Playbook

* **Churn and security wedge:** Target Rust ADE builders frustrated by `0.47.x` trait refactors, in-process `std::env` key exposure, external vector-daemon ops, and missing sandboxes.
* **Migration and PoV path:** Replace `rig-core` loops with stable `MIT` `srx-llm` and `srx-agent` traits (`FF-AGT-002`, `ADR-0011`), `SQLite FTS5` + `sqlite-vec` (`ADR-0003`), and `llguidance`. Enforce `srx-sandbox` (`ADR-0007`) with 5 SQLite circuit breakers (`$50` cap).
* **Counter-messaging:** Own a full ADE runtime inside `<40 MB` `srx-agent`. Ship sticky KV-cache pools, single-flight OAuth, `429`/`529` failover, `Cedar` gates, CoW worktrees, and `Refinery` merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean idiomatic Rust traits for multi-provider completion, typed `serde` tool calling, and zero-Python deployment.
* Broad community adoption (`9,496` stars) validating Rust as a primary agent runtime language.

### How Sharbh Outperforms or Uses It

* **First-party `MIT` `srx-llm` + `srx-agent`:** Owns minimal, stable internal traits purpose-built for ADEs — adding sticky KV-cache pooling, single-flight OAuth, 5 SQLite circuit breakers, and `llguidance` decoding with zero `0.47.x` churn (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Sandbox + credential isolation:** Keeps bearer keys out of child environments via the `srx-sandbox` host egress proxy, confining every tool invocation behind `Cedar` policies (`ADR-0004`, `ADR-0007`).
* **Full ADE runtime:** Integrates Task DAG IR, `ChangeId` worktrees, `srx-index`, and Refinery merge queues natively (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never expose raw provider API keys inside agent tool-execution processes.
* Never bind core ADE orchestration traits directly to rapid pre-1.0 external SDK churn.
* Never skip `TrustRank` taint tracking or OS sandboxing around agent tool loops.

---

## Primary Sources

* [0xPlaygrounds/rig Repository (`MIT`)](https://github.com/0xPlaygrounds/rig)
* [0xPlaygrounds/rig Releases (v0.47.2)](https://github.com/0xPlaygrounds/rig/releases)
* [Rig Official Site](https://rig.rs)
* [adk-rust Dossier](../adk-rust/README.md)

---

## Cross-References

* [ADR-0003: Search and Indexing Architecture](../../adr/0003-search.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADR-0011: Local Inference Engine Strategy](../../adr/0011-inference.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [adk-rust Dossier](../adk-rust/README.md)
* [Kalosm Dossier](../kalosm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
