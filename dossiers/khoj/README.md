# Khoj

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [khoj-ai/khoj](https://github.com/khoj-ai/khoj) *(transferred from `debanjum/khoj`; `khoj.dev`)*
* **Access & License:** Open-source copyleft, **`AGPL-3.0`** *(in **maintenance mode**; recommends `khoj-ai/pipali`)*
* **Language / Stack:** **Python `3.11.5–3.12` + PostgreSQL** (`docker-compose.yml`, `gunicorn-config.py`, `computer.Dockerfile`, `prod.Dockerfile`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Khoj** (`khoj-ai/khoj`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `khoj-ai/khoj` | SPDX `AGPL-3.0` | release `2.0.0` | stars `38,514` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Self-host Python/pip server and Docker Compose launchers (`http://localhost:42110`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Browser-served UI; successor `khoj-ai/pipali` targets local desktop coworker UX. |
| **IDE** | Partial | Dedicated clients for **Obsidian** (`docs.khoj.dev/clients/obsidian`) and **Emacs** (`docs.khoj.dev/clients/emacs`). |
| **Web** | Full | Self-hosted web app and `/server/admin` configuration console. |
| **Mobile** | None | Browser-only on mobile. |
| **Tablet** | None | Browser-only on tablet. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Maintenance-mode banner:** Root README explicitly declares Khoj is in **maintenance mode** and directs active local-coworker users to **`khoj-ai/pipali`** (`pipali.ai`).
* **Auth flags & admin console:** Supports single-user `--anonymous-mode`, multi-user Google OAuth, generic OIDC, SMTP magic links, and `KHOJ_ADMIN_PASSWORD` guarding `/server/admin`.
* **Containerized computer mode:** Repository ships `computer.Dockerfile` alongside `Dockerfile`, `prod.Dockerfile`, `docker-compose.yml`, and `gunicorn-config.py`.
* **Multi-format personal knowledge base:** Indexes Markdown, Org-mode, PDF, Word, Notion, GitHub repos, and images plus live web search and MCP servers.

---

## Core Concepts and Technical Mechanisms

* **Personal AI second brain:** Pairs semantic retrieval over personal notes and GitHub repositories with multi-step research loops and custom-persona agents.
* **Hybrid cloud and local model routing:** Connects OpenAI, Anthropic, Gemini, DeepSeek, and `kimi` alongside local `Ollama`, `LM Studio`, `vLLM`, or OpenAI-compatible servers.
* **Scheduled research automations:** Runs recurring briefings delivered via user-configured SMTP or `Resend`, alongside voice chat and image generation.
* **Multi-client editor reach:** Serves Browser, **Obsidian**, and **Emacs** clients against one shared backend (`http://localhost:42110`, `/server/admin`).
* **Heavy Python/Postgres server stack:** Requires Python `3.11.5–3.12` and PostgreSQL (or `docker-compose.yml` + `gunicorn-config.py` + `computer.Dockerfile`) for self-hosting.
* **Why Sharbh disqualifies it:** Excluded copyleft **`AGPL-3.0`** license prevents code, prompt, template, schema, or runtime linkage inside `MIT` Sharbh — compounded by upstream maintenance-mode status.

```mermaid
flowchart LR
    Notes["Markdown / Org / PDF / GitHub"] --> Khoj["Khoj 2.0.0 (AGPL-3.0, Maintenance)"]
    Khoj --> Pg["PostgreSQL + Python / Gunicorn"]
    Khoj --> Tools["MCP Servers + Web + Voice"]
    Pg --> Clients["Browser / Obsidian / Emacs"]
```

---

## Release Notes and Feature Evolution

* **`2.0.0` (`2026-12-20`, pushed `2026-12-20`, `38,514` stars, `2,608` forks, `AGPL-3.0`):** Final/mature `2.0.0` milestone with only `4` open issues; upstream README marks Khoj in **maintenance mode** and points new development toward `khoj-ai/pipali`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `src/`, `documentation/`, `scripts/`, `tests/`, `Dockerfile`, `computer.Dockerfile`, `prod.Dockerfile`, `docker-compose.yml`, `gunicorn-config.py`, `manifest.json`, `versions.json`, `pyproject.toml`, and `uv.lock`.
* **Auth knobs:** `--anonymous-mode`, `KHOJ_ADMIN_PASSWORD`, Google OAuth, OIDC, and SMTP magic links.

---

## Developer Workflow Analysis

1. **Launch self-host stack:** Operator downloads `docker-compose.yml`, sets `KHOJ_ADMIN_PASSWORD` and LLM API keys, and starts `docker compose up`.
2. **Configure `/server/admin`:** Admin connects cloud or local (`Ollama`/`vLLM`) LLM providers, auth mode, and optional MCP servers.
3. **Sync personal knowledge:** Users connect Browser, Obsidian, or Emacs clients to index Markdown, Org-mode, PDF, and GitHub files.
4. **Run agents and briefings:** Users create persona agents, run deep research loops, or schedule SMTP/Resend briefings.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python/Gunicorn/PostgreSQL Docker stack; excluded from runtime adoption).
* **GitHub traction:** `38,514` stars, `2,608` forks, and `4` open issues on `khoj-ai/khoj` (`AGPL-3.0`), release `2.0.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license contamination:** Linking, embedding, or reusing `AGPL-3.0` server code, prompts, or schemas triggers viral source-disclosure obligations incompatible with Sharbh's `MIT` license.
* **`--anonymous-mode` exposure:** Enabling single-user anonymous mode on a shared network exposes indexed notes, credentials, and MCP tools with zero authentication.
* **CVEs and advisories:** Maintenance-mode status means lower forward patch priority across Python, `gunicorn`, PostgreSQL, and `computer.Dockerfile` stacks.
* **User pain points:** Maintenance-mode transition to `pipali`; heavy Docker + PostgreSQL requirement for personal note search; `AGPL-3.0` enterprise adoption blocker.

---

## SWOT Analysis

* **Strengths:** Strong concept (`38,514` stars, `2.0.0`), broad format reach (Markdown, Org-mode, PDF, Word, GitHub), clean Obsidian/Emacs client model, and `--anonymous-mode` to OIDC flexibility.
* **Weaknesses:** Excluded **`AGPL-3.0`** copyleft license, explicit **maintenance-mode** status, and heavy Python/PostgreSQL/Docker stack.
* **Opportunities:** Validates building local-first personal knowledge indexing, scheduled digests, and MCP workflows inside `MIT` pure-Rust `srx-memory` and `srxd`.
* **Threats:** Actively maintained permissive (`MIT`/`Apache-2.0`) local-first tools supersede unmaintained `AGPL-3.0` knowledge servers rapidly.

---

## Competitive Positioning and TCO

| Dimension | Khoj (`2.0.0`) | Sharbh `srx-memory` + `srxd` Target |
| --- | --- | --- |
| Primary license | **`AGPL-3.0`** *(copyleft)* | Clean-room **`MIT`** core |
| Maintenance status | Maintenance mode (points to `pipali`) | Active first-party roadmap |
| Runtime stack | Python `3.11.5–3.12` + PostgreSQL + Docker | Pure-Rust static binary + embedded SQLite |
| Knowledge sources | Notes, PDF, Word, Notion, GitHub, web | Repos, ASTs, git history, specs, docs |
| Client model | Browser, Obsidian, Emacs | Native CLI, TUI, Desktop, IDE, Web, Mobile |
| Auth custody | `KHOJ_ADMIN_PASSWORD` / `--anonymous-mode` | OS keyring + fail-closed `srx-policy` |

* **Operational TCO:** Clean `MIT` licensing and zero-Docker SQLite storage avoid both `AGPL-3.0` legal exposure and PostgreSQL container administration.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Knowledge worker / Emacs or Obsidian user:** Wants private RAG search and voice/research agents across Markdown and Org-mode notes.
* **Self-hoster:** Wants flexible deployment switching cleanly between `--anonymous-mode` local use and OIDC multi-user teams.
* **Compliance officer:** Wants strict exclusion of maintenance-mode `AGPL-3.0` codebases from commercial `MIT` developer tools.
* **Switching costs:** Low for users because notes remain plain Markdown/Org-mode/PDF files that index directly into Sharbh `srx-index` with zero vendor lock-in.

---

## STRIDE Threat Model

| Category | Risk in Khoj (`2.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `--anonymous-mode` exposed beyond localhost | Require local IPC tokens and explicit auth |
| **Tampering** | `AGPL-3.0` code copied accidentally into `MIT` repo | Strict `Disqualified` license gate |
| **Repudiation** | Scheduled automations run outside code-review trail | Persist job receipts inside `srx-audit.db` |
| **Information Disclosure** | Ambient SMTP/LLM keys in `docker-compose.yml` | Use `ByoProxyInjected` OS-keyring custody |
| **Denial of Service** | Maintenance-mode stack misses urgent DoS fixes | Own pure-Rust core actively with cargo-deny |
| **Elevation of Privilege** | `computer.Dockerfile` agent runs unguarded actions | Isolate tools inside `srx-sandbox` + `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Reuse of `AGPL-3.0` code inside `MIT` Sharbh | Copyleft license breach | Critical | Clean-room audit | Mark `Disqualified`; zero code/prompt reuse |
| Unpatched vuln during maintenance mode | Host/data compromise | High | Lifecycle audit | Refuse runtime coupling to maintenance-mode repo |
| `--anonymous-mode` bound to LAN interface | Private notes exposed | High | Network bind check | Default local-only + fail-closed auth |
| PostgreSQL/Docker fails on dev machine | Knowledge base unavailable | Medium | Health probe | Embed SQLite FTS5 locally with zero DB server |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Knowledge workers, Emacs/Obsidian power users, and self-hosters who build private RAG search, voice chat, and scheduled digests over personal notes. |
| **Positioning & Messaging** | Self-hosted open-source AI second brain (`2.0.0`, `AGPL-3.0`) that indexes Markdown, Org-mode, PDF, Word, Notion, and GitHub across Browser, Obsidian, and Emacs. |
| **Distribution & Acquisition Channels** | High-star GitHub funnel (`khoj-ai/khoj`, `38,514` stars, `2,608` forks), Docker Compose stacks, Obsidian/Emacs plugins, and README redirect to `khoj-ai/pipali`. |
| **Pricing, Packaging & Monetization** | Self-hosted copyleft `AGPL-3.0` software (`$0` plus user LLM/SMTP keys). Commercial `khoj.dev` hosted billing details remain `Undisclosed` during maintenance transition. |
| **Sales Motion & Adoption Loop** | Self-hosted Docker launch: run `docker-compose.yml` (`Python` + `PostgreSQL`), set `KHOJ_ADMIN_PASSWORD` or `--anonymous-mode`, connect Obsidian/Emacs, and configure `/server/admin`. |
| **Ecosystem, Partnerships & Moats** | Rich document parsers, `MCP` support, hybrid `Ollama`/`vLLM`/cloud model routing, and native Obsidian/Emacs clients built large community adoption before `2.0.0`. |
| **Retention, Expansion & Risks** | Multi-client note habits retain individuals. Fatal risks include `AGPL-3.0` viral license blocks, maintenance-mode status, `--anonymous-mode` exposure, and `PostgreSQL` ops weight. |

### Sharbh Counter-GTM Playbook

* Displace `Khoj` cleanly by removing both viral `AGPL-3.0` compliance risk and maintenance-mode uncertainty (`2.0.0` points to `pipali`). Keep zero upstream code, prompts, or schemas (`Disqualified`).
* Migrate knowledge-base users smoothly because notes stay plain Markdown, Org-mode, and PDF files. Index them directly into `MIT` pure-Rust `srx-memory`, `srx-index` (`SQLite FTS5` with zero Docker or `PostgreSQL`), and `srxd` with `ByoProxyInjected` auth.
* Counter-message on active governance and fail-closed security (`ADR-0007`): Sharbh enforces `cargo-deny` license gates, `srx-sandbox` plus `Cedar` policies, local IPC tokens, and `srx-audit.db` receipts for scheduled tasks.

---

## How Sharbh Surpasses or Uses This

### What Makes Khoj Effective Today

* Delivered a polished self-hosted personal AI second brain (`38,514` stars, `2.0.0`) spanning Markdown, Org-mode, PDF, GitHub, Obsidian/Emacs clients, MCP tools, voice chat, and scheduled briefings.

### How Sharbh Outperforms or Uses It

* **Strict `Disqualified` boundary:** Excludes Khoj completely from code, prompt, template, schema, and runtime linkage due to its copyleft **`AGPL-3.0`** license and maintenance-mode status.
* **Pure-Rust `MIT` knowledge plane:** Builds fast, offline-first indexing, scheduled tasks, and MCP integration directly inside `srx-memory` and `srxd` with embedded SQLite instead of PostgreSQL + Docker.
* **Active security posture:** Maintains live dependency auditing (`cargo-deny`) and fail-closed `Cedar` policy gates around local agent automations.

### Structural Weaknesses Sharbh Refuses to Inherit

* Viral copyleft **`AGPL-3.0`** licensing terms.
* Runtime dependence on a repository explicitly placed in maintenance mode.
* Heavy Python, Gunicorn, PostgreSQL, and Docker Compose requirements for local note search.

---

## Primary Sources

* [khoj-ai/khoj Repository (AGPL-3.0, Maintenance Mode)](https://github.com/khoj-ai/khoj)
* [Khoj Official Documentation](https://docs.khoj.dev/)

---

## Cross-References

* [Open WebUI Dossier](../open-webui/README.md)
* [LibreChat Dossier](../librechat/README.md)
* [LobeHub Dossier](../lobehub/README.md)
* [n8n Dossier](../n8n/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
