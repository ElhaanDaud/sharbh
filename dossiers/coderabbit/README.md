# CodeRabbit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [CodeRabbit](https://www.coderabbit.ai)
* **Access & License:** **Proprietary** SaaS, CLI binaries, IDE extensions, and MCP server (`.coderabbit.yaml` schemas and templates use permissive terms)
* **Language / Stack:** Cloud ingress workers, TypeScript and YAML configuration, sandboxed `ast-grep`, external linters (`clippy`, `golangci-lint`, `eslint`, `ruff`, `semgrep`, `gitleaks`, `trivy`), and LLM review agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeRabbit** (Platform, CLI, IDE Extensions, MCP Server, Issue Planner)
<!-- srx:research:start -->
* **Verified Snapshot:** source `coderabbit.ai` | license `Proprietary` | plans `Free / Pro / Team / Advanced / Enterprise` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs `coderabbit review --uncommitted`, `--committed`, and `--agent` for local pre-push reviews and agent loops. |
| **TUI** | None | No dedicated full-screen terminal UI ships; terminal output stays linear or feeds another CLI agent. |
| **Desktop GUI** | None | No standalone desktop application ships outside IDE hosts and web browsers. |
| **IDE** | Full | Ships extensions for VS Code, Cursor, Windsurf, and JetBrains IDEs (beta) with sidebar reviews and fix handoff. |
| **Web** | Full | Hosts PR dashboards, `Issue Planner` specs, `Learnings` records, analytics, and `mcp.coderabbit.ai` OAuth setup. |
| **Mobile** | None | No native iOS or Android app ships; access relies on mobile web views or Git host apps. |
| **Tablet** | None | No tablet-specific layout or touch workspace ships; access relies on responsive web pages. |
| **TV** | None | No TV dashboard or big-screen wallboard client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent-ready CLI output:** `coderabbit review --agent` emits concise remediation output for coding agents before `git push`.
* **Bi-directional MCP hub (`mcp.coderabbit.ai`):** Exposes more than 150 operations via OAuth and PKCE while acting as an MCP client to Jira, Linear, Confluence, and Datadog.
* **`CodeGraph` MCP tool set:** Five structural tools expose impact queries: `explore`, `node`, `search`, `callers`, and `impact`.
* **Seat accounting & pricing tiers:** Charges only PR-authoring developers (Free `$0`, Essentials/Pro `~$24-28`/dev/mo annual, Team `~$48`/dev/mo annual, Advanced `~$72`/dev/mo annual with `CodeRabbit Secure` blast-radius mapping, Enterprise custom; some tiers use usage-based "Carrots").

---

## Core Concepts and Technical Mechanisms

* **Hybrid deterministic and agentic pipeline:** Executes `ast-grep`, linters, and SAST scanners (`ruff`, `eslint`, `semgrep`, `gitleaks`, `trivy`) inside a sandbox, then invokes LLM agents with shell inspection tools.
* **Pre-push local review loop:** Intercepts defects on uncommitted or committed diffs before CI round-trips through the local CLI and IDE extensions.
* **`Learnings` and `.coderabbit.yaml`:** Stores review rules and team conventions inside `AGENTS.md`, `CLAUDE.md`, repository YAML files, and the hosted `Learnings` store.
* **`Issue Planner`:** Ingests tickets from Jira, Linear, GitHub Issues, or GitLab, queries `CodeGraph`, and emits phased implementation plans.
* **CI auto-fix loops:** Monitors failing CI steps after review comments post and proposes follow-up patches automatically.
* **Local pre-push CLI modes:** Ships `coderabbit review --uncommitted`, `--committed`, and `--agent` to feed structured fixes to local coding agents.
* **Bi-directional MCP hub (`mcp.coderabbit.ai`):** Exposes `150+` OAuth/PKCE operations and connects outbound to Jira, Linear, Confluence, and Datadog.
* **`CodeGraph` structural tools:** Provides five impact-query tools named `explore`, `node`, `search`, `callers`, and `impact`.
* **Declarative review filters:** Uses `.coderabbit.yaml` settings such as `reviews.auto_review`, `drafts`, `incremental_reviews`, and `path_filters`.
* **`CodeRabbit Secure` posture:** Adds blast-radius mapping on the Advanced tier while competing with local zero-token `VerifyLane 0` checks.

