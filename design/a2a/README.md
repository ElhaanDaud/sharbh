# A2A (Linux Foundation)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [a2aproject/A2A](https://github.com/a2aproject/A2A)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** HTTP/gRPC/SSE Agent Cards
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **A2A** (Linux Foundation)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `a2aproject/A2A` | SPDX `Apache-2.0` | release `v1.0.1` | stars `27,010` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Agent-to-Agent (A2A) protocol was launched by Google (April 2025) and donated to The Linux Foundation (June 2025) under **Apache-2.0** with multi-language SDKs including Rust. It complements MCP (tools) and ACP (editor-to-agent UI) by standardizing task delegation across independent remote agents.

* **Agent Cards:** Machine-readable discovery manifests describing capabilities, authentication schemes, and supported content types.
* **Opaque remote execution:** Remote agents execute without exposing internal memory, prompts, or tool wiring to callers.
* **Lifecycle & transports:** Models asynchronous task states (`working`, `input-required`, `completed`, `failed`) over JSON-RPC 2.0, HTTP/REST, gRPC, SSE, and webhooks.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Networked HTTP/gRPC/SSE protocol suited to cross-organization or cluster boundaries; exposed optionally behind `srx-cluster` or `agentgateway` sidecars.
* **Licensing & supply-chain posture:** **Apache-2.0** (Linux Foundation).
* **Overkill for local subagents:** Running HTTP/gRPC servers and Agent Card discovery just to coordinate same-machine worker subagents adds latency, serialization cost, and attack surface compared to framed local UDS RPC or ACP v2.
* **Verdict rationale:** Optional remote delegation protocol (not used for same-machine subagents).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enables vendor-neutral task delegation between autonomous agents across organizational and framework boundaries with opaque internal state.
* Pairs cleanly with `agentgateway` / `kgateway` for enterprise egress authorization, PII masking, and telemetry.

### How Sharbh Outperforms or Uses It
* **Strict boundary for remote delegation only:** Same-machine subagents inside Sharbh communicate via authenticated Unix Domain Sockets (UDS) inside `srxd` / `srx-agent`, never A2A HTTP stacks.
* **Optional enterprise `Interop`:** Exposes outbound/inbound A2A task delegation behind `AgentPolicyGate`, `Cedar` authorization, and optional `agentgateway` egress proxies (single hop, `srx.policy_applied=true`), carrying `TrustRank` taint tags on opaque remote responses.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No local HTTP server attack surface on solo laptops:** Default local workflows spawn zero A2A listeners.
* **No blind trust of opaque remote agent outputs:** Remote task artifacts enter local workspaces as untrusted tainted outputs subject to `VerificationEnvelope` checks and `Cedar` policy gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
