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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official CLI runs local and CI scans; `SafeChain` wraps package-manager installs. |
| **TUI** | None | Ships no native full-screen interactive terminal UI. |
| **Desktop GUI** | None | No first-party native desktop app ships; third-party web wrappers exist. |
| **IDE** | Full | Plugins for `VS Code`, `Cursor`, and `JetBrains` show inline issues and `AutoFix` diffs. |
| **Web** | Full | Primary SaaS console manages triage, SLAs, compliance reports, cloud links, and `AutoFix` PRs. |
| **Mobile** | Partial | No native mobile IDE app; scans iOS/Android repos and renders in mobile browsers. |
| **Tablet** | Partial | Browser dashboard supports high-level triage only; no native tablet app ships. |
| **TV** | None | No TV client or wallboard ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`SafeChain` wrapper (`AGPL-3.0-or-later`):** Intercepts `npm`, `yarn`, `pnpm`, `pip`, and `poetry` install commands to block known malware before execution.
* **`Aikido` MCP server:** Exposes code and secret checks directly to AI coding assistants before commit.
* **Commercial pricing:** Tiered per-developer SaaS plans published at `aikido.dev/pricing`.

---

## Core Concepts & Technical Mechanisms

Aikido Security consolidates developer AppSec checks into one commercial `SaaS` dashboard to cut tool sprawl across repos and cloud accounts.

* **Consolidated scanner suite:** Bundles `SAST`, `SCA`, `secret` detection, `IaC`, container, `DAST`, and cloud posture checks.
* **Noise deduplication:** Groups related alerts, filters unreachable `CVEs`, and ranks issues by exploit exposure.
* **`AutoFix` remediation:** Proposes pull requests and inline patches for vulnerable packages and source code flaws.
* **`SafeChain` install firewall:** Wraps `npm`, `yarn`, `pnpm`, `pip`, and `poetry` to block known malware before install.
* **`Aikido` `MCP` server:** Lets AI assistants run code and secret checks before committing edits.
* **Mobile repo scanning:** Covers `iOS` and `Android` repositories plus mobile pentest workflows.
* **Multi-surface plugins:** Ships extensions across `VS Code`, `Cursor`, `JetBrains`, `CLI`, and web consoles.
* **Copyleft companion split:** `SafeChain` uses `AGPL-3.0-or-later` dual terms, excluded from `MIT` Sharbh core.
* **Legacy backlog noise:** Broad scanner bundles still require strict `New-Code` gating to avoid alert fatigue.
* **Cloud data coupling:** Core triage, risk scores, and `AutoFix` orchestration depend on proprietary vendor `SaaS`.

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

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Unified AppSec SaaS** | Combined `SAST`, `SCA`, secrets, `IaC`, containers, and `DAST` in one console. | Replaced 5–8 separate AppSec tools with one dashboard. |
| **`SafeChain` launch (`AGPL-3.0-or-later`)** | Wrapped package-manager installs to stop known malware early. | Created dual-license copyleft boundary outside `MIT`. |
| **`Aikido` MCP server** | Exposed code/secret checks directly to AI coding agents. | Shifted checks closer to edit time while staying cloud-linked. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Component | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `SafeChain` shell wrapper | Workstation | Intercepts `npm`, `yarn`, `pnpm`, `pip`, and `poetry` installs. |
| `Aikido` MCP server | IDE / agent | Registers code and secret check tools in AI assistants. |
| SaaS SLA & triage policies | Web console | Manages org-wide compliance rules and `AutoFix` PR settings. |
| **Full internal rule schema** | Closed SaaS | Proprietary ranking and analyzer weights remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Connect repos & clouds:** Org links Git repos and cloud accounts to Aikido's commercial SaaS console.
2. **Block risky installs:** `SafeChain` wraps `npm`/`pip`/`poetry` commands before install scripts execute.
3. **Inspect inline or MCP:** Developers view `SAST`/`SCA`/secret alerts inside IDE plugins or via MCP.
4. **Apply `AutoFix`:** Platform proposes remediation patches or pull requests for ranked flaws.
5. **Triage compliance queue:** Security leads track SLAs and deduplicated backlogs in the web dashboard.

---

## Empirical Metrics and Benchmarks

