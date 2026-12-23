# Open WebUI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [open-webui/open-webui](https://github.com/open-webui/open-webui) (`openwebui.com`)
* **Access & License:** Custom source-available, **Open WebUI License** *(Copyright Open WebUI Inc.; All rights reserved; GitHub API returns `NOASSERTION`; CLA required)*
* **Language / Stack:** **Svelte** frontend + **Python 3.12** backend + **Docker** images (`:main`, `:slim`, `:cuda`, `:ollama`, `:dev`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Open WebUI** (`open-webui/open-webui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-webui/open-webui` | SPDX `NOASSERTION` | release `v0.14.3` | stars `161,663` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `open-webui serve` via `uvx` or `pip` alongside Docker images. |
| **TUI** | None | Browser-first interface; no full-screen terminal UI. |
| **Desktop GUI** | None | Self-hosted web server accessed at `localhost:8080` or Docker port `3000`. |
| **IDE** | None | No native code editor or IDE plugin documented in the root README. |
| **Web** | Full | Svelte web UI supporting offline operation, Ollama, OpenAI-compatible APIs, RAG, `MCP`, and `ACP` agents. |
| **Mobile** | None | Responsive browser UI; no native mobile app in root README. |
| **Tablet** | None | Browser UI only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local data directory:** Configures persistent storage via `DATA_DIR=~/.open-webui` when launched with `uvx --python 3.12 open-webui@latest serve`.
* **Five Docker image tags:** Publishes `:main`, `:slim` (external embeddings/voice), `:cuda`, `:ollama` (bundled Ollama), and `:dev` on `ghcr.io/open-webui/open-webui`.
* **Governance and CLA files:** Ships root `CONTRIBUTOR_LICENSE_AGREEMENT`, `LICENSE`, `LICENSE_HISTORY`, and `LICENSE_NOTICE`.
* **`ACP` agent terminal integration:** Links to `docs.openwebui.com/features/open-terminal/agents` for connecting agents over Agent Client Protocol (`ACP`).

---

## Core Concepts and Technical Mechanisms

* **Offline-first self-hosted web hub:** Pairs a `Svelte` browser frontend with a `Python 3.12` backend at `localhost:8080` or container port `3000`.
* **CLI launch and package installation:** Starts local instances with `open-webui serve`, `uvx --python 3.12 open-webui@latest serve`, or `pip install open-webui`.
* **Persistent local data directory:** Stores application state, chat logs, and database records inside `DATA_DIR=~/.open-webui` across restarts.
* **Multi-backend model and RAG routing:** Connects local `Ollama` daemons, `OpenAI`-compatible endpoints, `OpenAPI` connectors, and built-in `RAG` pipelines inside one server.
* **Agent protocol bridges:** Integrates external `MCP` tools and `ACP` agents through `docs.openwebui.com/features/open-terminal/agents` inside the browser workspace.
* **Five container release tags:** Publishes `ghcr.io/open-webui/open-webui` images across `:main`, `:cuda`, `:ollama` (bundled runtime), `:slim` (external voice and embeddings), and `:dev`.
* **Build and container configuration:** Defines runtime builds and templates inside root `Dockerfile`, `.dockerignore`, `.env.example`, and `Makefile`.
* **Frontend quality configuration:** Enforces formatting and lint rules with `.eslintrc.cjs`, `.eslintignore`, `.prettierrc`, and `.pre-commit-config.yaml`.
* **License and CLA governance files:** Documents all-rights-reserved *Open WebUI License* terms and contributor duties in `LICENSE`, `LICENSE_HISTORY`, `LICENSE_NOTICE`, and `CONTRIBUTOR_LICENSE_AGREEMENT`.
* **API metadata compliance trap:** Returns `NOASSERTION` from the GitHub license API, which hides custom commercial and branding limits from automated scanners.
* **Sharbh disqualification boundary:** Excludes `open-webui` from code, prompt, or schema reuse under `MIT` rules while keeping `srx`, `srxd`, `ACP v2`, and `ADR-0007` clean-room.

```mermaid
flowchart LR
    User["Self-Hosted Operator (Browser)"] --> Ui["Svelte Web UI + Python 3.12 Server"]
    Ui --> Models["Ollama / OpenAI-Compatible APIs"]
    Ui --> Ext["RAG + MCP + ACP Agents"]
    Ui --> Lic["Blocked: Custom Open WebUI License"]
```

---

## Release Notes and Feature Evolution

* **`v0.14.3` (`2026-12-18`, pushed `2026-12-21`, `161,661` stars, `23,444` forks, `Open WebUI License`):** Massive self-hosted platform adding `ACP` agent integration, `MCP` tooling, OpenAPI connectors, multilingual READMEs across 20+ languages, and five Docker image variants.

---

## Application Settings, Keybindings, and Configuration Schema

* **Python runtime:** Pins Python `3.12` via `uvx` or `pip install open-webui`.
* **Container runtime:** Ships root `Dockerfile`, `.dockerignore`, `.env.example`, and `Makefile`.
* **Frontend linting:** Uses `.eslintrc.cjs`, `.eslintignore`, `.prettierrc`, and `.pre-commit-config.yaml`.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Sharbh does not copy code, prompts, templates, or schemas from `open-webui/open-webui`.
2. **Upstream operator install:** Users run `DATA_DIR=~/.open-webui uvx --python 3.12 open-webui@latest serve` or launch `ghcr.io/open-webui/open-webui:main`.
3. **Connect models and `ACP`:** Operators attach Ollama, OpenAI-compatible APIs, or external `ACP` agents through the browser interface.
4. **Sharbh clean-room stance:** Build independent `MIT` local-first chat, RAG, `MCP`, and `ACP v2` surfaces natively in pure Rust.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified license; Python 3.12 plus Svelte/Docker stack exceeds native Rust RSS).
* **GitHub traction:** `161,661` stars, `23,444` forks, and `194` open issues on `open-webui/open-webui` (`Open WebUI License`), release `v0.14.3`.

---

## Security Posture, CVEs, and User Pain Points

* **Custom license compliance trap:** GitHub API returns `NOASSERTION`, masking custom all-rights-reserved terms that surprise teams assuming `MIT` licensing.
* **Heavy Python/Docker dependency footprint:** Bundling local AI dependencies inside `:main`/`:cuda`/`:ollama` images expands image size and patching surface.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** License transition churn documented in `LICENSE_HISTORY`; Python `3.12` pinning; no native editor, CoW worktrees, or `Refinery` merge queue.

---

## Architectural Trade-offs and Limitations

* **Custom source-available license vs `MIT`:** Incompatible with Sharbh's strict clean-room permissive allowlist.
* **Web chat hub vs full coding ADE:** Strong for general team chat and RAG, yet lacks native terminals, AST/SCIP editing, CoW worktrees, and merge queues.
* **Python + Svelte + Docker vs static Rust:** Higher operational and RAM overhead than a single `srx`/`srxd` binary.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`161,661` stars), strong offline-first positioning, `ACP`/`MCP`/Ollama support, `:slim` vs `:cuda` Docker tiers, and low open-issue count (`194`).
* **Weaknesses:** Restrictive custom *Open WebUI License* with CLA, heavy Python/Docker stack, and no native coding-ADE worktrees or editor surfaces.
* **Opportunities:** Validates offering offline-first local model switching, `ACP v2`, `MCP`, and embedded RAG inside a clean-room `MIT` pure-Rust runtime.
* **Threats:** License restrictions push compliance-sensitive enterprises toward uniform `MIT` alternatives (`LibreChat`, Sharbh `srx`).

