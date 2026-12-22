# OMC (`oh-my-claudecode`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-claudecode](https://github.com/Yeachan-Heo/oh-my-claudecode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript and Node.js orchestration wrapper registering lifecycle hooks (`hooks/hooks.json`), `.omc` persistent state, and multi-provider CLI workers (`claude`, `codex`, `gemini`) inside `tmux`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMC (`oh-my-claudecode`)** (`Yeachan-Heo/oh-my-claudecode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-claudecode` | SPDX `NOASSERTION` | release `v5.27.0` | stars `41,411` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMC (`v5.24.0`) layers zero-config multi-agent role orchestration over Claude Code using a staged pipeline, specialized personas, `.omc` disk state, and event-driven Node.js hooks.

* **Staged team pipeline:** Enforces `team-plan`, optional `team-prd`, `team-exec`, `team-verify`, and `team-fix` loops so single turns do not conflate planning, coding, and self-grading.
* **Bounded fix cycle concept:** Routes failures from `team-verify` back into `team-fix` before retrying verification rather than stopping with broken diffs.
* **Specialized agent personas:** Ships preset roles covering architect, executor, debugger, designer, QA tester, and security reviewer prompts.
* **Multi-provider CLI workers:** Launches external worker CLIs (`codex`, `gemini`, `claude`) in isolated `tmux` panes for cross-model execution and review.
* **Persistent `.omc` state:** Stores workflow plans, artifacts, and transition logs outside transient chat context to survive auto-compaction.
* **Alternative execution modes:** Offers `Autopilot` (automated end-to-end pipelines), `Execute` (single-agent verified loops), and `Ralph` (persistence retry loops).
* **Lifecycle hooks (`hooks/hooks.json`):** Registers `UserPromptSubmit`, `SessionStart`, and checkpoint scripts executing Node.js helpers automatically on session events.
* **Zero-config onboarding:** Wraps existing Claude Code setups via slash commands such as `/oh-my-claudecode:team` or `/team`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Slash commands and Node.js wrapper scripts running atop Claude Code and `tmux` workers. |
| TUI | Partial | Coordinates multi-pane `tmux` layouts for parallel worker CLIs; no native TUI binary. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Available indirectly wherever Claude Code runs in integrated terminals. |
| Web | None | No web IDE workspace. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Team slash trigger:** `/oh-my-claudecode:team` (or `/team`) launches the staged `team-plan` through `team-fix` workflow.
* **Workspace marker:** `SessionStart` hooks detect `.omc-workspace` markers and perform background npm registry version checks.
* **Hook manifest:** `hooks/hooks.json` wires `UserPromptSubmit`, `SessionStart`, and state-persistence callbacks into Node.js scripts.
* **Companion ecosystem:** Shares design lineage with `oh-my-openagent` (`OmO`) and `tmux`-based multi-CLI orchestration patterns.

---

## Architecture

```mermaid
flowchart LR
  Plan["team-plan + team-prd"] --> Exec["team-exec (Parallel Worktrees)"]
  Exec --> Verify["team-verify (srx-verify + srx-oracle)"]
  Verify -- "Pass" --> Done["Refinery Merge"]
  Verify -- "Fail" --> Fix["team-fix (Circuit Breakers)"]
  Fix --> Verify
```

* Sharbh compiles the four-stage state machine directly inside `srx-kernel` with persistent SQLite circuit breakers and process-isolated verification.

---

## Release Notes and Evolution

