# AnythingLLM

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Mintplex-Labs/anything-llm](https://github.com/Mintplex-Labs/anything-llm) | [anythingllm.com](https://anythingllm.com)
* **Access & License:** Open-source, **MIT** *(self-hosted terms noted in `TERMS_SELF_HOSTED.md`)*
* **Language / Stack:** **JavaScript / Node.js** desktop (macOS, Windows, Linux) and multi-user Docker server with RAG, MCP, and browser extension
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **AnythingLLM** (`Mintplex-Labs/anything-llm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Mintplex-Labs/anything-llm` | SPDX `MIT` | release `v1.21.0` | stars `69,464` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Docker/bare-metal server management scripts rather than a coding-agent CLI. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | Full | Ships macOS, Windows, and Linux desktop installers (`anythingllm.com/download`). |
| **IDE** | None | Document-chat and agent workspace, not a code editor or IDE. |
| **Web** | Full | Self-hosted Docker web app with multi-user permissions and embeddable chat widget. |
| **Mobile** | None | No native mobile app documented in the root README. |
| **Tablet** | Partial | Responsive web interface accessible from tablets. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Desktop vs Docker split:** Multi-user instance permissions and the embeddable website chat widget (`anythingllm-embed`) exist strictly in the Docker edition.
* **Browser companion:** Repository root ships a `browser-extension/` directory alongside `BARE_METAL.md` and `SECURITY.md`.
* **Local model breadth:** Supports any `llama.cpp`-compatible model, `Ollama`, NVIDIA NIM, and major closed LLM providers.

---

## Core Concepts and Technical Mechanisms

* **Local-first document `RAG` workspace:** Ingests user files by drag-and-drop into workspace embeddings and vector databases with source-cited chat answers (`v1.21.0`).
* **No-code `agent-flows` builder:** Lets operators compose multi-step visual agent workflows without hand-written orchestration code.
* **Scheduled `cron` agent tasks:** Runs recurring prompts and full agent jobs automatically on user-defined `cron` schedules.
* **First-class `MCP` and web browsing:** Attaches external `MCP` servers alongside web-browsing tools inside custom workspace agents.
* **Pluggable model and vector stack:** Swaps `llama.cpp`, `Ollama`, `NVIDIA NIM`, cloud LLM APIs, embedders, speech models, and vector backends inside server settings.
* **Desktop and Docker edition split:** Restricts multi-user `RBAC` permissions and the embeddable `anythingllm-embed` chat widget to the self-hosted Docker edition.
* **Node.js and Electron runtime:** Pairs an `Electron` desktop shell (`anythingllm.com/download`) with a `Node.js` backend rather than a compiled native daemon.
* **Companion browser and deploy tree:** Ships `browser-extension/` alongside `BARE_METAL.md`, `.devcontainer/`, `.dockerignore`, and `.hadolint.yaml` deployment manifests.
* **Repository hygiene and governance:** Configures `.nvmrc`, `.prettierrc`, and `.editorconfig`, and pairs root `MIT` `LICENSE` with `SECURITY.md` and `TERMS_SELF_HOSTED.md`.
* **Multi-user Docker threat surface:** Web workspaces with `cron` schedules, web-browsing agents, and `MCP` tools expand SSRF and privilege-escalation blast radius when exposed.
* **Sharbh pure-Rust supersession:** Replaces `Electron` and `Node.js` with `srxd`, `SQLite` `FTS5` plus `sqlite-vec` (`RRF`), `srx-kernel` cron, and `Landlock`/`Seatbelt`/`Cedar` (`ADR-0001`, `ADR-0003`, `ADR-0007`).

```mermaid
flowchart LR
    Desk["AnythingLLM Desktop (Mac / Win / Linux)"] --> Core["Node.js Backend + RAG Pipeline"]
    Web["Docker Multi-User Web + Embed Widget"] --> Core
    Core --> Flows["No-Code agent-flows + Scheduled Tasks (cron)"]
    Core --> Mcp["MCP Servers + Web-Browsing Agents"]
    Core --> Models["llama.cpp / Ollama / NVIDIA NIM / Cloud APIs"]
```

---

## Release Notes and Feature Evolution

* **`v1.21.0` (`2026-12-11`, pushed `2026-12-21`, `69,464` stars, `7,901` forks, `MIT`):** Massive active release featuring macOS/Windows/Linux desktop apps, multi-user Docker server, drag-and-drop RAG with citations, no-code `agent-flows`, cron Scheduled Tasks, `MCP` compatibility, web-browsing agents, and `llama.cpp` / `Ollama` / NVIDIA NIM support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Deployment guides:** Documents bare-metal (`BARE_METAL.md`), Docker (`.dockerignore`), and devcontainer (`.devcontainer/`) setups.
* **Security & terms:** Publishes `SECURITY.md` and `TERMS_SELF_HOSTED.md` alongside root `MIT` `LICENSE`.
* **Pluggable subsystems:** Separates LLM, embedder, speech model, and vector-database selections inside server settings.
* **Frontend/backend hygiene:** Configures `.hadolint.yaml`, `.prettierrc`, `.nvmrc`, and `.editorconfig`.

---

## Developer Workflow Analysis

1. **Install desktop or Docker:** Operator downloads the macOS/Windows/Linux app or starts the multi-user Docker image.
2. **Pick model and vector stack:** User selects `Ollama`, `llama.cpp`, NVIDIA NIM, or a cloud API alongside a local embedder.
3. **Upload docs and wire `MCP`:** Team drops documents into workspaces and attaches `MCP` tools.
4. **Build flows or schedules:** Operator configures `agent-flows` or recurring cron Scheduled Tasks with full agent tools.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Electron/Node.js stack plus local vector DB).
* **GitHub traction:** `69,464` stars and `7,901` forks on `Mintplex-Labs/anything-llm` (`MIT`), release `v1.21.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Multi-user Docker vs desktop boundary:** Exposing an authenticated Docker web workspace with `MCP` tools and cron tasks creates broad blast radius if `RBAC` or sandbox boundaries fail.
* **Node.js/Electron surface:** Heavy JavaScript dependency tree widens supply-chain audit scope (`322` open issues).
* **CVEs and advisories:** Historical self-hosted web-app CVEs exist in general NVD tracking for multi-user RAG servers; operators must track `SECURITY.md` patches actively.
* **User pain points:** Feature skew between Desktop and Docker editions; no native code editor, Git worktree DAG, or CLI/TUI coding workflow.

---

## Architectural Trade-offs and Limitations

* **Knowledge-base workspace vs coding ADE:** Optimizes for document RAG, no-code flows, and chat widgets rather than CoW Git worktrees, `Tree-sitter`/`SCIP` code indexing, and `Refinery` merge queues.
* **JS/Electron memory tax:** Significantly heavier baseline RSS and cold start than a pure-Rust daemon (`srxd`) and GPU GUI.
* **No CLI/TUI parity:** Leaves terminal-first engineers outside the primary UX.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`69,464` stars, `v1.21.0`), `MIT` core license, turnkey local RAG with citations, no-code `agent-flows`, cron Scheduled Tasks, `MCP` support, and broad local model routing (`llama.cpp`, `Ollama`, NVIDIA NIM).
* **Weaknesses:** Heavy Electron/Node.js footprint, Desktop-vs-Docker feature split, zero CLI/TUI/Git-worktree coding workflow, and `322` open issues.
* **Opportunities:** Validates turnkey local-first RAG, source-cited answers, scheduled cron jobs, and visual workflow UX inside Sharbh's pure-Rust `srx-gui` and `srx-memory` (`ADR-0001`, `ADR-0003`).
* **Threats:** Un-sandboxed `MCP` tools and scheduled web-browsing agents inside multi-user Docker deployments risk privilege escalation and SSRF.

---

## Competitive Positioning and TCO

| Dimension | AnythingLLM (`v1.21.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` *(+ `TERMS_SELF_HOSTED.md`)* | Clean-room `MIT` core |
| Runtime stack | JavaScript / Node.js / Electron | Pure Rust (`srxd` target `<15 MB` RSS) |
| Knowledge RAG | Drag-and-drop vector RAG + citations | SQLite FTS5 + `sqlite-vec` + `RRF` |
| Scheduled agents | Cron Scheduled Tasks | `srx-kernel` durable cron + budgets |
| Multi-surface | Desktop + Docker Web (no CLI/TUI) | CLI, TUI, Desktop, IDE, Web, Mobile |
| Code / Git ADE | None | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Pure-Rust binaries with embedded SQLite FTS5/`sqlite-vec` remove Node.js, Electron, and external vector-DB maintenance overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Knowledge-base operator:** Wants local drag-and-drop document RAG with verifiable source citations and zero cloud lock-in.
* **Automation engineer:** Wants recurring cron Scheduled Tasks paired with `MCP` tools and local `Ollama`/`llama.cpp` models.
* **Software engineering team:** Needs code editing, Git diffs, CoW worktrees, and CI merge gates alongside local RAG.
* **Switching costs:** Low; documents, `MCP` definitions, and local model endpoints transfer cleanly into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in AnythingLLM (`v1.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Exposed Docker multi-user login endpoint | Mutual Ed25519 `iroh` E2EE pairing |
| **Tampering** | Poisoned RAG document injects prompt rules | Untrusted context tags + `Cedar` gates |
| **Repudiation** | Cron job actions lack signed receipts | Hash-chained `srx-audit.db` wave lineage |
| **Information Disclosure** | Cross-workspace data leak or SSRF via web agent | Default-deny `srx-proxy` + isolated scopes |
| **Denial of Service** | Electron/Node + cron loops exhaust host RAM | Lean `srxd` + hard per-job budgets |
| **Elevation of Privilege** | Scheduled agent runs unsandboxed `MCP` tool | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Desktop vs Docker feature mismatch | Team migration surprises | Low | Feature matrix check | Ship identical core across all 6 surfaces |
| Web-browsing agent hits internal IP | SSRF exposure | High | Egress firewall block | Deny RFC1918/metadata IPs in `srx-proxy` |
| Heavy Node/vector stack drains RAM | Laptop slowdown | Medium | Memory telemetry | Use embedded SQLite FTS5 + `sqlite-vec` |
| Unattended cron task loops overnight | Runaway API spend | High | Cost watermark alert | Enforce hard per-schedule token caps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Knowledge workers, prosumer AI builders, and small teams who deploy private document RAG, no-code `agent-flows`, and multi-user chat on desktop or Docker. |
| **Positioning & Messaging** | Sells an all-in-one, turnkey local RAG workspace with source citations, scheduled cron agents, `MCP`, and zero-setup installers (`anythingllm.com`). |
| **Distribution & Acquisition Channels** | Massive organic GitHub viral loop (`Mintplex-Labs/anything-llm`, `69,464` stars, `7,901` forks, `v1.21.0`), `anythingllm.com/download`, Docker Hub, and browser extensions. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` core (`TERMS_SELF_HOSTED.md` noted); desktop and self-hosted Docker ship `$0`, while commercial enterprise/hosted details remain `Undisclosed` in dossier. |
| **Sales Motion & Adoption Loop** | Frictionless PLG desktop download or Docker pull: connect `Ollama`/`llama.cpp`, drop files into RAG workspaces, wire `MCP` tools, and automate cron tasks. |
| **Ecosystem, Partnerships & Moats** | Huge `69K+`-star community, broad model/embedder/vector-DB pluggability (`NVIDIA NIM`, `Ollama`, `llama.cpp`), no-code `agent-flows`, and `anythingllm-embed` widget. |
| **Retention, Expansion & Risks** | Desktop-versus-Docker feature split, heavy Electron/Node.js RSS, `322` open issues, SSRF/sandbox exposure on multi-user Docker cron agents, and zero Git/code ADE tools. |

### Sharbh Counter-GTM Playbook

* Target software engineers who outgrow document-only RAG workspaces and need CLI/TUI speed, Git diffs, CoW worktrees, and `Refinery` merge validation.
* Migrate RAG docs and `MCP` tools into `srxd`, SQLite FTS5/`sqlite-vec` (`RRF`), `srx-kernel` durable cron, and `srx-proxy` SSRF defense (`ADR-0001`, `ADR-0003`, `ADR-0007`).
* Counter split Desktop/Docker editions and Electron bloat with one pure-Rust `MIT` runtime that delivers parity across CLI, TUI, Desktop, IDE, Web, and Mobile (`ADR-0005`).

---

## How Sharbh Surpasses or Uses This

### What Makes AnythingLLM Effective Today

* Makes local-first RAG with source citations, no-code `agent-flows`, cron Scheduled Tasks, `MCP` tools, and `llama.cpp`/`Ollama` routing effortless across `69K+` GitHub stars (`MIT`, `v1.21.0`).

### How Sharbh Outperforms or Uses It

* **Embedded pure-Rust RAG + six surfaces:** Replaces Electron/Node.js and split Desktop/Docker editions with `srxd`, embedded SQLite FTS5/`sqlite-vec` (`RRF`), and identical CLI/TUI/Desktop/IDE/Web/Mobile parity (`ADR-0001`, `ADR-0003`).
* **Hardened scheduled agents:** Runs cron tasks inside `srx-kernel` with `Landlock`/`Seatbelt`/`Cedar` confinement, SSRF-safe `srx-proxy`, and hard token budgets (`ADR-0007`).
* **True software-engineering ADE:** Adds CoW Git worktrees, `Tree-sitter`/`SCIP` code indexing, and `Refinery` merge validation under pure `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Splitting core features (multi-user permissions, embed widgets) between Desktop and Docker editions.
* Heavy JavaScript/Electron runtime and dependency bloat for local AI tasks.
* Document-only workspace scope lacking Git worktrees, diff review, and CLI/TUI speed.

---

## Primary Sources

* [Mintplex-Labs/anything-llm Repository (MIT)](https://github.com/Mintplex-Labs/anything-llm)
* [AnythingLLM Official Site](https://anythingllm.com)
* [Mintplex-Labs/anything-llm Releases](https://github.com/Mintplex-Labs/anything-llm/releases)

---

## Cross-References

* [Cherry Studio Dossier](../cherry-studio/README.md)
* [5ire Dossier](../5ire/README.md)
* [Jan Dossier](../jan/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
