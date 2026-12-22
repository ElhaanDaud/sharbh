# Archon

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [coleam00/Archon](https://github.com/coleam00/Archon)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** deterministic YAML-DAG harness builder combining AI agent nodes (`Claude Code`, `Codex`, `Pi`), bash scripts, validation gates, and Git worktrees
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Archon** (`coleam00/Archon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coleam00/Archon` | SPDX `MIT` | release `v0.20.2` | stars `24,172` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Executes version-controlled YAML DAG workflows and provisions isolated Git worktrees. |
| **TUI** | None | No native interactive terminal UI ships upstream. |
| **Desktop GUI** | None | No native GPU desktop client ships upstream. |
| **IDE** | None | No IDE extension ships upstream. |
| **Web** | Partial | Workflow visibility and human approval UX via web components. |
| **Mobile** | None | No native mobile app or biometric approval view. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Version-controlled YAML DAGs:** Encodes repeatable explore -> implement loop -> deterministic bash validation -> AI review pipelines as committable YAML files.
* **Hybrid AI + deterministic nodes:** Mixes probabilistic coding-agent steps (`Claude Code`, `Codex`, `Pi`) with deterministic shell/linter/test nodes.
* **Per-run Git worktrees:** Runs `git worktree add` per workflow execution to keep concurrent issue runs conflict-free.
* **External triggers:** Supports GitHub issue webhooks, terminal invocation, and Slack triggers.

---

## Core Concepts & Technical Mechanisms

Archon (`coleam00/Archon`, created by Cole Medin) is an `MIT`, widely adopted (`24,161` stars) harness builder and workflow engine wrapping probabilistic coding agents inside deterministic YAML DAG pipelines.

* **Harness-over-chat paradigm:** Moves away from ad-hoc chat prompts toward reproducible, version-controlled `YAML` `DAG` pipelines.
* **Hybrid node graph:** Alternates AI nodes (plan, code, review) with deterministic `bash` nodes (linters, tests, typechecks) in one graph.
* **Loop-until-pass nodes:** Repeats bounded implementation steps until deterministic local test commands exit `0`.
* **Explicit validation gates:** Blocks downstream PR creation or merge steps until every required script gate passes.
* **Human approval checkpoints:** Pauses workflow branches for explicit operator sign-off prior to risky side effects.
* **Per-run `git worktree` isolation:** Assigns each parallel task its own working directory and branch sharing one Git object store (`5–10` concurrent runs).
* **Multi-agent node adapters:** Wraps `Claude Code`, `Codex CLI`, `Pi`, and compatible CLI tools across different graph stages.
* **PR packaging delivery:** Bundles completed outputs into clean GitHub pull requests ready for human review.
* **Agent-visible validation scripts:** Runs test/validation checks inside the same workspace the agent writes to—missing blind `srx-oracle` mount-namespace isolation.
* **TypeScript/Node.js runtime weight:** Higher idle RAM, slower startup, and missing `Landlock`/`AppContainer` or `Cedar` taint boundaries around shell nodes.

```mermaid
flowchart LR
    Trigger["GitHub Issue / CLI / Slack"] --> WT["git worktree add (Isolated Branch)"]
    WT --> P["AI Node: Plan"]
    P --> L["AI Loop: Implement Until Tests Pass"]
    L --> D["Deterministic Node: Bash / Lint / Test"]
    D --> R["AI Review + Human Approval Checkpoint"]
    R --> PR["GitHub Pull Request"]
```

---

## Release Notes and Feature Evolution

* **`v0.20.2` (verified `2026-12-20`, `24,161` stars):** High-velocity `MIT` releases refining YAML DAG workflows, worktree lifecycle cleanup, and multi-agent adapters.
* **Harness engineering wave:** Popularized mixing deterministic bash gates and Git worktrees with `Claude Code`/`Codex`/`Pi` loops.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| YAML workflow DAG | Repo `.yaml` | Defines AI + bash nodes and edges | `srx-kernel` `Task DAG IR` (`STRICT` SQLite) |
| Loop node | Graph node | Retries agent until tests exit `0` | Bounded retry + persistent 5 breakers |
| Deterministic gate | Graph node | Runs bash linter/test/build checks | `VerifyLane::Lane0` + `srx-oracle` |
| Approval checkpoint | Graph node | Pauses for operator sign-off | Ed25519-signed `ApprovalReceipt` |
| `git worktree` mode | Runtime | One branch/dir per concurrent run | Instant CoW worktrees (`srx-vcs`) |
| Agent adapters | Node config | Selects `Claude Code`, `Codex`, `Pi` | Native `srx-agent` + optional `ACP` |

---

## Developer Workflow Analysis

1. **Trigger & worktree:** Opening a GitHub issue, running CLI, or posting in Slack triggers a YAML workflow inside a fresh `git worktree`.
2. **Plan & iterative loop:** AI explore/plan node writes the plan; implementation node loops against deterministic local tests until passing.
3. **Script gate & review:** Bash nodes run linters and security checks, followed by AI diff-review nodes and human approval checkpoints.
4. **Sharbh upgrade:** `srx-kernel` runs hybrid DAGs natively in pure Rust with `STRICT` SQLite leases, Ed25519 `ApprovalReceipt` signatures, blind `srx-oracle` mount namespaces, and 6-surface supervision.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `24,161` GitHub stars on `coleam00/Archon`, release `v0.20.2`, pushed `2026-12-19`, SPDX `MIT`.
* **Concurrency pattern:** Upstream workflows routinely isolate `5–10` concurrent runs via Git worktrees.
* **Runtime RSS & startup:** Exact Node.js/TypeScript daemon overhead versus Sharbh `<50 MB` `srxd` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Broad shell-node permissions (pain point):** Deterministic bash workflow nodes run with full host user rights—zero `Landlock`/`AppContainer` or `Cedar` taint tracking.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `coleam00/Archon` `v0.20.2` as of `2026-12-20`; track Node.js deps and GitHub issue prompt-injection risks.
* **Reward-hacking / visible checks (pain point):** Validation scripts remain editable/readable inside the agent's worktree rather than isolated inside blind `srx-oracle` namespaces.
* **No cryptographic approval receipts (pain point):** Human checkpoints lack signed Ed25519 `ApprovalReceipt` verification bound to exact diffs.
* **Limited supervision UX (pain point):** Omits native TUI, GPU desktop, mobile biometric approval, and TV wallboard views.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge adoption (`24,161` stars, `MIT`); crystal-clear YAML DAG combining AI and deterministic bash nodes; loop-until-pass ergonomics; isolated `git worktree` runs; GitHub/Slack triggers. |
| **Weaknesses** | Node.js/TypeScript runtime overhead; unsandboxed shell nodes without `Cedar` tainting; agent-visible validation scripts enable reward hacking; no signed `ApprovalReceipt`; lacks TUI/Desktop/Mobile/TV. |
| **Opportunities** | Pure-Rust `srx-kernel` DAG IR upgrades Archon's hybrid deterministic pattern with `STRICT` SQLite leases, CoW worktrees, blind `srx-oracle`, and 6-surface approvals. |
| **Threats** | Pre-1.0 workflow schema churn (`v0.20.2`); prompt-injection issues via untrusted GitHub/Slack triggers eroding trust in automated PR pipelines. |

### Strategic Takeaways

* **SO:** Mirror Archon's hybrid deterministic-plus-agent DAG pattern natively inside `srx-kernel` (`STRICT` SQLite, single-active leases, breakers, crash recovery).
* **WO:** Move validation holdouts into OS-isolated blind `srx-oracle` mount namespaces so agents cannot modify or game tests.
* **ST:** Gate every shell/AI node inside `srx-sandbox` (`Cedar` taint rules) and sign human approvals as Ed25519 `ApprovalReceipt` records.
* **WT:** Never trust untrusted GitHub/Slack trigger text without `TrustRank::UntrustedExternal` isolation.

---

## Competitive Positioning and TCO

| Dimension | `Archon` (`v0.20.2`) | `Bernstein` (`v4.1.2`) | `srx-kernel` + `Refinery` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API | `Apache-2.0` (`$0`) + API | `MIT` (`$0`) | `MIT` core, zero Node tax |
| **Idle Footprint** | Node.js/TypeScript (`Unmeasured`) | Python loop | `<50 MB` `srxd` | CoW worktree efficiency |
| **Offline / Air-Gap** | Local repo + API/local CLI | Air-gap profiles | Fully offline | `AirgapLocal` default |
| **Validation Isolation** | Agent-visible worktree scripts | Agent-visible Janitor | Blind `srx-oracle` namespace | Zero reward hacking |
| **Approval Security** | Web pause checkpoint | HMAC audit + JWS cards | Ed25519 `ApprovalReceipt` | 6-surface biometric sign-off |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Harness Engineer** | Replace flaky chat prompts with repeatable YAML DAGs. | Node.js runtime weight and visible editable tests. | Low; YAML DAG graphs convert cleanly. | `STRICT` SQLite `Task DAG IR` + blind `srx-oracle`. |
| **Team Lead** | Run `5–10` GitHub issues in parallel without merge chaos. | Unsandboxed shell nodes + no mobile approval UI. | Low; standard Git worktree model. | CoW worktrees + `Refinery` + mobile `ApprovalReceipt`. |
| **AppSec Reviewer** | Stop untrusted issues from steering PR bots safely. | Issue/Slack text lacks `TrustRank` taint gates. | Low; wrap triggers at intake. | `UntrustedExternal` isolation + `Cedar` policy. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged GitHub/Slack trigger kicks off unauthorized workflow. | Platform webhook secrets. | Needs `TrustRank::UntrustedExternal` tagging on bodies. |
| **Tampering** | Agent edits test script inside worktree to force green gate. | AI review node checks diff post-loop. | Needs OS-isolated blind `srx-oracle` holdouts. |
| **Repudiation** | Human approval clicked without cryptographic diff binding. | Web component checkpoint state. | Persist Ed25519 `ApprovalReceipt` in `srx-audit.db`. |
| **Information Disclosure** | Bash node leaks host env secrets during build/test. | Separate Git worktrees isolate files only. | Run nodes in `srx-sandbox` with empty env + proxy. |
| **Denial of Service** | Loop-until-pass retries infinitely draining API budget. | Manual / node retry limits. | Persistent SQLite 5-breaker cost/stall caps. |
| **Elevation of Privilege** | Prompt injection in issue text runs arbitrary bash node. | Optional human approval pause. | Confine bash + AI nodes via `srx-sandbox` + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent weakens tests to pass gate** | Critical | High | False-green PR merged | Blind `srx-oracle` / `AssertionBalanceGate` | Run immutable holdouts outside agent namespace. |
| **Prompt injection from GitHub issue** | Critical | Medium | Malicious edit or shell run | `TrustRank` taint gate | Treat issue text as untrusted; require sign-off. |
| **Infinite loop-until-pass token burn** | High | Medium | Rapid API quota exhaustion | Persistent 5-breaker guard | Hard retry/USD caps inside `srx-kernel.db`. |
| **Stale worktree disk buildup** | Low | High | Wasted SSD capacity | Worktree GC monitor | Auto-prune merged/abandoned CoW trees. |
| **Pre-1.0 YAML schema break** | Low | High | Broken workflow definitions | Schema validator | Version DAG IR cleanly in `srx-kernel`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Harness engineers and engineering leads who automate repeatable issue-to-PR workflows across `Claude Code`, `Codex CLI`, and `Pi` with versioned YAML DAGs. |
| **Positioning & Messaging** | Champions the "harness-over-chat" paradigm: deterministic bash test gates, loop-until-pass nodes, human checkpoints, and parallel `git worktree` PRs. |
| **Distribution & Acquisition Channels** | High-velocity creator-led GitHub and educational distribution (`coleam00/Archon` by Cole Medin, `24,172` stars, `v0.20.2`, pushed `2026-12-19`, `archon.diy`). |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source TypeScript engine; teams fund underlying model APIs or CLI subscriptions (`Claude Code`, `Codex`, `Pi`). |
| **Sales Motion & Adoption Loop** | Community-led adoption: clone repo, commit YAML DAGs, wire GitHub issue or Slack triggers, and watch `5–10` concurrent worktree PRs finish. |
| **Ecosystem, Partnerships & Moats** | Strong creator mindshare (`24K+` stars), clean multi-CLI node adapters (`Claude Code`, `Codex`, `Pi`), and GitHub/Slack/CLI trigger hooks. |
| **Retention, Expansion & Risks** | Node.js/TypeScript daemon overhead, unsandboxed bash nodes without `Cedar` taint rules, agent-editable test scripts that allow reward hacking, and no signed `ApprovalReceipt`. |

### Sharbh Counter-GTM Playbook

* Displace TypeScript YAML harnesses when teams hit reward-hacking tests inside agent worktrees, untrusted issue prompt injection, or absent mobile sign-off.
* Convert Archon YAML DAGs into `srx-kernel` `Task DAG IR` (`STRICT` SQLite), `srx-vcs` CoW clones, blind `srx-oracle` namespaces, and Ed25519 `ApprovalReceipt` gates (`ADR-0006`).
* Message Sharbh as clean-room `MIT` pure Rust that keeps hybrid AI-plus-deterministic DAG rigor and adds `srx-sandbox`, `srx-audit.db`, and 6-surface `gpui` supervision.

---

## How Sharbh Surpasses or Uses This

### What Makes Archon Effective Today

* Popular `MIT` harness builder (`24,161` stars, `v0.20.2`) pairing deterministic bash validation gates, loop-until-pass nodes, human approvals, and parallel Git worktrees around `Claude Code`, `Codex`, and `Pi`.

### How Sharbh Outperforms or Uses It

* **Immutable `srx-kernel` DAG (`STRICT` SQLite):** Executes hybrid deterministic and agent nodes in pure Rust with single-active leases, 5 circuit breakers, and crash recovery (`ADR-0006`).
* **Signed Ed25519 `ApprovalReceipt` gates:** Binds every human approval cryptographically to the exact diff and action, never bypassable by agents.
* **Blind `srx-oracle` holdouts:** Runs hidden validation suites in separate mount namespaces so agents cannot game test gates.
* **Six-surface pure-Rust supervision:** Monitor and approve runs across CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js/TypeScript runtime overhead for a core orchestration kernel.
* Agent-visible validation scripts enabling reward hacking.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Archon.

---

## Primary Sources

* [coleam00/Archon GitHub repository](https://github.com/coleam00/Archon)
* [Archon Official Website](https://archon.diy/)
* [Archon Releases (`v0.20.2`)](https://github.com/coleam00/Archon/releases)

---

## Cross-References

* [Bernstein Dossier](../bernstein/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