* **Flagship release snapshot (`v5.24.0`, pushed `2026-12-20`):** `Yeachan-Heo/oh-my-claudecode` (`41,402` stars, `MIT`) ships a Node.js and TypeScript orchestration layer over Claude Code with `hooks/hooks.json` and `.omc` disk state.
* **Staged team pipeline:** Separates `team-plan`, optional `team-prd`, `team-exec`, `team-verify`, and `team-fix` cycles so one turn does not merge planning, coding, and self-grading.
* **Execution modes and roles:** Adds `Autopilot`, `Execute`, and `Ralph` persistence modes alongside preset architect, executor, debugger, designer, QA, and security personas.
* **Multi-provider `tmux` delegation:** Launches external `codex`, `gemini`, and `claude` CLIs inside isolated `tmux` panes; shares lineage with `oh-my-openagent` (`OmO`).
* **Release-history note:** Detailed per-tag changelog diffs before `v5.24.0` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Trigger / File / Mode | Scope | Behavior | Sharbh Mapping (`srx-kernel` / `srx-flow`) |
| --- | --- | --- | --- |
| `/oh-my-claudecode:team` (`/team`) | Slash command | Starts `team-plan` to `team-fix` loop | Native `srx-kernel` state machine |
| `hooks/hooks.json` | Lifecycle hooks | Runs `UserPromptSubmit`, `SessionStart`, checkpoints | In-daemon `srx` event hooks |
| `.omc` directory | Persistent state | Plans, artifacts, transition logs | `srx-kernel.db` + `srx-audit.db` (`specs/kernel.md`) |
| `.omc-workspace` | Workspace marker | Triggers background npm version check | Disabled by default (offline-first) |
| `Autopilot` / `Execute` / `Ralph` | Execution modes | End-to-end, single-agent, retry loop | Bounded Task DAG modes |
| Preset personas | Role prompts | Architect, executor, QA, security | Process-isolated `srx-verify` / `srx-oracle` |
| `tmux` worker panes | Multi-CLI fan-out | Runs `codex`, `gemini`, `claude` | CoW worktrees + Refinery merges |

* **Zero-config entry:** Works directly atop an existing Claude Code installation with no forked binary.
* **Network side effect:** `SessionStart` hooks perform background npm registry version checks when `.omc-workspace` is detected.

---

## Developer Workflow Analysis

1. **Workspace detection:** Starting Claude Code fires `hooks/hooks.json` (`SessionStart`), which checks `.omc-workspace`, loads `.omc` state, and queries the npm registry.
2. **Plan and PRD stage:** The user triggers `/team` (`/oh-my-claudecode:team`), entering `team-plan` and optional `team-prd` with architect personas.
3. **Parallel execution:** `team-exec` delegates tasks across preset executor roles or external `codex`, `gemini`, and `claude` CLIs inside `tmux` panes.
4. **Verification stage:** `team-verify` evaluates diffs using QA and security personas before accepting results.
5. **Fix loop:** Verification failures route into `team-fix`, then cycle back to `team-verify` until checks pass.
6. **Resume after compaction:** `.omc` disk artifacts preserve plans and transition logs across session restarts and auto-compactions.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `41,402` GitHub stars, release `v5.24.0`, pushed `2026-12-20`, SPDX license `MIT` (`Yeachan-Heo/oh-my-claudecode`).
* **Runtime footprint:** Adds Node.js hook scripts and `tmux` panes atop external vendor CLIs, raising idle RAM and spawn latency above pure-Rust workers.
* **Benchmark note:** Sharbh contains no measured pass-rate or token-cost comparison between OMC's Node.js loop and `srx-kernel`'s compiled state machine.

---

## Architectural Trade-offs, Security & User Pain Points

* **Wrapper stack overhead:** Layers Node.js scripts and `tmux` panes over proprietary external CLIs (Claude Code), multiplying failure modes and startup cost.
* **Vendor lock-in:** Hooks, flags, and prompt formats depend tightly on Claude Code's CLI contract rather than a model-agnostic daemon.
* **Unbounded retry burn:** Without persistent SQLite circuit breakers, `team-fix` / `team-verify` loops can spin and exhaust API budgets on stuck defects.
* **Prompt-level role separation:** Shared mutable workspace files allow executor and verifier collusion unless isolated by OS mounts and fresh contexts.
* **Unwanted network checks:** `SessionStart` hooks querying the npm registry violate strict offline or air-gapped developer defaults.

