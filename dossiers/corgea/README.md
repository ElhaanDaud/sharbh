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

## Core Concepts & Technical Mechanisms

Corgea targets alert fatigue in traditional SAST tools through agentic triage and automated pull-request remediation.

* **Agentic false-positive triage:** LLM agents inspect data-flow paths, call sites, and upstream sanitizers to classify third-party SAST alerts as real or benign.
* **Scanner ingestion:** Corgea imports alerts from tools such as Semgrep, Snyk, Checkmarx, and GitHub Advanced Security into one workbench.
* **Verified AutoFix PRs:** The platform generates remediation patches, runs retry checks inside its workflow, and opens pull requests for developer review.
* **Incremental CLI:** `corgea-cli` runs scoped scans locally and inside CI pipelines to flag issues before branch merge.
* **MCP server integration:** The command `corgea mcp install` registers Corgea tools inside Cursor, Claude Code, Windsurf, and VS Code.

```mermaid
flowchart LR
  SAST["SAST Alerts (Semgrep, Snyk, GHAS)"] --> Triage["LLM False-Positive Triage"]
  CLI["corgea-cli Local Scan"] --> Triage
  Triage --> Fix["AutoFix Patch Generator"]
  Fix --> PR["Remediation Pull Request"]
  Triage --> MCP["IDE MCP Server"]
```

---

## Surface Audit

| Surface | Status | Observed Capabilities & Notes |
| :--- | :--- | :--- |
| `CLI` | Supported | Ships `corgea-cli` for incremental local scans, CI jobs, and `corgea mcp install` setup. |
| `TUI` | Unsupported | No full-screen terminal UI ships; operators inspect output through CLI text or the web workbench. |
| `Desktop GUI` | Unsupported | No standalone desktop application ships outside web browsers and IDE hosts. |
| `IDE` | Supported | Integrates through MCP into VS Code, Cursor, Windsurf, and Claude Code rather than a standalone editor. |
| `Web` | Supported | Hosts the vulnerabilities workbench, bulk triage controls, AutoFix PR queues, and scanner integrations. |
| `Mobile` | Unsupported | No native iOS or Android app ships; access relies on mobile web views. |
| `Tablet` | Unsupported | No tablet-specific interface ships; access relies on responsive web layouts. |
| `TV` | Unsupported | No TV dashboard or big-screen wallboard client ships. |

---

## Empirical Metrics and Benchmarks

* **Triage noise reduction:** Focuses on filtering benign third-party SAST alerts via LLM data-flow inspection (`Unmeasured` independently inside Sharbh CI).
* **AutoFix PR turnaround:** Cloud triage + retry verification + PR round-trips take minutes versus local worktree edits (`Unmeasured`).
* **AI pentesting status:** Expanded into AI-driven penetration testing (`beta`) and governance workbenches (`corgea.com`).
* **Supported scanner connectors:** Ingests findings from `Semgrep`, `Snyk`, `Checkmarx`, and `GitHub Advanced Security` (`GHAS`).

---

## Security Posture, CVEs, and User Pain Points

* **Cloud source-code and finding egress:** Importing `Semgrep`/`Snyk`/`GHAS` alerts alongside repo source transmits sensitive vulnerability paths to Corgea cloud servers.
* **Opaque LLM triage:** False-negative risk exists when closed LLM triage suppresses genuine data-flow bugs without formal proof or PoV repro checks.
* **Closed proprietary CLI/MCP:** `corgea-cli` and hosted MCP tooling block source auditing or offline `Airgap-Local` use.
* **External PR governance:** Triage suppressions live in vendor web dashboards instead of immutable `ChangeId` Git attestations.
* **Unpinned MCP setup risk:** Running `corgea mcp install` mutates IDE configs directly unless reviewed under `AgentPolicyGate`.

---

## Architectural Trade-offs & Limitations

* **Closed-source cloud analysis:** Code context and vulnerability records upload to a proprietary SaaS backend for triage and patch generation.
* **Probabilistic dismissal risk:** An LLM triage layer can suppress a true exploit if it misreads a sanitizer or dynamic dispatch path.
* **External PR churn:** AutoFix opens separate Git host pull requests that add review round-trips outside the local worktree.
* **Vendor lock-in:** Triage rules, suppression state, and patch history sit inside Corgea's hosted workbench rather than versioned repo files.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* It reduces manual triage time because it combines raw SAST results with context-aware reachability analysis.
* Automated patch generation closes the gap between vulnerability detection and developer merge queues.
* CLI and MCP hooks expose verified alerts inside AI coding-agent workflows.

### How Sharbh Outperforms or Uses It

* **Strict `Bucket D` over `Bucket N`:** Inside `srx-verify`, probabilistic LLM triage (`Bucket N`) never overrides a deterministic failure (`Bucket D`).
* **Proof-backed dismissal:** A deterministic alert clears only after a replayable exploit check, formal proof, or explicit human waiver with `ChangeId` custody.
* **Isolated worktree fix handoff:** Verified alerts spawn a fix agent in a copy-on-write worktree instead of an external PR round-trip.
* **Standard `SARIF 2.1.0` exchange:** `srx-verify` ingests and emits `SARIF 2.1.0` locally across `VerifyLane 0`, `1`, and `2` with no SaaS lock-in.
* **Offline-capable triage:** Local models (`srx-llm`) or approved BYO endpoints run behind the Sharbh egress proxy with credential injection.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never let an LLM dismiss a deterministic SAST or compiler failure without `Bucket D` evidence or human sign-off.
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
