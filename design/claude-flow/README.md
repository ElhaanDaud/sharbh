# Claude Flow (`ruvnet/ruflo`, formerly `ruvnet/claude-flow`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [ruvnet/ruflo](https://github.com/ruvnet/ruflo)
* **Access & License:** Open-source, **MIT** *(renamed/graduated from `ruvnet/claude-flow` to `ruvnet/ruflo`)*
* **Language / Stack:** TypeScript / **Node.js**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Flow (`ruflo`)** (`ruvnet/ruflo`)
* **Rename Alias:** `ruvnet/ruflo` (formerly `ruvnet/claude-flow`)

> **Rename notice:** Upstream renamed `ruvnet/claude-flow` to `ruvnet/ruflo`. Both names refer to the same repository.
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ruvnet/ruflo` | SPDX `MIT` | release `v3.88.0` | stars `84,782` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Claude Flow (`ruflo`) layers multi-agent swarm topologies, vector memory, and MCP tools around external CLI agents such as Claude Code.

---

## Architectural Trade-offs & Limitations

* **Duplicate orchestration meta-layer:** Sits as a heavy Node.js abstraction over capabilities (`worktrees`, `memory`, `MCP`, `Task DAG`) that Sharbh implements deterministically inside `srx-kernel` and `srx-agent`.
* **High token burn & churn:** Complex swarm topologies amplify prompt tokens, latency, and debugging complexity; frequent rebranding (`claude-flow` -> `ruflo`) adds stability risk.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Explores multi-agent coordination patterns and shared memory over MCP for users running standalone Node.js CLI setups.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Rejected to avoid redundant orchestration layers and token waste.
* Sharbh uses lean, deterministic wave DAGs (`GSD`-style fresh micro-workers), CoW worktree isolation, and transactional `srx-kernel.db` leasing with SQLite circuit breakers.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never wraps a Rust ADE in a Node.js swarm meta-orchestrator or runs unconstrained peer-to-peer chat swarms that burn tokens without verifiable progress.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* Upstream rename alias: `ruvnet/ruflo` (formerly `ruvnet/claude-flow`)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
