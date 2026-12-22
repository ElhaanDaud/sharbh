# SonarQube

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [SonarQube](https://www.sonarsource.com/products/sonarqube/)
* **Access & License:** Community Build uses **`LGPL-3.0`**; Developer, Enterprise, and Data Center editions use **`Proprietary`** commercial licenses.
* **Language / Stack:** Java server runtime, Elasticsearch index, PostgreSQL database, multi-language analyzers, CLI scanners, IDE plugins, and MCP server.
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SonarQube** (Community Build, Server, Cloud, SonarQube for IDE, MCP Server)
<!-- srx:research:start -->
* **Verified Snapshot:** source `sonarsource.com` (Community `LGPL-3.0`, Server 2026.3+ MCP, Commercial `Proprietary`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `sonar-scanner` and language wrappers for CI builds and local project scans. |
| **TUI** | None | No interactive terminal UI ships; operators read CI logs, web dashboards, or IDE panels. |
| **Desktop GUI** | None | No standalone desktop client ships outside IDE hosts and browsers. |
| **IDE** | Full | Ships SonarQube for IDE (formerly `SonarLint`) for `VS Code`, `JetBrains`, `Eclipse`, and `Visual Studio`. |
| **Web** | Full | Hosts dashboards, quality gates, `AI Code Assurance` badges, security hotspots, and admin settings. |
| **Mobile** | None | No native iOS or Android app ships; access relies on mobile browsers. |
| **Tablet** | None | No tablet workspace ships; access relies on responsive web layouts. |
| **TV** | None | No TV client ships; wallboards rely on browser kiosks. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config compatibility (`sonar-project.properties`):** Legacy repos declare project keys, `sonar.host.url`, `sonar.token`, and `sonar.exclusions` globs in this file.
* **Server `2026.3+` MCP server:** Official `SonarQube` MCP server exposes quality gates, issue lists, and snippet scans to coding agents.
* **Commercial feature gating:** Interprocedural taint analysis and `AI CodeFix` require paid Developer, Enterprise, or Data Center tiers.

---

## Core Concepts & Technical Mechanisms

SonarQube runs static analysis, security hotspot triage, and quality-gate enforcement across `CI` pipelines and developer `IDEs`.

* **`Clean as You Code` policy:** Gates pull requests on new or changed code rather than legacy debt across the repo.
* **New-code quality gates:** Sets thresholds for `bugs`, `vulnerabilities`, `duplication`, and `coverage` on changed spans.
* **`AI Code Assurance`:** Marks projects with an AI-code label and applies stricter release gates before approval.
* **`AI CodeFix`:** Sends flagged issue context on paid tiers to an external `LLM` `API` for remediation patches.
* **Interprocedural taint analysis:** Traces untrusted inputs across functions and files in paid editions to detect injection flaws.
* **`SonarQube` `MCP` server (`2026.3+`):** Exposes quality-gate status, issue lists, and snippet scans to external agents.
* **Properties config (`sonar-project.properties`):** Configures project keys, `sonar.host.url`, `sonar.token`, and `sonar.exclusions` globs.
* **Multi-component `JVM` backend:** Requires a `Java` server, `Elasticsearch` index, and `PostgreSQL` database for self-hosting.
* **Dual license split:** Community Build carries `LGPL-3.0`; commercial tiers remain `Proprietary`—both excluded from `MIT` Sharbh core.
* **Exclusion-glob blind spot:** Broad `sonar.exclusions` patterns yield silent green gates without emitting `CoverageGap` warnings.

```mermaid
flowchart LR
  Scan["CLI Scanner or IDE Plugin"] --> Server["SonarQube Server (JVM + Search)"]
  Server --> Gate["Clean as You Code Quality Gate"]
  Server --> Taint["Interprocedural Taint (Paid Tiers)"]
  Server --> AI["AI Code Assurance and AI CodeFix"]
  Server --> MCP["SonarQube MCP Server"]
  Gate --> CI["CI Pass or Block"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`Clean as You Code` & IDE plugin** | Paired `sonar-scanner` with `SonarLint` (now SonarQube for IDE). | Focused PR checks on newly edited lines. |
| **`AI Code Assurance` & `AI CodeFix`** | Added repo-level AI labels and commercial LLM patch proposals. | Responded to AI-authored code growth behind paid tiers. |
| **Server `2026.3+` MCP server** | Shipped official MCP server for agent quality-gate queries. | Exposed gate verdicts to coding agents before merge. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Property | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `sonar.host.url` | `sonar-project.properties` | Target server URL; **reject** inside untrusted repo configs to stop egress hijacks. |
| `sonar.token` | Env / properties | Auth secret; never read plaintext tokens from repo files. |
| `sonar.exclusions` | `sonar-project.properties` | File exclusion globs; surface as explicit `CoverageGap` warnings in Sharbh. |
| **Server admin schema** | Web UI / Server | Full enterprise rule and SSO settings vary by edition (`Undisclosed` fixed table). |

---

## Developer Workflow Analysis

1. **Configure scanner:** Team runs `sonar-scanner` in CI alongside `sonar-project.properties` and server credentials.
2. **Analyze changed spans:** `JVM` server indexes results into `Elasticsearch` and `PostgreSQL` and evaluates `Clean as You Code` gates.
3. **Triage hotspots:** Developers inspect bugs, hotspots, and taint paths inside the web UI or IDE plugin.
4. **Propose paid fixes:** Commercial `AI CodeFix` sends issue context to external LLM APIs for patch suggestions.
5. **Query via MCP:** Agents call the `2026.3+` MCP server to check gate status before merge approval.

---

## Empirical Metrics and Benchmarks

* **Heavy server stack footprint:** `JVM` server + `Elasticsearch` + `PostgreSQL` require gigabytes of RAM vs. `<50 MB` idle `srxd` (`Unmeasured` exact peak RSS).
* **MCP server rollout:** Native MCP support shipped starting with Server `2026.3` (`sonarsource.com`).
* **Commercial tier pricing:** Developer/Enterprise/Data Center license pricing varies by lines of code (`Undisclosed` fixed table).

---

## Security Posture, CVEs, and User Pain Points

* **`LGPL-3.0` + `Proprietary` licensing:** Community Build carries copyleft `LGPL-3.0`; paid editions are proprietary—both excluded from `MIT` Sharbh core.
* **Untrusted `sonar-project.properties` hazard:** Malicious repos can set `sonar.host.url` or abuse `sonar.token` if scanners trust repo configs blindly.
* **Silent exclusion blind spots:** Broad `sonar.exclusions` globs hide unscanned files behind green gates without `CoverageGap` attribution.
* **External LLM egress:** Commercial `AI CodeFix` transmits flagged code snippets to external model APIs.
* **Coarse repo-level AI attribution:** Labels entire repositories instead of exact AST spans or `ChangeId` commits.
* **CVE record:** No verified single CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Proven `Clean as You Code` gate model; unified CLI/CI/IDE rules; Server `2026.3+` MCP server; interprocedural taint on paid tiers. |
| **Weaknesses** | Heavy `JVM` + `Elasticsearch` + `PostgreSQL` stack; `LGPL-3.0`/proprietary split; untrusted properties risks; silent exclusion blind spots. |
| **Opportunities** | Teams want fast local new-code quality gates with granular `ai_blame_spans` and signed `SARIF 2.1.0` receipts. |
| **Threats** | Lightweight pure-Rust `srx-verify` delivers local new-code gates, `DSSE` envelopes, and explicit `CoverageGap` checks with zero JVM. |

### Strategic Takeaways

* Replicate `Clean as You Code` inside pure-Rust `MIT` `srx-verify` (`NewCodeQualityGate`) with zero JVM or Elasticsearch.
* Reject `sonar.host.url` / `sonar.token` from repo configs and emit explicit `CoverageGap` (`AssuranceRank 3`) warnings on exclusions.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **SonarQube (Community)** | `LGPL-3.0` `JVM` + `ES` + `PG` | Gigabytes of RAM (`Unmeasured` peak RSS); self-hosted offline possible | Zero license fee; heavy server ops cost; lacks taint/`AI CodeFix` |
| **SonarQube (Commercial)** | Proprietary (`LOC`-tiered) | Same heavy `JVM`/`ES`/`PG` stack or SaaS | High commercial license cost; cloud `AI CodeFix` egress |
| **Sharbh (`srx-verify`)** | Pure-Rust **`MIT`** local engine | Zero JVM/ES/PG; full `Airgap-Local` support | Zero license cost; `DSSE` + `SARIF 2.1.0` built in |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Backend / CI lead** | Block new bugs and taint issues on PRs without stalling on legacy debt. | Low switching cost: adopt `srx-verify` `NewCodeQualityGate` with `SARIF 2.1.0` output. |
| **Enterprise AppSec officer** | Keep optional existing SonarQube servers callable during migration. | Zero disruption: invoke user-installed CLI/MCP strictly as optional `Interop`. |
| **Solo / OSS maintainer** | Enforce strong static gates locally without running JVM + Elasticsearch. | High pull off heavy server stacks toward single-binary `srx-verify`. |

---

## STRIDE Threat Model

| Threat | Mechanism in SonarQube | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Malicious repo sets `sonar.host.url` to hijack scanner traffic. | Reject `sonar.host.url` and `sonar.token` from repository configs. |
| **Tampering** | Broad `sonar.exclusions` silently hide vulnerable files. | Surface every exclusion as `CoverageGap` (`AssuranceRank 3`). |
| **Repudiation** | Repo-level AI badges obscure which commit or span came from agents. | Record exact `ai_blame_spans` per `ChangeId` in `srx-vcs`. |
| **Information Disclosure** | Commercial `AI CodeFix` uploads snippets to external LLM APIs. | Default to local `srx-llm` inside `Airgap-Local` mode. |
| **Denial of Service** | Heavy `JVM`/`ES`/`PG` clusters stall local or constrained CI runners. | Run lightweight pure-Rust `srx-verify` lanes locally. |
| **Elevation of Privilege** | Plaintext tokens in repo properties leak credentials to scanners. | Seal tokens in OS keyring via `srx-sandbox` host egress proxy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Silent exclusion produces false green gate** | High | High | `CoverageGap` check | Emit explicit `AssuranceRank 3` warning on excluded paths. |
| **Repo hijacks `sonar.host.url` for token theft** | Critical | Medium | Config parser reject | Strip `sonar.host.url`/`sonar.token` during repo import. |
| **`LGPL-3.0` code enters `MIT` workspace** | Critical | Low | `cargo-deny` / audit | Never copy or link SonarQube code into Sharbh crates. |
| **Heavy server RAM blocks local dev checks** | Medium | High | RAM monitor | Run zero-JVM `srx-verify` locally on changed spans. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise engineering VPs, CI platform owners, and AppSec teams that standardize pull-request quality gates across multi-language repositories. |
| **Positioning & Messaging** | Owns the `Clean as You Code` narrative that gates new code without stalls on legacy debt, now extended with `AI Code Assurance` and `AI CodeFix`. |
| **Distribution & Acquisition Channels** | Community Build (`LGPL-3.0`), `sonar-scanner` CLI in CI, SonarQube for IDE (`VS Code`, `JetBrains`, `Eclipse`, `Visual Studio`), and Server `2026.3+` MCP server. |
| **Pricing, Packaging & Monetization** | Open-core split: free `LGPL-3.0` Community Build versus `Proprietary` Developer, Enterprise, and Data Center tiers priced by lines of code (`Undisclosed` fixed table). |
| **Sales Motion & Adoption Loop** | Free `LGPL-3.0` self-hosted server and IDE plugin adoption converts teams upward to unlock branch analysis, interprocedural taint, and `AI CodeFix`. |
| **Ecosystem, Partnerships & Moats** | Decades of enterprise CI compliance inertia, `sonar-project.properties` ubiquity, multi-language rule catalogs, and broad IDE plugin integration. |
| **Retention, Expansion & Risks** | Heavy `JVM`, `Elasticsearch`, and `PostgreSQL` ops cost (`Unmeasured` peak RSS), `LGPL-3.0` incompatibility, silent `sonar.exclusions` blind spots, and cloud `AI CodeFix` egress erode fit. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Win teams frustrated by gigabyte-scale `JVM`/`Elasticsearch`/`PostgreSQL` server upkeep, `LOC`-tiered commercial renewals, or silent `sonar.exclusions` blind spots.
* **Concrete migration and proof-of-value:** Run `srx-verify` `NewCodeQualityGate` (`FF-VRF-002`) locally with zero JVM (`<50 MB` `srxd`), and record `ai_blame_spans` per `ChangeId` in `srx-vcs`. Emit `DSSE` and `SARIF 2.1.0` receipts, flag exclusions as `CoverageGap` (`AssuranceRank 3`), and keep corporate servers as optional `Interop` (`ADR-0001`, `ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Counter-messaging:** Deliver pure-Rust `MIT` new-code gates locally in `Airgap-Local` mode without copyleft splits, server clusters, or untrusted `sonar.host.url` config risks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* `Clean as You Code` stops legacy debt on pull requests and holds new edits to strict rules.
* Unified quality gates across CLI, CI, and IDE create one shared release contract for teams.
* The MCP server exposes quality-gate state to coding agents before merge approval.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `NewCodeQualityGate`:** `srx-verify` enforces bugs, complexity, coverage, and taint rules on changed spans with zero JVM or Elasticsearch overhead (`ADR-0001`, `ADR-0005`, `FF-VRF-002`).
* **Granular `ai_blame_spans` & signed CI:** `srx-vcs` records exact AI-authored AST spans per `ChangeId`, emitting `DSSE` envelopes and `SARIF 2.1.0` reports across `VerifyLane 0/1/2` (`ADR-0002`, `ADR-0003`, `ADR-0007`).
* **Strict import & `CoverageGap` warnings:** Rejects `sonar.host.url`/`sonar.token` from repo configs and flags `sonar.exclusions` as `CoverageGap` (`AssuranceRank 3`), allowing existing corporate servers only as optional `Interop` (`ADR-0004`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a JVM server, search cluster, or external database for local quality-gate checks.
* Never incorporate `LGPL-3.0` SonarQube code or proprietary commercial analyzers into `MIT` Sharbh crates.
* Never trust `sonar.host.url` or `sonar.token` directives from untrusted repositories.
* Never let file exclusion globs produce a clean verdict without explicit `CoverageGap` attribution.

---

## Primary Sources

* [SonarQube Official Site](https://www.sonarsource.com/products/sonarqube/)
* [SonarQube Documentation & MCP Server](https://docs.sonarsource.com)
* [SonarSource/sonarqube Repository (`LGPL-3.0`)](https://github.com/SonarSource/sonarqube)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
