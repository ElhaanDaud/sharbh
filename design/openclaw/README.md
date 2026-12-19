# OpenClaw

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript/Node.js, WebSocket gateway
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenClaw** (`openclaw/openclaw`)

---

## Core Concepts & Technical Mechanisms

Bridges messaging channels (Slack/Discord/Telegram/WhatsApp) to MCP/skills and agents.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript/Node.js, WebSocket gateway.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional external WebSocket/MCP trigger only; keep messaging attack surface outside the kernel.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Bridges messaging channels (Slack/Discord/Telegram/WhatsApp) to MCP/skills and agents.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external WebSocket/MCP trigger only; keep messaging attack surface outside the kernel.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; TypeScript/Node.js, WebSocket gateway) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
