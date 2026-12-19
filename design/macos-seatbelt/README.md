# macOS Seatbelt

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** deprecated macOS facility
* **Language / Stack:** SBPL profiles via `/usr/bin/sandbox-exec`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **macOS Seatbelt (`sandbox-exec`)**

---

## Core Concepts & Technical Mechanisms

Subprocess file/network restriction for native macOS builds. Allows indirect Mach/XPC egress; deprecation risk.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: SBPL profiles via `/usr/bin/sandbox-exec`.
* Licensing & supply-chain posture: **Proprietary** deprecated macOS facility.
* Verdict rationale: Best-effort Tier 2 guardrail for native macOS builds and Intel/<=macOS 15; cannot enforce `Airgap-Local` alone.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Subprocess file/network restriction for native macOS builds. Allows indirect Mach/XPC egress; deprecation risk.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Best-effort Tier 2 guardrail for native macOS builds and Intel/<=macOS 15; cannot enforce `Airgap-Local` alone.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** deprecated macOS facility; SBPL profiles via `/usr/bin/sandbox-exec`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