---

## SWOT Analysis

* **Strengths:** Clear `plan`/`exec`/`verify`/`fix` pipeline, preset specialist roles, multi-provider `tmux` workers, `.omc` persistence, and `41,402` stars (`MIT`).
* **Weaknesses:** Stacked Node.js + `tmux` + Claude Code wrapper overhead, vendor CLI coupling, prompt-only verifier separation, and automatic npm version checks.
* **Opportunities:** Its clean four-stage vocabulary adapts directly into `srx-kernel` with real OS verifier isolation and SQLite circuit breakers.
* **Threats:** Upstream Claude Code flag or hook changes break wrapper behavior, while unbounded `team-fix` loops risk runaway API spend.

---

## Competitive Positioning and TCO

| Dimension | OMC (`v5.24.0`) | Sharbh `srx-kernel` Target |
| --- | --- | --- |
| Primary runtime | Node.js + `tmux` + Claude Code | Pure Rust `srxd` (`MIT`) |
| Role isolation | Prompt personas on shared files | Read-only `srx-verify` + `srx-oracle` |
| Retry control | `team-fix` / `Ralph` loops | 5 SQLite persistent circuit breakers |
| Worktree strategy | `tmux` panes over external CLIs | APFS `clonefile` / `FICLONE` CoW + Refinery |
| Offline behavior | Background npm check on start | Strict offline-first, zero auto-network |
| Model coupling | Tied to Claude Code CLI contract | Provider-agnostic `srx-llm` (`ADR-0006`) |

* **Operational TCO:** Eliminating external CLI wrappers and `tmux` panes reduces spawn latency, idle RAM, and upgrade fragility.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Claude Code power user:** Wants structured multi-agent planning, coding, and QA without writing custom orchestration scripts.
* **Multi-model reviewer:** Wants `codex`, `gemini`, and `claude` workers checking each other inside one workflow.
* **Air-gapped engineer:** Wants predictable offline startup with zero background npm registry pings.
* **Switching costs:** Low; existing `.omc` Markdown plans translate cleanly into `.srx/` Task DAG inputs with zero repo lock-in.

---

## STRIDE Threat Model

