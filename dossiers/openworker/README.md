# OpenWorker

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [andrewyng/openworker](https://github.com/andrewyng/openworker)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** core engine, **TypeScript SDK**, **Python** desktop components, **`OpenShell`** isolation, **`MCP`** connectors
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`openworker`** (`andrewyng/openworker`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `andrewyng/openworker` | SPDX `MIT` | release `v0.3.1` | stars `24,077` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Rust core backend commands support local execution and SDK child-process embedding. |
| **TUI** | None | No native SSH or headless terminal UI ships upstream. |
| **Desktop GUI** | Native | Desktop AI coworker application focused on delivering finished work items. |
| **IDE** | None | No first-party IDE plugin or embedded code editor exists. |
| **Web** | None | No standalone browser workspace ships upstream. |
| **Mobile** | None | No native iOS or Android companion app exists. |
| **Tablet** | None | No native tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Per-launch local HTTP token:** Binds a local HTTP server using ephemeral per-launch authentication tokens held strictly in memory.
* **TypeScript SDK embedding:** Drives the Rust core either as a managed child process or through direct Rust embedding.
* **Standing cron automations:** Schedules recurring coworker tasks such as morning briefs, channel watches, and weekly reports.
* **Local Ollama and BYOM routing:** Connects to `14+` LLM providers or runs fully locally through `Ollama` endpoints.

---

## Core Concepts & Technical Mechanisms

OpenWorker (`andrewyng/openworker`) is an `MIT` Rust desktop AI coworker and harness SDK (`23,999` stars). It delivers finished workflows—including security review with re-scanned fixes, cloud posture audits, and inbox triage—under a four-layer governance model.

* **Dual-core engine design:** Pairs a memory-safe `Rust` execution engine with a `TypeScript` SDK and Python desktop components.
* **Four-layer governance model:** Separates `UI/App`, `Harness & Agent Loop`, `OpenShell` isolation, and `Connectors & Models` boundaries.
* **Hard-floor human approval ladder:** Uses earned autonomy while blocking risky or sensitive operations from self-approval.
* **Full provenance audit trail:** Records approval provenance, execution reasoning, and complete conversation transcripts per tool call.
* **Security review re-scan loop:** Pairs finding discovery with automated fix application and re-scanning to verify remediation.
* **Cloud posture audits:** Inspects cloud configuration issues as structured, end-to-end coworker deliverables.
* **Extensive connector catalog:** Ships `25+` built-in connectors (GitHub, Slack, Jira, Notion, Linear) plus arbitrary `MCP` tools.
* **Bring-your-own-model (`BYOM`):** Supports `14+` LLM providers out of the box alongside local `Ollama` inference.
* **Standing cron automations:** Triggers recurring autonomous duties such as morning briefs, channel watches, and weekly summaries.
* **Same-trust re-scan limit:** Runs remediation checks inside the same workspace trust context instead of an isolated `srx-oracle` namespace.

```mermaid
flowchart LR
    UI["UI / App Layer (Desktop + Local HTTP Token)"] --> Loop["Rust Harness & Agent Loop (Audit Trail + Approval Ladder)"]
    Loop --> Shell["OpenShell Isolation (File / Shell Execution)"]
    Loop --> Ext["14+ BYOM / Ollama + 25+ Connectors + MCP"]
    Loop --> Cron["Standing Cron Automations"]
    Sharbh["Sharbh srxd (srx-verify + Isolated srx-oracle + Cedar)"] -.supersedes.-> Loop
```

---

## Release Notes and Feature Evolution

* **`v0.3.1` (verified `2026-12-20`, `23,999` stars):** Active `MIT` release providing the Rust engine, TypeScript SDK, `OpenShell` boundary, `25+` connectors, and security re-scan flows.
* **Rapid community adoption:** Reached `23,999` GitHub stars with pushes on `2026-12-19`, validating demand for local-first Rust coworkers.
* **SDK posture:** Balances a desktop coworker app with an embeddable harness SDK for third-party local applications.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Layer | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Rust core engine | Runtime | Durable execution and model loop | `srxd` + `srx-agent` core daemon |
| Local HTTP server | IPC | Per-launch token kept in memory | `SO_PEERCRED` Unix socket + `WebTransport` |
| `OpenShell` boundary | Sandbox | Isolates configured shell/file tools | `srx-sandbox` (`Seatbelt`/`Landlock`/`Tier1MicroVm`) |
| Approval ladder | Policy | Hard-floor human gates for risky ops | `Cedar` taint policies + biometric sign-off |
| `25+` connectors / `MCP` | Tools | GitHub, Slack, Jira, Notion, Linear | Lazy `MCP` + `WASI 0.3` taint-scoped workers |
| Standing automations | Schedule | Cron triggers for briefs and audits | `srxd` declarative timer/scheduler jobs |

---

## Developer Workflow Analysis

1. **Local launch:** User starts the OpenWorker desktop app (or embeds the engine through the TypeScript SDK) with an in-memory local HTTP token.
2. **Provider and connector setup:** User selects one of `14+` BYOM providers or local `Ollama` and authorizes GitHub, Slack, Jira, Notion, or `MCP` connectors.
3. **Deliverable execution:** Coworker runs security fixes, cloud audits, or inbox triage, halting at hard-floor human approvals and re-scanning fixes automatically.
4. **Sharbh upgrade:** Engineers run deterministic `srx-verify` lanes (`VerifyLane::Lane0`, `cvc5` `Lane1`, `SARIF`, `Bucket D`), keep keys inside `srx-proxy --broker`, and validate fixes inside blind `srx-oracle` namespaces across all six surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `23,999` GitHub stars on `andrewyng/openworker`, release `v0.3.1`, pushed `2026-12-19`, SPDX `MIT`.
* **Ecosystem breadth:** `14+` supported LLM providers and `25+` built-in SaaS connectors plus `MCP`.
* **Idle desktop RSS:** Exact combined memory footprint of Rust engine, desktop shell, and Python components remains `Unmeasured`.
* **Re-scan accuracy:** Verified false-negative rates for automated security fix re-scans remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong governance posture:** In-memory per-launch tokens, hard-floor human gates, and full provenance audit trails cut accidental autonomous side effects.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `andrewyng/openworker` `v0.3.1` as of `2026-12-20`.
* **Same-trust re-scan gap (pain point):** Remediation verification runs inside the same mutable workspace trust boundary rather than a blind holdout oracle.
* **Broad SaaS connector risk (pain point):** `25+` connectors expand prompt-injection and credential-exfiltration surfaces unless strictly taint-gated.
* **Desktop-only reach (pain point):** Lacks an SSH/headless `Ratatui` TUI, `wasm32` Web client, Mobile approvals, Tablet, and TV wallboard surfaces.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`23,999` stars, `v0.3.1`); permissive `MIT` license; Rust core engine; four-layer governance (`OpenShell`); hard-floor human approvals; full audit trail; `25+` connectors and `14+` BYOM providers. |
| **Weaknesses** | Desktop-only UX (no TUI/Web/Mobile/Tablet/TV); vertical coworker scope omits full IDE, Git 3.0, and CoW worktrees; same-trust re-scan context lacks blind `srx-oracle` isolation. |
| **Opportunities** | Pairing hard-floor human approval ladders and automated re-scan loops with blind `srx-oracle` checks, `cvc5` verification, and `srx-proxy --broker` secret isolation. |
| **Threats** | Prompt-injection attacks traveling through inbox or Slack connectors; standalone IDE suites absorbing coworker automation workflows. |

### Strategic Takeaways

* **SO:** Enforce hard-floor human approval gates with `Cedar` policies and full `DSSE` provenance transcripts across all tool calls.
* **WO:** Separate remediation verification into blind `srx-oracle` namespaces so fixed code never grades itself.
* **ST:** Isolate cloud and SaaS tokens strictly inside `srx-proxy --broker` with zero raw secrets inside agent environments.
* **WT:** Never bind an autonomous agent engine to a desktop-only shell without a headless SSH TUI baseline.

---

## Competitive Positioning and TCO

| Dimension | `OpenWorker` (`v0.3.1`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Primary Scope** | General desktop AI coworker | Full ADE + verified coworker fabric | Unified engineering runtime |
| **Verification Loop** | Same-trust fix + re-scan | `VerifyLane::Lane0`, `cvc5`, `SARIF`, blind `srx-oracle` | Isolated proof gates |
| **Secret Handling** | App/OpenShell boundary | `srx-proxy --broker` (zero guest keys) | Airgapped default |
| **Surfaces** | Desktop + partial CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Engineer** | Find, fix, and re-scan code/cloud flaws safely. | Re-scans run inside mutable workspace trust scope. | Low; standard `MCP` and `SARIF` tools. | Blind `srx-oracle` + `VerifyLane` proofs. |
| **Engineering Manager** | Receive automated briefs and audit approvals. | Cannot review approvals over SSH TUI or mobile. | Low; cron specs translate cleanly. | Six-surface inbox + biometric approvals. |
| **SDK Builder** | Embed a safe local agent loop inside apps. | Multi-runtime stack (Rust + TS + Python). | Low; clean `ACP v2` / `MCP` boundaries. | Pure-Rust `srxd` daemon IPC. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local process hijacks OpenWorker HTTP API. | In-memory per-launch token auth. | Replace localhost HTTP with `SO_PEERCRED` sockets. |
| **Tampering** | Compromised fix disables security scanner rules. | Automated re-scan step runs post-fix. | Run `srx-oracle` inside separate read-only namespace. |
| **Repudiation** | Unclear why a risky connector action ran. | Audit trail logs approvals and reasoning. | Cryptographically chain entries in `srx-audit.db`. |
| **Information Disclosure** | SaaS or cloud token leaks inside shell tool. | `OpenShell` isolation boundary. | Hold all tokens inside `srx-proxy --broker`. |
| **Denial of Service** | Standing cron job loops continuously on error. | Approval gates pause risky steps. | Hard `srx-llm` 5-breaker cost/rate caps. |
| **Elevation of Privilege** | Inbox text tricks coworker into self-approval. | Hard-floor human approval ladder. | Enforce `Cedar` taint rules on `UntrustedExternal`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent patches test instead of flaw** | High | Medium | False green security report | Blind `srx-oracle` diff check | Reject change; run `Bucket D` Red-to-Green gate. |
| **Connector payload injects hostile prompt** | High | High | Unwanted Slack/Jira/PR action | Taint tag alert | Hard-block privileged calls pending human sign-off. |
| **Local HTTP port collision on startup** | Low | Medium | App fails to bind IPC | Startup error | Use per-user Unix domain sockets (`srxd`). |
| **Cron automation burns API quota overnight** | Medium | Medium | Unexpected LLM billing spike | Budget breaker | Halt job automatically at configured token cap. |
| **Python component version drift** | Low | Medium | Desktop automation crashes | Health check | Pure-Rust single binary eliminates Python drift. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineers, engineering managers, and SDK builders who want a local-first AI coworker for security re-scans, cloud audits, and triage. |
| **Positioning & Messaging** | Positions as an `MIT` Rust desktop coworker and embeddable harness SDK with `OpenShell` isolation, hard-floor approvals, and audit trails. |
| **Distribution & Acquisition Channels** | Distributes `MIT` releases (`v0.3.1`, 24,077 stars) via `andrewyng/openworker`, `openworker.com`, desktop installers, and the companion `TypeScript SDK`. |
| **Pricing, Packaging & Monetization** | Free `$0` `MIT` open-source application and SDK with `14+` BYOM providers or local `Ollama`; any paid team or cloud tier stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral desktop-plus-SDK loop: install locally with an ephemeral HTTP token, link GitHub/Slack/Jira/`MCP` (`25+` connectors), and schedule cron briefs. |
| **Ecosystem, Partnerships & Moats** | Andrew Ng brand reach (`24,077` stars), `25+` built-in SaaS connectors, `MCP` extensibility, and `14+` BYOM endpoints form strong distribution momentum. |
| **Retention, Expansion & Risks** | Standing cron automations lock in daily usage, while desktop-only reach, same-trust re-scans, and Python desktop drift (`Unmeasured` RSS) cap engineering fit. |

### Sharbh Counter-GTM Playbook

* Displace OpenWorker when engineering teams outgrow desktop-only approvals, Python component drift, or same-trust security re-scans that grade inside mutable workspaces.
* Upgrade workflows onto `srxd` and `srx-agent` with `srx-verify` (`VerifyLane::Lane0`, `cvc5` `Lane1`, `SARIF`, `Bucket D`), blind `srx-oracle` checks (`ADR-0008`), and `srx-proxy --broker`.
* Counter single-surface coworker shells with six-surface parity (`srx-ui`, SSH `Ratatui` TUI, `wasm32`, Mobile, Tablet, TV via `ADR-0001`), `Cedar` taint rules, and `MIT` code.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenWorker Effective Today

* Strong adoption (`23,999` stars, `v0.3.1`) proving demand for `MIT` Rust local-first AI coworkers.
* Ships four-layer governance (`OpenShell`), hard-floor human approvals, and complete provenance audit trails.
* Closes the security loop with automated fix and re-scan workflows across `14+` BYOM providers and `25+` connectors.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Deterministic verification lanes (`srx-verify`):** Executes `VerifyLane::Lane0`, `cvc5` `Lane1`, `SARIF` checks, and `Bucket D` Red-to-Green refutation inside blind `srx-oracle` namespaces (`ADR-0008`).
* **Brokered secret safety (`srx-proxy --broker`):** Keeps API keys and cloud tokens outside agent environments under `Cedar` taint rules.
* **Unified ADE across six surfaces:** Delivers code editing, GPU terminals, `ChangeId` stacked diffs, CoW worktrees, and CRDT team boards across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-surface desktop packaging lacking an SSH/headless TUI baseline.
* Running remediation verification inside the same mutable workspace trust boundary.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenWorker.

---

## Primary Sources

* [andrewyng/openworker GitHub repository](https://github.com/andrewyng/openworker)
* [OpenWorker Releases (`v0.3.1`)](https://github.com/andrewyng/openworker/releases)
* [OpenWorker Website](https://openworker.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
