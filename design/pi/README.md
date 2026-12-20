# Pi (`earendil-works/pi`, formerly `badlogic/pi-mono`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [earendil-works/pi](https://github.com/earendil-works/pi)
* **Access & License:** Open-source, **MIT** (`pi.dev`)
* **Language / Stack:** **TypeScript / Node.js** (also runnable on Bun), npm workspace monorepo (`pi-ai`, `pi-agent-core`, `pi-tui`, `pi-web-ui`, `pi-coding-agent`)
* **Sharbh Verdict:** **Supersede** *(clean-room deliver `<1k`-token minimal mode, branchable session trees, and cache-safe compaction natively in Rust; optional `pi-acp` escape hatch)*
* **Source Entry:** **Pi** (`earendil-works/pi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `earendil-works/pi` | SPDX `MIT` | release `v1.10.0` | stars `127,827` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Minimalist `<1k`-Token Baseline & 4 Core Tools
* Ships a `<1,000`-token system prompt paired with just four built-in tools (`read`, `write`, `edit`, `bash`), keeping baseline context overhead tiny and leaving token budget for code and local models.
* Intentionally omits built-in subagents, plan mode, permission popups, MCP, and OS sandboxing from core, delegating them to third-party TypeScript extensions/packages (e.g., micro-VM extensions like Gondolin, or line-hash editing extensions like `pi-hashline-edit-pro`).

### Wire Normalization, Branchable JSONL Trees & Cache-Safe Compaction
* **`pi-ai`:** Normalizes four major LLM wire protocols (OpenAI Completions, OpenAI Responses, Anthropic Messages, Google Generative AI).
* **Branchable JSONL session trees (`/tree`, `/fork`):** Stores conversation history as a DAG/tree of JSONL nodes so developers can fork explorations, backtrack, and compare branches without losing prior paths.
* **Headless RPC mode (`--mode rpc`):** Exposes JSON-line RPC over stdio; community **`pi-acp`** bridges RPC mode to ACP.
* **Cache-safe compaction (`CompactionEntry`):** Explicitly sets `cacheRetention: "none"` on transient summarization calls so compaction requests never pollute or evict hot provider prompt caches.

### Surfaces and Unofficial / Power-User Variations
* **Terminal CLI and `/tree`:** Exposes interactive sessions with `/tree` branchable session history and `--mode rpc` stdio output.
* **`pi install` extensions:** Installs community packs such as `opencode-pi`, Git safety guardrails, quota recovery tools, and memory packs.
* **Community GUIs:** Adds `pi-gui` (an open-source desktop app for worktrees) and `pi-web` (a browser UI).

---

## Architectural Trade-offs & Limitations

* **Node.js/TypeScript runtime dependency:** Requires Node.js (or Bun) and npm package management, inflating idle RSS and complicating single-binary distribution relative to pure Rust.
* **Security delegated to third-party npm packages:** Leaving OS sandboxing, MCP authorization, and permission boundaries entirely to community extensions produces uneven audit quality and fail-open gaps.
* **Basic default edit format:** Ships basic replacement/patch editing unless users install third-party extensions such as `pi-hashline-edit-pro`.
* **No unified IDE / worktree / verification surface:** Missing native CoW worktrees, LSP/DAP indexing, Task DAG IR, sequential Refinery merge queue, and blind holdout oracles.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Minimal `<1k`-token prompt + 4-tool baseline** preserves context capacity for smaller local models and keeps behavior predictable.
* **Branchable JSONL session trees** (`/tree`/`/fork`) and **cache-safe compaction (`cacheRetention: "none"`)** solve real long-session and prompt-cache-thrashing bugs.

### How Sharbh Outperforms or Uses It
* **Built-in `<1k`-token minimal mode in pure Rust:** Exposes an opt-in low-overhead profile inside `srx-agent` (`<40 MB` idle RSS, zero Node/Bun) delivering the 4-tool baseline with optional escalation to **hash-anchored edits**, LSP/DAP tooling, and PTC (`psychoscript` / `WASI 0.3`).
* **SQLite/append-only branchable session trees + `ChangeId` provenance:** Persists forked/branched session trees alongside `HolisticCheckpoint` manifests and `srx-vcs` worktrees inside `srx-kernel.db` so branching a conversation can optionally pair with branching the CoW Git worktree and DB snapshot atomically.
* **Cache-safe compaction by default:** Sets non-caching transient flags (`cacheRetention: "none"` semantics) across all compaction and summarization calls inside `AgentRuntime` while keeping prompt prefixes deterministically ordered.
* **First-party kernel security instead of npm extensions:** Keeps `srx-sandbox` (`Landlock`/`seccomp`/microVM), `Cedar` policies, host egress proxies, and `sigstore`-verified `WASI 0.3` extensions immutable in core while leaving optional **`pi-acp`** interop available for developers with custom Pi extension stacks.

### Structural Weaknesses Sharbh Refuses to Inherit
* Delegating OS sandboxing, MCP, and permission gating to unaudited third-party npm packages.
* Requiring Node.js/Bun for a minimalist coding-agent loop.
* Session forks disconnected from worktree state, `HolisticCheckpoint` manifests, and Refinery merge queues.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1, 18.2, 19)
* [OMP Dossier](../omp/README.md)
* [Senpi Dossier](../senpi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
