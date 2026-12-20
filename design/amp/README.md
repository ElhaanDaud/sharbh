# Amp (Amp Frontier Corporation)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Amp Code](https://ampcode.com)
* **Access & License:** **Proprietary** commercial license (free Hobby/BYOK tier; paid subscription tiers for hosted resources/team Spaces; spun out of Sourcegraph)
* **Language / Stack:** Rust binary with **embedded Bun JavaScript runtime** (`@ampcode/cli`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Amp**

---

## Core Concepts & Technical Mechanisms

* **Specialized read-only subagents (`Oracle` / `Librarian`):** Offloads frontier reasoning/debugging/review (`Oracle`) and external docs/repo research (`Librarian`) into isolated read-only subagents so main-thread context stays compact.
* **Threads, Orbs & MCP:** Synchronizes persistent threads across devices, executes isolated workloads on local/remote VM runners (**Orbs**), and speaks native **MCP** (including Sourcegraph code-search MCP). First-party ACP flag/package remains unverified beyond ecosystem bridge references.

### Surfaces and Unofficial / Power-User Variations
* **CLI (`@ampcode/cli`):** Serves as the primary local interface for Amp sessions and automation.
* **Editor plugins:** Provides VS Code and Neovim plugins that bridge the editor to the CLI.
* **Web threads UI:** Hosts persistent, cross-device thread views in a web browser.
* **CLI-first shift:** Amp moves away from heavy sidebar extensions for IDEs and prefers thin, CLI-first editor bridges.

---

## Architectural Trade-offs & Limitations

* **Closed source & cloud-coupled infrastructure:** Proprietary commercial terms block crate reuse; thread synchronization and Orb runners assume Amp-hosted cloud services.
* **Embedded Bun JS runtime inside Rust binary:** Retains JS runtime overhead and opaque edit/compaction/caching internals.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean role separation via read-only **Oracle** (deep debugging/review) and **Librarian** (research) subagents prevents noisy lookups from polluting the coding agent's context window.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Attached out of process via external CLI/ACP adapter behind `srx-sandbox` and `AgentPolicyGate` — never bundled into Sharbh's core.
* **Pure-Rust read-only subagents & `srx-oracle`:** Mirrors read-only research/review separation natively inside `srx-agent` (zero embedded Bun JS), pairing it with `srx-index` SCIP/FTS5 retrieval, `Kibitzer`-style sidecar warnings, and a cryptographically isolated **`srx-oracle`** holdout verifier.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary cloud-coupled thread and VM-runner infrastructure.
* Embedding a Bun JavaScript runtime inside a Rust CLI binary.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
