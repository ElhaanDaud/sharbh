# CAI (Cybersecurity AI)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aliasrobotics/cai](https://github.com/aliasrobotics/cai)
* **Access & License:** **Split / tiered license (non-permissive)** — GitHub SPDX `NOASSERTION`; legacy `CAI FREE` (~`v0.5.10`) framed for research use; `CAI PRO` (`v1.1.5+`) **Proprietary commercial**; repo archived
* **Language / Stack:** **Python** CLI/TUI over LiteLLM multi-provider routing
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CAI** (`aliasrobotics/cai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aliasrobotics/cai` | SPDX `NOASSERTION` | stars `9,904` | pushed `2026-08-22` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | Archived Python CLI (`cai`) driving LiteLLM-backed security agents. |
| **TUI** | Deprecated | Archived streaming terminal output inside interactive sessions. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No editor extension or `LSP` integration. |
| **Web** | None | No native hosted IDE or web workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Environment variables:** `ALIAS_API_KEY` (PRO model auth), `CAI_LICENSE_OFF=1` (bypass startup license check in legacy OSS mode), `CAI_MODEL` (LiteLLM identifier such as `alias/alias1`, `openai/gpt-4o`, or `anthropic/claude-3-5-sonnet`), `CAI_STREAM`, and `CAI_WORKSPACE`.
* **Provider keys:** Reads standard LiteLLM keys (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `OLLAMA_API_BASE`) from `.env` files or shell exports.
* **Successor variable:** Migrated deployments in CSI replace standalone CAI configuration with `CSI_BACKEND`.

---

## Core Concepts & Technical Mechanisms

CAI (Cybersecurity AI) provided an offensive and defensive security agent harness in `Python` before Alias Robotics archived the repository in August 2026 and shifted development to **CSI (Cybersecurity Superintelligence)**.

* **Multi-provider `LiteLLM` backend:** Routes security agent loops across `300+` remote and local LLMs, including `OpenAI`, `Anthropic`, `Ollama`, and Alias Robotics' proprietary `alias1`–`alias3` models.
* **Red-team and blue-team agent roles:** Ships preconfigured agent profiles for reconnaissance, exploitation, forensics, and defensive triage.
* **Session audit trails:** Records agent prompts, shell tool executions, and evidence artifacts inside `CAI_WORKSPACE` for post-run inspection.
* **Commercial tier gating:** `CAI PRO` (`v1.1.5+`) unlocked fine-tuned cybersecurity models and commercial license rights via `ALIAS_API_KEY`.
* **Air-gapped bypass mode:** Legacy community builds (`CAI FREE` ~`v0.5.10`) supported local or `BYOK` execution without a commercial key via `CAI_LICENSE_OFF=1`.
* **Iterative streaming TUI:** Streams model reasoning and command output directly into terminal panes controlled by `CAI_STREAM`.
* **Shell tool execution loop:** Executes offensive and diagnostic `CLI` tools directly from agent tool calls inside the operator environment.
* **Workspace scoping:** Centralizes logs, captures, and generated reports under the directory configured by `CAI_WORKSPACE`.
* **Archival successor migration:** Consolidated `CAI` into `CSI`, a multi-scaffold combiner mixing `CAI`, `Claude Code`, and external harnesses via `CSI_BACKEND`.
* **Research-artifact freeze:** Archived `aliasrobotics/cai` (`v1.1.5` final snapshot, pushed `2026-08-22`) as read-only with no active issue triage or security patches.

```mermaid
flowchart LR
    Operator["Security Operator"] --> CLI["CAI Python CLI / TUI"]
    CLI --> Gate["License Gate (ALIAS_API_KEY / CAI_LICENSE_OFF)"]
    CLI --> Router["LiteLLM Router (300+ models)"]
    Router --> Models["Alias Models / External APIs / Ollama"]
    CLI --> Tools["Shell & Security Tools"]
    CLI --> Store["CAI_WORKSPACE Evidence Logs"]
```

---

## Release Notes and Feature Evolution

* **Tiered OSS-to-PRO split:** Moved from legacy research-use `CAI FREE` (~`v0.5.10`) toward proprietary commercial `CAI PRO` (`v1.1.5+`).
* **August 2026 archival (`2026-08-22`, `9,902` stars):** Repository archived read-only; active development moved to **CSI (Cybersecurity Superintelligence)** (`CSI_BACKEND`).
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to archival status, non-permissive split licensing (`NOASSERTION`), and offensive scope mismatch.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env Var | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ALIAS_API_KEY` | Auth | Unlocks `CAI PRO` proprietary models | `srx-llm` + OS keychain |
| `CAI_LICENSE_OFF=1` | Licensing | Bypasses legacy startup check | Full unrestricted `MIT` core |
| `CAI_MODEL` | Routing | `LiteLLM` model ID (`alias/alias1`, etc.) | Multi-provider `srx-llm` router |
| `CAI_STREAM` / `CAI_WORKSPACE` | Runtime | Streaming TUI & evidence directory | `srx-ui` + `srx-audit.db` |
| `CSI_BACKEND` | Successor | Replaces standalone `CAI` in `CSI` | Pure-Rust `srx-verify` |

---

## Developer Workflow Analysis

1. **Legacy setup:** Security operator exported `CAI_MODEL`, provider keys (or `CAI_LICENSE_OFF=1`), and `CAI_WORKSPACE` inside a Python environment.
2. **Run security loop:** Streaming CLI/TUI called `LiteLLM` and executed offensive/diagnostic shell commands directly on the operator host.
3. **Post-archival state:** Read-only since `2026-08-22`; Alias Robotics migrated active work to closed `CSI` (`CSI_BACKEND`).
4. **Sharbh approach:** Provides native defensive AST policy gates, secret scanning, tamper-evident `srx-audit.db` logs, and fail-closed `srx-sandbox` OS confinement in pure `MIT` Rust.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no reproducible memory, cold-start latency, or container-isolation benchmarks (`Unmeasured` runtime overhead).
* **Repository baseline:** Reached `9,902` GitHub stars before archiving in August 2026 (final public push `2026-08-22`, snapshot `v1.1.5`).
* **Model routing breadth:** Claims support for `300+` LLM endpoints through `LiteLLM` abstraction overhead.

---

## Security Posture, CVEs, and User Pain Points

* **Archived and unpatched codebase:** Read-only archive status leaves `Python` dependencies, `LiteLLM` adapters, and shell execution loops without security fixes.
* **Ambiguous split licensing (pain point):** `NOASSERTION` SPDX metadata, research-only framing on `CAI FREE`, and proprietary `CAI PRO` terms fail Sharbh's `MIT` compliance allowlist.
* **`Python` + `LiteLLM` blast radius (pain point):** Inherits dynamic `Python` runtime overhead and `LiteLLM` supply-chain risk for sensitive security operations.
* **Offensive workflow scope mismatch:** Targets penetration testing and bug bounties rather than defensive ADE code review, AST policy checks, or verified worktree edits.
* **Unsandboxed shell execution risk:** Running LLM-generated offensive commands without kernel-level microVM or `Landlock` isolation risks accidental damage to operator hosts.
* **CVEs and advisories:** Frozen read-only since `2026-08-22`; zero subsequent upstream dependency security patches.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Popular CLI/TUI security ergonomics (`9,902` stars pre-archive); workspace audit logging (`CAI_WORKSPACE`); air-gapped local model option. |
| **Weaknesses** | Archived read-only (`2026-08-22`); non-permissive split license (`NOASSERTION` / `CAI PRO`); `Python` + `LiteLLM` supply-chain risk; unsandboxed shell execution. |
| **Opportunities** | Applying structured workspace audit trails and air-gapped local routing inside defensive pure-Rust `srx-verify` + `srx-audit.db` + `srx-sandbox`. |
| **Threats** | Unpatched `Python`/`LiteLLM` CVEs, license violations from research-restricted prompts, and destructive host damage from unsandboxed offensive shells. |

### Strategic Takeaways

* **SO:** Implement defensive AST policy gates, secret scanning, and tamper-evident `srx-audit.db` logs in pure `MIT` Rust (`FF-VRF-002`).
* **WO:** Confine every agent tool invocation inside OS-native `srx-sandbox` (`Landlock`, `seccompiler`, `Seatbelt`, or microVM) rather than bare Python shells.
* **ST:** Exclude archived `aliasrobotics/cai` and `NOASSERTION`/research-restricted prompts strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Eliminate `LiteLLM` / Python runtime dependencies from security-critical ADE control paths.

---

## Competitive Positioning and TCO

| Dimension | `CAI` (Archived) | `CSI` (Closed Successor) | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `NOASSERTION` / `CAI PRO` | Commercial closed | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `Python` + `LiteLLM` | Multi-scaffold stack | `<50 MB` local `srxd` | Zero Python |
| **Offline / Air-Gap** | `CAI_LICENSE_OFF=1` legacy | Commercial tier | Full `AirgapLocal` default | Built-in free |
| **Execution Safety** | Bare host shell loop | Harness-dependent | `Cedar` + `srx-sandbox` | Fail-closed |
| **Sharbh Status** | **Disqualified** (archived) | Excluded SaaS/closed | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Engineer** | Audit code safely with local models. | Archived `CAI` lacks patches & jails. | Low; keep `Ollama`/local weights. | `srx-verify` + `srx-sandbox`. |
| **Compliance Officer** | Block ambiguous split-licensed code. | `NOASSERTION` + `CAI PRO` terms. | Zero; excluded from Cargo graph. | Audited pure-`MIT` Rust crates. |
| **Developer** | Run defensive checks inside worktrees. | Offensive harness misses ADE diffs. | Zero; inline pre-merge loop. | AST policy + `srx-oracle` gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered `CAI_MODEL` redirects sensitive scan. | Operator env config. | Pinned `srx-llm` policy + `AirgapLocal`. |
| **Tampering** | Unsandboxed shell alters host evidence logs. | `CAI_WORKSPACE` path. | Hash-chained `srx-audit.db` outside jail. |
| **Repudiation** | Disputed offensive command execution. | Plain workspace logs. | Signed `srx-audit.db` receipts. |
| **Information Disclosure** | `.env` API keys leaked via tool output. | Manual env hygiene. | OS keychain + `srx-redact` masking. |
| **Denial of Service** | Unbounded scan loop hangs operator host. | Manual interrupt. | `srx-sandbox` caps + circuit breakers. |
| **Elevation of Privilege** | LLM-generated shell escapes onto host OS. | None by default. | Kernel `Landlock`/`Seatbelt`/microVM. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched `Python`/`LiteLLM` CVE** | Critical | High | Compromised security host | Advisory scan | Drop archived `CAI`; pure-Rust `srx-llm`. |
| **Unsandboxed destructive shell call** | Critical | Medium | Host damage or data loss | OS audit | Mandatory `srx-sandbox` confinement. |
| **Research-only / `PRO` license breach** | Critical | Low | Legal compliance exposure | License review | Keep clean-room `MIT` boundary. |
| **Provider key leak in `CAI_WORKSPACE`** | High | Medium | Unauthorized API spend | Secret scan | OS keychain + `srx-redact` before log. |
| **Successor pivot breaks workflows** | Medium | Confirmed | Stranded OSS operators | Archive notice | Maintain open first-party `MIT` core. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Penetration testers, bug-bounty operators, and security engineers who ran offensive and defensive LLM loops on `Ollama` or cloud APIs. |
| **Positioning & Messaging** | Alias Robotics positioned `CAI` as a cybersecurity agent harness routing across `300+` `LiteLLM` models and proprietary `alias1`–`alias3` endpoints. |
| **Distribution & Acquisition Channels** | Open-source discovery on `aliasrobotics/cai` (`9,904` stars before `2026-08-22` archive), Alias docs, Athena OS packages, and funneling toward commercial `CSI`. |
| **Pricing, Packaging & Monetization** | Split legacy `CAI FREE` (`v0.5.10`, research framing) and proprietary `CAI PRO` (`v1.1.5+` via `ALIAS_API_KEY`). Exact `CAI PRO` and `CSI` pricing remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Operators tested `CAI_LICENSE_OFF=1` or `BYOK` keys in Python CLI/TUI sessions (`CAI_WORKSPACE`), then hit license gates toward `CSI` (`CSI_BACKEND`). |
| **Ecosystem, Partnerships & Moats** | Paired `LiteLLM` model breadth with red-team/blue-team profiles and Athena OS integration before Alias moved active work into closed `CSI`. |
| **Retention, Expansion & Risks** | Read-only archival leaves `Python` and `LiteLLM` dependencies unpatched. Split `NOASSERTION` terms and unsandboxed shells block enterprise compliance adoption. |

### Sharbh Counter-GTM Playbook

* **Archive and supply-chain removal wedge:** Target stranded `CAI` operators facing unpatched read-only code (`2026-08-22`), `NOASSERTION` split licensing, and `LiteLLM` exposure from bare Python shells.
* **Migration path to pure-Rust `MIT` crates:** Replace `CAI_WORKSPACE` and `LiteLLM` loops with defensive `srx-verify` AST gates (`FF-VRF-002`, `ADR-0002`, `ADR-0004`). Route models via `srx-llm` and store logs in `srx-audit.db`.
* **Auditability and governance counter-messaging:** Exclude all `aliasrobotics/cai` code and research-restricted prompts (`ADR-0001`, `ADR-0006`). Isolate every tool inside fail-closed `srx-sandbox` (`Landlock`, `seccompiler`, `Seatbelt`, microVM) and `Cedar` gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Showed compact multi-provider CLI ergonomics and structured workspace audit logging for security operators.
* Popularized air-gapped local model routing for repeatable security triage loops.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `aliasrobotics/cai` from its `MIT` core, Cargo dependency graph, and default interop integrations (`ADR-0001`, `ADR-0006`).
* **Native defensive security in Rust:** Sharbh implements AST policy gates, secret scanning, and tamper-evident SQLite audit logs (`srx-audit.db`) in pure Rust with permissive licensing (`ADR-0002`, `ADR-0004`, `FF-VRF-002`).
* **Fail-closed sandboxing:** Every agent tool invocation runs inside OS-native sandboxes (`landlock`, `seccompiler`, or microVMs) instead of unrestricted Python shells (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on archived repositories whose active development moved behind proprietary commercial tiers.
* Embedding `NOASSERTION` or research-restricted prompt packs inside a permissive developer tool.
* Running offensive command-execution loops without default-deny isolation boundaries.

---

## Primary Sources

* [aliasrobotics/cai GitHub repository (archived)](https://github.com/aliasrobotics/cai)
* [Alias Robotics CAI documentation](https://aliasrobotics.github.io/cai/)
* [Alias Robotics official website](https://aliasrobotics.com)
* [Athena OS CAI integration documentation](https://athenaos.org)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Artiphishell Dossier](../artiphishell/README.md)
* [Design Directory Index](../README.md)
