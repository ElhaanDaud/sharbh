# Aider (`Aider-AI/aider`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** *(BYOK / local models e.g. Ollama; upstream maintenance cadence slowed through 2025–2026, prompting community forks such as Aider CE)*
* **Language / Stack:** **Python** (3.10–3.12), Tree-sitter, Git auto-commit loop
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Aider** (`Aider-AI/aider`)

---

## Core Concepts & Technical Mechanisms

### Tree-Sitter PageRank Repo-Map (`repomap.py`)
* Parses symbol definitions and references incrementally across dozens of languages using Tree-sitter queries, builds a cross-file dependency graph, and ranks nodes with **PageRank** weighted toward active chat files.
* Packs the highest-signal signatures and file boundaries strictly inside a configurable token budget so small or frontier LLMs navigate large repositories without dumping whole files into context.

### Model-Tuned Edit Formats & Prompt-Cache Prefix Ordering
* Selects from four edit formats matched to model strengths: **`diff`** (search/replace conflict blocks), **`diff-fenced`** (filename embedded inside the code fence), **`udiff`** (simplified unified diff), and **`whole`**.
* Orders prompt sections deterministically for Anthropic and DeepSeek **prompt caching**: *system prompt -> read-only files -> repo-map -> editable files*, paired with optional cache-warming pings to minimize TTFT and input token spend.
* Closes each successful turn with a tight Git auto-commit loop.

### Surfaces and Unofficial / Power-User Variations
* **Built-in web GUI:** Exposes a local web GUI through the `--browser` flag.
* **Unofficial desktop GUI (`AiderDesk`):** Ships as an open-source (`Apache-2.0`) Electron app with a side-by-side diff viewer and multi-project tabs.
* **Companion integrations:** `AiderDesk` adds token and cost dashboards, MCP support, and connectors for JetBrains and VS Code.

---

## Architectural Trade-offs & Limitations

* **Missing protocol and isolation layers:** Core Aider has **no native MCP, no native ACP, no subagent orchestration, and no OS kernel sandboxing** (MCP exists only in third-party companions/forks).
* **Slowed upstream cadence & Python runtime:** Packaging requires Python 3.10–3.12; upstream momentum slowed notably in 2025–2026 while the ecosystem standardized around MCP, ACP, and worktree agents.
* **No semantic LSP/SCIP or multi-worktree execution:** Tree-sitter regex-like tag extraction misses full type-checked call graphs and symbol renames across generics/macros; auto-committing directly onto the user's active branch risks colliding with manual edits or parallel agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **PageRank repo-map** remains a concise, language-agnostic baseline for packing relevant repository structure into tight local-LLM token budgets.
* Model-specific edit-format selection and **deterministic cache-ordered prompt prefixes** directly lower latency and API costs across long sessions.

### How Sharbh Outperforms or Uses It
* **Pure-Rust PageRank repo-map + SCIP/LSP upgrade inside `srx-index`:** Clean-room reimplements Tree-sitter PageRank ranking natively in Rust (zero Python, `<30 MB` idle RSS) and upgrades tag-only graphs with **SCIP** Protobuf symbol indexes, `SQLite FTS5` BM25 + vector **RRF (`k=60`)** fusion, and LRU-bounded LSP queries — giving small local models accurate cross-file subgraphs without stuffing context past ~30% fill.
* **Unified native patch + hash-anchored edit engine:** Supports Aider's `diff`, `diff-fenced`, `udiff`, and `whole` parsers alongside `apply_patch` and **hash-anchored edits** inside `srx-agent`, verified via `llguidance` / `baml-bridge` decoding where needed.
* **Worktree-safe Git 3.0 commits + full MCP/ACP/sandbox stack:** Replaces direct working-branch auto-commits with isolated APFS `clonefile` / Linux `FICLONE` CoW worktrees, immutable **`ChangeId`** provenance, and `HolisticCheckpoint` snapshots, backed by native **MCP** (`rmcp`), **ACP**, **Task DAG IR** subagents, deterministic prompt-cache prefix ordering, and `srx-sandbox` (`Landlock`/`seccomp`/microVM) isolation.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python 3.10–3.12 runtime and stagnant upstream maintenance lacking MCP, ACP, subagents, or OS sandboxing.
* Direct auto-commits mutating the human developer's active branch without isolated worktrees or blind holdout checks.
* Tag-only AST maps ungrounded by SCIP/LSP type resolution.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1 Tension #6, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
