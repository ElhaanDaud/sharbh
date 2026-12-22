# `adk-rust` (`zavora-ai/adk-rust`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [zavora-ai/adk-rust](https://github.com/zavora-ai/adk-rust)
* **Access & License:** Core crates **Apache-2.0**; optional vision codec crates (for example `adk-vision-sam-codec`) carry non-permissive **SAM License** (excluded from Sharbh)
* **Language / Stack:** **Rust** async multi-crate workspace mirroring Google ADK agent/workflow/tool abstractions
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`adk-rust`** (`zavora-ai/adk-rust`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zavora-ai/adk-rust` | SPDX `Apache-2.0` | release `v3.0.0` | stars `808` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Provides runner examples and evaluation binaries for headless Rust agent apps. |
| **TUI** | None | SDK library crate workspace rather than a terminal ADE. |
| **Desktop GUI** | None | Embedders build custom UIs around async Rust event streams. |
| **IDE** | None | No integrated editor, LSP, or diff viewer ships. |
| **Web** | Partial | Optional HTTP/A2A server crates expose REST and streaming endpoints. |
| **Mobile** | Library | Pure-Rust async crates cross-compile selectively without Python or Node runtimes. |
| **Tablet** | Library | Same embedded Rust library scope. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Feature-gated optional crates (`v3.0.0`):** Splits providers, memory, `A2A`, `MCP`, graph workflows, and vision codecs across workspace crates.
* **Non-permissive vision hazard:** Optional `adk-vision-sam-codec` pulls the non-allowlisted **SAM License** and stays excluded from Sharbh `Cargo.lock`.
* **Google ADK alignment:** Mirrors sequential, parallel, and loop workflow agents plus structured evaluation hooks from Google's Python/Go ADK ecosystem.
* **Active 2026 cadence:** Maintained actively (`v3.0.0`, pushed `2026-12-20`, `807` stars).

---

## Core Concepts & Technical Mechanisms

* **Multi-crate async Rust SDK:** Eliminates Python and Node interpreter overhead for server-side agents using `tokio`, `serde`, and typed Rust `Tool` traits.
* **Deterministic workflow combinators:** Composes `sequential`, `parallel`, and `loop` agent nodes explicitly around LLM reasoning steps.
* **Protocol interoperability:** Integrates `MCP` tool loading and Agent-to-Agent (`A2A`) `HTTP`/`JSON-RPC` endpoints natively in Rust.
* **Structured session and telemetry hooks:** Emits tracing spans compatible with `OpenTelemetry` collectors for debugging multi-agent flows.
* **Modular Cargo feature graph:** Lets downstream Rust services toggle `provider`, `memory`, `server`, and `codec` features inside `Cargo.toml`.
* **Graph-based execution support:** Expresses conditional routing and handoffs across multi-step agent topologies without Python glue code.
* **Evaluation harness crates:** Bundles headless runner binaries and `eval` hooks to verify agent outputs inside `CI` pipelines.
* **Memory abstraction traits:** Separates short-term `session` state from long-term retrieval adapters behind async Rust interfaces.
* **Vision codec extension risk:** Optional `adk-vision-sam-codec` attaches non-permissive `SAM License` code outside the core `Apache-2.0` boundary.
* **Major-version trait evolution:** Rapid progression to `v3.0.0` introduces breaking API changes across `workspace` sub-crates.

```mermaid
flowchart LR
    App["Rust Service / Caller"] --> Core["adk-rust Core (Apache-2.0, v3.0.0)"]
    Core --> Wf["Sequential / Parallel / Loop Workflows"]
    Core --> Proto["MCP Client + A2A Server"]
    Core --> Prov["LLM Provider Adapters"]
    Core -. "Excluded SAM License" .-> Sam["adk-vision-sam-codec"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Google ADK Rust port** | Recreated sequential, parallel, and loop workflow traits in async Rust. | Offered zero-Python agent orchestration for backend Rust services. |
| **Protocol expansion (`MCP`/`A2A`)** | Added `MCP` tool client and `A2A` HTTP/JSON-RPC server crates. | Enabled interop with external agent servers and tool hosts. |
| **`v3.0.0` (pushed `2026-12-20`)** | Current verified major release with feature-gated provider, memory, and codec crates. | Active cadence (`807` stars), though major bumps create API churn. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Cargo Feature | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `Cargo.toml` feature gates | Compile-time | Selects LLM providers, `MCP`, `A2A`, memory, graph workflows, and vision codecs. |
| `adk-vision-sam-codec` | Optional crate | Carries **SAM License**; forbid inside Sharbh via `cargo-deny`. |
| `OpenTelemetry` tracing config | Runtime | Exports spans for multi-agent execution and eval diagnostics. |
| **Keybindings / UI config** | None | Library workspace ships no TUI, editor, or GUI keymaps. |

---

## Developer Workflow Analysis

1. **Declare workspace features:** Service author adds `adk-rust` core crates in `Cargo.toml` and enables needed providers and protocols.
2. **Define typed tools:** Developer implements async Rust tool traits and attaches them to agent structs.
3. **Compose workflow graph:** Engineer chains sequential, parallel, or loop nodes for deterministic multi-step execution.
4. **Serve or evaluate:** App runs headless eval binaries or exposes HTTP/`A2A` endpoints with `OpenTelemetry` spans.
5. **Externalize safety controls:** Operator wraps host execution, credential proxies, and license audits outside `adk-rust`.

---

## Empirical Metrics and Benchmarks

* **Adoption and maintenance:** `807` GitHub stars, release `v3.0.0`, pushed `2026-12-20` (`Apache-2.0` core).
* **Idle RSS vs. `srx-agent`:** Side-by-side RSS and cold-start measurements against Sharbh's `srx-agent` remain `Unmeasured`.
* **Compile-time footprint:** Multi-crate feature trees scale build times with enabled provider and codec flags (`Unmeasured`).
* **Throughput benchmarks:** No standardized `SWE-bench` or multi-agent latency suite is reported (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **License contamination hazard:** Enabling optional `adk-vision-sam-codec` adds non-permissive **SAM License** terms outside Sharbh's Cargo allowlist.
* **No OS sandbox or `Cedar` gate:** Tool execution runs with caller host permissions unless isolated externally by `Landlock`, `seccomp`, or Seatbelt.
* **Missing credential egress proxy:** Lacks built-in host-side secret injection to keep provider API keys out of agent child processes.
* **Zero ADE security model:** Omits `TrustRank x ActionRisk` prompt-injection non-amplification and signed declassification receipts.
* **API churn cost:** Rapid major releases (`v3.0.0`) increase maintenance overhead for embedders.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Zero-Python async Rust design (`tokio`); deterministic sequential/parallel/loop combinators; `MCP`/`A2A` parity; `Apache-2.0` core license. |
| **Weaknesses** | Optional `SAM License` crate risk; lacks OS sandboxing, `Cedar` policies, CoW worktrees, and `ChangeId` provenance; fast major-version churn. |
| **Opportunities** | Pure-Rust server teams adopt typed ADK workflows to replace heavy Python agent stacks. |
| **Threats** | Larger Rust SDKs (`rig`) and purpose-built ADE kernels (`srx-agent`) compete directly for Rust agent adoption. |

### Strategic Takeaways

* Study the clean deterministic workflow combinators and `MCP`/`A2A` trait layout without importing `adk-rust` crates.
* Block non-allowlisted codec licenses such as `SAM License` permanently in `cargo-deny`.

---

## Competitive Positioning and TCO

| Option | License & Scope | Runtime Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **`adk-rust` (`v3.0.0`)** | `Apache-2.0` core + optional `SAM License` codec | Lean `tokio` library; `Unmeasured` RSS; offline via custom provider config | Zero license fee; ongoing `v3.x` trait-churn upgrade cost |
| **`rig` (`v0.47.2`)** | `MIT` Rust library (`9,496` stars) | Broad `20+` provider adapters; `Unmeasured` compile delta | Zero license fee; pre-1.0 `0.x` breaking-change churn |
| **Sharbh (`srx-agent` + `srx-kernel`)** | Pure-Rust **`MIT`** ADE kernel | `<40 MB` `srx-agent` target; built-in `Airgap-Local` mode | Zero license fee; stable internal traits with zero external SDK churn |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Rust backend engineer** | Embed deterministic multi-step agents inside a microservice without Python. | Low switching friction from `adk-rust` traits to `srx-kernel` Task DAG IR via typed adapters. |
| **ADE platform architect** | Enforce sandboxing, worktree isolation, and license compliance across agent tools. | High migration cost if deeply coupled to `adk-rust` `v3.0.0` graph types; build directly on `srx-agent`. |
| **Legal / compliance reviewer** | Block non-permissive ML/vision licenses from shipping in `MIT` products. | Moderate audit friction when optional workspace crates mix `Apache-2.0` and `SAM License`. |

---

## STRIDE Threat Model

| Threat | Mechanism in `adk-rust` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | External `A2A` / `MCP` endpoints require caller-supplied auth middleware. | Enforce `SO_PEERCRED` Unix sockets and signed `ACP v2` tokens in `srxd`. |
| **Tampering** | Untrusted tool outputs enter workflow graphs without `TrustRank` taint labels. | Gate every tool action with `TrustRank x ActionRisk` checks inside `srx-agent`. |
| **Repudiation** | `OpenTelemetry` spans lack immutable `ChangeId` Git provenance. | Bind mutations to signed `HolisticCheckpoint` manifests and `ChangeId` refs. |
| **Information Disclosure** | Ambient environment variables expose API keys inside tool handlers. | Inject bearer secrets only inside the `srx-sandbox` host egress proxy. |
| **Denial of Service** | Unbounded loop workflow agents can spin LLM calls without spend caps. | Apply Task DAG step limits and 5 SQLite spend circuit breakers in `srx-llm`. |
| **Elevation of Privilege** | Native Rust tool closures execute with full host process privileges. | Confine tool processes via `Landlock`, `seccomp`, Seatbelt, or microVM. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Accidental `SAM License` crate import** | High | Medium | `cargo-deny` CI gate | Exclude `adk-vision-sam-codec` via allowlist rules in CI. |
| **Infinite `loop` workflow exhausts budget** | High | Medium | Spend circuit breaker | Enforce step caps and SQLite token budgets in `srx-agent`. |
| **Breaking `v3.x` bump stalls workspace** | Medium | High | `cargo check` failure | Own minimal internal `AgentRuntime` traits inside `srx-kernel`. |
| **Unconfined tool mutates host files** | Critical | Medium | Sandbox audit log | Wrap every tool invocation in `srx-sandbox` and `Cedar` rules. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust backend and microservice engineers who want Google ADK sequential, parallel, and loop agent abstractions without Python or Node runtimes. |
| **Positioning & Messaging** | Pure-Rust async multi-crate SDK (`v3.0.0`) that delivers deterministic workflow combinators, `MCP` client tools, `A2A` endpoints, and `OpenTelemetry` tracing. |
| **Distribution & Acquisition Channels** | GitHub (`zavora-ai/adk-rust`, `808` stars, pushed `2026-12-20`) and modular `Cargo.toml` feature-gated workspace crates. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` core workspace crates (`Undisclosed` commercial services); optional `adk-vision-sam-codec` introduces non-permissive `SAM License` constraints. |
| **Sales Motion & Adoption Loop** | Cargo dependency adoption: enable provider/memory/`MCP`/`A2A` feature flags, implement typed `Tool` traits on `tokio`, and deploy headless binaries or HTTP servers. |
| **Ecosystem, Partnerships & Moats** | Google ADK pattern parity lowers migration friction for Python/Go ADK teams; `808`-star niche trails `rig` (`9,496` stars) and lacks ADE runtime lock-in. |
| **Retention, Expansion & Risks** | Feature-gated crates support backend expansion; `v3.0.0` API breaking churn, `SAM License` hazard, and absent OS sandbox/`Cedar`/`ChangeId` controls deter production ADE buyers. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target Rust teams that hit `adk-rust` `v3.0.0` breaking-trait churn, `SAM License` blockers, or absent OS sandboxing and host credential proxies.
* **Migration & proof-of-value motion:** Port sequential, parallel, and loop workflows to `MIT` `srx-agent` and `srx-kernel` `Task DAG IR` (`FF-AGT-002`, `ADR-0001`, `ADR-0002`). Add `srx-sandbox`, `llguidance`, and `HolisticCheckpoint` `ChangeId` provenance (`ADR-0004`, `ADR-0007`).
* **Crisp counter-messaging:** Market Sharbh as an ADE-native `MIT` Rust kernel with stable internal traits, zero `SAM License` contamination, and fail-closed `Cedar` execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean async Rust architecture showing zero-Python deterministic workflow combinators, `MCP` integration, and `A2A` framing.
* Active maintenance cadence with `Apache-2.0` core crate licensing.

### How Sharbh Outperforms or Uses It

* **First-party `MIT` `srx-agent` + `srx-kernel`:** Owns a minimal, ADE-specific Task DAG IR, single-lease claiming, `llguidance` schema constraints, and `ACP v2` / `rmcp` integration directly with zero `adk-rust` trait churn (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Kernel-backed sandboxing:** Wraps every tool execution in `srx-sandbox`, `Cedar` policies, and `TrustRank` taint tracking (`ADR-0004`, `ADR-0007`).
* **Strict license hygiene:** Excludes `adk-vision-sam-codec` and similar non-allowlisted codecs completely via `cargo-deny` (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never pull optional crates with non-permissive **SAM License** terms into Sharbh's workspace.
* Never adopt a generic backend agent SDK lacking OS sandboxing, worktrees, or `ChangeId` provenance.
* Never accept external major-version API churn inside core agent orchestration traits.

---

## Primary Sources

* [zavora-ai/adk-rust Repository (`Apache-2.0`)](https://github.com/zavora-ai/adk-rust)
* [adk-rust v3.0.0 Release Notes](https://github.com/zavora-ai/adk-rust/releases/tag/v3.0.0)
* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)

---

## Cross-References

* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
