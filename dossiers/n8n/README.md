# n8n

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [n8n-io/n8n](https://github.com/n8n-io/n8n) (`n8n.io`)
* **Access & License:** Fair-code source-available, **Sustainable Use License** + **n8n Enterprise License** *(GitHub API returns `NOASSERTION`; non-`master` branches unlicensed)*
* **Language / Stack:** **TypeScript / Node.js** + **Docker** (`docker.n8n.io/n8nio/n8n`, `.tbls.postgres.yml`, `.tbls.sqlite.yml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **n8n** (`n8n-io/n8n`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `n8n-io/n8n` | SPDX `NOASSERTION` | release `n8n@3.6.8` | stars `214,854` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Docker launch commands and self-hosting CLI tooling. |
| **TUI** | None | Visual browser-canvas automation platform. |
| **Desktop GUI** | None | Accessed via browser at `http://localhost:5678` or `app.n8n.cloud`. |
| **IDE** | None | Low-code node editor with inline JS/Python code steps rather than a systems IDE. |
| **Web** | Full | Complete visual workflow editor, AI agent builder, `MCP` client/server, and template gallery. |
| **Mobile** | None | No native mobile app documented in root README. |
| **Tablet** | None | Browser UI only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Restrictive branch license clause:** Root `LICENSE` explicitly states that branches other than `master` are **not licensed** at all.
* **Dual fair-code licensing:** Combines *Sustainable Use License* (`LICENSE.md`) and *n8n Enterprise License* (`LICENSE_EE.md`), causing GitHub API to report `NOASSERTION`.
* **Schema and security tooling:** Ships `.tbls.postgres.yml`, `.tbls.sqlite.yml`, `.aikido`, `.poutine.yml`, `.jscpd.json`, and `.env.ai-surfaces.example`.

---

## Core Concepts and Technical Mechanisms

* **Visual and code DAG engine:** Combines browser-canvas workflow nodes (`http://localhost:5678`) with inline `JavaScript`, `Python`, and `npm` package steps on `Node.js`.
* **Containerized self-host runtime:** Runs `docker.n8n.io/n8nio/n8n` on port `5678` and persists state inside the `n8n_data` volume at `/home/node/.n8n`.
* **Integration and template scale:** Exposes `1500+` connectors (`400+` in repo metadata) alongside `9,000+` community workflow templates and hosted `app.n8n.cloud` service.
* **AI agent and MCP orchestration:** Routes prompts across `OpenAI`, `Anthropic`, `Google`, and open models with `MCP` client and server nodes.
* **Human-in-the-loop governance:** Pauses multi-step executions for human approval gates and records workflow audit logs under enterprise controls.
* **Relational state persistence:** Stores workflow definitions, credentials, and execution state in `SQLite` or `Postgres` documented via `.tbls.sqlite.yml` and `.tbls.postgres.yml`.
* **Environment configuration profiles:** Separates AI feature flags, evaluation settings, and local development overrides across `.env.ai-surfaces.example`, `.env.eval.example`, and `.env.local.example`.
* **Static security and duplication checks:** Runs repository hygiene and pipeline scans through `.aikido`, `.poutine.yml`, and `.jscpd.json` configurations.
* **Agent instruction directories:** Maintains coding assistant rules across `.agents/`, `.claude/`, `.claude-plugin/`, `.opencode/`, `AGENTS.md`, and `CLAUDE.md`.
* **Fair-code and enterprise split:** Pairs the *Sustainable Use License* (`LICENSE.md`, `SUL`) with `LICENSE_EE.md` for `RBAC` and audit features, and causes GitHub `NOASSERTION`.
* **Branch license restriction:** Excludes `n8n-io/n8n` (`n8n@3.6.8`) from Sharbh reuse because `LICENSE` leaves non-`master` branches explicitly unlicensed.

```mermaid
flowchart LR
    Canvas["n8n Visual Canvas (Port 5678)"] --> Nodes["1500+ Integrations + JS/Python Code"]
    Nodes --> Ai["AI Agents + MCP Client/Server + Approvals"]
    Nodes --> Store["SQLite / Postgres Workflow State"]
    Store --> Lic["Blocked: Sustainable Use License (SUL)"]
```

---

## Release Notes and Feature Evolution

* **`n8n@3.6.8` (`2026-12-18`, pushed `2026-12-21`, `214,854` stars, `61,923` forks, `SUL` + `EE`):** One of GitHub's most starred automation platforms, evolving from general iPaaS workflows into AI-native agent pipelines with `MCP`, human approvals, RBAC, and `9,000+` templates.

---

## Application Settings, Keybindings, and Configuration Schema

* **Database schema docs:** Tracks Postgres and SQLite layouts via `.tbls.postgres.yml` and `.tbls.sqlite.yml`.
* **Environment examples:** Ships `.env.ai-surfaces.example`, `.env.eval.example`, and `.env.local.example`.
* **Agent config directories:** Includes `.agents/`, `.claude/`, `.claude-plugin/`, `.opencode/`, `AGENTS.md`, and `CLAUDE.md`.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Sharbh does not copy source code, prompts, templates, or schemas from `n8n-io/n8n`.
2. **Upstream self-host launch:** External operators run `docker run -it --rm --name n8n -p 5678:5678 -v n8n_data:/home/node/.n8n docker.n8n.io/n8nio/n8n`.
3. **Compose AI workflows:** Users connect visual nodes, inline JS/Python scripts, `MCP` servers, and human-approval steps.
4. **Sharbh clean-room stance:** Build pure-Rust `MIT` Git-versioned agent workflows inside `srxd` with zero `SUL` restrictions.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified `SUL` license; Node.js + Docker + Postgres/SQLite server).
* **GitHub traction:** `214,854` stars, `61,923` forks, and `1,123` open issues on `n8n-io/n8n` (`SUL` + `LICENSE_EE.md`), release `n8n@3.6.8`.

---

## Security Posture, CVEs, and User Pain Points

* **Fair-code (`SUL`) legal trap:** GitHub API shows `NOASSERTION`, and `n8n` explicitly bars commercial redistribution/resale as a service plus leaves non-`master` branches unlicensed.
* **Arbitrary JS/Python code nodes:** Running user/LLM-generated npm packages inside a shared Node server requires strict OS/container sandboxing.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,123` open issues; heavy Docker/Postgres operations; enterprise features (`RBAC`/audit) gated under `LICENSE_EE.md`.

---

## Architectural Trade-offs and Limitations

* **iPaaS automation vs coding ADE:** Excels at connecting SaaS webhooks and business workflows, not editing codebases, indexing `SCIP`/`LSP`, or running CoW Git worktrees.
* **Excluded `SUL` license:** Incompatible with Sharbh's clean-room `MIT` allowlist.
* **JSON workflow blobs vs Git diffs:** Visual node graphs are harder to review, branch, and merge via `Refinery` than typed specs.

---

## SWOT Analysis

* **Strengths:** Enormous ecosystem (`214,854` stars), `1500+` integrations, `9,000+` templates, `MCP` client/server support, human approvals, and inline JS/Python escape hatches.
* **Weaknesses:** Excluded *Sustainable Use License* (`SUL`) + `EE` commercial split, unlicensed non-`master` branches, `1,123` open issues, and heavy Node/Docker stack.
* **Opportunities:** Validates pairing declarative workflows with explicit human-approval gates and `MCP` interoperability inside clean-room `MIT` Rust.
* **Threats:** Permissive `MIT`/`Apache-2.0` orchestration tools and `MCP` ecosystems reduce lock-in to fair-code iPaaS vendors.

---

## Competitive Positioning and TCO

| Dimension | n8n (`n8n@3.6.8`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | *Sustainable Use License* + `EE` | Clean-room `MIT` core |
| Runtime stack | TypeScript / Node.js / Docker | Pure-Rust `srx` / `srxd` |
| Core focus | Business iPaaS + visual AI DAGs | Multi-agent coding ADE + CoW worktrees |
| Extension sandbox | Shared Node / JS / Python nodes | `WASI 0.3` + `Landlock`/`Seatbelt` |
| Audit / RBAC | Gated in `LICENSE_EE.md` | Built-in `srx-audit.db` + `Cedar` (`MIT`) |
| Credential custody | Encrypted app DB (`n8n_data`) | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Disqualifying `n8n` prevents `SUL` legal entanglement and avoids dragging Node/Docker iPaaS infrastructure into Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Automation engineer:** Wants to chain `1500+` external SaaS triggers with AI agents, custom code nodes, and human-approval pauses.
* **Compliance operator:** Needs unambiguous `MIT` licensing where audit trails and RBAC are never gated behind `LICENSE_EE.md`.
* **Developer team:** Needs Git-diffable agent workflows and CoW worktrees rather than opaque Docker-hosted JSON node canvases.
* **Switching costs:** High inside `1500+` proprietary node schemas and `9,000+` templates; low when exposing standard `MCP` interfaces.

---

## STRIDE Threat Model

| Category | Risk in n8n (`n8n@3.6.8`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Non-`master` branches and `NOASSERTION` hide license state | Audit raw `LICENSE.md` and `LICENSE_EE.md` |
| **Tampering** | Custom JS/Python node mutates shared runtime | Isolate plugins in `WASI 0.3` + CoW worktrees |
| **Repudiation** | Enterprise audit trails locked behind `LICENSE_EE.md` | Built-in `srx-audit.db` receipts under `MIT` |
| **Information Disclosure** | Integration credentials stored inside single app DB | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Webhook floods exhaust workflow workers | Rate caps and budget circuit breakers in `srxd` |
| **Elevation of Privilege** | Arbitrary npm package execution on server host | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Commercial SaaS reuse breaches `SUL` | Legal action or forced shutdown | Critical | License audit gate | Disqualify strictly in `dossiers/` |
| Custom JS/Python node leaks DB creds | Cross-integration secret theft | High | Sandbox policy check | Strip ambient env; enforce `WASI 0.3` |
| Heavy workflow DB grows unchecked | Server outage | Medium | Storage watermark | Bound local SQLite retention in `srxd` |
| Visual DAG JSON conflicts in Git | Broken team collaboration | Medium | Diff check | Prefer readable Git-native specs in `.srx/` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Automation engineers, RevOps teams, and enterprises connecting SaaS webhooks, `MCP` servers, and AI agents across business workflows. |
| **Positioning & Messaging** | Markets a fair-code visual plus code automation platform (`n8n@3.6.8`, `214,854` stars) offering `1500+` integrations and `9,000+` workflow templates. |
| **Distribution & Acquisition Channels** | Acquires users via `n8n-io/n8n` (`61,923` forks), `n8n.io` template library, `app.n8n.cloud`, and `docker.n8n.io/n8nio/n8n` self-host images. |
| **Pricing, Packaging & Monetization** | Uses fair-code *Sustainable Use License* (`SUL`, restricting resale) plus proprietary `LICENSE_EE.md` for RBAC/audit; SaaS/EE price tiers stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Lands builders with free self-hosted Docker workflows and `9,000+` templates, then converts organizations to `app.n8n.cloud` or `LICENSE_EE.md`. |
| **Ecosystem, Partnerships & Moats** | Builds massive network effects around `1500+` SaaS connectors, `9,000+` community templates, and inline JS/Python/npm escape hatches. |
| **Retention, Expansion & Risks** | Retains users through workflow lock-in; `SUL` legal restrictions, unlicensed non-`master` branches, `1,123` open issues, and opaque JSON diffs block clean ADE use. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Remove fair-code *Sustainable Use License* (`SUL`) commercial-resale traps, unlicensed branch hazards, and `LICENSE_EE.md` paywalls (`Disqualified`).
* **Migration path to `MIT` Rust crates:** Replace Docker, Node, and Postgres iPaaS servers with `srx` and `srxd` (`ADR-0007`). Confine extensions in `WASI 0.3` (`Landlock`/`Seatbelt`) with `Cedar` policies, `ByoProxyInjected`, and `srx-audit.db`.
* **Auditability & governance counter-messaging:** Unlike opaque JSON blobs and enterprise-gated logs, Sharbh keeps RBAC and `srx-audit.db` receipts in `MIT` Rust. Git-diffable `.srx/` specs pair with CoW worktrees and `Refinery`.

---

## How Sharbh Surpasses or Uses This

### What Makes n8n Effective Today

* Proves tremendous demand (`214,854` stars) for combining visual workflow orchestration, human-approval pauses, `MCP` client/server bridges, and custom code nodes across `1500+` integrations.

### How Sharbh Outperforms or Uses It

* **Unambiguous `MIT` core:** Ships `Cedar` policy gating, `srx-audit.db` receipts, and workflow orchestration under clean-room `MIT` with zero `SUL` or `EE` restrictions.
* **Pure-Rust `WASI 0.3` safety:** Replaces shared-host JS/Python/npm node execution with capability-sandboxed `WASI 0.3` components and `Landlock`/`Seatbelt` (`ADR-0007`).
* **Git-native coding control plane:** Focuses on CoW Git worktrees, `SCIP`/`LSP` semantic editing, and `Refinery` merge queues instead of business iPaaS canvases.

### Structural Weaknesses Sharbh Refuses to Inherit

* Excluded *Sustainable Use License* (`SUL`), `LICENSE_EE.md` feature gates, and unlicensed non-`master` branches.
* Heavy TypeScript, Node.js, Docker, and Postgres runtime baseline.
* Shared-runtime arbitrary npm/Python node execution without `WASI 0.3` sandboxing.

---

## Primary Sources

* [n8n-io/n8n Repository (SUL / Enterprise License)](https://github.com/n8n-io/n8n)
* [n8n Documentation](https://docs.n8n.io)
* [n8n-io/n8n Releases](https://github.com/n8n-io/n8n/releases)

---

## Cross-References

* [Dify Dossier](../dify/README.md)
* [Composio Dossier](../composio/README.md)
* [Clawith Dossier](../clawith/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