* **Noise reduction claims:** Vendor positions deduplication and reachability filtering to trim raw `SAST`/`SCA` queues (`Unmeasured` independently in Sharbh CI).
* **Inner-loop latency vs. `srx-verify`:** Cloud dashboard sync and multi-scanner runs lag `<200 ms` local `VerifyLane 0` (`Unmeasured`).
* **Commercial pricing:** Tiered per-developer SaaS plans (`aikido.dev/pricing`).

---

## Security Posture, CVEs, and User Pain Points

* **`SafeChain` copyleft hazard:** Companion firewall uses `AGPL-3.0-or-later` / commercial dual licensing—excluded from `MIT` Sharbh core.
* **Cloud source & secret ingestion:** Requires granting vendor cloud access to repos, cloud accounts, and findings.
* **Closed proprietary core:** Core analyzers, deduplication rankings, and `AutoFix` prompts cannot be audited.
* **Split enforcement plane:** Separate cloud, IDE, CLI, and MCP hooks risk policy drift across workstations.
* **Alert fatigue risk:** Broad scanner bundles trigger backlog noise without strict `New-Code` diff gating.
* **CVE record:** No verified single CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Consolidates 5–8 AppSec tools into one workflow; deduplication + reachability ranking; `SafeChain` install firewall; `Aikido` MCP server. |
| **Weaknesses** | Proprietary SaaS cloud dependency; `AGPL-3.0-or-later` `SafeChain`; per-seat pricing; split enforcement planes; unverified `AutoFix` edits. |
| **Opportunities** | Developers want unified local `SAST`/`SCA`/secret/`IaC` checks inside one `<200 ms` offline gate with zero extra seat fees. |
| **Threats** | Pure-Rust `srx-verify` + single `AgentPolicyGate` (`Cedar`) delivers consolidated local checks, shared secret matching, and `ChangeId` receipts. |

### Strategic Takeaways