| Category | Risk in OMC (`v5.24.0`) | Mitigation in Sharbh (`srx-kernel`) |
| --- | --- | --- |
| **Spoofing** | Worker modifies verifier notes on shared disk | Fresh context + read-only mount in `srx-verify` |
| **Tampering** | Executor alters tests or `.omc` logs to pass | Append-only `srx-audit.db` + `srx-oracle` isolation |
| **Repudiation** | Missing tamper-evident loop history | Signed transition log in `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | `SessionStart` leaks workspace trigger to npm | Zero automatic startup network calls |
| **Denial of Service** | Unbounded `Ralph` / `team-fix` burns budget | 5 persistent fault, stall, retry, and spend breakers |
| **Elevation of Privilege** | Node.js hook runs unguarded scripts on prompt | Kernel-confined hooks + `Cedar` policy gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Infinite `team-fix` loop | Runaway token and API spend | High | Repeated fault signature | Persistent SQLite circuit breakers |
| Executor/verifier collusion | Broken code passes review | High | Shared mutable workspace | Process-isolated `srx-verify` + read-only mount |
| Claude Code CLI breaking change | Hooks or flags stop working | Medium | Hook exit failure | First-party `srx-kernel` + `ADR-0006` routing |
| Offline startup stall | `SessionStart` npm check fails | Low | Registry timeout | Strict offline-first default; no startup pings |
| Lost `tmux` pane state | Partial worker run orphaned | Medium | Missing pane PID | Durable SQLite lease tracking in `srx-kernel.db` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `Claude Code` power users, multi-model code reviewers, and solo or small-team engineers that want structured planning, execution, and QA loops without custom scripts. |
| **Positioning & Messaging** | Markets zero-config multi-agent orchestration (`v5.27.0`, `41,411` stars) atop `Claude Code` via staged `team-plan`, `team-prd`, `team-exec`, `team-verify`, and `team-fix` cycles plus `Autopilot`, `Execute`, and `Ralph` modes. |
| **Distribution & Acquisition Channels** | Distributed through `Yeachan-Heo/oh-my-claudecode` (`41,411` stars), `npm`, `ohmyclaudecode.com`, and slash commands (`/team`, `/oh-my-claudecode:team`) inside `Claude Code`. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` (GitHub API reports `NOASSERTION`) at `$0` with `None` disclosed SaaS tiers; user TCO comes from `Claude Code`, `codex`, and `gemini` token burn across `team-fix` and `Ralph` loops. |
| **Sales Motion & Adoption Loop** | Zero-config drop-in install via `hooks/hooks.json` (`UserPromptSubmit`, `SessionStart`) and persistent `.omc` disk state across compactions; surfaces stay limited to CLI and `tmux` panes. |
| **Ecosystem, Partnerships & Moats** | `41,411` stars, shared lineage with `OmO` and `omx`, and cross-provider `tmux` pane delegation (`claude`, `codex`, `gemini`) anchor strong `Claude Code` community loyalty. |
| **Retention, Expansion & Risks** | Deep `Claude Code` CLI coupling, unbounded `team-fix` retry spend, shared-file executor/verifier collusion, and `SessionStart` npm registry pings erode offline and enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Runaway-spend & air-gap displacement wedge:** Target `OMC` users burned by `Ralph`/`team-fix` token loops, `Claude Code` hook breaks, automatic `SessionStart` npm pings, or shared-workspace verifier collusion.
* **Compiled state-machine migration path:** Import `.omc` Markdown plans into `.srx/` Task DAG inputs and run `team-plan`/`team-exec`/`team-verify`/`team-fix` inside `MIT` `srx-kernel` (`srx-kernel.db`, `5` SQLite breakers). Pair read-only `srx-verify` plus `srx-oracle` with APFS `clonefile`/`FICLONE` CoW worktrees and `srx-llm` (`ADR-0006`, `specs/kernel.md`).
* **Crisp counter-messaging:** Frame `OMC` as a Node.js plus `tmux` wrapper locked to one vendor CLI. Sharbh executes compiled pure-Rust waves offline with tamper-evident `srx-audit.db` logs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear four-stage operational vocabulary (`plan`, `exec`, `verify`, `fix`) that cuts variance compared with free-form single-agent coding loops.
* Proven multi-provider worker delegation across architect, executor, QA, and security roles with persistent `.omc` disk state.

### How Sharbh Outperforms or Uses It
* **Compiled pure-Rust state machine:** Implements `team-plan`, `team-exec`, `team-verify`, and `team-fix` natively inside `srx-kernel` with zero Node.js or Claude Code dependency ([ADR-0006](../../adr/0006-transport.md)).
* **5 persistent circuit breakers:** Enforces SQLite-backed fault-signature, retry, stall, and budget breakers inside `srx-kernel.db` (never rewound by rollback manifests, [specs/kernel.md](../../specs/kernel.md)).
* **Process-level verifier isolation:** Executes `team-verify` inside `srx-verify` and `srx-oracle` with read-only mounts and fresh context — blocking executor/verifier collusion.
* **CoW parallel worktrees:** Runs `team-exec` subtasks in isolated `APFS clonefile` / Linux `FICLONE` worktrees joined by Refinery merge checks.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Node.js orchestration wrapper stacked atop closed-source vendor CLIs as primary runtime.
* No unbounded verify/fix loops lacking persistent circuit breakers and probe caps.
* No offline-breaking npm registry checks fired automatically on session start.

---

## Primary Sources

* [Yeachan-Heo/oh-my-claudecode GitHub repository](https://github.com/Yeachan-Heo/oh-my-claudecode)
* [OMC official site and documentation](https://ohmyclaudecode.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 7, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
