# Claude Flow (`ruflo`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT** *(renamed/graduated from `ruvnet/claude-flow` to `ruvnet/ruflo`)*
* **Language / Stack:** TypeScript / **Node.js**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Flow (`ruflo`)** (`ruvnet/ruflo`)

---

## Core Concepts & Technical Mechanisms

Claude Flow (`ruflo`) layers multi-agent swarm topologies, vector memory, and MCP tools around external CLI agents such as Claude Code.

---

## Architectural Trade-offs & Limitations

* **Duplicate orchestration meta-layer:** Sits as a heavy Node.js abstraction over capabilities (`worktrees`, `memory`, `MCP`, `Task DAG`) that Sharbh implements deterministically inside `ade-kernel` and `ade-agent-worker`.
* **High token burn & churn:** Complex swarm topologies amplify prompt tokens, latency, and debugging complexity; frequent rebranding (`claude-flow` -> `ruflo`) adds stability risk.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Explores multi-agent coordination patterns and shared memory over MCP for users running standalone Node.js CLI setups.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Rejected to avoid redundant orchestration layers and token waste.
* Sharbh uses lean, deterministic wave DAGs (`GSD`-style fresh micro-workers), CoW worktree isolation, and transactional `ade-kernel.db` leasing with SQLite circuit breakers.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never wraps a Rust ADE in a Node.js swarm meta-orchestrator or runs unconstrained peer-to-peer chat swarms that burn tokens without verifiable progress.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
