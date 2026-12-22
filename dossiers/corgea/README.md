# Corgea

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Corgea](https://corgea.com)
* **Access & License:** **Proprietary** commercial SaaS platform, CLI client, and MCP server.
* **Language / Stack:** Cloud orchestration backend, Python/CLI client (`corgea-cli`), LLM triage and patch agents, and third-party SAST connectors.
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Corgea** (Platform, `corgea-cli`, AutoFix PRs, MCP Server)
<!-- srx:research:start -->
* **Verified Snapshot:** source `corgea.com` (`corgea-cli` + `corgea mcp install` + AI pentest beta) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `corgea-cli` for incremental local scans, CI jobs, and `corgea mcp install` setup. |
| **TUI** | None | No full-screen terminal UI ships; operators inspect output via CLI text or the web workbench. |
| **Desktop GUI** | None | No standalone desktop app ships outside browsers and IDE hosts. |
| **IDE** | Full | Integrates through MCP into VS Code, Cursor, Windsurf, and Claude Code rather than a standalone editor. |
| **Web** | Full | Hosts the vulnerabilities workbench, bulk triage controls, `AutoFix` PR queues, and scanner connectors. |
| **Mobile** | None | No native iOS or Android app ships; access relies on mobile web views. |
| **Tablet** | None | No tablet-specific interface ships; access relies on responsive web layouts. |
| **TV** | None | No TV dashboard or wallboard client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **MCP setup command (`corgea mcp install`):** Registers Corgea tools inside `Cursor`, `Claude Code`, `Windsurf`, and `VS Code` configs.
* **Scanner connectors:** Imports findings from `Semgrep`, `Snyk`, `Checkmarx`, and `GitHub Advanced Security` (`GHAS`).
* **AI pentest expansion:** Offers beta AI-driven penetration testing and governance workflows on `corgea.com`.

---

## Core Concepts & Technical Mechanisms

Corgea targets alert fatigue in traditional `SAST` tools through agentic triage and automated pull-request remediation.

* **Agentic false-positive triage:** `LLM` agents inspect data-flow paths, call sites, and `sanitizers` to classify `SAST` alerts as real or benign.
* **Multi-scanner ingestion:** Aggregates findings from `Semgrep`, `Snyk`, `Checkmarx`, and `GHAS` inside one web workbench.
* **Verified `AutoFix` PRs:** Generates remediation patches, runs retry checks in the cloud, and opens `PR` diffs for review.
* **Incremental CLI (`corgea-cli`):** Executes scoped scans locally and inside `CI` pipelines before branch merge.
* **MCP server integration:** `corgea mcp install` registers vulnerability query and fix tools inside external `IDE` coding agents.
* **Context-aware reachability:** Checks whether reported `sinks` are reachable across surrounding source context before alerting developers.
* **Bulk governance workbench:** Tracks `suppressions`, triage statuses, and patch history inside a vendor-hosted dashboard.
* **AI pentesting (`beta`):** Expands beyond static alert triage into active automated `pentest` workflows.
* **Cloud SaaS execution boundary:** Runs triage prompts and retry checks on proprietary remote servers rather than local `Airgap-Local` hosts.
* **External PR feedback loop:** Delivers fixes as separate remote `Git` host pull requests rather than inline `CoW` worktree edits.

```mermaid
flowchart LR
  SAST["SAST Alerts (Semgrep, Snyk, GHAS)"] --> Triage["LLM False-Positive Triage"]
  CLI["corgea-cli Local Scan"] --> Triage
  Triage --> Fix["AutoFix Patch Generator"]
  Fix --> PR["Remediation Pull Request"]
  Triage --> MCP["IDE MCP Server"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **SAST triage + `AutoFix` launch** | Paired LLM false-positive triage with automated PR remediation across `Semgrep`, `Snyk`, `Checkmarx`, and `GHAS`. | Cut manual alert triage toil behind a proprietary SaaS workflow. |
| **`corgea-cli` & MCP server** | Added incremental CLI scans and `corgea mcp install` for `Cursor`, `Claude Code`, `Windsurf`, and `VS Code`. | Brought vendor findings directly into AI coding agent sessions. |
| **AI pentest `beta` expansion** | Extended platform into automated penetration testing and governance views. | Broadened vendor scope without publishing source or offline editions. |

* **Release cadence:** Exact public changelog dates and version tags remain `Undisclosed`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Command / Format | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `corgea-cli` scan config | Local / CI | Configures scoped incremental scans and scanner imports. |
| `corgea mcp install` | IDE config | Mutates external IDE MCP config files for `Cursor`, `Claude Code`, `Windsurf`, and `VS Code`. |
| Web triage suppressions | Vendor SaaS | Stores dismissal rules and governance audits inside hosted dashboard. |
| **Full config schema** | SaaS / CLI | Exact config keys and self-hosted air-gap flags remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Connect scanners:** Team attaches `Semgrep`, `Snyk`, `Checkmarx`, or `GHAS` alert feeds into Corgea SaaS.
2. **Triage alerts:** Cloud LLM agents evaluate data-flow reachability and mark benign alerts suppressed.
3. **Generate `AutoFix` PR:** Platform creates a remediation diff, runs retry checks, and opens a Git pull request.
4. **Query from IDE:** Developer runs `corgea mcp install` to pull alerts into `Cursor` or `Claude Code`.
5. **Govern suppressions:** Security lead reviews waivers in the hosted web workbench rather than Git-versioned receipts.

---

## Empirical Metrics and Benchmarks

* **Triage noise reduction:** Targets benign `SAST` alert suppression via LLM data-flow inspection (`Unmeasured` independently in Sharbh CI).
* **`AutoFix` PR turnaround:** Cloud triage, retries, and PR round-trips add latency relative to local worktree edits (`Unmeasured`).
* **Scanner breadth:** Integrates `Semgrep`, `Snyk`, `Checkmarx`, and `GitHub Advanced Security` (`GHAS`).
* **Commercial pricing & false-negative rate:** Exact seat pricing and verified false-negative rates remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Cloud source and finding egress:** Uploading `SAST` alerts alongside source context sends vulnerability paths to third-party servers.
* **Probabilistic dismissal risk:** Closed LLM triage can suppress genuine bugs if it misreads sanitizers or dynamic dispatch.
* **Closed proprietary CLI/MCP:** Blocks source audits, clean forks, and offline `Airgap-Local` operation.
* **External suppression state:** Triage waivers sit in a vendor web dashboard instead of immutable `ChangeId` Git attestations.
* **Unpinned MCP config mutation:** Running `corgea mcp install` modifies IDE configs unless gated by `AgentPolicyGate`.
* **CVE record:** No public CVE advisory was confirmed in this snapshot (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Reduces `SAST` alert fatigue across `Semgrep`, `Snyk`, `Checkmarx`, and `GHAS`; pairs triage with `AutoFix` PRs and IDE MCP tools. |
| **Weaknesses** | Proprietary closed SaaS; source/finding egress to cloud; probabilistic LLM dismissal risk without proof; vendor-locked suppression state. |
| **Opportunities** | Developers want unified `SARIF 2.1.0` triage and instant fix loops right inside local coding workspaces. |
| **Threats** | Local-first pure-Rust engines (`srx-verify`) enforce `Bucket D` over `Bucket N` with zero SaaS egress and CoW worktree fixes. |

### Strategic Takeaways

* Never allow probabilistic LLM triage (`Bucket N`) to suppress deterministic failures (`Bucket D`) without replayable proof or human waivers.
* Use open `SARIF 2.1.0` locally in `srx-verify` instead of vendor-locked SaaS dashboards.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Corgea** | Proprietary SaaS + `corgea-cli` + MCP | Cloud backend; no offline `Airgap-Local` mode | Commercial SaaS pricing `Undisclosed`; suppression-state lock-in |
| **Artiphishell (`MIT`)** | `MIT` Python/C/`Kubernetes` (`~55` services) | Heavy cluster footprint; PoV-gated proof | High cluster ops TCO; stale since `2025-08-27` |
| **Sharbh (`srx-verify`)** | Pure-Rust **`MIT`** local verifier | Local `SARIF 2.1.0` + CoW worktrees; full `Airgap-Local` | Zero license cost; zero SaaS lock-in; Git-versioned waivers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **AppSec engineer** | Cut false-positive `SAST` noise while catching real exploitable flaws. | Moderate lock-in on vendor suppression rules; export standard `SARIF 2.1.0` into `srx-verify`. |
| **Product developer** | Fix verified security findings without waiting on slow PR round-trips. | Low switching cost: spawn fix agents straight in local CoW worktrees. |
| **Regulated CISO / auditor** | Keep vulnerability inventories and source trees inside controlled boundaries. | High churn away from closed cloud SaaS toward local `Airgap-Local` `srx-verify` + `ChangeId` receipts. |

---

## STRIDE Threat Model

| Threat | Mechanism in Corgea | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | `corgea mcp install` registers external endpoints inside IDE configs. | Gate MCP registration and server auth behind `AgentPolicyGate` + `Cedar`. |
| **Tampering** | LLM triage can falsely dismiss true deterministic `SAST` alerts. | Enforce strict `Bucket D` over `Bucket N` inside `srx-verify`. |
| **Repudiation** | Web-dashboard waivers lack immutable Git-tracked provenance. | Store signed human waivers with `ChangeId` custody in `srx-audit.db`. |
| **Information Disclosure** | Source code and vulnerability inventories upload to Corgea SaaS. | Run `SARIF 2.1.0` scans and triage locally inside `Airgap-Local` mode. |
| **Denial of Service** | Cloud `AutoFix` queues and PR churn delay urgent merge fixes. | Execute fixes inline on local CoW worktrees before push. |
| **Elevation of Privilege** | Unchecked MCP tools mutate repo files or IDE settings outside policy. | Confine every tool call via `srx-sandbox` and default-deny `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **LLM hides real exploitable bug** | Critical | Medium | Missed-bug audit | Require `PoV` proof, formal check, or human waiver to clear `Bucket D`. |
| **Vulnerability paths leak to third-party SaaS** | High | High | Egress proxy log | Default to local `srx-verify` + `srx-llm` inside `Airgap-Local`. |
| **`corgea mcp install` alters IDE config silently** | Medium | Medium | Config diff check | Require explicit `AgentPolicyGate` approval for config writes. |
| **Stale SaaS waiver drifts from current code** | Medium | Medium | `ChangeId` mismatch | Bind every waiver directly to Git `ChangeId` and file hash. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec teams, CISOs, and product developers fight noisy `Semgrep`, `Snyk`, `Checkmarx`, and `GHAS` alert queues. Security leaders hold budget to cut manual triage hours and ship remediation diffs faster. |
| **Positioning & Messaging** | Corgea positions itself as an agentic `SAST` triage and `AutoFix` PR platform that filters false positives automatically. Messaging expands toward AI pentest beta workflows and in-IDE vulnerability queries. |
| **Distribution & Acquisition Channels** | Distribution runs through `corgea.com`, the `corgea-cli` scanner wrapper, and `corgea mcp install` hooks for `VS Code`, `Cursor`, `Windsurf`, and `Claude Code`. Existing `SAST` connectors pull enterprise pipelines directly into the platform. |
| **Pricing, Packaging & Monetization** | Ships as a closed commercial SaaS platform with an interactive web workbench, CLI client, and MCP bridge. Exact seat pricing, tier caps, and AI pentest packaging remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Security engineers attach `Semgrep`, `Snyk`, or `GHAS` feeds, review suppressed alerts in the web workbench, and open `AutoFix` pull requests. Developers extend adoption when they install Corgea MCP tools locally. |
| **Ecosystem, Partnerships & Moats** | Multi-scanner ingestion plus stored web suppression history create workflow inertia around Corgea's cloud dashboard. Tight IDE MCP hooks embed Corgea inside daily coding loops without a standalone editor. |
| **Retention, Expansion & Risks** | Retention depends on vendor-hosted triage waivers and AI pentest expansion. Risks include source code egress to third-party servers, zero `Airgap-Local` mode, and probabilistic LLM triage that hides true bugs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win regulated teams and AppSec leads who reject source uploads to third-party SaaS or silent `Bucket N` dismissals of deterministic `SAST` (`Bucket D`) failures.
* **Migration & proof-of-value motion:** Import standard `SARIF 2.1.0` reports directly into `MIT` `srx-verify` (`FF-VER-002`) across `VerifyLane 0/1/2` inside `Airgap-Local` mode (`ADR-0001`–`ADR-0008`). Require `PoV` proofs or signed `ChangeId` waivers in `srx-audit.db` and fix bugs in local CoW worktrees.
* **Counter-messaging:** Deliver faster inline remediation inside local worktrees at `$0` license cost without vendor-locked suppression dashboards, SaaS egress, or unverified `AutoFix` dismissals.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reduces manual triage time by combining raw `SAST` alerts with context-aware reachability analysis.
* Automated patch generation closes the gap between vulnerability discovery and developer merge queues.
* CLI and MCP hooks expose alerts inside AI coding-agent workflows.

### How Sharbh Outperforms or Uses It

* **Strict `Bucket D` over `Bucket N`:** Inside `srx-verify`, probabilistic LLM triage (`Bucket N`) never overrides a deterministic failure (`Bucket D`) (`ADR-0002`, `ADR-0005`, `FF-VER-002`).
* **Proof-backed dismissal & CoW fixes:** Deterministic alerts clear only via replayable exploit proof, formal check, or signed human waiver with `ChangeId` custody, spawning fixes in local CoW worktrees (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **Standard `SARIF 2.1.0` & offline triage:** Ingests and emits `SARIF 2.1.0` across `VerifyLane 0/1/2` with local `srx-llm` or egress-proxied BYO endpoints (`ADR-0001`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never let an LLM dismiss a deterministic `SAST` or compiler failure without `Bucket D` evidence or human sign-off.
* Never upload private source trees or vulnerability inventories to a proprietary SaaS by default.
* Never trap triage state or suppression audits inside a closed vendor web workbench.
* Never copy Corgea prompts, proprietary triage logic, or closed CLI binaries; Sharbh builds clean-room code under `MIT`.

---

## Primary Sources

* [Corgea Official Site](https://corgea.com)
* [Corgea Documentation & MCP Setup](https://docs.corgea.com)
* [Corgea Blog: AI AppSec Updates](https://corgea.com/blog)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
