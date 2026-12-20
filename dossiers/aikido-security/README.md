# Aikido Security

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Aikido Security](https://www.aikido.dev)
* **Access & License:** **Proprietary** commercial SaaS + CLI + IDE + MCP (**SafeChain** companion tool uses `AGPL-3.0-or-later` / commercial dual license)
* **Language / Stack:** Closed cloud platform, Node/TypeScript MCP and IDE plugins, CLI scanner, package-manager wrapper
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Aikido Security** (`aikido.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `aikido.dev` (AppSec SaaS + MCP + `SafeChain` `AGPL-3.0-or-later`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Aikido Security consolidates developer-side application security checks into one commercial SaaS dashboard. It combines multiple open and proprietary analyzers to reduce tool sprawl across repositories and cloud accounts.

* **Consolidated scanner suite:** Bundles SAST, SCA, secret detection, IaC checks, container scans, DAST, and cloud posture views in one console.
* **Noise deduplication:** Groups related alerts, filters unreachable CVEs, and ranks issues by exploit risk and exposure.
* **AutoFix:** Proposes pull requests and inline patches for vulnerable packages and source code flaws.
* **SafeChain:** Wraps package managers such as `npm`, `yarn`, `pnpm`, `pip`, and `poetry` to block known malware before install.
* **Aikido MCP Server:** Exposes code and secret checks to AI code assistants so agents inspect edits before commit.
* **Mobile scan support:** Adds repository checks and pentest workflows for iOS and Android projects.

```mermaid
flowchart LR
    Edit["Local Code or Dependency Change"] --> Gate["srx-verify New-Code Gate"]
    Gate --> Secret["Shared Secret Matcher"]
    Gate --> Sast["Local SAST and IaC Checks"]
    Gate --> Sca["Local Reachability and Policy"]
    Secret --> Policy["AgentPolicyGate (Cedar Deny-Wins)"]
    Sast --> Policy
    Sca --> Policy
    Policy --> Patch["Verified Patch with ChangeId Receipt"]
```

---

## Surface Audit

| Surface | Availability | Notes |
| :--- | :--- | :--- |
| `CLI` | Yes | Official CLI runs local and CI scans. **SafeChain** wraps package-manager install commands. |
| `TUI` | No | Aikido ships no native full-screen interactive terminal interface. |
| `Desktop GUI` | No | Aikido provides no first-party native desktop application. Third-party web wrappers exist. |
| `IDE` | Yes | Plugins for VS Code, Cursor, and JetBrains show inline issues and **AutoFix** diffs. |
| `Web` | Yes | Primary SaaS console manages triage, SLAs, compliance reports, cloud links, and **AutoFix** PRs. |
| `Mobile` | Partial | No native mobile IDE app; Aikido scans iOS/Android codebases and works in mobile browsers. |
| `Tablet` | Partial | Browser dashboard works for high-level triage only. No native tablet app exists. |
| `TV` | No | Aikido provides no native TV client or wallboard application. |

---

## Empirical Metrics and Benchmarks

* **Noise reduction claims:** Vendor positions deduplication and reachability filtering to cut raw SAST/SCA alert queues (`Unmeasured` independently inside Sharbh CI).
* **Inner-loop latency vs. `srx-verify`:** Cloud dashboard sync and multi-scanner orchestration run slower than `<200 ms` local `VerifyLane 0` (`Unmeasured`).
* **Commercial pricing:** Tiered per-developer SaaS plans (`aikido.dev/pricing`).

---

## Security Posture, CVEs, and User Pain Points

* **`SafeChain` copyleft hazard:** Companion install-time firewall uses `AGPL-3.0-or-later` / commercial dual licensing — excluded from Sharbh's `MIT` Cargo graph.
* **Cloud source and secret ingestion:** Consolidated SaaS posture requires granting vendor cloud access to repositories, cloud accounts, and findings.
* **Closed proprietary core:** Core analyzers, deduplication rankings, and AutoFix prompts remain unauditable.
* **Split workstation wrappers:** Wrapping `npm`/`yarn`/`pnpm`/`pip` externally adds supply-chain hook maintenance outside OS sandboxes.

---

## Architectural Trade-offs & Limitations

* **Proprietary SaaS dependency:** Core triage state, risk scores, **AutoFix** orchestration, and team dashboards require vendor cloud access.
* **Excluded companion license:** **SafeChain** uses `AGPL-3.0-or-later` (with commercial dual terms), so Sharbh cannot embed or copy its code.
* **Per-seat subscription fees:** Small teams and solo builders pay monthly fees to replace checks that run fast on local hardware.
* **Split enforcement plane:** Cloud dashboards, IDE plugins, CLI hooks, and MCP servers risk policy drift across developer machines.
* **Alert fatigue risk:** Broad multi-scanner bundles still trigger legacy backlog noise without strict `New-Code` gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces five to eight separate AppSec tools with one developer workflow across CLI, IDE, PRs, and MCP.
* Cuts triage effort through deduplication, risk ranks, and fast **AutoFix** patch suggestions.
* Blocks known malicious packages early via **SafeChain** before install scripts run.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust local consolidation in `srx-verify`:**
  * Unifies SAST, SCA, secret checks, and IaC rules inside one offline-capable Rust worker with zero SaaS fees.
  * Runs **New-Code** gates on `ChangeId` diffs so legacy backlog findings do not stall active edits.
* **Shared secret matcher across surfaces:**
  * Uses one deterministic matcher across editor buffers, CLI scans, MCP traffic, and git hooks to stop drift.
* **Single `AgentPolicyGate` enforcement:**
  * Evaluates local edits, **AutoFix**-style patches, and package installs through one deny-wins `Cedar` policy hop.
  * Replays regression checks before Sharbh accepts any agent-written security fix.
* **Clean-room license boundary:**
  * Rebuilds package-install safety without any `AGPL-3.0-or-later` **SafeChain** code.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never charges seat-based SaaS fees for local SAST, secret, IaC, or diff checks.
* Never floods developers with full-repo backlog alerts during incremental feature work.
* Never accepts **AutoFix** code changes without local verification receipts.
* Never splits secret and policy rules across separate IDE, CLI, and MCP engines.

---

## Primary Sources

* [Aikido Security Official Site](https://www.aikido.dev)
* [Aikido SafeChain Repository (`AGPL-3.0-or-later`)](https://github.com/AikidoSec/safe-chain)
* [Aikido Pricing & Plans](https://www.aikido.dev/pricing)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
