# Chrome DevTools MCP

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Node.js / Chromium MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chrome DevTools MCP**

---

## Core Concepts & Technical Mechanisms

Console/network/perf/source-map debugging.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Node.js / Chromium MCP.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: External browser debugging runner (ephemeral profile).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Console/network/perf/source-map debugging.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External browser debugging runner (ephemeral profile).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Node.js / Chromium MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
