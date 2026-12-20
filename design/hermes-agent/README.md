# Hermes Agent (`NousResearch/hermes-agent`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [NousResearch/hermes-agent](https://github.com/NousResearch/hermes-agent) | [hermes-agent.org](https://hermes-agent.org)
* **Access & License:** Open-source, **MIT** (verified via GitHub `/license` API; classifier reports `NOASSERTION`)
* **Language / Stack:** **Python** event-driven agent core + SQLite `FTS5` session search + `MEMORY.md`/`USER.md` + `SKILL.md` Curator + MCP client + messaging gateways
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NousResearch/hermes-agent` | SPDX `NOASSERTION` | release `v1.0.8` | stars `274,676` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary interactive and autonomous runner with `40+` built-in tools and local/remote terminal backends. |
| **TUI** | Partial | Terminal interaction through Python CLI loop and companion layers such as `oh-my-hermes`. |
| **Desktop GUI** | None | No first-party native GPU desktop client inside core repo. |
| **IDE** | None | No first-party VS Code or JetBrains plugin. |
| **Web** | Partial | Local dashboard and messaging gateways (Telegram, Discord, Slack). |
| **Mobile** | Indirect | Steered via Telegram, Discord, and Slack bot gateways. |
| **Tablet** | None | No native tablet interface. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Terminal execution backends:** Selects between local host, Docker, SSH, Modal, Daytona, and Vercel sandboxes.
* **Gateway admin guard:** Requires explicit `allow_admin_from` configuration to prevent unprivileged chat users from running privileged slash commands (for example `/goal gate add`).
* **Five core pillars:** Organizes runtime around Memory, Skills, Soul, Crons (scheduled background tasks), and the self-improving execution loop.
* **Ecosystem wrappers:** Serves as base runtime for parallel-lane layers such as [oh-my-hermes](../oh-my-hermes/README.md).

---

## Core Concepts and Technical Mechanisms

* **Layered durable memory (non-vector baseline):** Stores environment facts and preferences inside plain Markdown files (`MEMORY.md` and `USER.md`) alongside **SQLite FTS5** full-text session search. Avoids mandatory external vector DB infrastructure.
* **Pluggable `MemoryProvider` abstraction:** Exposes a `MemoryProvider` abstract base class managed by `MemoryManager`, allowing drop-in external graph/cognitive stores (such as Honcho or Cognee) with local fallback.
* **Auto-generated `SKILL.md` Curator:** After multi-step tool runs cross a complexity threshold, a Curator sub-agent distills the successful command sequence, parameters, and error-handling notes into reusable `SKILL.md` files loaded into future sessions.
* **40+ native tools + MCP client:** Combines filesystem, shell, web browsing, and code execution tools with dynamic MCP server ingestion across local and remote backends.
* **Provider-agnostic LLM routing:** Works with Nous Portal, OpenRouter, or any local OpenAI-compatible inference server.
* **Scheduled background Crons:** Executes recurring autonomous maintenance and monitoring routines without active chat prompts.

```mermaid
flowchart LR
    Chan["CLI / Telegram / Discord / Slack"] --> Core["Hermes Python Core (40+ Tools)"]
    Core --> Mem["MEMORY.md + USER.md + SQLite FTS5"]
    Core --> Cur["Curator Sub-Agent (SKILL.md Writer)"]
    Core --> Mcp["MCP Client"]
    Core --> Back["Backends (Local / Docker / SSH / Modal / Daytona)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption scale:** `274,676` GitHub stars (`NousResearch/hermes-agent`, `v1.0.8`, pushed `2026-12-20`) — one of the highest-starred open-source agent harnesses.
* **Runtime footprint:** Exact Python interpreter + dashboard idle RSS, Curator token cost per run, and FTS5 recall latency remain `Unmeasured` inside Sharbh's benchmark harness.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Upstream security policy states plainly that the OS environment (Docker/remote backend) — not the Python harness — is the primary boundary against adversarial prompts or chat users.
* **Disclosed CVEs (2026):**
  * **`CVE-2026-144411`:** Messaging gateway command injection via default slash-command execution (`/goal gate add`) invoking `shell=True` without admin gating.
  * **`CVE-2026-140425`:** Permissive CORS and WebSocket origin checks (`v0.16.0`–`v0.22.6`) allowed local browser scripts to read session tokens via `GET /` and run OS commands.
  * **`CVE-2026-14783`:** Path traversal in skill-view file handling.
  * **`CVE-2026-11461`:** Session title resolution authorization bypass.
  * **`CVE-2026-82021`:** Bundled MCP catalog supply-chain risk.
  * **`CVE-2026-130164`:** Screen environment file misconfiguration.
* **Unbounded prompt growth (pain point):** Auto-generated `SKILL.md` and `MEMORY.md` records expand baseline context cost unless pruned aggressively.
* **Memory/skill poisoning (pain point):** Self-written skill documents inherit tainted tool outputs without trust ranking.

---

## Architectural Trade-offs and Limitations

* **Python runtime and transitive sprawl:** Heavy interpreter startup and wide dependency surface conflict with a `<50 MB` static Rust daemon.
* **Host-privilege default:** Running locally without Docker/remote backends leaves host files and credentials exposed.
* **No `TrustRank` taint boundary:** Auto-written skills and memory lack cryptographically ranked provenance (`UserGlobal` vs. `RepoUnverified` vs. `ToolOutput`).
* **Six 2026 CVEs across gateways and dashboards:** Shows the real danger of exposing unauthenticated local HTTP/WebSocket dashboards and `shell=True` chat slash commands.

---

## How Sharbh Surpasses or Uses This

### What Makes Hermes Agent Effective Today

* Proves plain-Markdown durable memory (`MEMORY.md` / `USER.md`) plus SQLite `FTS5` session search delivers high utility without mandatory external vector DBs.
* Automates procedural skill distillation (`SKILL.md`) cleanly under `MIT`.

### How Sharbh Outperforms or Uses It

* **Trust-ranked memory & `srx-dream`:** Tags every learned record with `TrustRank` (`UserGlobal`, `RepoUnverified`, `ToolOutput`) and blocks tainted writes into executable skills (`Cedar` Invariant 3c, `ADR-0003`).
* **Token-capped Zone 0:** Caps base prompts under `1,000` tokens with `<= 8` inline skill stubs instead of injecting unbounded auto-written docs.
* **Hardened pure-Rust kernel (`srxd` + `srx-bots`):** Eliminates `shell=True`, permissive local CORS dashboards, and `GET /` token leaks by communicating over permissioned `UDS`/Named Pipes (`srx-proto` binary RPC) with zero Python runtime (`<50 MB` idle RSS).
* **Blind verification gate:** Validates learned heuristics via `srx-verify` and `srx-oracle` before promotion. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `shell=True` chat gateway slash commands and permissive localhost CORS token endpoints (`CVE-2026-144411`, `CVE-2026-140425`).
* Untrusted auto-written skill documents executing with ambient host privileges.
* Python interpreter startup overhead and unmanaged transitive packages.

---

## Primary Sources

* [Hermes Agent GitHub Repository](https://github.com/NousResearch/hermes-agent)
* [Hermes Agent Official Site](https://hermes-agent.org)
* [OpenCVE — Hermes Agent CVEs](https://www.opencve.io)
* [NeuralTrust — Hermes Agent Security Analysis](https://www.neuraltrust.ai)

---

## Cross-References

* [oh-my-hermes Dossier](../oh-my-hermes/README.md)
* [OpenClaw Dossier](../openclaw/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
