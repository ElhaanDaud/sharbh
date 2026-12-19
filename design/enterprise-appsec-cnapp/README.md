# Enterprise AppSec & CNAPP Suites

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** commercial enterprise suites (**Checkmarx One**, **Veracode**, **Datadog Code Security**, **Palo Alto Networks Cortex Cloud**)
* **Language / Stack:** Vendor cloud SaaS platforms, multi-language engines, IDE plugins, and **MCP** bridges
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Checkmarx One / Veracode / Datadog Code Security / Palo Alto Networks Cortex Cloud**

---

## Core Concepts & Technical Mechanisms

These commercial suites unify application security testing (AST) and cloud-native application protection (CNAPP) for regulated enterprises. Organizations adopt them for central compliance reports, cross-repo risk graphs, and audit retention.

* **Compliance SAST and SCA:** **Checkmarx One** runs multi-language SAST, SCA, IaC, secrets, and API checks with ASPM correlation. **Veracode** pairs source SCA with mature bytecode and binary static analysis.
* **Runtime-to-code correlation:** **Datadog Code Security** links APM traces and live service telemetry back to vulnerable source functions. **Palo Alto Networks Cortex Cloud** joins Prisma Cloud posture, runtime alerts, and code findings in one risk graph.
* **Interchange formats:** All four suites export or ingest **`SARIF 2.1.0`** findings and emit structured webhook alerts compatible with Sharbh `IncidentAlert` (`W-11`).
* **IDE plugins and MCP bridges:** Vendors ship VS Code and JetBrains extensions for inline issue triage. Bridges such as Checkmarx MCP expose read-only result queries to AI agents over `MCP`.

```mermaid
flowchart LR
  Suite["Enterprise SaaS (Checkmarx, Veracode, Datadog, Cortex)"] -->|"SARIF 2.1.0"| Verify["srx-verify Local Triage"]
  Suite -->|"Webhook (HMAC / mTLS)"| Alert["IncidentAlert (W-11)"]
  Suite -.->|"Opt-in InternetRelay MCP"| Mcp["srx-mcp Read-Only Bridge"]
  Verify --> Trust["TrustRank::UntrustedExternal"]
  Alert --> Trust
  Mcp --> Trust
  Trust --> Draft["Gated Local Draft Branch"]
```

---

## Surface Audit

| Surface | Upstream Support Status | Notes |
| --- | --- | --- |
| `CLI` | Vendor CLIs | Proprietary scan uploaders (`cx`, Veracode CLI/Java wrapper, `datadog-ci`, `cortexcli`). Most require tenant tokens and outbound SaaS egress. |
| `TUI` | None | No full interactive terminal UI ships across these four suites. CLI commands print summaries and exit codes. |
| `Desktop GUI` | None | No standalone native desktop ADE ships. Workflows stay inside web consoles and IDEs. |
| `IDE` | Official plugins | First-party VS Code, JetBrains, Visual Studio, and Eclipse extensions display findings, severity tags, and vendor fix guidance. |
| `Web` | Primary | Cloud SaaS consoles serve executive compliance reports, ASPM graphs, RBAC, policy editors, and audit logs. |
| `Mobile` | Limited (Datadog) | Datadog ships native iOS and Android apps for incident alerts. Other suites rely on mobile web browsers or Slack/PagerDuty links. |
| `Tablet` | Web browser only | Web portals work on tablet browsers. No dedicated stylus or tablet review workflow ships. |
| `TV` | Limited (wallboards) | Datadog provides dashboard TV modes for operations centers. Other suites lack dedicated TV clients. |

---

## Architectural Trade-offs & Limitations

* **Mandatory SaaS egress:** Core scan engines run inside vendor clouds or require tenant license pings. That architecture conflicts with Sharbh `AirgapLocal` defaults and zero-upload workspaces.
* **Proprietary lock-in:** Custom query languages, score formulas, and triage states stay trapped inside vendor databases. Sharbh never copies vendor rules, prompts, or UI templates.
* **High cost and latency:** Full enterprise binary or dataflow scans take minutes per commit and need per-seat or per-repo contracts. Solo developers and local agent loops need sub-second feedback.
* **Untrusted external context:** Findings, stack traces, and ticket notes imported from SaaS APIs can contain injected text from HTTP requests or dependencies.
* **Verdict rationale:** Regulated enterprises still require vendor compliance gates. Sharbh supports read-only `Interop` via open standards and avoids SaaS lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Satisfies enterprise audit, SLA, RBAC, and regulatory compliance programs across thousands of repositories.
* Joins runtime observability and cloud exposure data to vulnerable source lines (`Datadog`, `Cortex Cloud`).
* Exposes standard `SARIF 2.1.0` reports and `MCP` read bridges for agent triage.

### How Sharbh Outperforms or Uses It

* **Local-first non-SaaS default:** Sharbh runs baseline static checks, secret matchers, and `ast-grep-core` rules locally under `AirgapLocal`. Zero source code or prompt data leaves the machine unless an operator changes `EgressTier` and approves the destination.
* **Open-standard `Interop`:** `srx-verify` ingests offline `SARIF 2.1.0` exports from Checkmarx, Veracode, Datadog, or Cortex Cloud into local diff views. Operators need no Sharbh cloud proxy.
* **`IncidentAlert` (`W-11`) correlation:** Runtime alerts arrive at `srxd` via HMAC- or mTLS-verified webhooks with strict rate limits. Sharbh links alerts to local Git spans and opens gated draft branches for review.
* **Scoped `MCP` bridges:** Opt-in `srx-mcp` connections wrap vendor `MCP` servers as read-only tools under `McpScopePolicy` (`U-05`). Every imported result carries `TrustRank::UntrustedExternal` so vendor text cannot bypass `Cedar` approval rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never requires a proprietary SaaS subscription, tenant token, or cloud upload for core Sharbh security checks.
* Never bundles proprietary vendor scanners, CLI wrappers, or rule packs inside Sharbh distributions.
* Never forwards raw code snippets or secrets from `AirgapLocal` workspaces to vendor cloud APIs.
* Never executes vendor `MCP` suggestions or webhook payloads without `TrustRank::UntrustedExternal` checks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
