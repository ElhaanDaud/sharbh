# Wiz

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Wiz](https://www.wiz.io)
* **Access & License:** **Proprietary** commercial SaaS (Google Cloud acquired Wiz on March 11, 2026)
* **Language / Stack:** Closed cloud platform, Go CLI binary, eBPF Linux sensor, TypeScript IDE plugins, MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Wiz** (`wiz.io`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `wiz.io` (Google Cloud acquisition `2026-03-11`; CNAPP + Wiz Code + AI-SPM + MCP) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Wiz is a Cloud Native Application Protection Platform (**CNAPP**) that correlates code, cloud configuration, identity, and runtime data. Google Cloud completed the acquisition of Wiz on March 11, 2026. Wiz kept its multi-cloud brand across AWS, Azure, GCP, and OCI.

* **Agentless Security Graph:** Connects through cloud read APIs to inspect compute, IAM, network paths, and container images. Links toxic combinations into one graph without host agents.
* **Wiz Code:** Extends cloud context into repositories, pull requests, CI pipelines, and IDEs. Ties source findings to live exposure paths in production accounts.
* **AI-SPM:** Discovers shadow AI services, hosted model endpoints, model pipelines, and vector stores. Flags weak IAM access, public buckets, and sensitive data links.
* **Wiz Sensor:** Runs an eBPF Linux kernel probe on Kubernetes nodes and cloud hosts. Validates active runtime packages and streams threat alerts to Wiz Defend.
* **Wiz MCP Server:** Exposes Security Graph queries, blast-radius lookups, and remediation context to MCP clients. Lets AI code agents query cloud exposure over authenticated endpoints.
* **Wiz CLI:** Scans container images, IaC templates, directories, and secrets before deploy. Exports `SARIF 2.1.0` reports for CI gates and pull requests.

```mermaid
flowchart LR
    Cloud["Multi-Cloud APIs (AWS, Azure, GCP, OCI)"] --> Graph["Wiz Security Graph (SaaS)"]
    Sensor["Wiz Sensor (eBPF Runtime)"] --> Graph
    Code["Wiz Code and Wiz CLI"] --> Graph
    Graph --> Sarif["SARIF 2.1.0 Export"]
    Graph --> Hook["Signed IncidentAlert Webhook (W-11)"]
    Sarif --> Gate["Sharbh UntrustedExternal Boundary"]
    Hook --> Gate
    Gate --> Policy["AgentPolicyGate and Operator Review"]
```

---

## Surface Audit

| Surface | Availability | Notes |
| :--- | :--- | :--- |
| `CLI` | Yes | **Wiz CLI** (`wizcli`) scans IaC, containers, directories, and secrets, and outputs `SARIF 2.1.0` or JSON. |
| `TUI` | No | Wiz ships no interactive full-screen terminal interface. CLI prints structured text and exit codes. |
| `Desktop GUI` | No | Wiz provides no standalone native desktop client. Users open the console in a browser. |
| `IDE` | Yes | **Wiz Code** plugins exist for VS Code and JetBrains IDEs. They show inline diagnostics on file save. |
| `Web` | Yes | Primary **Security Graph** SaaS console covers CNAPP, AI-SPM, Wiz Defend, RBAC, and reports. |
| `Mobile` | Partial | No dedicated native code app; teams view web alerts and tickets on mobile browsers or chat apps. |
| `Tablet` | Partial | Browser access works for dashboard review only; Wiz ships no native tablet workspace. |
| `TV` | No | Wiz provides no native TV client or wallboard application. |

---

## Empirical Metrics and Benchmarks

* **Acquisition milestone:** Google Cloud completed the acquisition of Wiz on **March 11, 2026**, preserving the multi-cloud Wiz brand across AWS, Azure, GCP, and OCI.
* **Cloud scan latency vs. local checks:** SaaS Security Graph correlation lags local `<200 ms` `VerifyLane 0` checks (`Unmeasured` independently inside Sharbh CI).
* **Enterprise contract pricing:** Custom annual cloud-workload licensing (`Undisclosed` fixed public table).

---

## Security Posture, CVEs, and User Pain Points

* **Broad cloud read permissions:** Agentless Security Graph requires cross-account IAM read access across AWS/Azure/GCP/OCI, making tenant hardening critical.
* **MCP token exposure risk:** Authenticated Wiz MCP queries must keep API tokens sealed in host egress proxies outside child agent environments.
* **Untrusted webhook/SARIF inputs:** External findings arriving via `IncidentAlert` (`W-11`) or `SARIF 2.1.0` carry `UntrustedExternal` taint to prevent indirect prompt injection.
* **Proprietary cloud-only lock-in:** Solo developers and offline repos cannot deploy Wiz locally under `Airgap-Local` egress policies.

---

## Architectural Trade-offs & Limitations

* **Multi-cloud SaaS requirement:** Cross-account IAM graphs, snapshot scans, and threat feeds require external cloud API access and vendor infrastructure.
* **Proprietary lock-in:** Wiz keeps its Security Graph schema, correlation rules, eBPF sensor code, and Wiz Code engine closed.
* **High enterprise cost:** Commercial per-workload fees do not fit solo developers or small local-first repositories.
* **External trust risk:** Remote findings and webhook payloads come from outside the developer workstation. Blind agent execution on external alerts creates prompt-injection risk.
* **No offline local core:** Full Security Graph evaluation fails without cloud tenant credentials and network access.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Correlates source code, IaC, IAM policy, network reachability, and eBPF runtime state across AWS, Azure, GCP, and OCI.
* Reduces cloud alert volume when it links vulnerabilities to actual public exposure and privileged identities.
* Connects AI-SPM discovery with eBPF **Wiz Sensor** telemetry and standard `SARIF 2.1.0` exports.

### How Sharbh Outperforms or Uses It
* **Strict `Interop` ingestion boundary:**
  * Imports Wiz `SARIF 2.1.0` reports as optional external findings inside Sharbh review panes.
  * Accepts Wiz `IncidentAlert` (`W-11`) webhooks solely through a verified ingress boundary tagged `TrustRank::UntrustedExternal`.
  * Prevents `TrustRank::UntrustedExternal` payloads from automatic file edits, secret reads, or shell calls until an operator approves them under `AgentPolicyGate`.
* **Why Sharbh keeps CNAPP as `Interop`:**
  * Sharbh targets a `<50 MB` idle-RSS local Rust kernel (`srxd`) with offline-first operation.
  * Multi-cloud IAM scans, disk snapshot workers, and 24/7 fleet eBPF control planes belong in cloud SaaS, not inside a local ADE.
  * Optional **Wiz MCP Server** access stays behind the single-hop `AgentPolicyGate` -> `Credential Injector` -> upstream order so bearer tokens never enter proxy logs.
* **Local pre-deploy overlap stays first-party:**
  * Sharbh runs local secret checks, IaC lint rules, and SAST gates in pure Rust with zero SaaS dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles cloud snapshot infrastructure or proprietary SaaS agents inside `srxd`.
* Never trusts external webhook alerts or `SARIF 2.1.0` text fields as privileged agent instructions.
* Never sends local repository secrets or raw API tokens through MCP proxy logs.
* Never locks solo developer checks behind enterprise cloud tenant contracts.

---

## Primary Sources

* [Wiz Official Site](https://www.wiz.io)
* [Wiz Code Overview](https://www.wiz.io/platform/wiz-code)
* [SARIF 2.1.0 OASIS Specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
