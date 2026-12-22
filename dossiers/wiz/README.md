# Wiz

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Wiz](https://www.wiz.io)
* **Access & License:** **Proprietary** commercial SaaS (Google Cloud acquired Wiz on March 11, 2026)
* **Language / Stack:** Closed cloud platform, Go CLI binary, `eBPF` Linux sensor, TypeScript IDE plugins, `MCP` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Wiz** (`wiz.io`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `wiz.io` (Google Cloud acquisition `2026-03-11`; CNAPP + Wiz Code + AI-SPM + MCP) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | **Wiz CLI** (`wizcli`) scans IaC, containers, directories, and secrets, and outputs `SARIF 2.1.0` or JSON. |
| **TUI** | None | Ships no interactive full-screen terminal interface; CLI prints structured text and exit codes. |
| **Desktop GUI** | None | Provides no standalone native desktop client; users open the console in a browser. |
| **IDE** | Full | **Wiz Code** plugins exist for VS Code and JetBrains IDEs with inline diagnostics on file save. |
| **Web** | Full | Primary **Security Graph** SaaS console covers CNAPP, AI-SPM, Wiz Defend, `RBAC`, and reports. |
| **Mobile** | Partial | No dedicated native code app; teams view web alerts and tickets on mobile browsers or chat apps. |
| **Tablet** | Partial | Browser access works for dashboard review only; no native tablet workspace. |
| **TV** | None | No native TV client or wallboard application. |

### Hidden Flags, Environment Variables, and Wrappers

* **Signed alert ingress (`W-11`):** Delivers `IncidentAlert` webhooks through Sharbh's verified ingress boundary tagged `TrustRank::UntrustedExternal`.
* **`SARIF 2.1.0` export:** `wizcli` emits standard OASIS `SARIF 2.1.0` findings consumable in CI gates and Sharbh review panes.
* **Single-hop proxy order:** Optional `Wiz MCP Server` calls pass through `AgentPolicyGate` -> `Credential Injector` -> upstream so bearer tokens never enter proxy logs.
* **Acquisition context:** Google Cloud completed the acquisition of Wiz on March 11, 2026, keeping the multi-cloud Wiz brand across `AWS`, `Azure`, `GCP`, and `OCI`.

---

## Core Concepts and Technical Mechanisms

`Wiz` (`Proprietary`, Google Cloud acquisition `2026-03-11`, verified `2026-12-20`) is a Cloud Native Application Protection Platform (`CNAPP`) correlating code, cloud configuration, identity, and runtime telemetry across `AWS`, `Azure`, `GCP`, and `OCI`.

* **Agentless Security Graph:** Connects through cloud read APIs to inspect compute, `IAM`, network paths, and container images, linking toxic combinations into one graph without host agents.
* **`Wiz Code`:** Extends cloud context into repositories, pull requests, CI pipelines, and IDEs, tying source findings to live exposure paths in production accounts.
* **`AI-SPM`:** Discovers shadow AI services, hosted model endpoints, model pipelines, and vector stores, flagging weak `IAM` access, public buckets, and sensitive data links.
* **`Wiz Sensor` (`eBPF`):** Runs an `eBPF` Linux kernel probe on Kubernetes nodes and cloud hosts to validate active runtime packages and stream threat alerts to `Wiz Defend`.
* **`Wiz MCP Server`:** Exposes Security Graph queries, blast-radius lookups, and remediation context to authenticated `MCP` clients.
* **`Wiz CLI` (`wizcli`):** Scans container images, `IaC` templates, directories, and secrets before deploy, emitting `SARIF 2.1.0` reports for CI gates.
* **Multi-cloud correlation:** Preserves cross-cloud visibility across `AWS`, `Azure`, `GCP`, and `OCI` post-acquisition.
* **Toxic-combination ranking:** Suppresses isolated low-risk noise by prioritizing reachable vulnerabilities joined to privileged identities.
* **Signed webhook egress (`W-11`):** Pushes structured `IncidentAlert` events toward external automation pipelines.
* **Cloud-only SaaS authority:** Keeps graph schema, correlation rules, sensor code, and `Wiz Code` engine strictly closed on vendor infrastructure.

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

## Release Notes and Feature Evolution

* **Google Cloud acquisition (`2026-03-11`):** Completed acquisition while maintaining the multi-cloud Wiz brand across `AWS`, `Azure`, `GCP`, and `OCI`.
* **Expanded AI & agent surfaces:** Added `AI-SPM` discovery and authenticated `Wiz MCP Server` endpoints atop `Security Graph` and `Wiz Code`.
* **Sharbh intake status (verified `2026-12-20`):** Strict external **`Interop`** ingestion boundary via `SARIF 2.1.0`, signed `IncidentAlert` (`W-11`), and proxy-gated `MCP`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `wizcli` (`SARIF 2.1.0`) | CLI scan | Scans `IaC`, containers, dirs, secrets | External finding import |
| `IncidentAlert` (`W-11`) | Webhook | Signed alert payload from SaaS | Tagged `UntrustedExternal` |
| `Wiz MCP Server` | `MCP` API | Queries Security Graph blast radius | `AgentPolicyGate` + proxy |
| `Wiz Sensor` (`eBPF`) | Host probe | Linux runtime package & threat alerts | Cloud-fleet only; never `srxd` |
| Cloud read `IAM` roles | Tenant auth | Agentless multi-cloud graph sync | External ops managed |

---

## Developer Workflow Analysis

1. **Cloud & CI scanning:** Enterprise teams deploy `Wiz` cloud connectors, `Wiz Sensor`, and `wizcli` in CI to emit `SARIF 2.1.0` reports and signed `IncidentAlert` (`W-11`) webhooks.
2. **Untrusted ingress:** Sharbh ingests `SARIF 2.1.0` and verified `W-11` alerts tagged strictly as `TrustRank::UntrustedExternal` to stop indirect prompt injection.
3. **Human-approved triage:** Operator reviews linked blast-radius findings inside Sharbh review panes before authorizing any code edit or shell command under `AgentPolicyGate`.

---

## Empirical Metrics and Benchmarks

* **Acquisition milestone:** Google Cloud completed the acquisition of Wiz on March 11, 2026, preserving the multi-cloud Wiz brand across `AWS`, `Azure`, `GCP`, and `OCI`.
* **Cloud scan latency vs local checks:** SaaS Security Graph correlation lags local `<200 ms` `VerifyLane 0` checks (`Unmeasured` independently inside Sharbh CI).
* **Enterprise contract pricing:** Custom annual cloud-workload licensing (`Undisclosed` fixed public table).

---

## Security Posture, CVEs, and User Pain Points

* **Broad cloud read permissions:** Agentless Security Graph requires cross-account `IAM` read access across `AWS`/`Azure`/`GCP`/`OCI`, making tenant hardening critical.
* **`MCP` token exposure risk:** Authenticated `Wiz MCP` queries must keep API tokens sealed in host egress proxies outside child agent environments.
* **Untrusted webhook/`SARIF` inputs:** External findings arriving via `IncidentAlert` (`W-11`) or `SARIF 2.1.0` carry `UntrustedExternal` taint to prevent indirect prompt injection.
* **Proprietary cloud-only lock-in:** Solo developers and offline repos cannot deploy `Wiz` locally under `Airgap-Local` egress policies.
* **CVE status:** `Undisclosed` (proprietary SaaS); monitor vendor advisories and keep `eBPF` sensor upgrades strictly fleet-managed.

---

## SWOT Analysis

* **Strengths:** Multi-cloud Security Graph correlation (`AWS`/`Azure`/`GCP`/`OCI`); `AI-SPM` + `eBPF` `Wiz Sensor`; standard `SARIF 2.1.0` and `MCP` interfaces; Google Cloud backing.
* **Weaknesses:** Closed proprietary SaaS; custom enterprise per-workload fees; zero offline/`Airgap-Local` mode; heavy cloud snapshot infra.
* **Opportunities:** Consume `SARIF 2.1.0`, `W-11` alerts, and proxy-gated `MCP` blast-radius queries cleanly inside Sharbh review panes.
* **Threats:** Prompt injection inside external webhook/finding text; bearer token leakage through proxy logs; lock-in to enterprise tenant contracts.

### Strategic Takeaways

* Keep multi-cloud `CNAPP` and fleet `eBPF` strictly outside `<50 MB` idle `srxd` as external `Interop`.
* Enforce `TrustRank::UntrustedExternal` on every incoming `SARIF 2.1.0` or `W-11` alert and run local secret/`IaC`/SAST checks natively in pure Rust.

---

## Competitive Positioning and TCO

| Dimension | `Wiz` (`Proprietary` CNAPP) | Self-Hosted OSS Scanners (`Trivy`/`Semgrep` CLI) | Local `srx-verify` (Pure Rust) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Custom annual SaaS (`Undisclosed`) | OSS (`$0` + ops) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Scope** | Full multi-cloud + `eBPF` + `AI-SPM` | Repo / container / `IaC` | Local secret, `IaC`, SAST | Zero SaaS needed |
| **Offline / Air-Gap** | None (cloud SaaS) | Offline DB supported | Full offline default | Local-first |
| **Latency** | Cloud correlation loop | Seconds | `<200 ms` `VerifyLane 0` | `<50 MB` `srxd` idle |
| **Sharbh Status** | `SARIF` / `W-11` / `MCP` `Interop` | Optional CI lanes | Built-in pre-deploy gate | `UntrustedExternal` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cloud SecOps VP** | Correlate code to live cloud risk. | Isolated SAST misses IAM exposure. | High annual cloud contract. | `SARIF` + `W-11` ingress. |
| **App Developer** | Fix real reachable findings fast. | Alert dumps lack operator review. | Low; view inside review pane. | `AgentPolicyGate` triage. |
| **Solo / Airgap Dev** | Check secrets & `IaC` offline. | CNAPP requires cloud tenants. | Zero; local Rust checks. | Built-in `srx-verify`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `IncidentAlert` (`W-11`) webhook. | Verified signature ingress. | Reject unsigned payloads fail-closed. |
| **Tampering** | Prompt injection hidden in `SARIF` message. | `TrustRank::UntrustedExternal`. | Require human approval for edits/cmds. |
| **Repudiation** | Disputed remediation triggered by alert. | Audit record + operator approval. | Record alert digest in `srx-audit.db`. |
| **Information Disclosure** | `Wiz MCP` bearer token logged in proxy. | `Credential Injector` hop order. | Redact headers before any log sink. |
| **Denial of Service** | Alert flood overwhelms review inbox. | Webhook dedupe & rate limits. | Cap queued `W-11` alerts per repo. |
| **Elevation of Privilege** | Broad cross-account `IAM` read leaked. | Cloud tenant least-privilege. | Audit `Wiz` connector roles regularly. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt injection in `W-11`/`SARIF`** | Critical | Medium | Unapproved edit or command | `UntrustedExternal` gate | Block auto-exec; escalate to human. |
| **`MCP` token leaked in proxy logs** | Critical | Low | Cloud Security Graph exposure | Log scrubber audit | Rotate token; keep inject-last order. |
| **Enterprise cost blocks small teams** | Low | High | No Wiz tenant available | N/A | Run pure-Rust `srx-verify` locally. |
| **SaaS outage drops `MCP` queries** | Low | Low | Stale cloud blast radius | `MCP` timeout | Proceed with local static checks. |
| **Unsigned webhook replay** | High | Low | Spoofed incident spam | Signature / nonce check | Drop unverified requests immediately. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Cloud SecOps VPs, CISOs, and platform security teams governing multi-cloud infrastructure across `AWS`, `Azure`, `GCP`, and `OCI`. |
| **Positioning & Messaging** | Positions `Wiz` (Google Cloud acquisition `2026-03-11`) as a unified `CNAPP` linking `Wiz Code`, `AI-SPM`, `Wiz Defend` (`eBPF`), and `Wiz MCP Server` in one Security Graph. |
| **Distribution & Acquisition Channels** | Sells direct enterprise SaaS paired with `wizcli` CI binaries, VS Code/JetBrains `Wiz Code` plugins, `Wiz Sensor` (`eBPF`) agents, and authenticated `MCP` endpoints. |
| **Pricing, Packaging & Monetization** | Proprietary annual cloud-workload enterprise contracts (`Undisclosed` public rate card) with zero free local or solo tier. |
| **Sales Motion & Adoption Loop** | Lands fast via agentless cross-account `IAM` read connectors that surface toxic combinations, then expands into `Wiz Code` PR gates, `AI-SPM`, and `Wiz Sensor` runtime protection. |
| **Ecosystem, Partnerships & Moats** | Anchored by multi-cloud `AWS`/`Azure`/`GCP`/`OCI` parity post-Google Cloud acquisition, `SARIF 2.1.0` outputs, and toxic-combination graph ranking. |
| **Retention, Expansion & Risks** | Risks include broad cloud read `IAM` permissions, custom enterprise price barriers for small teams, zero `Airgap-Local` mode, and `MCP` bearer token or webhook injection hazards. |

### Sharbh Counter-GTM Playbook

* Position Sharbh as a clean `Interop` consumer (`FF-SEC-005`, `ADR-0001`, `ADR-0003`) that ingests `wizcli` `SARIF 2.1.0`, signed `IncidentAlert` (`W-11`) webhooks, and proxy-gated `Wiz MCP Server` lookups.
* Let solo and air-gapped teams start locally with `<200 ms` `VerifyLane 0` secret, `IaC`, and SAST checks in pure-Rust `srx-verify` (`ADR-0004`, `ADR-0008`). Connect `Wiz` only when enterprise cloud tenants exist.
* Keep `CNAPP` snapshot infra and `eBPF` sensors outside `<50 MB` `srxd` (`ADR-0002`, `ADR-0006`). Tag all Wiz inputs `TrustRank::UntrustedExternal` and keep tokens strictly inside `AgentPolicyGate` -> `Credential Injector`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Correlates source code, `IaC`, `IAM` policy, network reachability, and `eBPF` runtime state across `AWS`, `Azure`, `GCP`, and `OCI`.
* Cuts cloud alert volume when it links vulnerabilities to actual public exposure and privileged identities.
* Connects `AI-SPM` discovery with `eBPF` `Wiz Sensor` telemetry and standard `SARIF 2.1.0` exports.

### How Sharbh Outperforms or Uses It

* **Strict `Interop` ingestion boundary (`ADR-0001`, `ADR-0003`, `FF-SEC-005`):** Imports Wiz `SARIF 2.1.0` reports as optional external findings inside Sharbh review panes and accepts `IncidentAlert` (`W-11`) webhooks solely through a verified ingress boundary tagged `TrustRank::UntrustedExternal`, blocking automatic edits, secret reads, or shell calls until approved under `AgentPolicyGate`.
* **Cloud-outside-kernel split (`ADR-0002`, `ADR-0006`):** Keeps `<50 MB` idle `srxd` offline-first; multi-cloud `IAM` scans, snapshot workers, and fleet `eBPF` stay in SaaS, with optional `Wiz MCP Server` access ordered strictly `AgentPolicyGate` -> `Credential Injector` -> upstream so bearer tokens never enter proxy logs.
* **First-party local pre-deploy gates (`ADR-0004`, `ADR-0008`):** Runs local secret checks, `IaC` lint rules, and SAST gates natively in pure-Rust `srx-verify` with zero SaaS dependency.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundles cloud snapshot infrastructure or proprietary SaaS agents inside `srxd`.
* Never trusts external webhook alerts or `SARIF 2.1.0` text fields as privileged agent instructions.
* Never sends local repository secrets or raw API tokens through `MCP` proxy logs.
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
