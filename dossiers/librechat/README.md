# LibreChat

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [LibreChat-AI/LibreChat](https://github.com/LibreChat-AI/LibreChat) *(transferred from `danny-avila/LibreChat`; `librechat.ai`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript / Node.js / Bun** (`api/`, `client/`, `config/`, `bun.lock`, `Dockerfile.multi`, `deploy-compose.langfuse-fanout.yml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LibreChat** (`LibreChat-AI/LibreChat`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `LibreChat-AI/LibreChat` | SPDX `MIT` | release `v0.8.9` | stars `48,436` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Docker Compose, Bun/Node server scripts, and `config/` administration helpers. |
| **TUI** | None | Web-first platform; no terminal UI. |
| **Desktop GUI** | None | Self-hosted browser application (`Dockerfile.multi`, Railway/Sealos templates). |
| **IDE** | None | Experimental BYOM adds per-chat workspaces and PR tracking inside the web UI. |
| **Web** | Full | Complete multi-user web platform with RTL layouts, themes, passkeys, voice, and `MCP Apps`. |
| **Mobile** | None | Responsive browser UI; no native mobile app documented in root README. |
| **Tablet** | None | Browser UI only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Bun and Node tooling:** Ships `.bun-version`, `bun.lock`, `.nvmrc`, `Dockerfile`, and `Dockerfile.multi`.
* **Langfuse observability fan-out:** Includes root `deploy-compose.langfuse-fanout.yml` and Langfuse prompt catalog integration.
* **Agent guidance files:** Maintains `.claude/`, `.codex/`, `.devcontainer/`, `AGENTS.md`, `CONTEXT.md`, and `.oss-scanner/`.

---

## Core Concepts and Technical Mechanisms

* **Unified `MIT` multi-provider gateway:** Connects OpenAI, Anthropic, Google Gemini, DeepSeek, and local endpoints under `MIT` terms without custom commercial license riders.
* **Workspace monorepo layout:** Splits frontend React UI in `client/`, legacy Express routes in `api/`, and shared TypeScript logic inside `packages/api`.
* **Shared contracts and schemas:** `packages/data-provider` defines frontend-backend API types, while `packages/data-schemas` shares database models across backend services.
* **Declarative YAML configuration:** `librechat.yaml` (modeled on `librechat.example.yaml`) configures `endpoints`, model specs, `fileStrategy`, and user token `balance` limits.
* **Primary data and search stores:** `MongoDB` stores users, chats, and settings, while `Meilisearch` indexes conversations with `npm run reset-meili-sync` repair scripts.
* **Separate RAG and vector service:** A dedicated Python FastAPI RAG service chunks uploaded files and queries PostgreSQL `pgvector` stores for grounded context.
* **Native `MCP` and `MCP Apps`:** `mcpServers` connects external tools over `stdio`, `sse`, or `streamable-http` transports and renders interactive `MCP Apps` panels.
* **Deferred tool discovery and skills:** `defaultPinnedTools` pins core actions such as `artifacts` and `execute_code`, while deferred Tool Search loads Skills on demand.
* **Background and resumable agents:** Release `v0.8.9` adds Background Responses, resumable Subagents, inline Ask User prompts, Chat Projects, and Scheduled Chats.
* **Event-driven and BYOM workflows:** `agentEvents` and `remoteAgents` support Slack Agent Channels, pull request triggers, and experimental personal-machine workspaces.
* **Multi-user security controls:** Passkey authentication, explicit tool approval cards, role permissions, and `Dockerfile.multi` container builds isolate multi-tenant deployments.

```mermaid
flowchart LR
    Users["Multi-User Browser (Passkeys + Themes)"] --> Api["LibreChat API (TS / Node / Bun)"]
    Api --> Agents["Agents + Subagents + Background Responses"]
    Api --> Tools["MCP + MCP Apps + Deferred Tool Search + Skills"]
    Api --> Byom["Experimental BYOM Workspaces + Slack Channels"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.9` (`pushed 2026-12-21`, `48,435` stars, `9,991` forks, `MIT`):** Landmark release adding Chat Projects, passkeys, Slack Agent Channels (beta), Background Responses, SDK-backed Agents, `MCP Apps`, deferred Tool Search, Langfuse prompt catalog, experimental BYOM workspaces/PR tracking, inline Ask User prompts, resumable Subagents, and Read Aloud.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration directory:** Organizes deployment settings inside `config/`, `.env.example`, and `UPGRADING.md`.
* **App layout:** Splits backend in `api/` and frontend in `client/`, with multi-stage `Dockerfile.multi` and `deploy-compose.langfuse-fanout.yml`.

---

## Developer Workflow Analysis

1. **Deploy self-hosted server:** Operator launches LibreChat via `Dockerfile.multi`, Docker Compose, Railway, or Sealos.
2. **Configure auth and providers:** Team enables passkeys, connects OpenAI/Claude/Gemini/DeepSeek/Ollama, and attaches `MCP` servers.
3. **Create Chat Projects and Agents:** Engineers configure shared instructions, reference files, Skills, deferred Tool Search, and Langfuse prompts.
4. **Run background and BYOM flows:** Users trigger resumable Subagents, approve inline tool prompts, and manage experimental personal-machine workspaces.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Node/Bun web server plus multi-service compose stack).
* **GitHub traction:** `48,435` stars, `9,991` forks, and `1,033` open issues on `LibreChat-AI/LibreChat` (`MIT`), tag `v0.8.9`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong `MIT` posture vs peers:** Clean `MIT` license avoids the custom legal restrictions found in `open-webui` and `dify`.
* **Web/multi-tenant attack surface:** Hosting Code Interpreter, BYOM machine enrollment, and Slack channels requires strict per-user sandboxing and `Cedar`-style policy checks.
* **CVEs and advisories:** No specific CVE IDs cited in README excerpt (`v0.8.9` notes Node.js security updates and stronger auth/file/tool safeguards).
* **User pain points:** `1,033` open issues; heavy multi-service compose setup; BYOM and SDK-backed Agents remain highly experimental.

