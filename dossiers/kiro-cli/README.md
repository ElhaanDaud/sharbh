# Kiro CLI (AWS)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Kiro CLI (AWS)](https://kiro.dev/cli/) | [Kiro Docs](https://kiro.dev/docs/)
* **Access & License:** **Proprietary** (AWS commercial product; superseded legacy open-source `aws/amazon-q-developer-cli`, whose IDE plugins reach end of support April 30, 2027)
* **Language / Stack:** Rust / Node.js CLI binary (`kiro-cli`, retaining backward-compatible `q` / `q chat` aliases), **ACP** editor bridge, and AWS-focused **MCP** integrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kiro CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** source `kiro.dev/cli` (rebrand from Amazon Q Developer CLI; Q IDE plugins EOS `2027-04-30`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `kiro-cli` binary retaining `q` and `q chat` compatibility aliases plus `q update`. |
| **TUI** | Full | Interactive terminal chat, spec review, hook triggers, and subagent streaming. |
| **Desktop GUI** | Indirect | Companion Kiro desktop IDE shares `.kiro/specs/` and steering conventions. |
| **IDE** | Full | Connects to JetBrains and `ACP`-capable editors through the `kiro-cli` `ACP` stdio bridge. |
| **Web** | None | No standalone web IDE ships. |
| **Mobile** | None | Terminal/IDE only. |
| **Tablet** | None | Terminal/IDE only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Amazon Q Developer CLI transition:** AWS transitioned `aws/amazon-q-developer-cli` to `kiro-cli` while keeping Builder ID, IAM Identity Center, and social/GitHub auth states intact.
* **Legacy EOS milestone (`2027-04-30`):** AWS scheduled end of support for legacy Amazon Q Developer IDE plugins (VS Code, JetBrains, Eclipse, Visual Studio) and older paid tiers on April 30, 2027.
* **Spec-driven conventions (`.kiro/specs/`):** Generates EARS-style specifications, steering files, event hooks, and custom subagents.
* **`ACP` + AWS `MCP` bridge:** Serves stdio `ACP` sessions to external editors (such as JetBrains) while exposing AWS documentation and resource `MCP` servers.

---

## Core Concepts and Technical Mechanisms

`kiro-cli` is AWS's proprietary terminal coding agent (rebranded from Amazon Q Developer CLI) pairing `.kiro/specs/` workflows with a stdio `ACP` bridge and AWS `MCP` tooling.

* **Spec-first coding workflow:** Turns prompts into versioned `.kiro/specs/` `EARS`-style artifacts before multi-file edits.
* **Steering files:** Applies persistent repository instructions across agent sessions inside `.kiro/` folders.
* **Event-driven hooks:** Runs automated repo hooks on file save, prompt, or build lifecycle events.
* **`ACP` stdio editor bridge:** Decouples agent execution from editors so `JetBrains` and `ACP` clients attach without bespoke plugins.
* **Custom subagent presets:** Defines scoped helper agents inside local configuration files.
* **Backward-compatible `q` aliases:** Retains `q`, `q chat`, and `q update` entrypoints for legacy `Amazon Q Developer CLI` users.
* **`AWS` identity stack:** Authenticates through `Builder ID`, `IAM Identity Center`, or social/GitHub sign-in flows.
* **`AWS` `MCP` servers:** Pre-wires cloud documentation and resource lookup over `MCP` for infrastructure teams.
* **Legacy plugin `EOS` (`2027-04-30`):** Phases out older `Amazon Q` IDE plugins in favor of `Kiro` surfaces.
* **Proprietary runtime boundary:** Blocks source auditing, crate reuse, or redistribution inside Sharbh's `Apache-2.0` core.

```mermaid
flowchart LR
    Editor["ACP Client / Sharbh (Interop)"] --> Gate["srx-sandbox + Cedar + Egress Allowlist"]
    Gate --> Cli["kiro-cli (stdio ACP, Proprietary AWS)"]
    Cli --> Specs[".kiro/specs/ + Steering + Hooks"]
    Cli --> Mcp["AWS MCP Servers"]
    Cli --> Aws["AWS Auth (Builder ID / IAM Identity Center)"]
```

---

## Release Notes and Feature Evolution

* **`Amazon Q Developer CLI` rebrand:** Replaced legacy `aws/amazon-q-developer-cli` branding with `kiro-cli` while preserving `q` aliases and auth tokens.
* **Legacy IDE plugin `EOS` (`2027-04-30`):** Announced sunset date for legacy Amazon Q Developer IDE plugins and older paid tiers.
* **Sharbh intake status (verified `2026-12-20`):** Optional BYO-subscription stdio `ACP` **`Interop`** target; `.kiro/specs/` imported natively into `Task DAG IR`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Path | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.kiro/specs/` | Repo | `EARS`-style design specs and tasks | Clean-room import to `Task DAG IR` |
| `q` / `q chat` | CLI alias | Legacy compatibility commands | External `Interop` invocation |
| `ACP` stdio mode | IPC | Connects external IDE hosts | Gated by `srx-sandbox` |
| Steering / event hooks | Repo | Persistent rules and auto-triggers | Blocked until `Cedar` approves |
| `Builder ID` / `IAM` | Auth | AWS account session credentials | Never required by `srx` core |

---

## Developer Workflow Analysis

1. **Optional BYO attach:** AWS-subscribed teams install `kiro-cli` externally and connect over stdio `ACP`.
2. **Isolate inside `srx-sandbox`:** Sharbh wraps the proprietary binary with `AgentPolicyGate` and pinned egress allowlists.
3. **Import `.kiro/specs/` offline:** Teams keep `EARS` specs portable by importing them straight into Sharbh's `Task DAG IR`.
4. **Gate untrusted hooks:** Repo event hooks and `MCP` definitions remain disabled until explicit `Cedar` approval.
5. **Run open default:** Non-AWS workflows execute inside pure-Rust `srx-agent` with zero cloud-vendor account gates.

---

## Empirical Metrics and Benchmarks

* **Adoption and token latency:** Exact `kiro-cli` active seat counts, spec-to-merge accuracy, and p95 latency stay `Undisclosed` outside AWS announcements.
* **Idle RSS vs. `srx-agent`:** Combined binary and `MCP` subprocess memory versus Sharbh's `<40 MB` pure-Rust target stays `Unmeasured`.
* **Spec conversion overhead:** Extra prompt turns spent on `.kiro/specs/` generation versus direct execution stay `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed-source AWS runtime:** Proprietary licensing blocks source audit, crate reuse, or redistribution inside Sharbh's `Apache-2.0` core.
* **Cloud vendor lock-in:** Auth, model routing, and default `MCP` tools assume AWS accounts and billing.
* **Migration churn:** Rebranding from Amazon Q Developer CLI plus April 30, 2027 plugin EOS forces enterprise re-validation.
* **Repository config trust:** Untrusted `.kiro/` hooks or `MCP` definitions execute local commands unless gated fail-closed.
* **CVEs and advisories:** Proprietary closed-source binary; no public NVD CVE identifier is verified as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Standard stdio `ACP` bridge; structured `.kiro/specs/` `EARS` workflow; `IAM Identity Center` integration; pre-wired AWS `MCP` servers. |
| **Weaknesses** | Proprietary AWS binary; cloud vendor lock-in; un-auditable source; rebrand/EOS migration churn (`2027-04-30`). |
| **Opportunities** | Import open `.kiro/specs/` into `Task DAG IR` so teams keep spec artifacts portable without AWS lock-in (`FF-AGT-003`). |
| **Threats** | Untrusted `.kiro/` hooks running arbitrary local commands and vendor pricing/EOS changes disrupting CI workflows. |

### Strategic Takeaways

* **SO:** Offer clean-room `.kiro/specs/` import into Sharbh's pure-Rust `Task DAG IR` (`FF-AGT-003`).
* **WO:** Keep primary agent execution inside open `MIT` `srx-agent` with zero AWS account requirement (`ADR-0001`, `ADR-0002`).
* **ST:** Wrap optional BYO `kiro-cli` inside `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists (`ADR-0004`, `ADR-0006`, `ADR-0007`).
* **WT:** Never auto-execute repository hooks or bundle proprietary cloud CLIs inside Sharbh releases.

---

## Competitive Positioning and TCO

| Dimension | `kiro-cli` (`Proprietary` `Interop`) | Open `ACP` CLIs (`MIT`/`Apache-2.0`) | `Sharbh srx-agent` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Commercial AWS tier (`Proprietary`) | Permissive OSS (`$0` + API) | `MIT` core (`$0`) | Open core |
| **Idle Footprint** | Rust/Node + `MCP` subprocesses | Variable runtime stack | `<40 MB` pure-Rust target | Low idle RSS |
| **Offline / Air-Gap** | Blocked (AWS cloud auth/models) | Local endpoint possible | Full `AirgapLocal` default | Local-first |
| **Spec Workflow** | `.kiro/specs/` (`EARS` style) | Ad-hoc markdown plans | Native `Task DAG IR` | Portable specs |
| **Sharbh Status** | Optional BYO `ACP` `Interop` | Separate dossiers | Built-in primary agent | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AWS Platform Eng** | Edit cloud IaC with `IAM` auth. | Rebrand churn + plugin EOS. | Low; keep BYO `ACP` bridge. | Sandboxed `kiro-cli` `Interop`. |
| **Tech Lead** | Enforce spec-first design review. | Specs locked to one cloud CLI. | Zero; import `.kiro/specs/`. | Native `Task DAG IR` import. |
| **Security Engineer** | Stop untrusted repo hooks. | Auto-run hooks risk host access. | Low; fail-closed `Cedar` rules. | Explicit approval gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Cloned repo plants fake `kiro-cli` hook. | User config separation. | Block untrusted repo hooks by default. |
| **Tampering** | Hook edits files outside assigned task. | Limited CLI prompts. | Confine binary inside `srx-sandbox`. |
| **Repudiation** | Disputed cloud-agent edit source. | Session chat logs. | Emit `VerificationEnvelope` per `ACP` turn. |
| **Information Disclosure** | Proprietary binary exfiltrates secrets. | AWS enterprise terms. | Seal keys in host proxy + allowlist. |
| **Denial of Service** | Cloud quota cap or EOS halts dev loop. | Legacy `q` transition grace. | Keep open local `srx-agent` fallback. |
| **Elevation of Privilege** | Repo `.kiro/` `MCP` runs host commands. | Manual trust prompts. | Gate `MCP` spawn with `Cedar` policy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted `.kiro/` hook executes** | Critical | Medium | Host command execution | `Cedar` trust block | Deny auto-run until user approves. |
| **Legacy `Q` plugin EOS (`2027-04-30`)** | High | High | Broken IDE integration | Version/EOS audit | Migrate to `ACP` or native `srx-agent`. |
| **AWS auth/network outage** | High | Low | Agent loop stalls | `ACP` error status | Switch to local `srx-agent` + `mistral.rs`. |
| **Proprietary egress policy violation** | High | Medium | Unapproved cloud traffic | Egress allowlist block | Fail closed under `AirgapLocal`. |
| **Spec-to-code drift** | Medium | Medium | Outdated `.kiro/specs/` | `Task DAG IR` diff | Re-sync spec status on merge. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS-centric enterprise engineering teams and cloud platform developers who use `Builder ID` or `IAM Identity Center` for spec-driven infrastructure and application coding. |
| **Positioning & Messaging** | Proprietary AWS terminal agent (`kiro-cli`, rebranded from `Amazon Q Developer CLI` with `q` aliases) that pairs `.kiro/specs/` `EARS` workflows, AWS `MCP` servers, and stdio `ACP`. |
| **Distribution & Acquisition Channels** | `kiro.dev/cli` distribution, automated `Amazon Q` migration (`2027-04-30` legacy IDE plugin EOS), AWS enterprise accounts, and `ACP` bridges for `JetBrains` and compatible editors. |
| **Pricing, Packaging & Monetization** | Proprietary AWS commercial subscription tiers (`Undisclosed` exact rates in dossier; legacy `Amazon Q` paid tiers sunset on `2027-04-30`). |
| **Sales Motion & Adoption Loop** | Enterprise cloud account expansion: retain existing `Builder ID`/`IAM` auth and `q chat` habits, standardize teams on `.kiro/specs/`, and wire AWS `MCP` servers plus event hooks. |
| **Ecosystem, Partnerships & Moats** | Deep `IAM Identity Center` governance, pre-wired AWS documentation/resource `MCP` servers, and `.kiro/specs/` steering conventions anchor AWS enterprise shops. |
| **Retention, Expansion & Risks** | `.kiro/specs/` artifacts and `IAM` billing create vendor lock-in. Risks include closed-source un-auditability, `Q`-to-`Kiro` migration churn, and untrusted repo hook execution. |

### Sharbh Counter-GTM Playbook

* Position `kiro-cli` as an optional `BYO`-subscription stdio `ACP` `Interop` target (`FF-AGT-003`). AWS teams keep `IAM Identity Center` workflows inside `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists (`ADR-0001`, `ADR-0004`, `ADR-0006`).
* Eliminate AWS lock-in through clean-room `.kiro/specs/` `EARS` import directly into Sharbh's pure-Rust `Task DAG IR` (`ADR-0002`, `ADR-0003`, `ADR-0005`). Teams transition smoothly to offline `srx-agent` + `mistral.rs` without losing spec history.
* Counter-message on open auditability and fail-closed safety (`ADR-0007`, `ADR-0008`): Sharbh ships zero closed cloud binaries, enforces `AirgapLocal` defaults, and blocks untrusted `.kiro/` hooks or `MCP` servers until `Cedar` approves.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean stdio `ACP` interoperability combined with maintained AWS `MCP` tooling for AWS-heavy engineering teams.
* Structured `.kiro/specs/` workflow promotes explicit design review before code edits.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop` only:** Calls user-installed `kiro-cli` out-of-process over stdio `ACP` behind `srx-sandbox`, `AgentPolicyGate`, and pinned host egress allowlists with zero proprietary binaries bundled (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Native open `.kiro/specs/` import:** Clean-room parses `.kiro/specs/` `EARS`-style specs directly into Sharbh's pure-Rust `Task DAG IR` so teams run spec-driven workflows offline without AWS lock-in (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Fail-closed untrusted hooks:** Blocks untrusted repo hooks and `MCP` configs from raising host permissions (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on a closed-source single-cloud-vendor CLI as Sharbh's primary agent runtime.
* Never bind local spec-driven development to AWS `Builder ID` or `IAM Identity Center` accounts.
* Never auto-run repository event hooks without explicit `Cedar` policy approval.

---

## Primary Sources

* [Kiro CLI Official Page](https://kiro.dev/cli/)
* [Kiro Documentation & ACP Guide](https://kiro.dev/docs/)
* [aws/amazon-q-developer-cli Legacy Repository](https://github.com/aws/amazon-q-developer-cli)
* [Kiro Dossier](../kiro/README.md)

---

## Cross-References

* [Kiro Dossier](../kiro/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
