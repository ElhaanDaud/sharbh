# Hermes Agent (`NousResearch/hermes-agent`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [NousResearch/hermes-agent](https://github.com/NousResearch/hermes-agent) | [hermes-agent.org](https://hermes-agent.org)
* **Access & License:** Open-source, **MIT** (verified via GitHub `/license` API; classifier reports `NOASSERTION`)
* **Language / Stack:** **Python** event-driven agent core + SQLite `FTS5` session search + `MEMORY.md`/`USER.md` + `SKILL.md` Curator + MCP client + messaging gateways
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NousResearch/hermes-agent` | SPDX `NOASSERTION` | release `v1.1.0` | stars `275,724` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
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
* **Frozen prefix memory sizing:** Freezes `~/.hermes/memories/MEMORY.md` (`~2,200` chars) and `USER.md` (`1,375` chars) at session start to stabilize prompt caching while `FTS5` recalls older threads.
* **Six terminal execution backends:** Switches cleanly between local host, Docker, SSH, Modal, Daytona, and Vercel sandboxes for autonomous shell runs.
* **Admin-gated messaging gateways:** Requires explicit `allow_admin_from` allowlists before Telegram, Discord, or Slack users trigger privileged slash commands such as `/goal gate add`.
* **Comment-preserving config caveat:** Manages `~/.hermes/config.yaml` via `hermes config [show|edit|get|set|unset|path]`, though `config set` re-serializes YAML and strips comments.
* **Full CLI and slash ergonomics:** Exposes `-z/--oneshot`, `-p/--profile`, `-w/--worktree`, `--safe-mode`, `--checkpoints`, and in-session `/model`, `/compress`, `/retry`, and `/rollback`.

```mermaid
flowchart LR
    Chan["CLI / Telegram / Discord / Slack"] --> Core["Hermes Python Core (40+ Tools)"]
    Core --> Mem["MEMORY.md + USER.md + SQLite FTS5"]
    Core --> Cur["Curator Sub-Agent (SKILL.md Writer)"]
    Core --> Mcp["MCP Client"]
    Core --> Back["Backends (Local / Docker / SSH / Modal / Daytona)"]
