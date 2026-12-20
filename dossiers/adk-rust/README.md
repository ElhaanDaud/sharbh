# `adk-rust` (`zavora-ai/adk-rust`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [zavora-ai/adk-rust](https://github.com/zavora-ai/adk-rust)
* **Access & License:** Core crates **Apache-2.0**; optional vision codec crates (for example `adk-vision-sam-codec`) carry non-permissive **SAM License** (excluded from Sharbh)
* **Language / Stack:** **Rust** async multi-crate workspace mirroring Google ADK agent/workflow/tool abstractions
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`adk-rust`** (`zavora-ai/adk-rust`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zavora-ai/adk-rust` | SPDX `Apache-2.0` | release `v3.0.0` | stars `807` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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
| **Mobile** | Library | Pure-Rust async crates can cross-compile selectively without Python/Node runtimes. |
| **Tablet** | Library | Same embedded Rust library scope. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Feature-gated optional crates (`v3.0.0`):** Splits providers, memory, A2A, MCP, graph workflows, and vision codecs across workspace crates so consumers disable heavy or non-permissive features.
* **Non-permissive vision hazard:** Optional `adk-vision-sam-codec` pulls the non-allowlisted **SAM License** and must stay excluded from Sharbh `Cargo.lock`.
* **Google ADK alignment:** Mirrors sequential, parallel, and loop workflow agents plus structured evaluation hooks from Google's Python/Go ADK ecosystem.
* **Active 2026 cadence:** Maintained actively (`v3.0.0`, pushed `2026-12-20`, `807` stars).

---

## Core Concepts and Technical Mechanisms

* **Multi-crate async Rust SDK:** Eliminates Python/Node interpreter overhead for server-side agents using `tokio` and strongly typed Rust tool traits.
* **Deterministic workflow combinators:** Composes sequential, parallel, and loop agent nodes explicitly around LLM reasoning steps.
* **Protocol interoperability:** Integrates MCP tool loading and Agent-to-Agent (`A2A`) HTTP/JSON-RPC endpoints natively in Rust.
* **Structured session and telemetry hooks:** Emits tracing spans compatible with OpenTelemetry collectors for debugging multi-agent flows.

```mermaid
flowchart LR
    App["Rust Service / Caller"] --> Core["adk-rust Core (Apache-2.0, v3.0.0)"]
    Core --> Wf["Sequential / Parallel / Loop Workflows"]
    Core --> Proto["MCP Client + A2A Server"]
    Core --> Prov["LLM Provider Adapters"]
    Core -. "Excluded SAM License" .-> Sam["adk-vision-sam-codec"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and maintenance:** `807` GitHub stars, release `v3.0.0`, pushed `2026-12-20`.
* **Idle RSS vs. `srx-agent`:** Exact side-by-side RSS and cold-start benchmarks comparing `adk-rust` against Sharbh's `srx-agent` remain `Unmeasured`.
* **Compile-time footprint:** Multi-crate feature trees scale build times with enabled provider/codec flags (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **License contamination hazard:** Enabling optional `adk-vision-sam-codec` introduces non-permissive **SAM License** terms outside Sharbh's strict Cargo allowlist.
* **General-purpose SDK gap:** Provides service-agent building blocks without OS sandboxing (`Landlock`/`seccomp`/Seatbelt), `Cedar` policies, or host credential-injecting egress proxies.
* **Zero ADE security model:** Lacks `TrustRank x ActionRisk` prompt-injection non-amplification and signed declassification receipts.
* **Upgraded API churn:** Rapid major releases (`v3.0.0`) create trait-churn overhead compared to owning Sharbh's minimal internal `AgentRuntime` trait.

---

## Architectural Trade-offs and Limitations

* **Backend-service orientation:** Lacks CoW Git worktrees, `ChangeId` provenance, `HolisticCheckpoint` rollback manifests, and Refinery merge queues.
* **Heavy transitive graph:** Broad provider/A2A/codec crates bloat dependency audits relative to Sharbh's lean `MIT` kernel.
* **No unified IDE or PTY control plane:** Cannot attach persistent `srx-pty` sessions across six surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean async Rust architecture demonstrating zero-Python deterministic workflow combinators, MCP integration, and A2A framing.
* Active maintenance cadence with `Apache-2.0` core crate licensing.

### How Sharbh Outperforms or Uses It

* **First-party `MIT` `srx-agent` + `srx-kernel`:** Owns a minimal, ADE-specific Task DAG IR, single-lease claiming, `llguidance` schema constraints, and `ACP v2` / `rmcp` integration directly with zero `adk-rust` trait churn (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Kernel-enforced sandboxing:** Wraps every tool execution in `srx-sandbox`, `Cedar` policies, and `TrustRank` taint tracking (`ADR-0004`, `ADR-0007`).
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
