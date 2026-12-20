# Kilo Code

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Kilo-Org/kilocode](https://github.com/Kilo-Org/kilocode)
* **Access & License:** Client/runtime **MIT**; hosted `Kilo Gateway`, cloud agents (`Kilo-Org/cloud`), and team billing **Proprietary**
* **Language / Stack:** TypeScript/JavaScript SDK, local daemon/CLI (`kilo serve`), `@kilocode/kilo-indexing`, VS Code & JetBrains extensions; cloud control plane on Cloudflare Workers/Durable Objects/Queues
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kilo Code** (`Kilo-Org/kilocode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kilo-Org/kilocode` | SPDX `MIT` | release `v7.10.0` | stars `28,351` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kilo Code combines lineage from Roo Code, Cline, and OpenCode-derived server layers behind a local daemon and optional commercial gateway.

* **Local Daemon Session Handoff (`kilo serve`):** A local HTTP/daemon server bridges IDE extensions (VS Code, JetBrains), the terminal CLI, and remote/cloud session handoff so tasks continue across surfaces.
* **Specialized Modes & Autonomous CI:** Inherits `Code`, `Ask`, `Architect`, and `Debug` modes alongside `kilo run --auto` for headless CI execution, Markdown rules/skills, and an MCP marketplace.
* **Mid-Task Model Switching:** Supports switching mid-conversation across BYOK/local models or 500+ hosted models routed through `Kilo Gateway`.
* **Local Indexing Package:** Ships `@kilocode/kilo-indexing` for client-side repository indexing independent of the hosted gateway.

### Surfaces and Unofficial / Power-User Variations
* **CLI (`@kilocode/cli`):** Supports local agent runs plus cloud agent orchestration from the terminal.
* **IDE extensions:** Provides extensions for VS Code and JetBrains linked to the local daemon.
* **Cloud control plane:** Connects local clients to the proprietary Cloud control plane for hosted agent sessions.

---

## Architectural Trade-offs & Limitations

* **Split OSS/commercial boundary:** While the client/daemon is `MIT`, hosted `Kilo Gateway`, cloud agents, and billing rely on proprietary Cloudflare Workers/Durable Objects/Queues infrastructure.
* **JS/TS daemon footprint:** Running `kilo serve` and `@kilocode/kilo-indexing` in Node.js/TS carries higher idle memory overhead and GC latency than a single Rust control daemon.
* **Multi-lineage complexity:** Merging concepts from Cline, Roo Code, and OpenCode-derived servers produces overlapping configuration layers and migration surface area.
* **Unverified credential isolation:** Routing BYOK/gateway traffic from a local daemon lacks documented host-side credential-injecting egress proxies or `Cedar`-gated per-host allowlists.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Local daemon architecture cleanly lets an IDE panel, CLI, and remote client attach to the same live session.
* Mid-task model switching lets developers pair fast/cheap models for editing with frontier reasoning models for planning or debugging.
* Autonomous CI mode (`--auto`) and Markdown rules keep local and headless workflows aligned.

### How Sharbh Outperforms or Uses It
* **Single `<50 MB` idle Rust `srxd`:** Replaces `kilo serve` with a framed Unix-domain-socket daemon enforcing platform peer creds (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`) plus per-launch capability tokens across separate `client`, `worker`, and `admin` sockets.
* **Unified local indexing and model router:** Moves indexing out of Node.js into lazy `srx-index` (SQLite FTS5/vec, Tree-sitter, SCIP, `fastembed`, LRU LSP/DAP) and mid-task model switching into `srx-llm` (`mistral.rs`/Candle/Ollama/`mlx-lm`/remote BYOK) governed by a host-wide Resource Lease Broker tracking CPU RSS and GPU VRAM.
* **Zero hosted gateway dependency:** Ships all local-first routing, session handoff, and offline `Degraded-Queued` buffering without requiring a proprietary cloud gateway or Cloudflare control plane.

### Structural Weaknesses Sharbh Refuses to Inherit
* Commercial gateway coupling for multi-model routing or team features.
* Node.js/TypeScript daemon and indexer processes duplicating memory overhead alongside editor and LSP children.
* Multi-lineage config sprawl; Sharbh standardizes on one layout (`AGENTS.md`, `.srx/`, lazy `SKILL.md`) and one Task DAG IR.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