---

## Competitive Positioning and TCO

| Dimension | Open WebUI (`v0.14.3`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | Custom *Open WebUI License* | Clean-room `MIT` core |
| Runtime stack | Python 3.12 + Svelte + Docker | Pure-Rust `srx` / `srxd` |
| Protocol support | `MCP`, OpenAPI, `ACP` | `MCP`, `ACP v2`, `LSP`, `SCIP`, `WASI 0.3` |
| Coding workspace | Chat / RAG / Open Terminal | Native editor, CoW worktrees, `Refinery` |
| Credential storage | Container env / app DB | OS keyring + `ByoProxyInjected` |
| Default sandbox | Container boundary | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Disqualifying `open-webui` removes custom license review overhead and Python/Docker baseline memory costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosting engineer:** Wants an offline-capable interface uniting local Ollama, cloud OpenAI-compatible APIs, `MCP`, and `ACP` agents.
* **Compliance operator:** Needs unambiguous OSI-approved `MIT` licensing rather than custom all-rights-reserved terms with CLA requirements.
* **Engineering team:** Needs native code editing, CoW Git worktrees, and OS-sandboxed agent execution beyond a browser chat hub.
* **Switching costs:** Low for standard OpenAI-compatible endpoints and `MCP`/`ACP` servers; high legal friction if building atop custom-licensed forks.

---

## STRIDE Threat Model

| Category | Risk in Open WebUI (`v0.14.3`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `NOASSERTION` masks custom license obligations | Audit root `LICENSE` and `LICENSE_NOTICE` directly |
| **Tampering** | Compromised Python/Docker layer alters server | Pure-Rust static binary + `cargo deny` |
| **Repudiation** | Multi-user chat logs lack signed receipts | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Provider keys stored in container env/DB | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Heavy local embedding/voice models starve RAM | Lazy loading and resource budgets in `srxd` |
| **Elevation of Privilege** | Connected `ACP` terminal executes on host | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Team assumes `MIT` on `NOASSERTION` badge | Custom license breach | Critical | Raw `LICENSE` audit | Disqualify in `dossiers/` |
| Large `:main`/`:cuda` Docker image lags patches | Known CVEs in Python deps | High | Image scanner | Ship minimal static Rust binary |
| Plaintext provider keys inside Docker env | Credential exposure | High | Secret scanner | Keep keys inside OS keyring only |
| Un-sandboxed `ACP` terminal command | Host file loss | High | Policy gate | Isolate `ACP` runs inside CoW + sandbox |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Self-hosted AI operators, internal IT teams, and Ollama power users that want an offline-capable browser hub for chat, RAG, `MCP`, and `ACP` agents. |
| **Positioning & Messaging** | Markets an all-in-one self-hosted AI web platform (`v0.14.3`, `161,663` stars, `23,444` forks) uniting Ollama, OpenAI-compatible APIs, RAG, and `ACP` open-terminal agents across 20+ languages. |
| **Distribution & Acquisition Channels** | Massive organic reach via `open-webui/open-webui` GitHub (`161,663` stars), `openwebui.com`, `uvx` / `pip`, and five `ghcr.io` Docker tags (`:main`, `:slim`, `:cuda`, `:ollama`, `:dev`). |
| **Pricing, Packaging & Monetization** | Custom source-available *Open WebUI License* (all rights reserved, branding/commercial limits, CLA, GitHub API `NOASSERTION`); exact commercial license fees remain `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Self-serve launch via `uvx --python 3.12 open-webui@latest serve` or Docker Compose hooks teams via Ollama. Custom license compliance review follows later. |
| **Ecosystem, Partnerships & Moats** | `161,663`-star mindshare, `:slim` vs `:cuda` container tiers, low open-issue count (`194`), and deep Ollama plus OpenAI-compatible community integrations form a strong hub moat. |
| **Retention, Expansion & Risks** | Custom *Open WebUI License* terms (`LICENSE_HISTORY`) and CLA friction push compliant firms toward `MIT` tools. Heavy Python 3.12 Docker stacks also lack native editors or CoW worktrees. |

### Sharbh Counter-GTM Playbook

* **License-risk & Docker-bloat displacement wedge:** Target compliance-sensitive teams caught by `NOASSERTION` metadata that masks the all-rights-reserved *Open WebUI License* and CLA, plus heavy `:main`/`:cuda` Python 3.12 Docker images.
* **Clean-room `MIT` Rust migration path:** Reconnect Ollama endpoints, OpenAI-compatible APIs, `MCP` servers, and `ACP v2` agents into `MIT` `srx` and `srxd`. Replace container env keys with OS-keyring `ByoProxyInjected`, local RAG, `srx-editor`, CoW worktrees, `Refinery`, and `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`).
* **Auditability & governance counter-messaging:** Guarantee unambiguous OSI-approved `MIT` licensing with zero copied code, templates, or CLA gates, verified by `cargo deny` and append-only `srx-audit.db` wave receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes Open WebUI Effective Today

* Proves enormous demand (`161,661` stars) for an offline-capable, self-hosted AI hub uniting Ollama, OpenAI-compatible APIs, RAG, `MCP`, and `ACP` agents with clean `:slim` vs `:cuda` packaging.

### How Sharbh Outperforms or Uses It

* **Uniform `MIT` licensing:** Delivers local-first chat, RAG, `MCP`, and `ACP v2` inside Sharbh under clean-room `MIT` with zero custom commercial restrictions or CLA friction.
* **Single pure-Rust runtime:** Replaces Python `3.12`, Svelte, and Docker baselines with low-RSS native `srx` and `srxd`.
* **Complete coding ADE:** Adds native editor panes, CoW Git worktrees, `Refinery` merge queues, and `Landlock`/`Seatbelt`/`Cedar` sandboxing (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom all-rights-reserved *Open WebUI License* with contributor license agreement.
* Heavy Python `3.12` plus Svelte plus Docker image operational footprint.
* Browser-only chat ergonomics lacking native CoW worktrees and merge queues.

---

## Primary Sources

* [open-webui/open-webui Repository (Open WebUI License)](https://github.com/open-webui/open-webui)
* [open-webui/open-webui Releases](https://github.com/open-webui/open-webui/releases)
* [open-webui/open-webui License File](https://github.com/open-webui/open-webui/blob/main/LICENSE)
* [Open WebUI Documentation](https://docs.openwebui.com/)
* [Open WebUI Open Terminal Agents Docs](https://docs.openwebui.com/features/open-terminal/agents)

---

## Cross-References

* [LibreChat Dossier](../librechat/README.md)
* [Dify Dossier](../dify/README.md)
* [AnythingLLM Dossier](../anything-llm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
