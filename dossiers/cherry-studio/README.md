# Cherry Studio

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [CherryHQ/cherry-studio](https://github.com/CherryHQ/cherry-studio) | [cherryai.com](https://cherryai.com)
* **Access & License:** Open-source, **AGPL-3.0** *(strong network copyleft — excluded strictly from Sharbh code, prompt, template, and schema reuse)*
* **Language / Stack:** **TypeScript / Electron** multi-provider desktop AI workspace (`AGENTS.md`, `CLAUDE.md`, `.zed/`, `.oxfmtrc.json`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Cherry Studio** (`CherryHQ/cherry-studio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CherryHQ/cherry-studio` | SPDX `AGPL-3.0` | release `v2.2.9` | stars `54,665` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop GUI application rather than a scriptable CLI coding agent. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full | Full-featured Electron desktop workspace (`cherryai.com/download`). |
| **IDE** | None | Supports agent file/command tools; not a native code editor or IDE. |
| **Web** | None | Documentation portal hosted at `cherryai.com/docs`. |
| **Mobile** | Partial | Connects agents externally to messaging platforms through Channels. |
| **Tablet** | None | No dedicated tablet app documented in the root README. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local model backends:** Connects local `Ollama` and `LM Studio` endpoints alongside cloud APIs inside unified provider settings.
* **Messaging Channels:** Bridges scheduled and interactive agents out to external messaging platforms.
* **Repo tooling layout:** Includes `.agents/`, `.claude/`, `.zed/`, `.changeset/`, `.env.example`, `.oxfmtrc.json`, and `CONTRIBUTING.i18n.yaml`.

---

## Core Concepts and Technical Mechanisms

* **Electron desktop runtime:** Runs a multi-process `TypeScript` and `Electron` shell over `Chromium` (`cherryai.com/download`) with no `CLI` or `TUI` mode.
* **Custom scoped agents:** Defines isolated agents with per-agent instructions, workspace folders, model choices, and explicit tool permissions.
* **Multi-model side-by-side comparison:** Evaluates responses from multiple cloud and local models inside one unified conversation thread.
* **Local inference backends:** Routes requests to local `Ollama` and `LM Studio` endpoints alongside cloud provider API keys in one panel.
* **File, browser, and GUI automation:** Grants desktop agents tools to edit files, run shell commands, browse pages, and trigger GUI automation.
* **MCP and Skills extensibility:** Connects external `MCP` servers and reusable `Skills` packages to expand tool registries across agents.
* **Scheduled tasks and Channels:** Triggers recurring background agent jobs and bridges outputs to external messaging platforms via `Channels`.
* **Local knowledge bases:** Indexes local files, workspace folders, and web pages for retrieval inside desktop agent conversations.
* **Repository agent conventions:** Ships `.agents/`, `.claude/`, `.zed/`, `AGENTS.md`, and `CLAUDE.md` definitions alongside `CONTRIBUTING.i18n.yaml` localization rules.
* **Build and lint toolchain:** Enforces formatting and Node runtime pins through `.oxfmtrc.json`, `.pre-commit-config.yaml`, `.editorconfig`, `.node-version`, `.nvmrc`, and `.changeset/`.
* **Disqualification boundary:** Excludes `CherryHQ/cherry-studio` (`v2.2.9`) from Sharbh reuse because `.env.example` and all workspace code carry `AGPL-3.0` copyleft.

```mermaid
flowchart LR
    Ui["Cherry Studio Desktop (Electron / AGPL-3.0)"] --> Ag["Custom Agents (Instructions + Perms + Tools)"]
    Ag --> Auto["Files / Commands / Browser / Computer Auto"]
    Ag --> Ext["Skills + MCP + Scheduled Tasks + Channels"]
    Ui --> Kb["Local Knowledge Bases (Files / Folders / Web)"]
    Ui --> Prov["Multi-Model Compare + Ollama / LM Studio"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.9` (`2026-12-20`, pushed `2026-12-21`, `54,665` stars, `5,427` forks, `AGPL-3.0`):** Very active Electron workspace consolidating custom agents, tool permissions, browser and computer automation, Skills, `MCP`, scheduled tasks, messaging Channels, local knowledge bases, multi-model side-by-side comparison, and `Ollama`/`LM Studio` integration.

---

## Application Settings, Keybindings, and Configuration Schema

* **Provider hub:** Centralizes cloud services, API keys, and local `Ollama`/`LM Studio` settings in one panel.
* **Agent config:** Scopes per-agent instructions, workspace folders, selected models, and tool permissions.
* **Repo checks:** Configures `.pre-commit-config.yaml`, `.editorconfig`, `.node-version`, `.nvmrc`, and `.oxfmtrc.json`.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh adoption:** Strictly excluded due to **`AGPL-3.0`** network copyleft (`AGENTS.md`).
2. **Observable user flow (analysis only):** Users download the desktop client, configure cloud or `Ollama`/`LM Studio` models, create scoped agents with `MCP`/Skills and knowledge bases, and compare multi-model outputs side by side.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Electron desktop workspace).
* **GitHub traction:** `54,665` stars and `5,427` forks on `CherryHQ/cherry-studio` (`AGPL-3.0`), release `v2.2.9`.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` network copyleft exclusion:** Incompatible with Sharbh's clean-room `MIT` core license allowlist (`AGENTS.md`); zero code, prompt, template, or schema reuse allowed.
* **Computer-automation blast radius:** Pairing GUI/browser automation and messaging Channels with shell commands carries high privilege-escalation risk without kernel OS sandboxing.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Massive backlog (`4,333` open issues), heavy Electron Chromium RAM usage, and zero CLI/TUI or CoW Git worktree integration.

---

## Architectural Trade-offs and Limitations

* **Strict `AGPL-3.0` disqualification:** Strong network copyleft blocks any permissive linking or commercial embedding inside Sharbh.
* **Desktop-only Electron architecture:** Lacks pure-Rust daemon efficiency, CLI/TUI parity, and native code-editor / `Refinery` merge-queue workflows.
* **Huge issue surface (`4,333` open issues):** Signals fast feature expansion outpacing stabilization across automation, Channels, and providers.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`54,665` stars, `v2.2.9`), polished multi-model comparison UX, per-agent permission scoping, local knowledge bases, Skills, `MCP`, Channels, and `Ollama`/`LM Studio` parity.
* **Weaknesses:** **`AGPL-3.0` copyleft (`Disqualified`)**, `4,333` open issues, Electron RAM bloat, missing CLI/TUI parity, and missing CoW Git worktree/ADE workflows.
* **Opportunities:** Clean-room UX validation for multi-model side-by-side comparison, per-agent permission scopes, and local knowledge bases inside Sharbh's `MIT` `srx-gui`.
* **Threats:** Accidental `AGPL-3.0` contamination if contributors copy prompts, schemas, or UI code; un-sandboxed computer automation risk.

---

## Competitive Positioning and TCO

| Dimension | Cherry Studio (`v2.2.9`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **`AGPL-3.0` (`Disqualified`)** | Clean-room `MIT` core |
| Runtime shell | TypeScript / Electron | Pure Rust (`srxd` + `srx-gui`) |
| Multi-model compare | Side-by-side chat compare | Blind `srx duel` + `srx-oracle` |
| Automation sandbox | Per-agent tool permissions | `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`) |
| CLI / TUI / Git ADE | None (GUI only) | Full 6-surface ADE + CoW `Refinery` |
| Code reuse status | Strictly excluded | Zero code, prompt, or schema reuse |

* **Operational TCO:** Pure-Rust `MIT` engineering avoids `AGPL-3.0` compliance obligations, Electron Chromium overhead, and `4,300+` open-issue sprawl.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-model evaluator:** Wants side-by-side model comparison inside one thread to pick the best answer.
* **Desktop power operator:** Wants scoped custom agents, `MCP`, local knowledge bases, and scheduled tasks in one UI.
* **Enterprise compliance team:** Strictly blocks `AGPL-3.0` desktop suites and demands `MIT`/`Apache-2.0` licensing.
* **Switching costs:** Low; `MCP` servers, local `Ollama`/`LM Studio` endpoints, and document corpora transfer cleanly into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Cherry Studio (`v2.2.9`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Messaging Channel sender impersonation | Mutual Ed25519 pairing + allowlists |
| **Tampering** | Accidental `AGPL-3.0` code/prompt bleed | Strict `Disqualified` clean-room gate |
| **Repudiation** | Automated desktop actions lack receipts | Append-only `srx-audit.db` wave lineage |
| **Information Disclosure** | Computer-auto screenshot leaks secrets | `ByoProxyInjected` + secret masking |
| **Denial of Service** | Electron multi-process RAM bloat | Pure-Rust `srxd` + bounded caches |
| **Elevation of Privilege** | Un-sandboxed browser/computer/shell tool | Fail-closed `Cedar` + `Landlock`/`Seatbelt` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` code copied into Sharbh | Copyleft obligation on core | High | `cargo deny` + PR review | Quarantine as `Disqualified`; zero reuse |
| Computer automation clicks wrong target | Destructive desktop action | High | Action confirmation gate | Require blast-radius card + `srx-sandbox` |
| Unverified Channel triggers shell tool | Remote command execution | High | Sender policy deny log | Default-deny external Channel tool calls |
| Electron RAM surge on large KB | Laptop slowdown | Medium | Memory telemetry | Use embedded SQLite FTS5 + `sqlite-vec` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Desktop AI power users, prompt evaluators, and local-LLM builders using `Ollama`, `LM Studio`, `MCP` servers, and local document knowledge bases. |
| **Positioning & Messaging** | `Cherry Studio` pitches an all-in-one desktop AI workspace uniting multi-model chat comparison, scoped agents, local knowledge bases, automation, and Channels. |
| **Distribution & Acquisition Channels** | Massive viral GitHub adoption (`CherryHQ/cherry-studio`, `54,665` stars, `5,427` forks, `v2.2.9`) and direct Electron installers on `cherryai.com/download`. |
| **Pricing, Packaging & Monetization** | Open-source `AGPL-3.0` desktop client (`$0` software download) with BYOK or local model endpoints. Commercial licensing or enterprise pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Users download the Electron binary, connect `Ollama`, `LM Studio`, or cloud keys, attach `MCP` tools and local files, and compare replies side by side. |
| **Ecosystem, Partnerships & Moats** | `54,665`-star community momentum, `CONTRIBUTING.i18n.yaml` multilingual reach, `MCP`/Skills support, and broad messaging Channel connectors form its adoption moat. |
| **Retention, Expansion & Risks** | `AGPL-3.0` copyleft blocks permissive enterprise embedding. `4,333` open issues, Electron RAM bloat, and un-sandboxed GUI/shell automation elevate risk. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and risk removal wedge:** Trigger replacement when `AGPL-3.0` legal reviews block `Cherry Studio` distribution, Electron RAM slows laptops, or teams demand sandboxed automation plus CLI, TUI, and Git parity.
* **Migration path to pure-Rust `MIT` crates:** Transfer `MCP` servers, `Ollama`/`LM Studio` endpoints, and document corpora into pure-Rust `MIT` `srx-gui`, `srx duel` (`srx-oracle`), and `srx-memory` (SQLite FTS5 + `sqlite-vec`). Pair them with `Refinery` CoW worktrees (`ADR-0001`, `ADR-0005`).
* **Auditability and governance counter-messaging:** Keep a strict zero-reuse `Disqualified` boundary (`AGENTS.md`) and log wave receipts in `srx-audit.db`. Confine every interactive and scheduled tool call behind `Cedar`, `Landlock`/`Seatbelt`, and `ByoProxyInjected` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes Cherry Studio Effective Today

* Combines polished multi-model side-by-side comparison, per-agent permission scopes, local knowledge bases, Skills, `MCP`, Channels, and `Ollama`/`LM Studio` routing inside one desktop UI (`54,665` stars).

### How Sharbh Outperforms or Uses It

* **Pure `MIT` clean-room alternative:** Rebuilds multi-model comparison (`srx duel`), local RAG (`srx-memory`), and scoped agents in pure Rust with zero `AGPL-3.0` encumbrance (`AGENTS.md`).
* **Six-surface parity and `Refinery`:** Unifies GUI polish with CLI, TUI, native code editing, CoW Git worktrees, and deterministic CI gates (`ADR-0001`, `ADR-0005`).
* **Hardened automation boundary:** Enforces `Landlock`/`Seatbelt`/`Cedar` and strict Channel sender allowlists around every scheduled and interactive tool call (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* **`AGPL-3.0` network copyleft** licensing.
* Desktop-only Electron runtime carrying `4,300+` open issues and Chromium memory bloat.
* Coupling computer/browser automation and messaging Channels without kernel sandboxing.

---

## Primary Sources

* [CherryHQ/cherry-studio Repository (AGPL-3.0)](https://github.com/CherryHQ/cherry-studio)
* [Cherry Studio Official Site](https://cherryai.com)
* [CherryHQ/cherry-studio Releases](https://github.com/CherryHQ/cherry-studio/releases)

---

## Cross-References

* [AnythingLLM Dossier](../anything-llm/README.md)
* [5ire Dossier](../5ire/README.md)
* [Agent Duel Dossier](../agent-duel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
