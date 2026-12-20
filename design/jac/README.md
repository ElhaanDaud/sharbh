# Jac (`jaseci-labs/jac`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [jaseci-labs/jac](https://github.com/jaseci-labs/jac)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Object-Spatial Programming (OSP) language compiling/transpiling across Python, JS, and native targets
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jac** (`jaseci-labs/jac`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jaseci-labs/jac` | SPDX `MIT` | release `v0.40.4` | stars `950` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Jac is an MIT-licensed superset/OSP (Object-Spatial Programming) language integrating graph persistence, API exposure, and LLM calls directly into syntax:

* **Object-Spatial Programming (nodes, edges, walkers):** Models application state as persistent typed graphs traversed by mobile computation units (`walkers`), eliminating repetitive ORM/traversal boilerplate.
* **First-class LLM primitives (`by llm()`):** Binds typed function signatures straight to model calls without manual prompt serialization or schema parsing boilerplate.
* **Integrated runtime/API projection:** Exposes walker entrypoints directly as HTTP APIs while supporting Python/JS ecosystem reuse and emerging native compilation paths.

---

## Architectural Trade-offs & Limitations

* **Python/JS runtime weight & hidden egress:** Embedding LLM calls as implicit language expressions obscures cost accounting, token budgets, `TrustRank` taint tracking, and `Airgap-Local` egress enforcement unless routed through an explicit host proxy.
* **Implicit persistence magic:** Built-in graph persistence hides SQL/transaction boundaries that Sharbh intentionally keeps explicit (`srx-kernel.db`, `srx-audit.db`, `srx-index.db`, `srx-oracle.db`).
* **Unfit for host ADE runtime:** Cannot meet Sharbh's `<50 MB` idle RSS, `<16 ms` editor latency, or zero-Python systems guarantees.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Ergonomic, MIT-licensed syntax uniting graph modeling, typed LLM invocation, and multi-target deployment for teams building AI-native web/data apps.
* Strong developer experience for rapid agent-graph prototyping inside Python/JS ecosystems.

### How Sharbh Outperforms or Uses It
* **Optional external LSP / CLI / MCP target (`Interop`):**
  * Developers authoring Jac applications get normal editor/LSP/terminal/worktree support inside Sharbh, with Jac's CLI discovered externally via `srx doctor`.
  * When Jac apps run agentic tests inside Sharbh, outbound LLM calls route through Sharbh's **host credential-injecting egress proxy** so API keys never enter Jac worker environments and `Airgap-Local` stays enforceable.
  * **Explicit architecture in Sharbh core:** Sharbh keeps graph/DAG state (`srx-kernel.db`), model transport (`srx-llm`), and authorization (`Cedar` `AgentPolicyGate`) strictly explicit and separated—never burying network LLM invocations behind hidden expression syntax.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds hidden `by llm()` network side effects inside pure business-logic or kernel functions.
* Never bundles Python/JS Jac runtimes inside Sharbh's core `MIT` Rust distribution.
* Never obscures transaction, egress, or token-budget boundaries behind magical language persistence.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
