# Enterprise AppSec & CNAPP Suites

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** commercial enterprise suites (**Checkmarx One**, **Veracode**, **Datadog Code Security**, **Palo Alto Networks Cortex Cloud**)
* **Language / Stack:** Vendor cloud SaaS platforms, multi-language engines, IDE plugins, and **`MCP`** bridges
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [Checkmarx One](https://checkmarx.com) | [Veracode](https://www.veracode.com) | [Datadog Code Security](https://www.datadoghq.com/product/code-security/) | [Palo Alto Cortex Cloud](https://www.paloaltonetworks.com/cortex)
* **Source Entry:** **Checkmarx One / Veracode / Datadog Code Security / Palo Alto Networks Cortex Cloud**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `Checkmarx One / Veracode / Datadog Code Security / Cortex Cloud` | license `Proprietary` | interchange `SARIF 2.1.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Vendor CI uploaders (`cx`, Veracode CLI/Java wrapper, `datadog-ci`, `cortexcli`) emit `SARIF 2.1.0`; most require tenant tokens and outbound SaaS egress. |
| **TUI** | None | No interactive terminal UI ships across these four suites; CLI prints summaries and exit codes. |
| **Desktop GUI** | None | No standalone offline desktop ADE ships; workflows stay in web consoles and IDEs. |
| **IDE** | Full | First-party `VS Code`, `JetBrains`, `Visual Studio`, and `Eclipse` extensions display inline findings and fix guidance. |
| **Web** | Full | Primary cloud SaaS consoles serve executive compliance reports, ASPM graphs, `RBAC`, policy editors, and audit logs. |
| **Mobile** | Partial | `Datadog` ships native iOS/Android incident-alert apps; others rely on browsers or chat links. |
| **Tablet** | Partial | Browser portals only; no dedicated tablet review workspace. |
| **TV** | Partial | `Datadog` provides dashboard TV wallboards; others lack dedicated TV clients. |

### Hidden Flags, Environment Variables, and Wrappers

* **Standard `SARIF 2.1.0` interchange:** All four platforms export or ingest standardized `SARIF 2.1.0` finding bundles compatible with `srx-verify` local triage.
* **Signed webhook alerts:** Push `HMAC`/`mTLS`-authenticated runtime and SAST alerts mapping cleanly onto Sharbh `IncidentAlert` (`W-11`).
* **Read-only `MCP` queries:** Vendor `MCP` bridges (such as `Checkmarx MCP`) expose read-only finding queries behind explicit `InternetRelay` opt-in and `McpScopePolicy` (`U-05`).

---

## Core Concepts and Technical Mechanisms

These commercial suites unify application security testing (`AST`) and cloud-native application protection (`CNAPP`) for regulated enterprises seeking central compliance reporting, cross-repo risk graphs, and audit retention.

* **Compliance SAST & SCA (`Checkmarx One`):** Runs multi-language `SAST`, `SCA`, `IaC`, secrets, and API checks joined inside `ASPM` correlation graphs.
* **Bytecode & binary AST (`Veracode`):** Pairs source `SCA` with mature bytecode and binary static analysis for regulated releases.
* **Trace-to-code correlation (`Datadog Code Security`):** Links `APM` traces and live service telemetry directly back to vulnerable source functions.
* **Posture + runtime graph (`Cortex Cloud`):** Joins `Prisma Cloud` posture, runtime alerts, and code findings in one risk graph.
* **Universal `SARIF 2.1.0` interchange:** Exports standardized `OASIS` `SARIF 2.1.0` reports ingested offline by `srx-verify` local diff views.
* **Signed `IncidentAlert` (`W-11`) webhooks:** Delivers `HMAC`- or `mTLS`-verified runtime alerts into `srxd` with strict rate limits.
* **Vendor `MCP` read bridges:** Exposes read-only finding queries (such as `Checkmarx MCP`) behind opt-in `InternetRelay` and `McpScopePolicy` (`U-05`).
* **Untrusted external taint:** Tags every imported `SARIF`, webhook, and `MCP` payload `TrustRank::UntrustedExternal` so vendor text cannot bypass `Cedar`.
* **Mandatory SaaS egress:** Core scan engines run in vendor clouds or require tenant license pings, conflicting with `AirgapLocal` defaults.
* **Proprietary lock-in boundary:** Keeps custom query languages, score formulas, and triage databases strictly outside Sharbh's `Apache-2.0` core.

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

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `manual`):** Composite entry covering `Checkmarx One`, `Veracode`, `Datadog Code Security`, and `Palo Alto Networks Cortex Cloud` (`Proprietary`, `SARIF 2.1.0`).
* **`MCP` bridge emergence:** Vendors now ship read-only `MCP` query adapters alongside `IDE` plugins and CI uploaders.
* **Sharbh intake status (verified `2026-12-20`):** Read-only open-standard **`Interop`** only; zero vendor scanners or rule packs bundled in Sharbh.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cx` / `datadog-ci` / `cortexcli` | Vendor CLI | Uploads scans to tenant cloud | External CI only |
| `SARIF 2.1.0` bundle | Interchange | Offline standardized findings | Imported to `srx-verify` |
| `IncidentAlert` (`W-11`) | Webhook | `HMAC`/`mTLS` runtime alert | Rate-limited `srxd` ingress |
| `McpScopePolicy` (`U-05`) | `MCP` policy | Scopes read-only vendor bridges | Explicit `InternetRelay` opt-in |
| `EgressTier` (`AirgapLocal`) | Sharbh gate | Zero outbound cloud upload | Default local-first posture |

---

## Developer Workflow Analysis

1. **Centralized CI / runtime scan:** Regulated enterprise runs `Checkmarx`, `Veracode`, `Datadog`, or `Cortex Cloud` inside CI or production fleets.
2. **Untrusted standard ingest:** Offline `SARIF 2.1.0` exports or signed `IncidentAlert` (`W-11`) webhooks enter `srx-verify` / `srxd` tagged `TrustRank::UntrustedExternal`.
3. **Gated local remediation:** Sharbh correlates alerts to local Git spans and opens draft branches strictly behind `Cedar` approval rules.

---

## Empirical Metrics and Benchmarks

* **Commercial enterprise licensing:** Annual seat/LOC/workload contract pricing remains `Undisclosed` outside vendor quotes.
* **Scan turnaround vs `VerifyLane 0`:** Cloud SAST/CNAPP pipelines take minutes versus `<200 ms` local `ast-grep-core` and `rustsec` inner-loop checks (`Unmeasured`).
* **False-positive triage volume:** Enterprise findings frequently require tuning and runtime reachability filtering (`Datadog` / `Cortex`) to cut noise.

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory cloud source egress:** Regulated codebases must upload source archives or bytecode to vendor clouds unless deploying private enterprise appliances.
* **Untrusted external finding text:** Alert descriptions and stack snippets imported via webhooks or `MCP` carry `TrustRank::UntrustedExternal` taint to prevent indirect prompt injection.
* **High contract lock-in:** Annual enterprise renewals tie compliance history to closed SaaS risk graphs.
* **Slow local developer feedback:** Waiting on centralized CI scans blocks rapid iterative local fixes inside worktrees.
* **CVE status:** `Undisclosed` (proprietary SaaS); monitor vendor advisories and keep tenant tokens strictly outside worker sandboxes.

---

## SWOT Analysis

* **Strengths:** Satisfies enterprise audit, SLA, `RBAC`, and regulatory compliance; runtime-to-code correlation; standard `SARIF 2.1.0` & `MCP` read bridges.
* **Weaknesses:** Mandatory SaaS egress; proprietary lock-in; minute-scale scan latency; expensive annual contracts (`Undisclosed` list prices).
* **Opportunities:** Bridge enterprise compliance findings cleanly via offline `SARIF 2.1.0` and `W-11` webhooks while keeping local `srx-verify` instant.
* **Threats:** Prompt injection inside alert/stack snippets; raw source/secret upload out of `AirgapLocal` workspaces.

### Strategic Takeaways

* Keep proprietary `AppSec`/`CNAPP` suites strictly as open-standard read-only `Interop` (`SARIF 2.1.0`, `W-11`, `McpScopePolicy`).
* Run baseline secret matchers, `ast-grep-core`, and static checks locally under `AirgapLocal` with zero SaaS dependency.

---

## Competitive Positioning and TCO

| Dimension | `Enterprise AppSec/CNAPP` (`Proprietary`) | Self-Hosted OSS (`Trivy`/`ast-grep`) | Local `srx-verify` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Custom annual contracts (`Undisclosed`) | OSS (`$0` + ops) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Offline / Air-Gap** | Rare (private appliance only) | Offline DB supported | Full `AirgapLocal` default | Zero cloud upload |
| **Loop Latency** | Minutes (cloud CI) | Seconds | `<200 ms` `VerifyLane 0` | `<50 MB` `srxd` idle |
| **Compliance / SLA** | Enterprise audit portals | Manual reports | Signed `EvidenceTier` | Interop via `SARIF` |
| **Sharbh Status** | Read-only `Interop` | Optional CI lane | Built-in local default | `UntrustedExternal` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Regulated CISO** | Maintain enterprise audit reports. | Devs bypass slow SaaS portals. | High annual vendor contract. | `SARIF` + `W-11` bridge. |
| **App Developer** | Fix real bugs inside local diffs. | Minute-scale CI breaks flow. | Zero; local `srx-verify`. | `<200 ms` inner loop. |
| **Airgap Lead** | Keep source code on-prem. | SaaS uploaders violate policy. | Zero; `AirgapLocal` default. | Zero cloud dependency. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `IncidentAlert` (`W-11`) hits `srxd`. | `HMAC` / `mTLS` verification. | Drop unsigned payloads fail-closed. |
| **Tampering** | Stack trace injects prompt instructions. | `TrustRank::UntrustedExternal`. | Require `Cedar` approval for edits. |
| **Repudiation** | Disputed fix linked to vendor alert. | Audit record + Git span link. | Hash alert payload in `srx-audit.db`. |
| **Information Disclosure** | `AirgapLocal` code uploaded to SaaS. | `EgressTier` fail-closed gate. | Block uploaders without opt-in. |
| **Denial of Service** | Runtime alert flood saturates `srxd`. | Strict ingress rate limits. | Coalesce duplicate `W-11` alerts. |
| **Elevation of Privilege** | Vendor `MCP` bridge runs write actions. | `McpScopePolicy` (`U-05`). | Restrict bridges strictly read-only. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unintended `AirgapLocal` upload** | Critical | Low | IP/source sent to SaaS | `EgressTier` policy block | Require explicit opt-in & approval. |
| **Prompt injection via alert text** | Critical | Medium | Malicious local draft edit | `UntrustedExternal` tag | Quarantine suggestion; human review. |
| **Webhook flood stalls `srxd`** | Medium | Medium | Delayed local review queue | Rate-limiter metric | Drop/coalesce burst alerts. |
| **Vendor rule false-positive noise** | Low | High | Triage fatigue | Runtime reachability filter | Prioritize confirmed local repros. |
| **Contract lock-in blocks exit** | High | Medium | Lost historical triage DB | Architecture review | Export/archive `SARIF 2.1.0` locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated enterprise CISOs and security architects who manage `RBAC`, audit retention, and `ASPM` risk across `Checkmarx One`, `Veracode`, `Datadog Code Security`, and `Cortex Cloud`. |
| **Positioning & Messaging** | Sells unified `SAST`, `SCA`, bytecode analysis, runtime `APM` correlation, and cloud posture governance as mandatory compliance infrastructure. |
| **Distribution & Acquisition Channels** | Direct enterprise field sales, cloud marketplaces, compliance partners, and first-party extensions across `VS Code`, `JetBrains`, `Visual Studio`, and `Eclipse`. |
| **Pricing, Packaging & Monetization** | Custom annual enterprise contracts billed by seat, lines of code, or cloud workload (`Undisclosed` public list pricing). |
| **Sales Motion & Adoption Loop** | Top-down security deals mandate CI uploaders (`cx`, `datadog-ci`, `cortexcli`, Veracode CLI) and web SaaS consoles, followed by IDE and `MCP` bridges. |
| **Ecosystem, Partnerships & Moats** | Deep compliance audit trails, runtime-to-code telemetry (`Datadog`, `Cortex Cloud`), and `SARIF 2.1.0` plus read-only `MCP` adapters lock in enterprise workflows. |
| **Retention, Expansion & Risks** | Multi-year contracts drive high retention. However, mandatory SaaS source egress, minute-scale CI latency, and alert noise push developers past slow web portals. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support all `4` suites strictly as read-only `Interop` (`FF-SEC-007`) via offline `SARIF 2.1.0`, `HMAC`/`mTLS` `IncidentAlert` (`W-11`), and `McpScopePolicy` (`U-05`).
* **Zero-lock-in expansion path:** Keep enterprise compliance intact on day one. Shift developer inner loops to `<200 ms` local `VerifyLane 0` (`ast-grep-core`, `rustsec`, `srx-verify`) and `srx-audit.db` under `AirgapLocal` (`ADR-0001`, `ADR-0002`, `ADR-0003`).
* **Boundary messaging:** Keep proprietary scanners and rule packs outside `MIT` Sharbh (`ADR-0006`). Tag external alerts `TrustRank::UntrustedExternal` behind `Cedar` (`ADR-0004`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Satisfies enterprise audit, SLA, `RBAC`, and regulatory compliance programs across thousands of repositories.
* Joins runtime observability and cloud exposure data to vulnerable source lines (`Datadog`, `Cortex Cloud`).
* Exposes standard `SARIF 2.1.0` reports and `MCP` read bridges for agent triage.

### How Sharbh Outperforms or Uses It

* **Local-first non-SaaS default:** Runs baseline static checks, secret matchers, and `ast-grep-core` rules locally under `AirgapLocal`. Zero source code or prompt data leaves the machine unless an operator changes `EgressTier` (`ADR-0001`, `ADR-0002`, `ADR-0003`).
* **Open-standard `Interop` (`FF-SEC-007`):** `srx-verify` ingests offline `SARIF 2.1.0` exports from `Checkmarx`, `Veracode`, `Datadog`, or `Cortex Cloud` into local diff views with no Sharbh cloud proxy (`ADR-0006`).
* **`IncidentAlert` (`W-11`) & `McpScopePolicy` (`U-05`):** Accepts `HMAC`/`mTLS`-verified webhooks with strict rate limits and wraps vendor `MCP` servers read-only under `TrustRank::UntrustedExternal` so vendor text cannot bypass `Cedar` (`ADR-0004`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never requires a proprietary SaaS subscription, tenant token, or cloud upload for core Sharbh security checks.
* Never bundles proprietary vendor scanners, CLI wrappers, or rule packs inside Sharbh distributions.
* Never forwards raw code snippets or secrets from `AirgapLocal` workspaces to vendor cloud APIs.
* Never executes vendor `MCP` suggestions or webhook payloads without `TrustRank::UntrustedExternal` checks.

---

## Primary Sources

* [Checkmarx One Official Site](https://checkmarx.com)
* [Veracode Official Site](https://www.veracode.com)
* [Datadog Code Security](https://www.datadoghq.com/product/code-security/)
* [Palo Alto Networks Cortex Cloud](https://www.paloaltonetworks.com/cortex)
* [SARIF 2.1.0 OASIS Specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
