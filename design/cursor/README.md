# Cursor

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** (Anysphere; acquired Continue Dev in June 2026 and Graphite)
* **Language / Stack:** TypeScript, Electron (Chromium + Node.js) fork of `Code - OSS`; proprietary cloud inference, indexing, and background sandbox infrastructure
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Cursor**

---

## Core Concepts & Technical Mechanisms

Cursor demonstrates how separating AI interactions into latency tiers improves perceived editor responsiveness while reusing VS Code's UX surface.

* **Tiered Latency Architecture:** Splits assistance into three distinct loops: **Tab completion** (`<300 ms`), **inline edits** (`2–5 s`), and asynchronous **Agent / Composer** ReAct loops running multi-file edits and terminal commands.
* **Speculative Background Intent Prediction:** Pre-computes likely next edits in the background and gates Tab ghost-text display with an RL-trained acceptance filter to cut noisy suggestions.
* **`Priompt` Priority Context Packing:** Allocates prompt token budgets using declarative priority weights so high-priority slices (active selection, recent edits, diagnostics) survive pruning before older context.
* **Merkle-Tree SHA-256 Incremental Indexing:** Computes SHA-256 hashes over file leaves and directory nodes to detect exact subtree changes, minimizing incremental re-upload/re-embedding work and enabling team-level index reuse.
* **Background Agents:** Dispatches asynchronous tasks inside isolated cloud sandboxes that produce diffs/PRs independently of the local editor window.

### Surfaces and Unofficial / Power-User Variations
* **Cursor CLI and Cloud Agents:** The CLI runs as `agent` or `cursor-agent` with an Ink TUI, headless CI mode, service accounts, and `CURSOR_CONFIG_DIR`. Cloud and Background Agents execute remote tasks outside the editor window.
* **Debug Mode:** Inserts automated runtime log instrumentation. It creates competing root-cause hypotheses before it writes a patch.
* **Browser and Visual Editor:** Supports point-and-prompt DOM edits. Live flexbox, typography, and color controls write changes directly back to source files.
* **Subagents:** Ships `Explore`, `Bash`, and `Browser` subagents. It reads `.cursor/agents/` and stays compatible with `.claude/agents` and `.codex/agents`.
* **Hooks and Cursor Blame:** Exposes `stop`, `beforeSubmitPrompt`, `PreToolUse`, and `PostToolUse` hooks. Cursor Blame records line-level attribution across human, Tab, and model edits.

---

## Architectural Trade-offs & Limitations

* **Closed-source Electron stack:** Forking `Code - OSS` + Chromium carries large idle RAM overhead, slow cold start, and continuous upstream rebase burden.
* **Cloud-coupled core loop:** Tab prediction, Merkle-synced indexing, and Background Agents depend on Anysphere's proprietary cloud servers, conflicting with local-first `Airgap-Local` privacy requirements.
* **No inspectable policy/verification boundary:** Users cannot audit proprietary prompt templates, server-side retention rules, or run blind holdout verification (`VerificationEnvelope`) locally.
* **Opaque ecosystem consolidation:** Acquiring Continue Dev (archived June 2026) and Graphite narrows independent OSS alternatives tied to Cursor's stack.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Latency-tiered UX (sub-300 ms next-edit Tab, short inline edits, async multi-file agent) matches developer attention rhythm.
* Priority-weighted context budgeting (`Priompt`-style packing) keeps prompts dense within fixed context windows.
* Merkle-tree SHA-256 incremental hashing avoids full-repo re-indexing after small edits.

### How Sharbh Outperforms or Uses It
* **Pure-Rust tiered-latency pipeline:** Sharbh delivers all three tiers natively inside `srx-editor` + `srx-llm`—sub-300 ms local FIM/next-edit routing (e.g., `Apache-2.0` Mellum/small local models with VRAM leasing), fast AST-aware inline edits (`srx-editor` + `ast-grep-core`), and async worktree agents (`srx-agent`)—with zero Electron/Chromium memory tax (`<50 MB` idle `srxd`).
* **Local-only Merkle SHA-256 indexer:** `srx-index` implements clean-room SHA-256 Merkle subtree hashing over local worktrees into SQLite (`srx-index.db` FTS5/vec + SCIP + Tree-sitter PageRank repo-map), never transmitting repository chunks to a third-party cloud unless explicitly routed by policy.
* **Deterministic priority packer + prompt-cache ordering:** Sharbh builds a clean-room token-budget packer placing immutable cacheable prefixes first, pinning LSP diagnostics and `Kibitzer` sidecar memory warnings, and dropping low-priority context deterministically.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary Electron forks, closed cloud indexing, and vendor-operated background agent silos.
* Copying proprietary `Priompt` code, prompts, or closed server schemas—Sharbh clean-room implements algorithmic concepts in `MIT OR Apache-2.0` Rust.
* Sending repository embeddings or file chunks off-machine under opaque SaaS terms instead of enforcing the 3-tier OS egress lattice (`Airgap-Local` default).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
