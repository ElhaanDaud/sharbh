# MS Agent Framework / CrewAI / Mastra

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Cores **MIT / Apache-2.0** *(CrewAI cloud/governance **Proprietary**; Mastra `ee/` **Proprietary Enterprise License**)*
* **Language / Stack:** **.NET (C#) / Python / TypeScript (Node.js)**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MS Agent Framework / CrewAI / Mastra**

---

## Core Concepts & Technical Mechanisms

* **Microsoft Agent Framework (`microsoft/agent-framework`):** Consolidates AutoGen multi-agent conversations with Semantic Kernel DI/plugins/telemetry for .NET and Python services.
* **CrewAI (`crewAIInc/crewAI`):** Role-based persona "crews" paired with deterministic event "Flows" in Python.
* **Mastra (`mastra-ai/mastra`):** Full-stack Node.js/TS agent framework bundling workflows, RAG, memory, evals, and local studio (`ee/` enterprise split).

---

## Architectural Trade-offs & Limitations

* **Incompatible non-Rust runtimes & open-core `ee/` splits:** Heavy .NET/Python/Node.js service orientations conflict with Sharbh's `<50 MB` idle Rust desktop/CLI architecture; persona-heavy crews add token overhead and brittleness to repository engineering.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serve teams building web backends or enterprise service agents natively inside .NET, Python, or TypeScript stacks.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Excluded from Sharbh's workspace, runtime, and interop defaults.
* Sharbh builds lean, deterministic coding workflows natively in `MIT OR Apache-2.0` Rust (`ade-kernel` + `ade-agent-worker` + `rmcp`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds .NET/Python/Node.js enterprise agent frameworks or `ee/` open-core boundaries into Sharbh.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
