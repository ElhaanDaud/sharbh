# Dify

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [langgenius/dify](https://github.com/langgenius/dify) (`dify.ai`)
* **Access & License:** Source-available, **Modified Apache-2.0** *(additional commercial conditions in root `LICENSE`; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** **Python** backend + **Next.js** web studio + **Docker** (`api/`, `cli/`, `connectors/`, `dify-agent/`, `dify-agent-runtime/`, `docker/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Dify** (`langgenius/dify`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langgenius/dify` | SPDX `NOASSERTION` | stars `163,470` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `cli/` helper directory alongside Docker Compose self-hosting. |
| **TUI** | None | Visual web-studio focus; no terminal UI. |
| **Desktop GUI** | None | Cloud, VPC, or self-hosted Docker web application. |
| **IDE** | None | Visual workflow canvas inside browser rather than a code editor. |
| **Web** | Full | Next.js visual editor for Workflows, Chatflows, RAG, Dify Agent, and Marketplace. |
| **Mobile** | None | No native mobile app documented in root README. |
| **Tablet** | None | Browser UI only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-OSI license clauses:** Root `LICENSE` modifies Apache-2.0 with additional commercial restrictions, causing GitHub API to report `NOASSERTION`.
* **Agent runtime directories:** Includes `dify-agent/`, `dify-agent-runtime/`, `connectors/`, `e2e/`, `api/`, `cli/`, and `docker/`.
* **Agent metadata files:** Contains `.agents/`, `.claude/`, `.claude-plugin/`, `AGENTS.md`, `SECURITY.md`, and `depot.json`.

---

## Core Concepts and Technical Mechanisms

* **Visual workflow graph engine:** Executes `Workflows` and `Chatflows` inside `api/core/workflow/` across `LLM`, `Agent`, `Code`, `Template`, and `Condition` nodes.
* **DSL and API backend:** Parses visual graph schemas and routes sessions, workspace permissions, and model providers inside `api/`.
* **Next.js visual studio:** Renders the browser canvas, retrieval previews, and Marketplace panels from the `web/` frontend application.
* **Sandboxed agent runtime:** Isolates agent tool calls inside `dify-agent/` and `dify-agent-runtime/` with `shellctl-runner` (`Go`) and Linux `Landlock` policies.
* **Asynchronous event state:** Tracks active agent runs, temporary credentials, and execution event streams through `Redis` coordination.
* **Tool and protocol connectors:** Attaches `MCP` servers, `Skills`, custom HTTP APIs, webhooks, and third-party integrations from `connectors/`.
* **Integrated RAG pipeline:** Imports documents and web pages, configures chunk indexes, and previews passage rankings inside the studio UI.
* **Human-in-the-loop triggers:** Supports human-review pauses, cron schedules, and webhook triggers inside multi-step `Workflows` and `Chatflows`.
* **CLI and end-to-end suites:** Ships operator commands in `cli/` alongside automated browser test suites inside `e2e/` and `Makefile`.
* **Multi-target deployment:** Targets `cloud.dify.ai`, private VPC clusters, or self-hosted `Docker Compose` stacks defined under `docker/` and `depot.json`.
* **Disqualification rationale:** Excludes `langgenius/dify` because root `LICENSE` enforces non-OSI *Modified Apache-2.0* terms (`NOASSERTION`) outside Sharbh's allowlist.

```mermaid
flowchart LR
    Studio["Next.js Visual Studio (Dify 1.21.0)"] --> Core["Python API + Workflow Engine"]
    Core --> Agent["dify-agent + Sandbox + MCP + Skills"]
    Core --> Rag["Document / Web RAG Indexing"]
    Core --> Lic["Blocked: Modified Apache-2.0 License"]
```

---

## Release Notes and Feature Evolution

* **`1.21.0` (`2026-12-11`, pushed `2026-12-21`, `163,466` stars, `25,915` forks, `Modified Apache-2.0`):** Huge self-hosted and cloud platform adding `dify-agent`, `dify-agent-runtime`, `MCP` server support, Skills, Marketplace connectors, and Next.js visual workflow editing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Service layout:** Splits code across `api/`, `cli/`, `connectors/`, `dify-agent/`, `dify-agent-runtime/`, `docker/`, and `web/`.
* **Repo tooling:** Ships `.vite-hooks/`, `codecov.yml`, `Makefile`, `e2e/`, and multilingual READMEs across 15+ languages.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Sharbh does not copy code, prompts, templates, or schemas from `langgenius/dify`.
2. **Upstream workflow authoring:** Teams launch Dify Cloud or Docker Compose and drag nodes inside the visual workflow/chatflow editor.
3. **Connect tools and RAG:** Operators attach Skills, `MCP` servers, webhooks, schedules, and knowledge bases.
4. **Sharbh clean-room stance:** Deliver pure-Rust, `MIT`-licensed workflow orchestration, RAG, and `MCP` tooling without Modified Apache-2.0 terms or Docker overhead.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified license; multi-container Python/Next.js/Docker stack).
* **GitHub traction:** `163,466` stars, `25,915` forks, and `1,693` open issues on `langgenius/dify` (`Modified Apache-2.0`), release `1.21.0`.

---

## Security Posture, CVEs, and User Pain Points

* **License ambiguity risk:** `NOASSERTION` hides additional commercial conditions inside root `LICENSE`; unsafe for teams expecting pure `Apache-2.0`.
* **Large multi-container attack surface:** Combining Python API, Next.js frontend, connectors, agent sandbox, and Marketplace plugins widens patching and supply-chain scope.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,693` open issues; heavy multi-service Docker Compose deployment; non-OSI commercial licensing clauses.

---

## Architectural Trade-offs and Limitations

* **Low-code SaaS builder vs developer ADE:** Built for visual drag-and-drop AI apps and support bots rather than Git-native coding, CoW worktrees, and `Refinery` merge queues.
* **Modified Apache-2.0 boundary:** Additional commercial conditions prohibit clean-room reuse inside Sharbh's `MIT` workspace.
* **Heavy operational stack:** Multi-service Docker Compose far exceeds Sharbh's single static Rust daemon (`srxd`).

---

## SWOT Analysis

* **Strengths:** Massive global adoption (`163,466` stars), polished visual workflow/chatflow/RAG studio, human-review pause steps, `MCP`/Skills, and Marketplace.
* **Weaknesses:** Non-OSI *Modified Apache-2.0* license, `1,693` open issues, heavy multi-container Python/Next.js/Docker stack, and weak Git-native coding focus.
* **Opportunities:** Validates human-review pause nodes, retrieval preview debugging, and scheduled/webhook triggers inside Sharbh's pure-Rust orchestrator.
* **Threats:** Permissive `MIT`/`Apache-2.0` runtimes and native Rust ADEs reduce appetite for Modified Apache-2.0 multi-container stacks.

---

## Competitive Positioning and TCO

| Dimension | Dify (`1.21.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | *Modified Apache-2.0* (excluded) | Clean-room `MIT` core |
| Runtime stack | Python + Next.js + Docker Compose | Pure-Rust `srx` / `srxd` |
| Core workflow | Low-code visual DAG / chatflow | Code-first + CoW worktrees + `Refinery` |
| Agent tools | `MCP` + Skills + Marketplace | `MCP` + `ACP v2` + `WASI 0.3` |
| Sandbox model | `dify-agent-runtime` container | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| RAG storage | Multi-service external vector DB | Embedded SQLite FTS5 / `sqlite-vec` |

* **Operational TCO:** Disqualifying `dify` avoids commercial license review risk and multi-container Docker Compose maintenance overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AI app engineer:** Wants visual workflow nodes, human-review pauses, schedules, webhooks, and RAG debugging in one workspace.
* **Compliance operator:** Needs strictly OSI-approved `MIT` software without additional commercial restrictions inside `LICENSE`.
* **Platform team:** Wants low-RSS, Git-versioned agent orchestration instead of a heavy multi-container web studio with `1,693` open issues.
* **Switching costs:** High inside proprietary Dify Marketplace plugins and visual DAG JSON; low when authoring workflows in standard Git-tracked specs.

---

## STRIDE Threat Model

| Category | Risk in Dify (`1.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `NOASSERTION` conceals Modified Apache-2.0 terms | Verify raw root `LICENSE` clauses |
| **Tampering** | Untrusted Marketplace plugin alters workflow | Pin `WASI 0.3` digests and require review |
| **Repudiation** | Multi-service cloud logs fragment audit trails | Unified append-only `srx-audit.db` |
| **Information Disclosure** | Connector tokens stored across backend services | Local OS keyring + `ByoProxyInjected` |
| **Denial of Service** | Webhook/schedule loops spike compute spend | Focus-bound triggers and budget caps in `srxd` |
| **Elevation of Privilege** | Sandbox escape inside `dify-agent-runtime` | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Commercial deployment violates Modified Apache-2.0 | Legal liability | Critical | Raw `LICENSE` check | Disqualify in `dossiers/` |
| Heavy Docker stack drifts out of sync | Outages during upgrade | Medium | Version pin check | Ship single static Rust `srxd` binary |
| Marketplace connector leaks API keys | Multi-tenant secret exposure | High | Secret scanner | Isolate tokens inside `ByoProxyInjected` |
| Unbounded RAG chunking bloats latency | Slow responses and high cost | Low | Budget estimator | Pre-pack token budgets inside `srx` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets AI app builders, low-code product teams, and enterprise IT units who assemble visual chatflows, RAG pipelines, and webhook bots in browsers. |
| **Positioning & Messaging** | Positions Dify (`1.21.0`) as an all-in-one visual agentic workflow studio (`dify.ai`) across `Workflows`, `Chatflows`, `dify-agent`, `MCP`, and `Skills`. |
| **Distribution & Acquisition Channels** | Acquires users via GitHub (`langgenius/dify`, `163,470` stars, `25,915` forks), self-hosted Docker Compose, `cloud.dify.ai`, 15+ translated READMEs, and the Marketplace. |
| **Pricing, Packaging & Monetization** | Uses an open-core model (`Modified Apache-2.0`, SPDX `NOASSERTION`) with commercial cloud and VPC plans; exact revenue and enterprise fees remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pulls developers in via Docker Compose quickstarts and Marketplace connectors, then converts multi-tenant teams onto `cloud.dify.ai` or private VPC licenses. |
| **Ecosystem, Partnerships & Moats** | Builds network effects through `connectors/`, `dify-agent-runtime/`, visual RAG retrieval previews, `MCP` support, and Marketplace plugin distribution. |
| **Retention, Expansion & Risks** | Locks teams into visual DAG JSON and Marketplace plugins, yet carries `1,693` open issues, multi-container Docker complexity, and `Modified Apache-2.0` legal friction. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target platform and compliance teams who discover `NOASSERTION` hides `Modified Apache-2.0` commercial clauses and reject heavy multi-container Python and Next.js maintenance.
* **Migration to `MIT` Rust crates:** Replace browser-bound visual blobs and `dify-agent-runtime` containers with single-binary `srxd` orchestration, Git-tracked workflows, CoW worktrees, `Refinery`, embedded SQLite FTS5/`sqlite-vec`, and `WASI 0.3` / `ACP v2`.
* **Auditability and governance counter-messaging:** Guarantee pure OSI `MIT` compliance, append-only `srx-audit.db` receipts, `ByoProxyInjected` keyring isolation, and fail-closed `Landlock`/`Seatbelt`/`Cedar` sandboxes (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes Dify Effective Today

* Achieved `163,466` stars by pairing a clear visual workflow/chatflow studio with human-review pauses, retrieval inspection, webhooks, schedules, Skills, `MCP`, and sandboxed agent steps.

### How Sharbh Outperforms or Uses It

* **Pure `MIT` Git-native orchestration:** Replaces Modified Apache-2.0 visual blobs with clean-room `MIT`, version-controlled workflows, CoW worktrees, and `Refinery` merge queues.
* **Single static binary:** Cuts multi-container Python, Next.js, and Docker Compose overhead with embedded SQLite FTS5/`sqlite-vec` and `srxd`.
* **Fail-closed security:** Enforces `Landlock`/`Seatbelt`/`Cedar` isolation and `ByoProxyInjected` keyring custody across every tool call (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Non-OSI *Modified Apache-2.0* source-available licensing conditions.
* Heavy multi-service Docker Compose baseline and `1,693`-issue maintenance load.
* Proprietary visual-canvas lock-in divorced from standard Git workflows.

---

## Primary Sources

* [langgenius/dify Repository (Modified Apache-2.0)](https://github.com/langgenius/dify)
* [langgenius/dify Releases](https://github.com/langgenius/dify/releases)
* [Dify Official Site](https://dify.ai)
* [Dify Documentation](https://docs.dify.ai/en/home)

---

## Cross-References

* [Open WebUI Dossier](../open-webui/README.md)
* [LibreChat Dossier](../librechat/README.md)
* [Clawith Dossier](../clawith/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
