# dmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript/Node.js wrapping `tmux` + `git`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dmux** (`standardagents/dmux`)

---

## Core Concepts & Technical Mechanisms

Per-pane git worktree/branch naming, read-only file browser, durable chat resume.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript/Node.js wrapping `tmux` + `git`.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional external helper only; Sharbh owns native Rust worktree orchestration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Per-pane git worktree/branch naming, read-only file browser, durable chat resume.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external helper only; Sharbh owns native Rust worktree orchestration.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; TypeScript/Node.js wrapping `tmux` + `git`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
