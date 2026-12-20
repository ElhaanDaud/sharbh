# JetBrains Junie / AI Assistant

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [JetBrains Junie](https://www.jetbrains.com/junie/)
* **Access & License:** **Proprietary** commercial products (Junie plugin/CLI, JetBrains Air, CI runner, AI Assistant); **Mellum** code-focused MoE model weights (e.g., Mellum 2 / 2.1, 12B MoE) are **Apache-2.0**
* **Language / Stack:** JVM/Kotlin/IntelliJ Platform; standalone Junie CLI with ACP server mode (`junie --acp true`); open-weight Mellum models runnable locally (Ollama, etc.) or in cloud
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JetBrains Junie / AI Assistant**

---

## Core Concepts & Technical Mechanisms

JetBrains combines proprietary JVM/Kotlin agent tooling with an open agent wire protocol and permissive open-weight code models.

* **Agent Client Protocol (`ACP`) Co-Stewardship:** Junie CLI exposes `junie --acp true`, speaking ACP—an open protocol reusing MCP JSON structures with coding-specific types (inline diffs, Markdown blocks) to decouple agents from editors.
* **Autonomous Task & CI Loops:** Executes multi-step task plans, shell commands, and test suites inside IntelliJ Platform projects, JetBrains Air, or headless CI runners.
* **Open-Weight Mellum MoE Models (`Apache-2.0`):** Mellum 2 / 2.1 (12B MoE) targets low-latency code completion, FIM, RAG, and fast sub-agent routing under a permissive license runnable locally offline.

### Surfaces and Unofficial / Power-User Variations

* **IDE Plugin:** Junie runs inside IntelliJ Platform IDEs with direct access to project indexes.
* **CLI and CI:** `Junie CLI` supports LLM-agnostic BYOK models, CI runners, and `Junie Lite`.
* **Semantic Bridge:** A live IDE-to-CLI bridge connects `Junie CLI` to active JetBrains index and refactor tools.
* **Multi-Agent App:** `JetBrains Air` coordinates ACP and MCP agents. It adds visual diffs and line-anchored comments.

---

## Architectural Trade-offs & Limitations

* **Proprietary JVM footprint:** Junie and IntelliJ Platform carry commercial licensing, JetBrains AI credit/BYOK dependencies, and heavy JVM memory consumption incompatible with a `<50 MB` idle daemon.
* **External trust boundary:** Running `junie` requires isolating an opaque commercial binary outside Sharbh's `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Co-stewards ACP, enabling clean editor-agnostic agent integration over structured stdio/JSON-RPC.
* Releases permissive `Apache-2.0` Mellum 12B MoE weights suitable for local-first low-latency completion and sub-agent routing.

### How Sharbh Outperforms or Uses It
* **Optional ACP `Interop` escape hatch:** For developers with JetBrains licenses, Sharbh invokes `junie --acp true` out-of-process behind `srx-sandbox`, `Cedar` policy authorization, and the host credential-injecting egress proxy—never bundling or requiring JVM/IntelliJ components.
* **Permissive local weights via `srx-llm`:** Sharbh can download and serve `Apache-2.0` Mellum weights locally inside `srx-llm` (under non-Cargo SBOM checks and Resource Lease Broker VRAM leasing) for sub-300 ms FIM and fast triage without JetBrains AI credits.
* **Pure-Rust primary engine:** Sharbh runs its own `srx-agent`, `srx-editor`, and `srx-oracle` verification loop natively without JVM startup or memory cost.

### Structural Weaknesses Sharbh Refuses to Inherit
* Heavy JVM/IntelliJ Platform runtime requirements inside core developer loops.
* Proprietary commercial lock-in or credit-billed inference dependencies when local-first open weights suffice.
* Allowing external ACP binaries unrestricted host filesystem, network, or daemon-socket access.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