```mermaid
flowchart LR
    Diff["Git Diff or Local Tree"] --> Static["ast-grep, Linters, SAST"]
    Static --> Graph["CodeGraph MCP Tools"]
    Mcp["External MCP (Jira, Linear, Confluence, Datadog)"] --> Agent["LLM Review Agent"]
    Learn["Learnings (AGENTS.md, CLAUDE.md)"] --> Agent
    Graph --> Agent
    Agent --> Out["PR Comments, CLI --agent, CI Auto-Fix"]
```

---

## Release Notes and Feature Evolution

* **Multi-surface review expansion:** Added local CLI modes (`--uncommitted`, `--committed`, `--agent`), IDE extensions (VS Code, Cursor, Windsurf, JetBrains beta), `Issue Planner`, and `CodeRabbit Secure`.
* **Bi-directional MCP hub (`mcp.coderabbit.ai`):** Exposed `150+` OAuth/PKCE operations plus five `CodeGraph` tools (`explore`, `node`, `search`, `callers`, `impact`) while connecting as an MCP client to Jira, Linear, Confluence, and Datadog.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Tool | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Auto-review block** | `.coderabbit.yaml` `reviews.auto_review` | `enabled`, `drafts`, `incremental_reviews` flags | `srx-verify` trigger policy |
| **Path filtering** | `.coderabbit.yaml` `path_filters` | Globs such as `!**/dist/**`, `!**/*.lock`, `!**/generated/**` | `srx-verify` ignore rules |
| **Rules & memory** | `AGENTS.md`, `CLAUDE.md`, `Learnings` | Repo conventions and team feedback memory | Canonical `.agents/` + `TrustRank` |
| **Local CLI flags** | `coderabbit review --uncommitted \| --committed \| --agent` | Pre-push local review emitting agent-ready fixes | Local `VerifyLane 0` (`<200 ms`) |
| **`CodeGraph` MCP** | `explore`, `node`, `search`, `callers`, `impact` | Structural blast-radius queries over OAuth/PKCE | Offline `srx-index` `scip_edges` |

---

## Developer Workflow Analysis

1. **Noise filtering:** Team configures `.coderabbit.yaml` with `path_filters` and `reviews.auto_review` (`drafts: false`, `incremental_reviews: true`).
2. **Pre-push local review:** Developer runs `coderabbit review --uncommitted --agent` locally and feeds findings into their coding agent before `git push`.
3. **Hybrid PR review:** On push, sandboxed `ast-grep`, linters, and SAST run alongside `CodeGraph` queries and LLM reasoning.
4. **CI auto-fix loop:** Failed CI steps trigger automated follow-up patches until checks pass.

---

## Empirical Metrics and Benchmarks

* **Benchmark standing:** Ranks consistently among top-3 to top-5 AI PR review tools in public evaluations such as Martian's Code Review Bench alongside Greptile, Cubic, and Kody AI.
* **Local static latency vs. `srx-verify`:** Cloud round-trip latency versus Sharbh's `<200 ms` local zero-token `VerifyLane 0` remains `Unmeasured` inside standardized harnesses.
* **False-positive rate under strict policies:** Exact precision/recall deltas when `CodeRabbit Secure` and all external linters activate remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Cloud source-code egress:** Private diffs and graph metadata transmit to CodeRabbit cloud and third-party LLM providers unless teams purchase enterprise self-hosting.
* **Alert noise and developer fatigue:** Strict SAST policies (`CodeRabbit Secure`) and uncalibrated linter stacks generate high volumes of low-severity comments on small PRs.
* **Hourly caps and rolling quotas:** Rapid local `--uncommitted` runs and batch CI pipelines hit tier rate limits that stall iteration.
* **Wide MCP credential surface:** Exposing 150+ remote MCP tools alongside outbound SaaS connectors enlarges token scope and indirect prompt-injection risk.
* **Configuration overhead:** Tuning `.coderabbit.yaml` ignore lists and path filters is required to stop noisy comments on trivial or generated files.

---

## Architectural Trade-offs and Limitations

