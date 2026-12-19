# GitHub Copilot CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary**
* **Language / Stack:** Node.js / standalone binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot CLI**

---

## Core Concepts & Technical Mechanisms

* Terminal-based, worktree-aware coding agent integrated with GitHub Copilot subscriptions, repositories, and PR workflows.

---

## Architectural Trade-offs & Limitations

* **Closed-source & GitHub subscription lock-in:** Requires paid Copilot authentication and GitHub-hosted cloud endpoints; zero reusable crates or offline local-model execution.
* **External runtime dependency:** Runs as a closed binary/Node.js tool outside Sharbh's immutable `Cedar` policy and `ade-oracle` holdout boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Familiar terminal workflow for developers already paying for GitHub Copilot seats and working inside GitHub-hosted repositories.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process behind `ade-sandbox`, `AgentPolicyGate`, and the host egress proxy for users bringing existing Copilot subscriptions.
* **Offline-capable pure-Rust primary runtime:** Sharbh delivers CoW worktree execution, Task DAG IR orchestration, local LLM routing (`ade-llm-worker`), and sequential **Refinery** merges with zero Copilot seat or cloud dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source vendor binary requiring cloud seat billing for core local terminal coding tasks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 2, 4, 19)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