---

## Architectural Trade-offs and Limitations

* **Self-hosted web monolith vs six-surface Rust ADE:** Optimized as a multi-user browser chat platform rather than a low-RSS native CLI/TUI/GUI/editor/mobile ADE.
* **Node/Bun/Docker stack vs static binary:** Higher memory usage and upgrade churn (`UPGRADING.md`) than pure-Rust `srx`/`srxd`.
* **Experimental coding primitives:** BYOM workspaces and PR tracking lack OS CoW worktrees, `SCIP`/`LSP` indexing, and `Refinery` merge queues.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`48,435` stars), remarkably complete `v0.8.9` feature set (`MCP Apps`, deferred Tool Search, passkeys, resumable Subagents, Background Responses), and active daily commits.
* **Weaknesses:** Heavy Node/Bun/Docker stack, `1,033` open issues, and highly experimental BYOM coding workspaces.
* **Opportunities:** Validates deferred Tool Search, Background Responses, inline Ask User cards, and resumable Subagents inside Sharbh's pure-Rust ADE.
* **Threats:** Native pure-Rust multi-surface ADEs beat browser monoliths on latency, idle RSS, and OS-enforced sandboxing for developer workflows.

---

## Competitive Positioning and TCO

| Dimension | LibreChat (`v0.8.9`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | TypeScript / Node / Bun + Docker | Pure-Rust `srx` / `srxd` |
| Tool scaling | Deferred Tool Search + `MCP Apps` | Lazy `MCP` + `WASI 0.3` stubs |
| Subagent lifecycle | Resumable background Subagents | CoW worktrees + `Refinery` (`ADR-0005`) |
| Auth / approvals | Passkeys + inline tool approvals | OS keyring + `ByoProxyInjected` + `Cedar` |
| Coding surface | Experimental BYOM web workspaces | Native editor, `LSP`, `SCIP`, 6 surfaces |

* **Operational TCO:** Moving LibreChat's best UX concepts into native Rust eliminates Node/Bun/Docker overhead and graduates experimental workspaces into deterministic CoW worktrees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an `MIT`-licensed multi-provider platform featuring `MCP Apps`, deferred Tool Search, and passkey security.
* **Team operator:** Wants Background Responses and resumable Subagents that survive dropped browser or SSH connections.
* **Developer team:** Wants true coding-ADE primitives (editor, `SCIP`, CoW worktrees, `Refinery`) beyond browser chat with experimental BYOM.
* **Switching costs:** Low; `MCP` configs, Markdown Skills, and OpenAI-compatible provider entries map cleanly into `.srx/`.

---

## STRIDE Threat Model

| Category | Risk in LibreChat (`v0.8.9`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Slack channel webhook spoofs user approval | Signed IPC + verified channel tokens |
| **Tampering** | Code Interpreter or BYOM agent alters host files | CoW worktrees + `Landlock`/`Seatbelt` |
| **Repudiation** | Background jobs span web/compose logs | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Multi-tenant server env leaks provider keys | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded background Subagents drain quotas | Hard budget and step circuit breakers |
| **Elevation of Privilege** | Broad host tools exposed to SDK-backed Agents | Per-session `Cedar` grants (`CMD_MCP_CALL`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Experimental BYOM exposes host machine | Unintended file/shell edits | High | Trust gate check | Enforce `Landlock`/`Seatbelt` + CoW defaults |
| Large backlog (`1,033` open issues) hides bugs | Delayed security/UX fixes | Medium | Release audit | Keep minimal pure-Rust workspace |
| Node/Bun dependency CVE | Web server compromise | High | Dependency scan | Ship static pure-Rust `srx` binary |
| Dropped chat connection loses agent progress | Wasted compute and context | Medium | Session checkpoint | Persist resumable runs in `srxd` SQLite |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and self-hosted enterprise IT teams who want a multi-user, multi-provider AI workspace with strict `MIT` licensing. |
| **Positioning & Messaging** | Positions `LibreChat` (`v0.8.9`) as the clean `MIT` alternative to `open-webui` and `dify`, uniting passkeys, `MCP Apps`, deferred Tool Search, Background Responses, and Slack Agent Channels. |
| **Distribution & Acquisition Channels** | Captures users via `48,436` GitHub stars (`9,991` forks), `Dockerfile.multi`, Docker Compose (`deploy-compose.langfuse-fanout.yml`), and one-click Railway or Sealos templates. |
| **Pricing, Packaging & Monetization** | Fully open-source `MIT` self-hosted platform; commercial enterprise support or hosted pricing details are `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Self-serve Docker Compose rollout connects OpenAI, Claude, Gemini, DeepSeek, or Ollama keys, then expands through Chat Projects, Langfuse prompts, and experimental BYOM workspaces. |
| **Ecosystem, Partnerships & Moats** | Broad model/auth parity, `MCP Apps`, Langfuse prompt catalog integration, and an active `9,991`-fork community under pure `MIT` terms. |
| **Retention, Expansion & Risks** | Heavy TypeScript/Node/Bun/Docker footprint, `1,033` open issues, and un-sandboxed experimental BYOM machine enrollment limit adoption as a primary coding ADE. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Convert teams who outgrow browser chat and experimental BYOM workspaces. Target operators burdened by Node/Bun/Docker compose maintenance and `1,033` open issues.
* **Migration and proof-of-value motion:** Import `MCP` configs, Markdown Skills, and OpenAI-compatible providers into `.srx/`. Graduate Background Responses and resumable Subagents into `srxd` SQLite checkpoints, CoW worktrees, `SCIP`/`LSP` indexing, and `Refinery` (`ADR-0005`).
* **Counter-messaging:** Keep clean-room `MIT` purity without Docker monoliths. Pair `ByoProxyInjected` keyring custody with `Landlock`/`Seatbelt`/`Cedar` (`CMD_MCP_CALL`) enforcement (`ADR-0007`) across six native Rust surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes LibreChat Effective Today

* Stands out as the premier `MIT`-licensed self-hosted AI platform (`48,435` stars, `v0.8.9`), combining passkeys, `MCP Apps`, deferred Tool Search, Background Responses, resumable Subagents, and Slack approvals.

### How Sharbh Outperforms or Uses It

* **Zero-Docker pure-Rust core:** Eliminates Node/Bun/compose weight while retaining deferred tool discovery, Background Responses, and resumable Subagents in `srxd`.
* **Production CoW coding control plane:** Graduates experimental BYOM workspace concepts into full OS CoW worktrees, `SCIP`/`LSP` indexing, and the `Refinery` merge queue (`ADR-0005`).
* **Hardened local-first defaults:** Pairs `ByoProxyInjected` keyring auth with `Landlock`/`Seatbelt`/`Cedar` sandboxing across all six surfaces (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy TypeScript, Node/Bun, and multi-container Docker deployment baselines.
* `1,033`-issue monolithic web app coupling chat UI polish with runtime execution.
* Experimental un-sandboxed personal-machine enrollment without CoW worktrees.

---

## Primary Sources

* [LibreChat-AI/LibreChat Repository (MIT)](https://github.com/LibreChat-AI/LibreChat)
* [LibreChat Releases (v0.8.9)](https://github.com/LibreChat-AI/LibreChat/releases)
* [LibreChat Example Configuration (`librechat.example.yaml`)](https://github.com/LibreChat-AI/LibreChat/blob/main/librechat.example.yaml)
* [LibreChat Official Site (librechat.ai)](https://librechat.ai/)

---

## Cross-References

* [Open WebUI Dossier](../open-webui/README.md)
* [Dify Dossier](../dify/README.md)
* [AnythingLLM Dossier](../anything-llm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
