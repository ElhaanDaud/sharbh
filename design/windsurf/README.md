# Windsurf

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** *(formerly Codeium; acquired by Cognition AI in late 2025 for ~$250M after collapsed OpenAI bid and Google DeepMind licensing/talent deals)*
* **Language / Stack:** TypeScript, Electron `Code - OSS` fork; proprietary cloud retrieval/indexing and hybrid model backend
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Windsurf**

---

## Core Concepts & Technical Mechanisms

Windsurf pairs a `Code - OSS` desktop editor with a stateful multi-step agent engine (`Cascade`) and custom completion models.

* **`Cascade` Agent Engine:** Maintains continuous awareness of open editors, recent edits, terminal output, and linter/compiler feedback across multi-file agent loops so users do not have to re-explain repository state each turn.
* **Hybrid Fast/Frontier Model Pairing:** Pairs low-latency proprietary `Supercomplete` / `Windsurf Tab` models for cursor-local edits with frontier planning models inside `Cascade`.
* **Devin Convergence Direction:** Following late-2025 acquisition by Cognition AI (creators of Devin), Windsurf's roadmap shifted toward bridging interactive desktop editing with Devin's asynchronous cloud microVM runs.

### Surfaces and Unofficial / Power-User Variations
* **Devin Desktop rebrand:** Cognition consolidated and rebranded Windsurf as **Devin Desktop**.
* **Devin Local (replaces Cascade):** Legacy `Cascade` reached end of life. **Devin Local** replaces it with a Rust rewrite on open ACP.
* **Codemaps and Arena Mode:** Codemaps generate SWE-1.5 architecture and data-flow maps. Arena Mode and Fusion route tasks across lead and sidekick models.
* **Unofficial `windsurf-unlocked` configs:** Community configurations add Graph RAG, vault memories, and ACP multi-provider profiles.

---

## Architectural Trade-offs & Limitations

* **Closed-source Electron footprint:** Inherits Chromium/Node.js RAM consumption, startup latency, and VS Code fork maintenance overhead.
* **Corporate transition risk:** Multiple high-profile M&A events in 2025 (collapsed OpenAI acquisition, Google DeepMind deal, Cognition AI acquisition) create product continuity and licensing uncertainty for teams building workflows around it.
* **Cloud-bound context engine:** Proprietary retrieval/indexing and custom Tab/Supercomplete models prevent offline or strictly local-first execution.
* **No independent sandbox/policy proof:** Lacks user-auditable OS-level confinement profiles (`Landlock`/microVM), `Cedar` authorization rules, or blind holdout verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Continuous `Cascade`-style context sharing across editor actions, terminal errors, and agent steps reduces manual copy-pasting of diagnostics.
* Combining small low-latency edit models with larger planning models keeps interactive typing responsive while reserving frontier budgets for multi-file reasoning.

### How Sharbh Outperforms or Uses It
* **Event-driven continuous context inside `srxd`:** Sharbh replaces proprietary `Cascade` state with structured events flowing between `srx-editor`, `srx-pty` (`OSC 133`/`7501` shell command boundaries and exit codes), and LRU LSP diagnostics in `srx-index`. Agents consume live structured context without screen scraping or cloud indexing.
* **Native Rust hybrid model router:** `srx-llm` routes fast completions/FIM to local small models (`mistral.rs`, `mlx-lm`, `llama-server`, or `Apache-2.0` Mellum weights) and reserves multi-step planning for larger local or BYOK frontier endpoints—all under explicit VRAM leases.
* **One runtime for interactive and async work:** Instead of stitching a desktop IDE fork to a separate SaaS microVM vendor, Sharbh runs interactive `Pair/XP` turns and asynchronous `Supervised Wave` / `Dark Factory` worktree DAGs over the same `srx-kernel` Task DAG IR and local/cluster `SandboxProvider`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Electron/Chromium desktop overhead and closed-source cloud retrieval dependencies.
* Vendor lock-in exposed to corporate M&A pivots, pricing changes, or abrupt product discontinuations.
* Unbounded ambient context injection without `TrustRank × ActionRisk` taint checks or secret redaction.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