* **Closed-source review engine:** Backends, prompt templates, and CLI binaries remain proprietary and unauditable.
* **Linter-config sensitivity:** Review accuracy falls on repos lacking local linter configs or on very large diffs hitting cloud context ceilings.
* **Transient comment provenance:** Findings stay tied to forge PR threads or CLI stdout rather than immutable worktree `ChangeId` attestations or merge-queue gates.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Combines `ast-grep`, native linters, and LLM reasoning across CLI (`--agent`), VS Code/Cursor/Windsurf/JetBrains, Web, `Issue Planner`, `Learnings`, and `mcp.coderabbit.ai`. |
| **Weaknesses** | Proprietary closed-source engine, default cloud source-code egress, rolling hourly quotas, noisy strict policies (`CodeRabbit Secure`), and `150+` MCP tool schemas. |
| **Opportunities** | Replace cloud round-trips with local pure-Rust `srx-verify` (`VerifyLane 0` `<200 ms`), offline `srx-index` `scip_edges`, and `ChangeId` evidence provenance. |
| **Threats** | High false-positive noise causes review fatigue; wide outbound MCP credentials expand indirect prompt-injection risk; strong rival PR reviewers compete in public benches. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`CodeRabbit`** | Proprietary (Free `$0`, Essentials/Pro `~$24-28`/dev/mo annual, Team `~$48`/dev/mo, Advanced `~$72`/dev/mo, Enterprise custom; some tiers use "Carrots") | Managed multi-surface PR review with Jira/Linear/Confluence/Datadog context. | Cloud egress by default, hourly caps, and closed backends. |
| **`Sharbh srx-verify`** | `MIT` (`$0` core software) | Local `<200 ms` zero-token `VerifyLane 0`, offline `srx-index`, and immutable `ChangeId` gates. | Requires local workspace configuration for optional external SaaS links. |
| **Greptile / Cubic / Kody AI** | Proprietary (`Undisclosed` exact parity in dossier) | Alternative top-5 AI PR review bots cited in Martian's Code Review Bench. | Share similar cloud-review egress trade-offs vs. offline Rust checks. |

* **Total cost note:** Public per-seat pricing applies only to PR-authoring developers as listed above; enterprise self-hosting pricing remains `Undisclosed`. Exact precision/recall and latency deltas vs. `srx-verify` remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **PR Author in Active Team:** Runs `coderabbit review --uncommitted --agent` locally to catch defects before CI round-trips.
* **Tech Lead / Reviewer:** Uses `Issue Planner`, `Learnings`, and `.coderabbit.yaml` `path_filters` to reduce manual review repetition.
* **Security-Conscious Team:** Evaluates `CodeRabbit Secure` blast-radius analysis or replaces cloud egress with local `srx-verify` gates.
* **Switching costs:** Low for `.coderabbit.yaml`, `AGENTS.md`, and `CLAUDE.md` rule ideas; moderate for hosted `Learnings` history and `mcp.coderabbit.ai` OAuth connections.

---

## STRIDE Threat Model

