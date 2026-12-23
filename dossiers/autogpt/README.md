# AutoGPT

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Significant-Gravitas/AutoGPT](https://github.com/Significant-Gravitas/AutoGPT) *(transferred/renamed from `Torantulino/Auto-GPT` and `Significant-Gravitas/Auto-GPT`; `agpt.co`)*
* **Access & License:** Split: **`autogpt_platform/` Polyform Shield License** + outside `MIT` *(GitHub SPDX `NOASSERTION`)*
* **Language / Stack:** **Python** multi-agent platform (`autogpt_platform/`, `classic/`, `local_executor/`, Docker Hub `significantgravitas/autogpt`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **AutoGPT** (`Significant-Gravitas/AutoGPT`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Significant-Gravitas/AutoGPT` | SPDX `NOASSERTION` | release `autogpt-platform-beta-v0.12.6` | stars `188,668` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Legacy `classic/` CLI runner and self-hosting scripts; primary platform runs via Docker and web UI. |
| **TUI** | None | No native terminal UI in the platform surface. |
| **Desktop GUI** | None | Browser-served platform UI only. |
| **IDE** | None | No native IDE integration. |
| **Web** | Full | Managed SaaS (`platform.agpt.co`) and self-hosted AI Experts workspace (`autogpt_platform/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Explicit split-license boundary:** Root `LICENSE` states all files inside `autogpt_platform/` fall under the non-OSI **Polyform Shield License** (non-compete source-available), while everything outside `autogpt_platform/` remains under `MIT`.
* **Shift from classic loop to AI Experts:** Current README centers on a managed/self-hostable team of specialist roles ("Otto · Head of AI", "Maria · SEO Content Manager", "Max", "Frankie") with recurring workflows and connected apps.
* **Local executor and MCP topics:** Repository layout includes `local_executor/`, `classic/`, `autogpt_platform/`, `experimental/`, and `orca.yaml`; GitHub topics advertise `mcp`, `mcp-client`, and `n8n-alternative`.
* **Security hygiene tooling:** Repo configures `.gitleaks.toml`, `.secrets.baseline`, `.oss-scanner`, `.deepsource.toml`, `.pr_agent.toml`, `AGENTS.md`, and `CLAUDE.md`.

---

## Core Concepts and Technical Mechanisms

* **Coordinator-to-specialist delegation:** Routes plain-English operator briefs from coordinator persona `Otto` to specialist roles (`Maria`, `Max`, `Frankie`) with custom context and skills.
* **Multi-service workflow platform:** Runs a `Python` and `Docker` automation stack (`significantgravitas/autogpt`) that competes in the `n8n-alternative` category.
* **Managed and self-hosted planes:** Delivers browser workspaces through hosted `platform.agpt.co` and self-hosted `autogpt_platform/` deployments.
* **`MCP` tool and app connectors:** Integrates external business apps and model context via `mcp` and `mcp-client` protocols.
* **Local command execution (`local_executor/`):** Separates local host task execution into `local_executor/` outside the managed web tier.
* **Legacy agent loop (`classic/`):** Retains the original autonomous CLI runner inside `classic/` alongside sandbox experiments in `experimental/`.
* **Split `Polyform Shield` license boundary:** Applies the non-OSI `Polyform Shield License` to `autogpt_platform/` while files outside it remain under `MIT`.
* **SPDX `NOASSERTION` masking hazard:** Causes automated root scanners to report `NOASSERTION` rather than expose non-compete restrictions inside `autogpt_platform/`.
* **Workspace orchestration and agent files:** Ships `orca.yaml`, `.orca/`, `.branchlet.json`, `.agents/`, `.claude/`, `AGENTS.md`, `CLAUDE.md`, and `CITATION.cff`.
* **Repository security scanner suite:** Enforces secret and quality checks through `.gitleaks.toml`, `.secrets.baseline`, `.oss-scanner`, `.deepsource.toml`, and `.pr_agent.toml`.
* **Clean-room `Disqualified` boundary:** Excludes all code, prompts, and schemas while `srx-orch` and `srxd` run `MIT` DAGs gated by `Cedar`, `srx-sandbox`, and `ByoProxyInjected` (`ADR-0007`).

```mermaid
flowchart LR
    User["User Brief (Plain English)"] --> Otto["Coordinator Role (Otto)"]
    Otto --> Spec["Specialist Roles (autogpt_platform)"]
    Spec --> Exec["local_executor / Connected Apps"]
    Spec --> Cloud["Managed platform.agpt.co or Docker"]
    Cloud --> Out["Recurring Workflow Outputs"]
```

---

## Release Notes and Feature Evolution

* **`autogpt-platform-beta-v0.12.6` (`2026-12-21`, pushed `2026-12-21`, `188,667` stars, `45,772` forks, `NOASSERTION` split license):** Active high-velocity platform beta separating the Polyform-licensed `autogpt_platform/` product from the legacy `MIT` `classic/` agent loop.

---

## Application Settings, Keybindings, and Configuration Schema

* **Monorepo layout:** Contains `autogpt_platform/`, `classic/`, `local_executor/`, `experimental/`, `docs/`, `assets/`, `.agents/`, `.claude/`, `.branchlet.json`, `.orca/`, `orca.yaml`, and `CITATION.cff`.
* **Distribution:** Ships Docker Hub images (`significantgravitas/autogpt`) and hosted cloud trials (`platform.agpt.co`).

---

## Developer Workflow Analysis

1. **Choose deployment:** User signs up on `platform.agpt.co` or self-hosts `autogpt_platform/` using Docker Compose and provider keys.
2. **Brief coordinator:** Operator describes a multi-step job to the coordinator role ("Otto") in plain English.
3. **Attach apps and skills:** Team configures specialist roles with instructions, context files, and external app integrations.
4. **Run recurring workflows:** Platform executes scheduled or event-driven specialist runs and reports status in the web UI.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (multi-container Docker/Python platform; excluded from runtime adoption).
* **GitHub traction:** `188,667` stars, `45,772` forks, and `864` open issues on `Significant-Gravitas/AutoGPT` (`NOASSERTION` split license), release `autogpt-platform-beta-v0.12.6`.

---

## Security Posture, CVEs, and User Pain Points

* **License contamination hazard:** Copying schemas, prompts, or modules from `autogpt_platform/` introduces non-OSI **Polyform Shield License** non-compete restrictions into an `MIT` project.
* **Broad app-connector blast radius:** Connecting specialist agents to sales, email, and content apps expands credential exposure and indirect prompt-injection reach.
* **CVEs and advisories:** Classic autonomous-execution history showed shell-escape and SSRF risks in unconstrained loops; verify NVD advisories before self-hosting any AutoGPT container.
* **User pain points:** `864` open issues; steep pivot from open `MIT` CLI tool to Polyform-licensed commercial platform; heavy Docker self-hosting footprint; `NOASSERTION` SPDX masking the split license from automated scanners.

---

## SWOT Analysis

* **Strengths:** Massive brand awareness (`188,667` stars), active daily commits, clear coordinator-plus-specialist UX framing, and strong security-scanner hygiene (`.gitleaks.toml`, `.secrets.baseline`).
* **Weaknesses:** Split **Polyform Shield License** excludes commercial competitors, heavy multi-container Python/Docker footprint, and split identity between `classic/` and `autogpt_platform/`.
* **Opportunities:** Validates keeping a clean coordinator-to-specialist mental model with inspectable task graphs inside pure-Rust `srx-orch`.
* **Threats:** Permissive `MIT`/`Apache-2.0` agent ADEs and native Rust orchestrators win enterprise adoption where Polyform non-compete terms fail legal review.

---

## Competitive Positioning and TCO

| Dimension | AutoGPT (`autogpt-platform-beta-v0.12.6`) | Sharbh `srx-orch` Target |
| --- | --- | --- |
| Primary license | Split: `autogpt_platform/` **Polyform Shield** + `MIT` | Uniform clean-room `MIT` core |
| Runtime stack | Python + Docker multi-service stack | Pure-Rust static binary (`srxd`) |
| Target domain | Business ops AI Experts (`n8n-alternative`) | Multi-surface software-engineering ADE |
| Local execution | `local_executor/` + hosted/Docker plane | Local-first CoW worktrees + `srx-sandbox` |
| Secret custody | Container env vars / connected-app tokens | OS keyring + `ByoProxyInjected` |
| Legal risk | Non-compete restriction in `autogpt_platform/` | Zero source-available contamination |

* **Operational TCO:** Uniform `MIT` licensing in Sharbh removes legal review overhead, while pure-Rust execution eliminates multi-container Docker upkeep for everyday engineering tasks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Operations team lead:** Wants recurring research, content, and workflow tasks delegated across specialist AI roles from one chat brief.
* **Compliance officer:** Wants automated SPDX clarity without hidden non-compete terms inside a `NOASSERTION` root license file.
* **Software engineer:** Wants deterministic code-editing DAGs in a fast local ADE rather than a browser business-ops platform.
* **Switching costs:** High legal switching risk if a team builds proprietary workflows on Polyform-licensed `autogpt_platform/`; low conceptual cost to adopt clean `MIT` `srx-orch` role graphs.

---

## STRIDE Threat Model

| Category | Risk in AutoGPT (`autogpt-platform-beta-v0.12.6`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Specialist role hijacked via external web/email input | Isolate untrusted inputs as tainted data spans |
| **Tampering** | Polyform code copied accidentally into `MIT` repo | Enforce SPDX allowlist + `Disqualified` block |
| **Repudiation** | Multi-agent delegation obscures which role triggered action | Record signed task DAG receipts in `srx-audit.db` |
| **Information Disclosure** | Connected-app OAuth tokens exposed across roles | Scope tokens per worker via `ByoProxyInjected` |
| **Denial of Service** | Recurring autonomous runs exhaust API quotas | Enforce hard step, turn, and spend ceilings in `srxd` |
| **Elevation of Privilege** | `local_executor` executes unguarded host commands | Gate every action through `Cedar` + `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Developer reuses `autogpt_platform/` snippet | `MIT` license breach / legal exposure | Critical | Clean-room review | Strict `Disqualified` policy; zero code reuse |
| Coordinator delegates runaway recurring task | High cloud API spend | High | Spend budget monitor | Enforce hard per-DAG cost circuit breakers |
| Connected-app webhook delivers malicious payload | Indirect prompt injection | High | Input taint tagging | Require `Cedar` approval for side-effect tools |
| Docker stack fails to start on dev laptop | Local workflow blocked | Medium | Health check | Ship single static Rust binary with zero Docker |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Operations leads, growth teams, and automation builders who seek an `n8n`-style AI workflow platform (`AI Experts` such as "Otto" and "Maria"). |
| **Positioning & Messaging** | Pivoted from viral 2023 autonomous CLI loops to a managed and self-hostable coordinator-to-specialist AI workforce (`platform.agpt.co`) with connected apps. |
| **Distribution & Acquisition Channels** | Massive organic funnel from `Significant-Gravitas/AutoGPT` (`188,668` stars, `45,772` forks, `autogpt-platform-beta-v0.12.6`), Docker Hub (`significantgravitas/autogpt`), and `agpt.co`. |
| **Pricing, Packaging & Monetization** | Split license: `MIT` outside `autogpt_platform/`, non-OSI `Polyform Shield License` inside `autogpt_platform/`; managed `platform.agpt.co` trial tiers (`Undisclosed` exact rates). |
| **Sales Motion & Adoption Loop** | Freemium SaaS and self-hosted Docker Compose funnel: teams trial specialist workflows in the browser and upgrade for managed execution and app connectors. |
| **Ecosystem, Partnerships & Moats** | Unmatched brand recognition, `mcp` and `mcp-client` support, connected business apps, and repo security hygiene (`.gitleaks.toml`, `.secrets.baseline`, `.oss-scanner`). |
| **Retention, Expansion & Risks** | `Polyform Shield` non-compete rules fail enterprise permissive audits (`NOASSERTION` masks split); `864` open issues, Docker bloat, and broad app-token blast radius hurt adoption. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `Significant-Gravitas/AutoGPT` `Disqualified` to strip `Polyform Shield License` non-compete exposure hidden under `NOASSERTION` and eliminate multi-container Python/Docker weight.
* **Migration to `MIT` pure-Rust Sharbh crates:** Implement coordinator-to-specialist role graphs cleanly inside `MIT` `srx-orch` and `srxd` with native CoW worktrees, `Cedar` gates, and `ByoProxyInjected` secret isolation (`ADR-0007`).
* **Auditability & governance counter-messaging:** Provide explicit SPDX transparency, signed task DAG receipts in `srx-audit.db`, input taint tagging, and hard per-DAG cost circuit breakers for engineering teams.

---

## How Sharbh Surpasses or Uses This

### What Makes AutoGPT Effective Today

* Holds unmatched open-source recognition (`188,667` stars, `45,772` forks) and evolved into an active coordinator-plus-specialist AI workflow platform (`autogpt-platform-beta-v0.12.6`) with security-scanning hygiene and recurring task automation.

### How Sharbh Outperforms or Uses It

* **Strict clean-room exclusion:** Marks AutoGPT **`Disqualified`** to keep **Polyform Shield License** non-compete terms completely out of Sharbh's codebase, prompts, templates, and runtime.
* **Uniform `MIT` pure-Rust orchestration:** Builds deterministic coordinator-to-specialist DAGs inside `srx-orch` with native CoW worktrees, `Cedar` policy gates, and zero Docker requirement.
* **First-class SPDX auditing:** Explicitly flags `NOASSERTION` split licenses during research intake so downstream teams never inherit hidden commercial restrictions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Non-OSI **Polyform Shield License** restrictions inside `autogpt_platform/`.
* Heavy multi-container Python/Docker runtime stack for local orchestration.
* Broad ambient app-token sharing across autonomous specialist roles.

---

## Primary Sources

* [Significant-Gravitas/AutoGPT Repository (Split Polyform Shield / MIT)](https://github.com/Significant-Gravitas/AutoGPT)
* [Significant-Gravitas/AutoGPT Releases (autogpt-platform-beta-v0.12.6)](https://github.com/Significant-Gravitas/AutoGPT/releases)
* [AutoGPT Platform Site](https://agpt.co/)
* [AutoGPT Managed Platform](https://platform.agpt.co/)

---

## Cross-References

* [n8n Dossier](../n8n/README.md)
* [LobeHub Dossier](../lobehub/README.md)
* [Dify Dossier](../dify/README.md)
* [Open WebUI Dossier](../open-webui/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