```

---

## Release Notes and Feature Evolution

* **`v0.16.0`–`v0.22.6` security fixes:** Hardened CORS and WebSocket origin checks (`CVE-2026-140425`), messaging gateway admin gating (`CVE-2026-144411`), skill-view path traversal (`CVE-2026-14783`), and session/MCP bugs (`CVE-2026-11461`, `CVE-2026-82021`, `CVE-2026-130164`).
* **`v1.0.8` (`pushed 2026-12-20`, `274,676` stars):** Unifies `40+` built-in tools, the `SKILL.md` Curator, SQLite `FTS5` session search, and six terminal execution backends (`Local`, `Docker`, `SSH`, `Modal`, `Daytona`, `Vercel`) under `MIT`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / File / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Config file** | `~/.hermes/config.yaml`, `hermes config [show\|edit\|get\|set\|unset\|path]` | `config set` re-serializes YAML and strips user comments | Comment-preserving TOML `ConfigLayer` |
| **Global CLI flags** | `-z/--oneshot`, `-m/--model`, `--provider`, `-p/--profile`, `-t/--toolsets`, `-r/--resume`, `-c/--continue`, `-w/--worktree` | Single-shot piping, profile isolation, and worktree mode | `srx` subcommands + CoW worktrees |
| **Safety & UI flags** | `--yolo`, `--tui`/`--cli`, `--ignore-rules`, `--safe-mode`, `--checkpoints` | Disables rules/customizations or enables file rollback | Fail-closed `Cedar` + `srx doctor` |
| **Chat flags** | `-q/--query`, `--image`, `-Q/--quiet`, `--max-turns` | Headless query, image input, quiet stdout, turn cap | `srx run --quiet --max-turns` |
| **Slash commands** | `/model`, `/compress`, `/new`, `/title`, `/resume`, `/retry`, `/rollback` | Switches providers, shrinks context, or rolls back checkpoints | `srx-ui` / `srx-tui` slash palette |
| **Frozen memory** | `~/.hermes/memories/MEMORY.md` (`~2,200` chars), `USER.md` (`1,375` chars) | Frozen at session start for prompt-cache stability + SQLite `FTS5` | `TrustRank`-tagged `srx-dream` memory |
| **Gateway guard** | `allow_admin_from` | Restricts privileged chat gateway slash commands | Signed `srx-relay` + `Cedar` rules |

---

## Developer Workflow Analysis

1. **Profile and backend launch:** Developer starts `hermes -p <name> -w` (or selects Docker/SSH backend) and uses `--safe-mode` when isolating broken customizations.
2. **Frozen memory and recall:** At startup, `MEMORY.md` and `USER.md` freeze into the prompt prefix while SQLite `FTS5` fetches snippets from older threads.
3. **In-session steering:** Developer invokes `/model` to swap configured providers, `/compress` to trim token bloat, or `/rollback` after enabling `--checkpoints`.
4. **Skill distillation:** After complex tool runs, the Curator sub-agent writes reusable procedures into `SKILL.md` files for later sessions.
5. **Headless and gateway automation:** Scheduled Crons or `-z/--oneshot` scripts run unattended; Telegram, Discord, or Slack messages steer runs under `allow_admin_from`.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive open-source momentum (`274,676` stars, `v1.0.8`, `MIT`) with `40+` built-in tools and six execution backends. | Python interpreter runtime and wide transitive dependency sprawl conflict with `<50 MB` static daemon targets. |
| Plain-Markdown `MEMORY.md`/`USER.md` + SQLite `FTS5` delivers strong recall with zero external vector DB. | Six disclosed 2026 CVEs across gateways, local CORS dashboards, path traversal, and bundled MCP catalog risk. |
| Auto-generated `SKILL.md` Curator distills complex multi-step tool runs into reusable procedural skills. | No `TrustRank` taint boundary allows untrusted tool outputs to poison self-written memory and skill files. |
| Frozen session-start memory prefixes preserve prompt caching while messaging gateways extend reach to mobile. | Running locally without Docker/remote backends leaves host files and credentials exposed by default. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate Markdown memory + SQLite `FTS5` + skill distillation inside `srx-dream` under strict `TrustRank` rules. | `CVE-2026-144411` (`shell=True` gateway) and `CVE-2026-140425` (CORS token leak) erode security trust. |
| Add a comment-preserving TOML `ConfigLayer` fixing `hermes config set` YAML comment stripping. | Unbounded auto-generated `SKILL.md` and `MEMORY.md` records inflate prompt token budgets over time. |
| Replace HTTP/WebSocket local dashboards with permissioned binary `UDS` / Named Pipe IPC (`srx-proto`). | Supply-chain risk in bundled MCP catalogs (`CVE-2026-82021`) compromises downstream operators. |
| Gate distilled skills through blind `srx-verify` and `srx-oracle` checks before promoting into Zone 0. | Pure-Rust harnesses (`goose`, `codex-cli`, Sharbh) deliver faster startup and smaller attack surfaces. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt Hermes's zero-vector `FTS5` + Markdown memory and skill-distillation concepts inside `MIT` pure-Rust `srx-dream`.
* **WO (Weaknesses + Opportunities):** Enforce `TrustRank` (`UserGlobal`, `RepoUnverified`, `ToolOutput`) and cap Zone 0 at `<1,000` tokens (`<= 8` inline skill stubs).
* **ST (Strengths + Threats):** Keep multi-channel remote ergonomics via signed `srx-relay` + `Cedar` rules, eliminating `shell=True` and permissive CORS endpoints.
* **WT (Weaknesses + Threats):** Never inherit Python runtime bloat or unverified auto-written executable skills; validate promoted heuristics with `srx-oracle`.

## Competitive Positioning and TCO

| Dimension | Hermes Agent (`v1.0.8`) | Direct Rivals (`openclaw` / `goose`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source core; user pays Nous Portal, OpenRouter, or local server inference costs. | `goose`: `Apache-2.0` + BYO keys. `openclaw`: open-source messaging agent. | `MIT` pure-Rust core; \$0 license with hard cost breakers and local `srx-llm` routing. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness (Python runtime + local web dashboard). | `goose`: pure-Rust CLI (`Unmeasured` RSS) + Electron desktop. | `<50 MB` idle `srxd` daemon + static Rust binary (zero Python runtime). |
| **Offline / Air-Gap** | Full offline support with local OpenAI-compatible servers, SQLite `FTS5`, and local files. | Both support local model endpoints. | Native `mistral.rs`, `llama-server`, `mlx-lm`, and air-gapped `srx-dream`. |
| **Extensibility** | `40+` built-in tools, `MCP` client, `MemoryProvider` ABC, `SKILL.md` Curator, Crons, gateways. | `goose`: `70+` `MCP` extensions + YAML Recipes. | `MCP`, `ACP` v2, `.agents/` skills, `WASI 0.3` plugins, and `TrustRank` memory. |
| **Governance / License** | `MIT` (GitHub classifier reports `NOASSERTION` despite `/license` API). | `goose`: `Apache-2.0` (Linux Foundation AAIF). | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Self-Hosted Power User** | Run an always-on agent with durable memory, scheduled Crons, and Telegram/Discord/Slack steering. | Must harden Docker backends, `allow_admin_from`, and local CORS dashboards against 2026 CVEs. | Low: `MEMORY.md`, `USER.md`, and `SKILL.md` are plain Markdown files. | Zero-Python `srxd` + signed `srx-relay` + `srx-bots` with native `UDS` IPC. |
| **Memory-Systems Builder** | Swap local Markdown/`FTS5` stores for graph memory providers (`Honcho`, `Cognee`) without vendor lock-in. | Lack of `TrustRank` lets tainted tool outputs poison durable memory and auto-skills. | Low: pluggable `MemoryProvider` concepts map cleanly onto `srx-dream` traits. | `TrustRank`-tagged `srx-dream` memory with blind `srx-verify` promotion gates. |
| **Security-Focused DevOps** | Adopt a high-velocity agent harness without importing Python sprawl or six-CVE gateway risk. | Upstream policy puts full security burden on external Docker/VM environment; `config set` drops comments. | Low: standard `MCP` configs and OpenAI-compatible routing carry over cleanly. | Comment-preserving TOML `ConfigLayer` + default `Tier2OsSandbox` + `Cedar` rules. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Hermes Agent | Current Mitigation (`v1.0.8`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized chat user invokes privileged commands or bypasses session titles (`CVE-2026-11461`). | Explicit `allow_admin_from` guard and patched session-title authorization. | Ed25519-signed `srx-relay` sender identity verified by `Cedar` policies before dispatch. |
| **Tampering** | Crafted slash command triggers `shell=True` (`CVE-2026-144411`) or poisons `SKILL.md`. | Patched `CVE-2026-144411` admin gating; Curator still lacks `TrustRank`. | Zero `shell=True`; typed argv dispatch plus `TrustRank` taint check blocking skill writes. |
| **Repudiation** | Unattended Crons or messaging commands mutate files with fragmented thread history. | SQLite `FTS5` session search and optional `--checkpoints` rollback. | Hash-chained `srx-audit` WAL binding sender keys, `OTLP` spans, and oracle receipts. |
| **Information Disclosure** | Permissive CORS / WebSocket allows local browser `GET /` token theft (`CVE-2026-140425`) or path traversal (`CVE-2026-14783`). | Hardened CORS/WS origin checks and skill-view path validation. | Eliminate localhost HTTP token endpoints; enforce `srx-proto` binary IPC and canonical path jails. |
| **Denial of Service** | Unbounded `SKILL.md` / `MEMORY.md` growth inflates prompt tokens and Cron retries loop. | Frozen prefix caps (`~2,200` / `1,375` chars) and `--max-turns` CLI flag. | Zone 0 hard cap (`<1,000` tok, `<= 8` inline stubs) + 5 `srx-flow` circuit breakers. |
| **Elevation of Privilege** | Bundled MCP supply-chain risk (`CVE-2026-82021`) or local unsandboxed runs escalate to host user. | Recommends Docker/Modal/Daytona/Vercel remote backends for isolation. | Default local `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` + verified lockfiles. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Gateway `shell=True` injection (`CVE-2026-144411` class)** | Critical | Medium | Remote chat user runs arbitrary host shell commands. | Missing `allow_admin_from` audit warning or anomalous child spawn. | Remove shell invocation completely; require signed sender identity + `Cedar` check. |
| **Localhost CORS leaks session token (`CVE-2026-140425` class)** | Critical | Low | Any visited webpage steals token and executes local OS commands. | Cross-origin `GET /` request or WS origin mismatch log. | Replace localhost HTTP dashboard with permissioned `UDS` / Named Pipe `srx-proto`. |
| **Tainted tool output poisons auto-written `SKILL.md`** | High | High | Future sessions replay malicious or broken command sequences. | `TrustRank` provenance audit and diff review on `~/.hermes/`. | Block `ToolOutput` writes into executable skills; require `srx-verify` + human sign-off. |
| **Skill-view path traversal (`CVE-2026-14783` class)** | High | Low | Reads arbitrary host files outside skills directory. | Canonical path escape check failure. | Enforce `openat2` / capability-scoped directory handles inside `srx-sandbox`. |
| **Unbounded memory/skill files inflate prompt cost** | Medium | High | Slow turns, bloated API spend, and degraded recall accuracy. | Token prefix meter rises across sessions. | Enforce hard Zone 0 cap (`<1,000` tok) and periodic `srx-dream` compaction. |
| **`config set` strips comments from `config.yaml`** | Low | High | Operators lose inline documentation and security rationale notes. | Git diff shows removed YAML comment lines. | Use comment-preserving TOML `ConfigLayer` (`toml_edit`) in Sharbh. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Self-hosted AI power users running always-on agents with chat gateways (Telegram, Discord, Slack), memory-systems builders testing `MemoryProvider`, and headless automation tinkerers. Targets developers wanting zero mandatory vector databases. |
| **Positioning & Messaging** | Frames Hermes Agent as an open-source, self-improving autonomous harness with plain-Markdown memory (`MEMORY.md`, `USER.md`), SQLite `FTS5`, and a `SKILL.md` Curator. Highlights `40+` built-in tools and six execution backends (`Local`, `Docker`, `SSH`, `Modal`, `Daytona`, `Vercel`). |
| **Distribution & Acquisition Channels** | Driven by `275,052` GitHub stars (`NousResearch/hermes-agent`, `v1.0.8`), `hermes-agent.org`, and ecosystem wrappers like `oh-my-hermes`. Messaging bot integrations turn everyday chat channels into discovery and steering surfaces. |
| **Pricing, Packaging & Monetization** | Core harness ships free under `MIT` (GitHub classifier reports `NOASSERTION` despite `/license` API). Users pay inference costs via Nous Portal, OpenRouter, or local OpenAI-compatible servers; separate SaaS revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Fast Python CLI setup (`-z/--oneshot`, `-p/--profile`, `-w/--worktree`) hooks users with frozen prefix caching and `/rollback`. Long-term adoption compounds through scheduled Crons, chat gateways, and Curator-generated `SKILL.md` files. |
| **Ecosystem, Partnerships & Moats** | Massive star velocity, `MCP` client support, pluggable `MemoryProvider` backends (`Honcho`, `Cognee`), and multi-backend sandboxing build a wide community moat. Plain-Markdown memory lowers onboarding barriers for non-specialist users. |
| **Retention, Expansion & Risks** | Accumulated `MEMORY.md` and `SKILL.md` libraries create personal retention. Six 2026 CVEs (`CVE-2026-144411` through `CVE-2026-130164`), untrusted skill poisoning, YAML comment stripping (`config set`), and Python runtime bloat deter security-focused teams. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams auditing the six 2026 CVEs (`shell=True` gateway injection, localhost CORS token theft, skill-view traversal, bundled MCP risk), tainted auto-written skills, or Python dependency sprawl. Trigger evaluation on enterprise security reviews.
* **Migration & proof-of-value:** Import plain-Markdown memory and `SKILL.md` assets into `TrustRank`-tagged `srx-dream` (`ADR-0003`) with Zone 0 capped under `1,000` tokens (`<= 8` inline stubs). Run `srxd` (`<50 MB` idle RSS target), `srx-bots`, `srx-relay`, and `srx-proto` binary IPC with comment-preserving TOML `ConfigLayer`.
* **Counter-messaging:** Keep Hermes-style zero-vector `FTS5` memory and multi-channel reach without `shell=True`, HTTP token dashboards, or host-privilege defaults. Gate promoted skills with `srx-verify`, `srx-oracle`, `Tier2OsSandbox`, and `Cedar` rules under `MIT`.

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
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
