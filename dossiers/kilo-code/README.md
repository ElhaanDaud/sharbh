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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@kilocode/cli` runs `kilo serve` and headless `kilo run --auto` for CI pipelines. |
| **TUI** | Partial | Interactive terminal sessions share `kilo.jsonc` with IDE extensions. |
| **Desktop GUI** | Indirect | Connects VS Code and JetBrains plugins to the local HTTP/SSE daemon. |
| **IDE** | Full | First-party VS Code and JetBrains extensions backed by `kilo serve`. |
| **Web** | Companion | Proprietary `Kilo-Org/cloud` control plane runs hosted agent sessions. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No TV display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local daemon (`kilo serve`):** Serves HTTP/SSE state so IDE panels, CLI, and remote clients attach to one live session.
* **Headless CI flag (`kilo run --auto`):** Bypasses interactive prompts and enforces pre-configured `kilo.jsonc` glob/tool auto-approve rules.
* **Legacy mode migration:** Supports `.kilocodemodes` copied from Roo Code `.roomodes` alongside newer `.kilo/agents/*.md` files.

---

## Core Concepts and Technical Mechanisms

Kilo Code combines lineage from Roo Code, Cline, and OpenCode-derived server layers behind a local daemon and optional commercial gateway.

* **Local daemon handoff (`kilo serve`):** HTTP/SSE backend bridges VS Code, JetBrains, and CLI clients so tasks continue across surfaces.
* **Specialized modes and CI:** Inherits `Code`, `Ask`, `Architect`, and `Debug` modes alongside `kilo run --auto`, Markdown rules, and an MCP marketplace.
* **Mid-task model switching:** Switches mid-conversation across BYOK/local models or `500+` hosted models routed through `Kilo Gateway`.
* **Local indexing package:** Ships `@kilocode/kilo-indexing` for client-side repository indexing independent of the hosted gateway.

```mermaid
flowchart LR
    Ide["VS Code / JetBrains / CLI"] --> Daemon["kilo serve (HTTP / SSE Daemon, MIT)"]
    Daemon --> Cfg["kilo.jsonc + .kilo/agents/*.md"]
    Daemon --> Idx["@kilocode/kilo-indexing (Local)"]
    Daemon --> Gw["BYOK / Kilo Gateway (Proprietary Cloud)"]
```

---

## Release Notes and Feature Evolution

* **`v7.10.0` (`pushed 2026-12-20`, `28,351` stars, `MIT` client):** Unified Roo Code, Cline, and OpenCode server lineage behind shared `kilo.jsonc`, `kilo serve`, `@kilocode/cli`, `@kilocode/kilo-indexing`, and optional Cloudflare-hosted `Kilo Gateway` cloud agents.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Global & project config** | `~/.config/kilo/kilo.jsonc`, `./kilo.jsonc`, `.kilo/kilo.jsonc` | JSONC shared across VS Code, JetBrains, and CLI | Canonical `.srx/config.toml` layers |
| **Custom agents & modes** | `.kilo/agents/*.md`, `.kilocodemodes` | Markdown agents plus legacy `.roomodes` compatibility | `.agents/` + `Cedar` role rules |
| **Local daemon** | `kilo serve` | HTTP/SSE backend for cross-surface session handoff | `<50 MB` `srxd` UDS daemon |
| **Autonomous CI** | `kilo run --auto` | Uses `kilo.jsonc` glob/tool auto-approve rules | `srx run` with `Cedar` policy floor |

---

## Developer Workflow Analysis

1. **Shared JSONC setup:** Developer authors `~/.config/kilo/kilo.jsonc` and project `.kilo/kilo.jsonc` once for VS Code, JetBrains, and CLI.
2. **Cross-surface session:** `kilo serve` keeps one live session reachable from IDE panels and terminal clients.
3. **Mid-task model swap:** Developer plans with a frontier reasoning model and switches mid-thread to a faster BYOK or gateway model for edits.
4. **Headless CI automation:** Pipelines execute `kilo run --auto` governed by `kilo.jsonc` auto-approve globs and tool rules.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `28,351` GitHub stars (`Kilo-Org/kilocode`, `v7.10.0`, pushed `2026-12-20`).
* **Daemon RSS:** Node.js/TypeScript memory overhead for `kilo serve` and `@kilocode/kilo-indexing` remains `Unmeasured` against `srxd` (`<50 MB` idle target).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on `kilo.jsonc` auto-approve globs and app-level prompts; lacks host-side credential-injecting egress proxies or `Cedar` OS confinement.
* **Split OSS/commercial boundary (pain point):** `Kilo Gateway`, cloud agents, and billing require proprietary Cloudflare Workers/Durable Objects/Queues infrastructure.
* **Multi-lineage config sprawl (pain point):** Combining Cline, Roo Code, and OpenCode conventions creates overlapping config paths (`.kilocodemodes`, `.kilo/agents/*.md`, `kilo.jsonc`).

---

## Architectural Trade-offs and Limitations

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

## Primary Sources

* [Kilo-Org/kilocode GitHub Repository](https://github.com/Kilo-Org/kilocode)
* [Kilo Code Official Documentation](https://kilo.ai/docs)

---

## Cross-References

* [Roo Code Dossier](../roo-code/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