* Consolidate `SAST`, `SCA`, secrets, and `IaC` locally inside `srx-verify` behind one deny-wins `AgentPolicyGate`.
* Never embed `AGPL-3.0-or-later` `SafeChain` code or split secret rules across separate IDE, CLI, and MCP engines.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Aikido Security** | Proprietary SaaS (`SafeChain` `AGPL-3.0-or-later`) | Cloud console + Node/TS plugins; limited offline | Per-developer SaaS fees (`aikido.dev/pricing`); cloud lock-in |
| **Socket (`socket.dev`)** | Proprietary SaaS (`socket-cli` `MIT`) | Install firewall proxy + cloud feed | Per-seat commercial cost; custom `sfw-free` terms |
| **Sharbh (`srx-verify`)** | Pure-Rust **`MIT`** local engine | Single offline Rust worker; full `Airgap-Local` | Zero license cost; zero SaaS seat fees |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Startup / solo dev** | Cover `SAST`, `SCA`, secrets, and `IaC` without juggling 8 tools. | Low switching cost: enable `srx-verify` `New-Code` gates with zero SaaS fees. |
| **AI-assisted developer** | Stop agents from committing secrets or malicious packages. | Strong pull toward single-hop `AgentPolicyGate` + shared secret matcher. |
| **Compliance / OSS lead** | Audit security gates without `AGPL-3.0` dual licenses or cloud uploads. | Hard blocker in `SafeChain`/SaaS; satisfied by pure-Rust `MIT` `srx-verify`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Aikido | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Split IDE/CLI/MCP hooks allow inconsistent policy checks. | Route all surfaces through one deny-wins `AgentPolicyGate` (`Cedar`). |
| **Tampering** | `AutoFix` patches run without mandatory local proof replay. | Replay regression checks before accepting any agent fix. |
| **Repudiation** | Cloud PR fixes lack local `ChangeId` policy receipts. | Bind verified patches to `ChangeId` receipts in `srx-audit.db`. |
| **Information Disclosure** | SaaS console ingests repo source, cloud links, and findings. | Run `SAST`/`SCA`/secret checks locally in `Airgap-Local` mode. |
| **Denial of Service** | Legacy backlog floods stall incremental PR workflows. | Gate strictly on `ChangeId` diffs (`New-Code` quality gate). |
| **Elevation of Privilege** | External install wrappers bypass kernel-level sandboxing. | Confine install hooks, `build.rs`, and proc-macros inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Policy drift across IDE, CLI, and MCP** | High | Medium | Consistency check | Share one secret matcher and `AgentPolicyGate` across all surfaces. |
| **`AGPL-3.0-or-later` code enters core** | Critical | Low | `cargo-deny` / audit | Rebuild install safety clean-room in `MIT` Rust. |
| **Unverified `AutoFix` introduces bug** | High | Medium | Regression suite | Require `srx-verify` replay pass before merge. |
| **Backlog noise triggers alert fatigue** | Medium | High | Dismissal rate | Enforce `New-Code` gating on changed `ChangeId` spans. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Startup CTOs, AppSec leads, and engineering managers who consolidate 5–8 fragmented scanners (`SAST`, `SCA`, secrets, `IaC`, `DAST`, containers) for dev teams. |
| **Positioning & Messaging** | Sells developer-friendly "no-noise" AppSec consolidation with reachability filters, `AutoFix` PRs, and `SafeChain` malware blocks before install. |
| **Distribution & Acquisition Channels** | Acquires via `aikido.dev` SaaS self-serve onboarding, `VS Code`/`Cursor`/`JetBrains` marketplaces, `Aikido` MCP server, and open-source `SafeChain` (`AikidoSec/safe-chain`). |
| **Pricing, Packaging & Monetization** | Commercial per-developer tiered SaaS plans published at `aikido.dev/pricing` (exact seat rates `Undisclosed` in dossier); `SafeChain` ships dual-licensed (`AGPL-3.0-or-later` / commercial). |
| **Sales Motion & Adoption Loop** | Product-led land-and-expand: link Git repos and cloud accounts to web triage, install IDE plugins and `SafeChain`, then upgrade for compliance SLAs and `AutoFix`. |
| **Ecosystem, Partnerships & Moats** | Tight loop across `npm`/`yarn`/`pnpm`/`pip`/`poetry` install wrappers, IDE inline fixes, mobile repo scans, and AI assistant MCP checks. |
| **Retention, Expansion & Risks** | Proprietary SaaS code/secret ingestion blocks air-gapped use, `AGPL-3.0-or-later` `SafeChain` creates compliance friction, and split IDE/CLI/MCP hooks risk drift. |

### Sharbh Counter-GTM Playbook

* Displace commercial per-seat AppSec fees and `AGPL-3.0-or-later` `SafeChain` legal blockers on teams that require air-gapped, zero-upload local verification.
* Consolidate `SAST`, `SCA`, secrets, and `IaC` into `<200 ms` `srx-verify` (`FF-VER-002` New-Code gate) behind `AgentPolicyGate` (`Cedar`) and `srx-sandbox` (`ADR-0001`–`ADR-0008`).
* Counter closed cloud triage with pure-Rust `MIT` auditability, zero seat fees, one shared secret matcher, and replay checks recorded in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces five to eight separate AppSec tools with one developer workflow across CLI, IDE, PRs, and MCP.
* Cuts triage effort through deduplication, risk ranks, and fast `AutoFix` suggestions.
* Blocks known malicious packages early via `SafeChain` before install scripts run.

### How Sharbh Outperforms or Uses It

* **Consolidated pure-Rust `srx-verify`:** Unifies `SAST`, `SCA`, secret checks, and `IaC` rules in one offline Rust worker with **New-Code** gates on `ChangeId` diffs (`ADR-0001`, `ADR-0005`, `FF-VER-002`).
* **Shared secret matcher & `AgentPolicyGate`:** Uses one deterministic matcher across editor, CLI, MCP, and Git hooks behind one deny-wins `Cedar` hop, replaying regressions on every agent fix (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Clean-room `MIT` boundary:** Rebuilds package-install safety without any `AGPL-3.0-or-later` `SafeChain` code (`ADR-0003`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never charge seat-based SaaS fees for local `SAST`, secret, `IaC`, or diff checks.
* Never flood developers with full-repo backlog alerts during incremental feature work.
* Never accept `AutoFix` code changes without local verification receipts.
* Never split secret and policy rules across separate IDE, CLI, and MCP engines.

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