| Threat | Mechanism in `CodeRabbit` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged OAuth/PKCE token or webhook targets `mcp.coderabbit.ai` integrations. | Eliminate mandatory remote review hubs; enforce local signed `ChangeId` provenance. |
| **Tampering** | Indirect prompt injection in PR text, Jira tickets, or Confluence pages steers auto-fix patches. | Treat external ticket/comment payloads as untrusted data and isolate auto-fix proposals behind `srx-verify`. |
| **Repudiation** | Ephemeral PR thread comments lack immutable patch hashes or reproducible gate records. | Bind every `srx-verify` finding to immutable `ChangeId`, patch hash, and `Bucket D`/`Bucket N` evidence. |
| **Information Disclosure** | Private diffs, repo history, and graph metadata transmit to cloud LLM providers by default. | Keep `VerifyLane 0` and `srx-index` 100% local and offline by default. |
| **Denial of Service** | Rolling hourly caps and batch CI quotas stall local `--uncommitted` and PR pipelines. | Run local `ast-grep-core` and workspace linters with zero quotas or network dependencies. |
| **Elevation of Privilege** | `150+` exposed MCP tools plus outbound SaaS connectors widen token blast radius. | Inject concise `SKILL.md` lookup stubs instead of large remote MCP tool manifests. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Review fatigue from noisy `CodeRabbit Secure` alerts** | Medium | High | High dismissed-comment ratio | Calibrate `path_filters` and promote only verified defects into local `ast-grep-core` rules. |
| **Pre-push stall on hourly SaaS quota** | Medium | Medium | HTTP rate-limit response on CLI | Fall back immediately to zero-token local `VerifyLane 0` checks. |
| **Reduced accuracy on large diffs or unconfigured repos** | Medium | Medium | Missing linter config warning | Run offline `srx-index` `scip_edges` and baseline workspace linters locally. |
| **Unintended source-code cloud upload** | High | Medium | Egress policy audit | Keep cloud `coderabbit` CLI strictly optional; never enable cloud review by default. |
| **Overloaded agent context from `150+` MCP schemas** | Medium | High | Prompt-token budget check | Replace broad remote tool lists with compact `SKILL.md` commands. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering managers, tech leads, and PR-heavy software teams seeking automated `GitHub`/`GitLab` PR reviews, `Issue Planner` specs, and IDE pre-push checks. |
| **Positioning & Messaging** | Markets hybrid deterministic (`ast-grep`, linters, `SAST`) plus LLM PR review ranked top-3 to top-5 on Martian's Code Review Bench. |
| **Distribution & Acquisition Channels** | Acquires via `GitHub`/`GitLab` marketplace PR bots, `VS Code`/`Cursor`/`Windsurf`/`JetBrains` extensions, `coderabbit` CLI (`--agent`), and `mcp.coderabbit.ai`. |
| **Pricing, Packaging & Monetization** | Freemium proprietary SaaS charging per PR-authoring developer: Free (`$0`), Essentials/Pro (`~$24-28`/dev/mo annual), Team (`~$48`/dev/mo), Advanced (`~$72`/dev/mo), Enterprise custom (`Undisclosed` self-host). |
| **Sales Motion & Adoption Loop** | Product-led install on one repo spreads across teams via PR comment visibility, local `--uncommitted` CLI hooks, and `Learnings` memory. |
| **Ecosystem, Partnerships & Moats** | Connects bi-directional `mcp.coderabbit.ai` (`150+` ops) to Jira, Linear, Confluence, and Datadog alongside five `CodeGraph` tools. |
| **Retention, Expansion & Risks** | Expands into `CodeRabbit Secure` Advanced seats, yet suffers alert noise fatigue, rolling hourly quota stalls, and mandatory cloud source egress. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams hit by `~$24-72`/dev/mo per-author SaaS bills, rolling hourly CLI caps, noisy `CodeRabbit Secure` alerts, or private-code egress bans.
* **Migration & proof-of-value:** Convert `.coderabbit.yaml` ignore patterns and `AGENTS.md` rules into `<200 ms` local `VerifyLane 0` checks (`srx-verify`, `FF-VRF-001`, `ADR-0004`) plus offline `srx-index` `scip_edges` (`ADR-0002`) with `ChangeId` evidence.
* **Counter-messaging:** Stop paying monthly seat tolls to upload private diffs to a closed review cloud when `MIT` pure-Rust `srx-verify` catches defects locally offline before `git push`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines deterministic `ast-grep` rules and native linters with LLM reasoning over a cross-file code graph.
* Pre-push `--agent` mode catches defects early and emits structured tasks for coding agents.
* Connects tickets, architectural rules, and repeat defect memory inside one review workflow.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust review (`srx-verify`):** `VerifyLane 0` runs `ast-grep-core` and workspace linters in `<200 ms` locally with zero tokens and zero cloud egress (`ADR-0001`, `ADR-0004`, `FF-VRF-001`).
* **Offline `CodeGraph` (`srx-index`):** Local `tree-sitter` skeletons and 1–2 hop `scip_edges` queries replace hosted `explore`, `node`, `search`, `callers`, and `impact` tools (`ADR-0002`).
* **Compact `SKILL.md` stub:** Injects concise lookup commands instead of 150+ remote MCP schemas into agent context windows (`ADR-0005`).
* **Defect-to-rule promotion with `ChangeId` provenance:** Promotes verified findings into local `ast-grep-core` rules bound to immutable `ChangeId`, patch hash, and `Bucket D` / `Bucket N` evidence tiers inside Refinery (`ADR-0003`, `ADR-0007`).
* **Optional external interop:** Teams with active CodeRabbit seats may invoke the user-installed `coderabbit` CLI externally without linking it into Sharbh core (`ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload private source code or git history to a proprietary review cloud by default.
* Never gate pre-push reviews on rolling SaaS quotas, hourly caps, or network availability.
* Never inject 150+ remote MCP schemas into agent context windows by default.
* Never copy closed CodeRabbit backends, prompts, or binaries; Sharbh core stays strictly clean-room under `MIT`.

---

## Primary Sources

* [CodeRabbit Official Site](https://www.coderabbit.ai)
* [CodeRabbit Pricing Page](https://www.coderabbit.ai/pricing)
* [CodeRabbit Documentation](https://docs.coderabbit.ai)
* [Cubic: CodeRabbit vs. AI Review Alternatives](https://www.cubic.dev/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
