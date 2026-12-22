# LobeHub

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [lobehub/lobehub](https://github.com/lobehub/lobehub) *(renamed from `lobehub/lobe-chat`; `lobehub.com`)*
* **Access & License:** Custom source-available, **LobeHub Community License** *(Copyright LobeHub LLC; All rights reserved since 1.0; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** **TypeScript / Bun / Node** + **Docker Compose** (`.bunfig.toml`, `.env.desktop`, `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.gemini/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LobeHub** (`lobehub/lobehub`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lobehub/lobehub` | SPDX `NOASSERTION` | release `v2.3.11` | stars `86,811` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Docker Compose and Bun/Node dev scripts. |
| **TUI** | None | Browser and desktop-oriented team agent platform. |
| **Desktop GUI** | Partial | Ships `.env.desktop` config alongside self-hosted web/cloud surfaces. |
| **IDE** | None | No built-in code editor documented in the root README excerpt. |
| **Web** | Full | Primary team agent workspace (`lobehub.com`) with Marketplace, Skills, and `MCP`. |
| **Mobile** | None | No native mobile app documented in root README excerpt. |
| **Tablet** | None | Web UI focus. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Custom community license:** Root `LICENSE` applies the *LobeHub Community License* (all rights reserved since v1.0, Copyright LobeHub LLC), causing GitHub API to report `NOASSERTION`.
* **Hosted model router branding:** README integrates LobeBase (`lobebase.com`) for model access alongside self-hosted Docker Compose deployment.
* **Multi-agent repo configs:** Includes `.agents/`, `.claude/`, `.codex/`, `.conductor/`, `.cursor/`, `.cursorindexingignore`, and `.gemini/`.

---

## Core Concepts and Technical Mechanisms

* **Rebrand from LobeChat to LobeHub:** Evolved from `lobe-chat` into *"Super-Agents on Your Team"* — proactive agents that join team chats and execute tasks.
* **Long-horizon team onboarding model:** Frames agents across lifecycle stages (*Day 1 welcome*, *Week 1 first task*, *Month 1–2 growing*, *Month 3 review*).
* **Marketplace, Skills, and `MCP`:** Pairs a plugin and agent Marketplace with Skills, `MCP` support, `loop-engineering` topics, and Docker Compose self-hosting.
* **Disqualification rationale:** Sharbh disqualifies `lobehub` because `LICENSE` uses the `LobeHub Community License` (`NOASSERTION`) outside Sharbh's permissive allowlist.
* **Repository rename trail:** Points from `lobehub/lobe-chat` to `lobehub/lobehub` (`lobehub.com`, `lobebase.com`) through release `v2.3.11`.
* **Environment and build configs:** Includes `.env.example`, `.env.example.development`, `.env.desktop`, `.bunfig.toml`, `.npmrc`, and `.nvmrc`.
* **Automation and release files:** Ships `.githooks/`, `.i18nrc.js`, `.releaserc.cjs`, and `.cursorindexingignore` at the repository root.
* **Multi-agent editor directories:** Contains `.agents/`, `.claude/`, `.codex/`, `.conductor/`, `.cursor/`, and `.gemini/` metadata.
* **Peer comparison context:** Tracked alongside `LibreChat` inside `dossiers/` with `ADR-0005` and `ADR-0007` boundary references.
* **Sharbh replacement architecture:** Uses `srx-collab`, `srx-router`, `srxd`, `srx-audit.db`, `LSP`, `SCIP`, `WASI 0.3`, `Cedar`, `Landlock`, and `Seatbelt`.

```mermaid
flowchart LR
    Team["Team Chat Channels"] --> Hub["LobeHub v2.3.11 (TS / Bun / Docker)"]
    Hub --> Agents["Proactive Super-Agents + Loop Engineering"]
    Hub --> Ext["Marketplace + Skills + MCP + LobeBase"]
    Ext --> Lic["Blocked: LobeHub Community License"]
```

---

## Release Notes and Feature Evolution

* **`v2.3.11` (`2026-12-20`, pushed `2026-12-21`, `86,811` stars, `16,462` forks, `LobeHub Community License`):** Rapidly shipping v2 platform rebranded from `lobe-chat` to `lobehub`, adding proactive team super-agents, Marketplace, LobeBase model routing, and `.env.desktop` support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Environment files:** Ships `.env.desktop`, `.env.example`, and `.env.example.development`.
* **JS/TS tooling:** Uses `.bunfig.toml`, `.nvmrc`, `.npmrc`, `.releaserc.cjs`, `.i18nrc.js`, and `.githooks/`.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh linkage:** Sharbh does not copy code, prompts, templates, or schemas from `lobehub/lobehub`.
2. **Upstream self-host path:** External teams deploy LobeHub via Docker Compose or one-click cloud deploy buttons.
3. **Connect team chats and Marketplace:** Operators add proactive agents, Skills, `MCP` tools, and model keys (or LobeBase).
4. **Sharbh clean-room stance:** Build proactive, auditable team agents strictly under `MIT` in pure Rust (`srxd` + CoW worktrees + `Cedar`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (disqualified custom license; TypeScript/Bun/Docker Compose stack).
* **GitHub traction:** `86,811` stars, `16,462` forks, and `1,426` open issues on `lobehub/lobehub` (`LobeHub Community License`), release `v2.3.11`.

---

## Security Posture, CVEs, and User Pain Points

* **License transition trap:** Teams remembering LobeChat's early permissive perception risk violating v1.0+ *LobeHub Community License* terms (`NOASSERTION` on GitHub API).
* **Proactive autonomous agent risk:** Agents embedded in team chats taking work autonomously require strict `Cedar` tool grants, taint tracking, and human-in-the-loop blast-radius caps.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,426` open issues; heavy TypeScript/Bun/Docker deployment; custom community license restrictions.

---

## Architectural Trade-offs and Limitations

* **Custom all-rights-reserved license vs `MIT`:** Blocks code, prompt, template, and schema reuse inside Sharbh.
* **Team chat agent app vs coding ADE:** Built around proactive chat teammates and Marketplace UX rather than `SCIP`/`LSP` editing, CoW worktrees, and `Refinery` merge queues.
* **Heavy JS/Docker footprint:** Far higher RAM and maintenance overhead than static pure-Rust `srx`/`srxd`.

---

## SWOT Analysis

* **Strengths:** Polished design engineering (`86,811` stars), strong team-agent framing, active v2 release cadence (`v2.3.11`), Marketplace, Skills, and `MCP`.
* **Weaknesses:** Custom all-rights-reserved *LobeHub Community License*, `1,426` open issues, heavy TS/Bun/Docker stack, and LobeBase monetization tie-in.
* **Opportunities:** Reinforces designing clear onboarding/review progression for Sharbh's autonomous `srxd` agents while staying `100%` clean-room `MIT`.
* **Threats:** Compliance-sensitive teams migrate toward strictly `MIT` platforms (`LibreChat`, Sharbh `srx`).

---

## Competitive Positioning and TCO

| Dimension | LobeHub (`v2.3.11`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | *LobeHub Community License* | Clean-room `MIT` core |
| Runtime stack | TypeScript / Bun / Docker | Pure-Rust `srx` / `srxd` |
| Agent model | Proactive team-chat super-agents | CoW worktrees + `Refinery` (`ADR-0005`) |
| Model routing | BYO keys / LobeBase | Neutral local/BYO `srx-router` |
| Credential custody | Server env / desktop config | OS keyring + `ByoProxyInjected` |
| Policy / sandbox | App-level controls | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Disqualifying `lobehub` eliminates custom license review overhead and keeps Sharbh free of Bun/Docker runtime dependencies.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Team lead engineer:** Wants autonomous agents integrated into existing team chats with clear review milestones.
* **Compliance operator:** Needs unambiguous `MIT` software rather than custom community licenses with all rights reserved.
* **Security team:** Needs hard OS sandboxing, `Cedar` grants, and taint checks before letting proactive agents act inside team channels.
* **Switching costs:** Medium inside proprietary Marketplace items and LobeBase routing; low for standard `MCP` tools and Markdown Skills.

---

## STRIDE Threat Model

| Category | Risk in LobeHub (`v2.3.11`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `NOASSERTION` hides custom community license terms | Audit raw root `LICENSE` clauses |
| **Tampering** | Untrusted Marketplace agent alters team data | Pin `WASI 0.3` digests and require review |
| **Repudiation** | Proactive chat actions scatter across channels | Unified append-only `srx-audit.db` receipts |
| **Information Disclosure** | Team chat secrets leak into model router | Scrub secrets via `ByoProxyInjected` |
| **Denial of Service** | Unbounded loop-engineering agents burn budget | Hard step and cost circuit breakers in `srxd` |
| **Elevation of Privilege** | Chat-triggered agent executes privileged tools | Per-session `Cedar` grants (`CMD_MCP_CALL`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Org adopts LobeHub assuming `MIT` | Custom license breach | Critical | Raw `LICENSE` audit | Mark `Disqualified` in `dossiers/` |
| Proactive chat agent runs unwanted write | Team workflow disruption | High | Approval gate check | Require blast-radius card for mutating ops |
| Heavy backlog (`1,426` open issues) | Lingering UX/security defects | Medium | Issue ratio audit | Maintain lean pure-Rust workspace |
| LobeBase/server env leaks provider key | Unauthorized API billing | High | Secret scanner | Keep keys strictly inside OS keyring |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Team leads and non-IDE knowledge workers adopting proactive chat-based super-agents with Marketplace discovery, Skills, and `MCP` connectors. |
| **Positioning & Messaging** | LobeHub (`v2.3.11`) rebranded from `lobe-chat` to position autonomous *"Super-Agents on Your Team"* across Day 1 to Month 3 onboarding and `loop-engineering` stages. |
| **Distribution & Acquisition Channels** | Captures massive top-of-funnel reach via `lobehub/lobehub` (`86,811` stars, `16,462` forks), `lobehub.com`, Docker Compose templates, and one-click cloud deploy buttons. |
| **Pricing, Packaging & Monetization** | Uses a custom all-rights-reserved *LobeHub Community License* (`v1.0+`, `NOASSERTION` GitHub SPDX) coupled with `LobeBase` (`lobebase.com`) model routing; tier pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Team deploys via Docker Compose or `.env.desktop`, browses Marketplace agents, adds `MCP` tools and model keys (or `LobeBase`), and invites proactive agents into team channels. |
| **Ecosystem, Partnerships & Moats** | Polished Web UX, large `86,811`-star community momentum, and `.agents`/`.claude`/`.codex`/`.cursor`/`.gemini` ecosystem hooks anchor marketplace distribution. |
| **Retention, Expansion & Risks** | Legal exposure from the `v1.0+` custom license trap, heavy TypeScript/Bun/Docker RAM overhead, `1,426` open issues, and un-sandboxed proactive chat writes drive compliance exits (`Undisclosed` churn). |

### Sharbh Counter-GTM Playbook

* Displace LobeHub with compliance and security teams caught by the `v1.0+` *LobeHub Community License* restriction (`NOASSERTION` on GitHub API) and `LobeBase` vendor-routing tie-in.
* Migrate portable `MCP` servers and Markdown Skills into clean-room `MIT` `srx-collab`, `srx-router`, and `srxd` with `Refinery` worktrees (`ADR-0005`), dropping Docker/Bun overhead.
* Lead with strict clean-room governance and OS isolation: zero copied LobeHub code or templates, `ByoProxyInjected` keyring custody, `Landlock`/`Seatbelt`/`Cedar` (`CMD_MCP_CALL`) gates, and `srx-audit.db` receipts (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes LobeHub Effective Today

* Stands out for design polish (`86,811` stars, `v2.3.11`) and compelling team-agent UX uniting proactive chat teammates, Marketplace discovery, Skills, and `MCP`.

### How Sharbh Outperforms or Uses It

* **Uniform `MIT` licensing:** Delivers autonomous team agents and `srx-collab` under clean-room `MIT` with zero custom community-license restrictions.
* **Single pure-Rust runtime:** Cuts TypeScript, Bun, and Docker Compose baselines with low-RSS `srx` and `srxd`.
* **Sandboxed CoW autonomy:** Gates every proactive agent action with CoW worktrees, `Cedar` grants, and `srx-audit.db` receipts (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom all-rights-reserved *LobeHub Community License* applied since v1.0.
* Heavy TS/Bun/Docker Compose stack with `1,426` open issues.
* Built-in hosted model-router upsell coupling UI ergonomics to vendor routing.

---

## Primary Sources

* [lobehub/lobehub Repository (LobeHub Community License)](https://github.com/lobehub/lobehub)
* [LobeHub Official Site (lobehub.com)](https://lobehub.com)

---

## Cross-References

* [LibreChat Dossier](../librechat/README.md)
* [Open WebUI Dossier](../open-webui/README.md)
* [n8n Dossier](../n8n/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
