# Zhipu GLM-5 Harnesses

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Weights mostly **MIT** *(verify per release)*; API **Commercial**
* **Language / Stack:** OpenAI/Anthropic-compatible endpoints + community ACP adapters
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zhipu GLM-5 Harnesses**

---

## Core Concepts & Technical Mechanisms

Long-horizon tool-calling/skill-tuned open weights runnable locally or remotely.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: OpenAI/Anthropic-compatible endpoints + community ACP adapters.
* Licensing & supply-chain posture: Weights mostly **MIT** *(verify per release)*; API **Commercial**.
* Verdict rationale: Consumed via OpenAI-compatible local/remote router or optional ACP adapters.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Long-horizon tool-calling/skill-tuned open weights runnable locally or remotely.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Consumed via OpenAI-compatible local/remote router or optional ACP adapters.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Weights mostly **MIT** *(verify per release)*; API **Commercial**; OpenAI/Anthropic-compatible endpoints + community ACP adapters) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
