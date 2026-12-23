# Kilo Code

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Kilo-Org/kilocode](https://github.com/Kilo-Org/kilocode)
* **Access & License:** Client/runtime **MIT**; hosted `Kilo Gateway`, cloud agents (`Kilo-Org/cloud`), and team billing **Proprietary**
* **Language / Stack:** TypeScript/JavaScript SDK, local daemon/CLI (`kilo serve`), `@kilocode/kilo-indexing`, VS Code & JetBrains extensions; cloud control plane on Cloudflare Workers/Durable Objects/Queues
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kilo Code** (`Kilo-Org/kilocode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kilo-Org/kilocode` | SPDX `MIT` | release `v7.10.0` | stars `28,370` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

* **Local HTTP/SSE daemon:** Runs `kilo serve` over `HTTP/SSE` so `VS Code`, `JetBrains`, and `@kilocode/cli` share one live session.
* **Merged multi-tool lineage:** Combines `Roo Code`, `Cline`, and `OpenCode` server patterns under one `MIT` client runtime (`Kilo-Org/kilocode`, `v7.10.0`).
* **Layered JSONC configuration:** Resolves settings across `~/.config/kilo/kilo.jsonc`, `./kilo.jsonc`, and `.kilo/kilo.jsonc` for IDE and terminal parity.
* **Agent roles and legacy modes:** Loads custom Markdown agents from `.kilo/agents/*.md` and preserves `.kilocodemodes` compatibility from `.roomodes`.
* **Specialized task modes:** Switches workflows across `Code`, `Ask`, `Architect`, and `Debug` personas alongside Markdown rules and an `MCP` marketplace.
* **Headless CI execution:** Invokes `kilo run --auto` in pipelines to apply pre-configured `kilo.jsonc` glob and tool auto-approve rules.
* **Mid-task model swap:** Swaps models mid-thread between `BYOK` or local providers and `500+` hosted models behind `Kilo Gateway`.
* **Client-side code index:** Bundles `@kilocode/kilo-indexing` in TypeScript and `Node.js` to index repositories locally without cloud calls.
* **Proprietary cloud control plane:** Separates the `MIT` client from `Kilo-Org/cloud` hosted agents and billing built on `Cloudflare` Workers, Durable Objects, and Queues.
* **Sharbh UDS daemon replacement:** Replaces `kilo serve` with `<50 MB` pure-Rust `srxd` over Unix domain sockets with `SO_PEERCRED`, `LOCAL_PEERCRED`, and `LOCAL_PEERPID` (`ADR-0006`).
* **Sharbh zero-gateway routing:** Moves index and model routing into `srx-index` and `srx-llm` with `Degraded-Queued` offline mode and `Cedar` + `Landlock`/`Seatbelt` policy floors (`ADR-0007`).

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

## SWOT Analysis

* **Strengths:** Local `kilo serve` HTTP/SSE handoff across VS Code, JetBrains, and CLI; mid-task model switching; headless `kilo run --auto`; local `@kilocode/kilo-indexing`; `MIT` client; `28,351` stars (`v7.10.0`).
* **Weaknesses:** Proprietary `Kilo Gateway`/cloud plane (`Cloudflare` Workers/Queues); `Node.js`/TS daemon RAM overhead; multi-lineage config sprawl (`.kilocodemodes`, `.kilo/agents/*.md`, `kilo.jsonc`).
* **Opportunities:** Replaces `kilo serve` and JS indexing with `<50 MB` pure-Rust `srxd` UDS and unified `srx-index` + `srx-llm` routing ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Auto-approve globs in `kilo run --auto` bypass fine-grained `Cedar` policies and host credential-injecting egress proxies.

---

## Competitive Positioning and TCO

| Dimension | Kilo Code (`v7.10.0`) | Sharbh `srxd` + `srx-llm` Target |
| --- | --- | --- |
| Primary license | `MIT` client / proprietary cloud | Full `MIT` core + local-first |
| Idle footprint | `Node.js` `kilo serve` + indexer (`unmeasured`) | Target `<50 MB` `srxd` base |
| Config schema | `.kilocodemodes` + `.kilo/` + `kilo.jsonc` | Single `.srx/` + `AGENTS.md` layout |
| Model routing | BYOK or proprietary `Kilo Gateway` | Zero-gateway `srx-llm` (`ADR-0006`) |
| CI policy gate | Glob auto-approve rules | `Cedar` + OS sandbox (`ADR-0007`) |
| Local IPC auth | Local HTTP/SSE server | Partitioned UDS + OS peer creds |

* **Operational TCO:** Eliminating proprietary cloud gateways and `Node.js` indexer duplication lowers both recurring SaaS fees and laptop RAM cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-IDE engineer:** Wants one live session reachable across VS Code, JetBrains, and CLI with mid-task model swaps.
* **CI automation operator:** Wants headless `--auto` runs governed by strict, predictable permission boundaries.
* **Offline/air-gapped team:** Wants local indexing and routing without proprietary `Cloudflare` gateways.
* **Switching costs:** Low; migrating off `kilo.jsonc` consolidates overlapping configs into one `.srx/` layout with zero gateway lock-in.

---

## STRIDE Threat Model

| Category | Risk in Kilo Code (`v7.10.0`) | Mitigation in Sharbh (`srxd` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Local process accesses HTTP/SSE `kilo serve` | Partitioned UDS + `SO_PEERCRED` + cap token |
| **Tampering** | Broad `kilo.jsonc` globs auto-approve unsafe edits | Default-deny `Cedar` policy floor |
| **Repudiation** | Disconnected logs across CLI, IDE, and gateway | Unified `blake3` `srx-audit.db` |
| **Information Disclosure** | BYOK keys lack host credential-injecting proxy | Single host egress proxy (`ByoProxyInjected`) |
| **Denial of Service** | Duplicate JS indexer + IDE plugins bloat RAM | Single lazy `srx-index` + Lease Broker |
| **Elevation of Privilege** | Headless `kilo run --auto` lacks OS sandbox | Enforce `Landlock` / `Seatbelt` / `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Overlapping config precedence | Unexpected auto-approve rule | Medium | Config conflict check | Canonical `.srx/config.toml` + `config inspect` |
| Gateway outage / offline | Hosted routing stops | Medium | HTTP 5xx / timeout | Local-first `srx-llm` + `Degraded-Queued` |
| Auto-approve glob too wide | Unintended CI mutation | High | `Cedar` policy audit | Compile strict deny-wins `Cedar` rules |
| JS daemon memory bloat | Slow IDE/CLI handoff | Low | RSS monitor alert | `<50 MB` pure-Rust `srxd` (`ADR-0006`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-IDE engineers (VS Code and JetBrains) and CI automation teams who want one `MIT` agent CLI/extension with `500+` hosted models or BYOK routing. |
| **Positioning & Messaging** | Unified coding agent (`v7.10.0`) that merges Roo Code, Cline, and OpenCode lineage around `kilo serve` session handoff, mid-task model swaps, and `kilo run --auto`. |
| **Distribution & Acquisition Channels** | Massive GitHub reach (`Kilo-Org/kilocode`, `28,370` stars), VS Code/JetBrains marketplaces, `@kilocode/cli` npm installs, and `kilo.ai` hosted gateway funnel. |
| **Pricing, Packaging & Monetization** | `MIT` client, `@kilocode/cli`, and `@kilocode/kilo-indexing` (`$0` with BYOK/local). Proprietary commercial monetization via `Kilo Gateway`, `Kilo-Org/cloud`, and team billing (`Undisclosed` exact rates). |
| **Sales Motion & Adoption Loop** | Open-core land-and-expand: adopt `MIT` IDE extension plus `kilo serve` locally with `kilo.jsonc`, then upsell teams into `Cloudflare`-hosted `Kilo Gateway` and cloud agents. |
| **Ecosystem, Partnerships & Moats** | Cross-IDE continuity (`VS Code` + `JetBrains` + `CLI`), `.roomodes`/`.kilocodemodes` migration compatibility, local `@kilocode/kilo-indexing`, and `500+` gateway models. |
| **Retention, Expansion & Risks** | Shared `kilo.jsonc` and gateway billing lock in teams. Risks include proprietary `Cloudflare` Workers control-plane split, `Node.js` RAM bloat, config sprawl, and coarse `--auto` globs. |

### Sharbh Counter-GTM Playbook

* Trigger displacement when teams hit `Node.js` `kilo serve` memory overhead, untangle `.kilocodemodes`/`.kilo/`/`kilo.jsonc` config sprawl, or reject proprietary `Cloudflare`-hosted `Kilo Gateway` billing.
* Replace `kilo serve` and `@kilocode/kilo-indexing` with `<50 MB` pure-Rust `srxd` (`SO_PEERCRED`/`LOCAL_PEERCRED` UDS sockets, [ADR-0006](../../adr/0006-transport.md)). Consolidate into `srx-index` (`SQLite` FTS5/vec, Tree-sitter, `SCIP`, `fastembed`), `srx-llm` (`mistral.rs`/Candle/Ollama/`mlx-lm`/remote BYOK), `.srx/config.toml` + `AGENTS.md` + `SKILL.md`, and `Cedar` + `Landlock`/`Seatbelt` ([ADR-0007](../../adr/0007-sandbox.md)).
* Counter-message on full-stack `MIT` openness and safety: zero proprietary cloud gateway needed for multi-model routing, `ByoProxyInjected` host key custody, and deny-wins `Cedar` gates instead of coarse `kilo run --auto` globs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Local daemon architecture cleanly lets an IDE panel, CLI, and remote client attach to the same live session.
* Mid-task model switching lets developers pair fast/cheap models for editing with frontier reasoning models for planning or debugging.
* Autonomous CI mode (`--auto`) and Markdown rules keep local and headless workflows aligned.

### How Sharbh Outperforms or Uses It
* **Single `<50 MB` idle Rust `srxd`:** Replaces `kilo serve` with a framed Unix-domain-socket daemon enforcing platform peer creds (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`) plus per-launch capability tokens across separate `client`, `worker`, and `admin` sockets ([ADR-0006](../../adr/0006-transport.md)).
* **Unified local indexing and model router:** Moves indexing out of Node.js into lazy `srx-index` (SQLite FTS5/vec, Tree-sitter, SCIP, `fastembed`, LRU LSP/DAP) and mid-task model switching into `srx-llm` (`mistral.rs`/Candle/Ollama/`mlx-lm`/remote BYOK) governed by a host-wide Resource Lease Broker tracking CPU RSS and GPU VRAM ([ADR-0007](../../adr/0007-sandbox.md)).
* **Zero hosted gateway dependency:** Ships all local-first routing, session handoff, and offline `Degraded-Queued` buffering without requiring a proprietary cloud gateway or Cloudflare control plane.

### Structural Weaknesses Sharbh Refuses to Inherit
* Commercial gateway coupling for multi-model routing or team features.
* Node.js/TypeScript daemon and indexer processes duplicating memory overhead alongside editor and LSP children.
* Multi-lineage config sprawl; Sharbh standardizes on one layout (`AGENTS.md`, `.srx/`, lazy `SKILL.md`) and one Task DAG IR.

---

## Primary Sources

* [Kilo-Org/kilocode GitHub Repository](https://github.com/Kilo-Org/kilocode)
* [Kilo Code Releases (`v7.10.0`)](https://github.com/Kilo-Org/kilocode/releases)
* [Kilo Code Official Documentation](https://kilo.ai/docs)

---

## Cross-References

* [Roo Code Dossier](../roo-code/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
