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

## Core Concepts & Technical Mechanisms

SonarQube performs static analysis, security hotspot triage, and quality-gate enforcement across CI pipelines and developer IDEs.

* **Clean as You Code:** This policy gates pull requests on new or changed code rather than legacy debt across the full repository.
* **New-Code Quality Gates:** Teams set pass thresholds for bugs, vulnerabilities, duplication, and test coverage on new code spans.
* **AI Code Assurance:** Projects carry an explicit AI-code label and apply stricter quality gates before release approval.
* **AI CodeFix:** Commercial tiers send flagged issue context to an external LLM API to propose remediation patches.
* **Interprocedural taint analysis:** Paid editions trace untrusted input across function and file boundaries to detect injection vulnerabilities.
* **SonarQube MCP Server:** Official MCP tooling lets coding agents inspect quality gates, read issue lists, and scan code snippets.
* **Config compatibility (`sonar-project.properties`):** Legacy repositories declare project keys, server URLs, tokens, and exclusion globs in this properties file.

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

## Surface Audit

| Surface | Status | Observed Capabilities & Notes |
| :--- | :--- | :--- |
| `CLI` | Supported | Ships `sonar-scanner` and language wrappers for CI builds and local project scans. |
| `TUI` | Unsupported | No interactive terminal UI ships; operators inspect results via CI logs, web UI, or IDE panels. |
| `Desktop GUI` | Unsupported | No standalone desktop client ships outside IDE hosts and browser interfaces. |
| `IDE` | Supported | Ships SonarQube for IDE (formerly SonarLint) for VS Code, JetBrains, Eclipse, and Visual Studio. |
| `Web` | Supported | Hosts dashboards, quality gates, AI Code Assurance badges, security hotspots, and admin settings. |
| `Mobile` | Unsupported | No native iOS or Android app ships; access relies on mobile web browsers. |
| `Tablet` | Unsupported | No tablet-specific workspace ships; access relies on responsive web dashboards. |
| `TV` | Unsupported | No dedicated TV client ships; wallboards rely on third-party browser kiosks. |

---

## Empirical Metrics and Benchmarks

* **Heavy server stack footprint:** Running JVM server + Elasticsearch + PostgreSQL requires gigabytes of RAM — far beyond Sharbh's `<50 MB` `srxd` idle daemon target (`Unmeasured` exact peak RSS).
* **MCP server rollout:** Official SonarQube MCP server shipped natively starting with Server `2026.3` releases (`sonarsource.com`).
* **Commercial tier split:** Interprocedural taint analysis and AI CodeFix require paid Developer/Enterprise/Data Center licenses.

---

## Security Posture, CVEs, and User Pain Points

* **`LGPL-3.0` + `Proprietary` licensing:** Community Build carries `LGPL-3.0` copyleft; paid editions remain proprietary — both excluded from Sharbh's `MIT` core.
* **Untrusted `sonar-project.properties` hazard:** Malicious repositories could specify attacker-controlled `sonar.host.url` or abuse tokens if scanners trust repo configs blindly.
* **Exclusion-glob blind spot:** Overbroad `sonar.exclusions` patterns silently yield green quality gates without surfacing `CoverageGap` warnings.
* **External LLM egress in AI CodeFix:** Commercial fix proposals transmit flagged code snippets to external model APIs.

---

## Architectural Trade-offs & Limitations

* **Heavy runtime footprint:** Self-hosted servers require a JVM process, search cluster, and external relational database.
* **License split:** Community Build (`LGPL-3.0`) omits key security features, while paid editions lock interprocedural taint and AI CodeFix behind proprietary terms.
* **Coarse AI attribution:** Project-level AI flags mark an entire repository instead of individual AST spans or agent commits.
* **Risky properties fields:** `sonar.host.url` and `sonar.token` risk accidental secret leakage or untrusted egress if read directly from repo files.
* **Silent exclusion blind spots:** Broad `sonar.exclusions` globs hide unscanned files from pass metrics and distort release confidence.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean as You Code stops legacy debt on pull requests and holds new edits to strict rules.
* Unified quality gates across CLI, CI, and IDE create one shared release contract for engineering teams.
* The MCP server exposes quality-gate state to coding agents before merge approval.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `NewCodeQualityGate`:** `srx-verify` enforces bugs, complexity, coverage, and taint rules on changed spans with zero JVM or Elasticsearch overhead.
* **Granular `ai_blame_spans`:** `srx-vcs` records exact AI-authored line and AST spans per `ChangeId` and replaces coarse repository-wide AI flags.
* **Signed CI promotion:** `srx-verify` emits `DSSE` envelopes and `SARIF 2.1.0` reports for auditable promotion across `VerifyLane 0`, `1`, and `2`.
* **Strict `sonar-project.properties` import:** Sharbh rejects `sonar.host.url` and `sonar.token` fields from repository configs to stop secret theft and egress hijacks.
* **Explicit `CoverageGap` warnings:** Any `sonar.exclusions` rule surfaces as a `CoverageGap` (`AssuranceRank 3`) instead of a silent green pass.
* **Optional corporate `Interop`:** Enterprises with existing SonarQube servers may call user-installed CLI or MCP endpoints as optional external checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a JVM server, search cluster, or external database for local quality-gate enforcement.
* Never incorporate `LGPL-3.0` SonarQube code or proprietary commercial analyzers into Sharbh crates (`MIT` only).
* Never trust `sonar.host.url` or `sonar.token` directives from untrusted repositories.
* Never let file exclusion globs produce a clean verification verdict without explicit `CoverageGap` attribution.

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
