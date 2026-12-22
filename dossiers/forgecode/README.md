# ForgeCode (`tailcallhq/forgecode`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [tailcallhq/forgecode](https://github.com/tailcallhq/forgecode)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** Cargo workspace (`forge_domain`, `forge_services`, `forge_infra`, `forge_repo`, `forge_app`, `forge_main`) supporting `300+` LLM models
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ForgeCode** (`tailcallhq/forgecode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tailcallhq/forgecode` | SPDX `Apache-2.0` | release `v2.14.0` | stars `7,639` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Single Rust workspace binary with interactive shell mode, ZSH hooks, and headless automation. |
| **TUI** | Native | Built-in terminal UI supporting `:` command prefix while preserving user dotfiles and aliases. |
| **Desktop GUI** | None | No standalone desktop ADE shell. |
| **IDE** | Partial | VS Code companion extension adds `@[file:line]` reference helpers and terminal launch trigger. |
| **Web** | None | No hosted multi-tenant web workbench. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Worktree isolation (`--sandbox <NAME>`):** Creates a Git worktree rather than an OS kernel sandbox (`Landlock`/`seccomp`/Seatbelt).
* **Shell `:` prefix integration:** Preserves native Bash/Zsh/Fish dotfiles, aliases, and terminal muscle memory directly inside sessions.
* **Custom agent profiles (`.forge/agents/`):** Extends built-in `Muse`, `Forge`, and `Sage` specialists with repository-local definitions.
* **Undo snapshots (`forge_snaps` / `fs_undo`):** Tracks file-level checkpoints for quick working-tree rewind inside sessions.

---

## Core Concepts & Technical Mechanisms

ForgeCode is an `Apache-2.0`, Rust-native (`~94%` Rust) terminal coding harness structured as a clean layered Cargo workspace routing across `300+` LLMs.

* **Layered Cargo workspace:** Separates `forge_domain` (types), `forge_services` (business logic), `forge_infra` (OS/HTTP/MCP/process I/O), `forge_repo` (persistence), `forge_app` (orchestration), and `forge_main` (CLI/TUI/shell).
* **Built-in multi-agent trio:** Splits high-level planning (`Muse`), active edit/compile/test loops (`Forge`), and read-only research/context retrieval (`Sage`).
* **Resumable `task` subagents:** Dispatches scoped child tasks with `session_id` resumption and custom `.forge/agents/` configs.
* **Compaction engine:** Implements manual and automatic context thresholds inside `crates/forge_domain/src/compact/`.
* **Doom-loop detection:** Spots repetitive failing tool calls and breaks runaway retry loops.
* **Aggressive build/test recovery:** Captures compiler/test `stderr` natively and loops back to patch failures before returning control.
* **Workspace semantic search:** Indexes local codebases to retrieve relevant snippets without inflating context windows.
* **Git integration (`gix`):** Performs fast native Git diff, patch, and branch operations in Rust.
* **File-only snapshots (`forge_snaps`):** Rewinds working-tree edits via `fs_undo`, without binding conversation offsets or SQLite state.
* **App-layer `Policy` enum:** Gates actions via `Allow` / `Deny` / `Confirm` enums rather than Z3-verifiable `Cedar` policies or kernel sandboxes.

```mermaid
flowchart LR
    Main["forge_main (CLI / TUI / ZSH)"] --> App["forge_app (Muse / Forge / Sage)"]
    App --> Services["forge_services + forge_domain (Compaction + Doom-Loop)"]
    Services --> Infra["forge_infra (300+ LLMs + MCP + Git)"]
    Services --> Repo["forge_repo (forge_snaps File Undo)"]
    App -.no OS kernel sandbox.-> Shell["Host Shell Execution"]
```

---

## Release Notes and Feature Evolution

* **`v2.14.0` (verified `2026-12-20`, `7,639` stars):** Continues high-velocity `Apache-2.0` Rust releases expanding `300+` model adapters, terminal integration, and error-recovery loops.
* **Multi-agent pipeline maturity:** Refined `Muse` / `Forge` / `Sage` specialization plus resumable `task` subagents.
* **Open ACP gap (`Issue #2968`):** Lacks native `ACP` server mode, keeping external IDE/orchestrator attachment blocked.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--sandbox <NAME>` | CLI flag | Isolates files in Git worktree only | True OS `srx-sandbox` + CoW worktrees |
| `Policy` enum | App config | `Allow` / `Deny` / `Confirm` | Z3-analyzable `Cedar` deny-wins policies |
| `.forge/agents/` | Repo config | Custom agent definitions | `SKILL.md` + `srx-agent` roles |
| `:` command prefix | Shell TUI | Invokes agent inline inside shell | Native `srx-tui` / `srx-pty` bindings |
| `forge_snaps` (`fs_undo`) | Snapshot | File-only working-tree rewind | Two-phase `HolisticCheckpoint` manifest |
| `compact` thresholds | Domain config | Manual/auto context compaction | Bounded `srx-agent` compaction |

---

## Developer Workflow Analysis

1. **Inline shell start:** Developer launches ForgeCode inside Bash/Zsh/Fish preserving existing dotfiles and aliases, or uses VS Code `@[file:line]` helpers.
2. **Plan & research:** `Muse` outlines steps while `Sage` queries local semantic search to avoid bloating the main context window.
3. **Patch & recovery loop:** `Forge` edits files, runs build/test commands, captures `stderr`, breaks doom loops, and tracks `forge_snaps` file checkpoints.
4. **Sharbh upgrade:** Replaces single-process app-level checks with crash-isolated workers, `srx-sandbox` kernel confinement, persistent SQLite doom-loop breakers, and two-phase `HolisticCheckpoint` manifests.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `7,639` GitHub stars on `tailcallhq/forgecode`, release `v2.14.0`, pushed `2026-12-18`, SPDX `Apache-2.0`.
* **Language & model breadth:** `~94%` Rust codebase supporting `300+` LLM models across major cloud providers.
* **Idle RSS & startup:** Comparative RSS and latency benchmarks versus Sharbh `<50 MB` `srxd` + `<40 MB` `srx-agent` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Workspace-only `--sandbox` hazard (pain point):** `--sandbox <NAME>` isolates Git worktree paths only; shell commands still run unconfined with full host user privileges.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `tailcallhq/forgecode` `v2.14.0` as of `2026-12-20`; track Rust HTTP/MCP transitive deps via `cargo-audit`.
* **Missing native ACP mode (pain point):** Open/inactive Issue `#2968` leaves ForgeCode unable to act as a drop-in ACP server for Zed or external ADEs.
* **File-only undo drift (pain point):** `forge_snaps` (`fs_undo`) rewinds files without synchronizing session log offsets, SQLite state, or external DB branches.
* **Single-CLI scope (pain point):** Lacks persistent Task DAG IR, single-active-lease claiming, sequential `Refinery` merge queue, and blind holdout verification.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` layered Rust workspace (`domain`/`services`/`infra`/`repo`); `300+` LLM routing; `Muse`/`Forge`/`Sage` trio; compaction + doom-loop detection; `gix` Git integration; `forge_snaps` undo. |
| **Weaknesses** | `--sandbox` is Git worktree only (zero OS kernel confinement); app-layer `Allow`/`Deny`/`Confirm` enums; no native `ACP` (`#2968`); file-only undo drifts from session/DB state; single-CLI scope. |
| **Opportunities** | Extending ForgeCode's clean Rust layering into multi-process crash-isolated workers (`srxd` + `8` lazy workers) with `Cedar` + `HolisticCheckpoint` delivers true enterprise ADE safety. |
| **Threats** | Native Rust peers (`Codex CLI`, Sharbh) pairing equal speed with real `Landlock`/Seatbelt sandboxing and full `ACP` support. |

### Strategic Takeaways

* **SO:** Enforce ForgeCode-style layer separation across Sharbh crates via `cargo tree` boundary gates and disposable worker processes.
* **WO:** Upgrade `--sandbox` and `Policy` enums to Z3-analyzable `Cedar` policies + `srx-sandbox` (`Landlock`/Seatbelt/microVM) + host egress proxy.
* **ST:** Move doom-loop breakers into non-rewindable `srx-kernel.db` / `srx-audit.db` tables and upgrade `fs_undo` to two-phase `HolisticCheckpoint`.
* **WT:** Ship native `ACP` and `MCP` across Sharbh extension planes from Day 1.

---

## Competitive Positioning and TCO

| Dimension | `ForgeCode` (`v2.14.0`) | `Codex CLI` | `OpenCode` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) + API | `Apache-2.0` + API | `MIT` + API | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Single Rust CLI (`Unmeasured`) | Pure Rust | TypeScript/Bun | `<50 MB` `srxd` + lazy workers |
| **Offline / Air-Gap** | Needs local OpenAI-compat | OpenAI-centric | Local endpoints | `AirgapLocal` + local weights |
| **Extensibility** | `.forge/agents/` + `MCP` (no `ACP`) | `MCP` + `AGENTS.md` | `MCP` + `ACP` + plugins | `MCP` + `ACP` + `WASI 0.3` |
| **Sandbox & Undo** | Worktree only + file undo | `Landlock`/Seatbelt | App prompts | `srx-sandbox` + `HolisticCheckpoint` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Terminal Dev** | Keep Zsh/Fish aliases while running fast coding agents. | `--sandbox` leaves host shell unconfined. | Low; `Apache-2.0` CLI + standard `MCP`. | Equal Rust speed + real `Landlock`/Seatbelt sandboxing. |
| **Reliability Engineer** | Roll back failed agent edits atomically across state stores. | `fs_undo` rewinds files only, drifting SQLite/chat logs. | Low; transparent inside `srx-kernel`. | Two-phase `HolisticCheckpoint` binding OID + log + SQLite. |
| **Multi-Agent Lead** | Coordinate parallel worktrees with persistent retry caps. | Single-CLI doom-loop resets on rollback. | Low; standard `SKILL.md` / `MCP` workflows. | Task DAG IR + `Refinery` + non-rewindable 5 breakers. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | External MCP tool mimics trusted local command. | Separate `forge_infra` adapters. | Needs `TrustRank` taint tags across tool returns. |
| **Tampering** | Confined `--sandbox` command edits host `~/.bashrc`. | Git worktree separates repo checkout only. | Child shell runs with full host FS permissions. |
| **Repudiation** | `fs_undo` rolls back edits obscuring prior destructive run. | Local snapshot history. | Append-only `srx-audit.db` never rewinds. |
| **Information Disclosure** | Agent reads `~/.ssh` or API keys from host env. | App-layer `Policy` prompts. | Needs `srx-sandbox` + host egress proxy injection. |
| **Denial of Service** | Agent retries failing command indefinitely draining tokens. | In-memory doom-loop detection. | Resets on restart/rewind; needs SQLite 5 breakers. |
| **Elevation of Privilege** | Misleading `Confirm` prompt approves destructive shell op. | `Allow`/`Deny`/`Confirm` enum gates. | Needs deny-wins `Cedar` + `ApprovalReceipt`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **User mistakes `--sandbox` for kernel isolation** | Critical | High | Host FS / secret exposure from shell cmd | Security audit | Enforce explicit OS `srx-sandbox` capability badges. |
| **Undo drift between files and chat/DB** | Medium | Medium | Confused agent replays stale assumptions | Checkpoint phase check | Use two-phase `HolisticCheckpoint` manifest. |
| **Doom-loop bypass via session restart** | Medium | Medium | Repeated token burn | SQLite circuit breaker | Persist breaker counters outside rewindable state. |
| **Editor cannot attach via `ACP`** | Low | High | Manual terminal copy-paste | Issue `#2968` gap | Implement native `ACP` server across `srxd`. |
| **Unbounded parallel subagent context** | Medium | Medium | Slow turns and cost spikes | Compaction metrics | Enforce bounded `srx-llm` budgets per task. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal power users and polyglot engineers who keep Bash/Zsh/Fish dotfiles and want a fast `Apache-2.0` Rust CLI that routes `300+` LLMs. |
| **Positioning & Messaging** | Positions `ForgeCode` (`tailcallhq/forgecode`, `Apache-2.0`, `v2.14.0`, `7,639` stars) as a high-speed Rust shell-native multi-agent (`Muse`/`Forge`/`Sage`) coding harness. |
| **Distribution & Acquisition Channels** | Spreads via GitHub (`7,639` stars, pushed `2026-12-21`), native Rust CLI releases, shell `:` hooks, and a companion VS Code `@[file:line]` extension. |
| **Pricing, Packaging & Monetization** | Distributes as `$0` `Apache-2.0` OSS paired with BYO keys across `300+` models; managed team or enterprise pricing tiers are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Lands via instant shell integration (`:` prefix), repository `.forge/agents/` customization, `forge_snaps` (`fs_undo`) safety, and aggressive compiler `stderr` recovery. |
| **Ecosystem, Partnerships & Moats** | Clean `~94%` Rust workspace (`forge_domain` through `forge_main`), `gix` Git ops, and `300+` model adapters build velocity, yet absent `ACP` (`Issue #2968`) limits IDE reach. |
| **Retention, Expansion & Risks** | `--sandbox <NAME>` isolates Git worktrees without OS kernel confinement, `fs_undo` drifts from SQLite/session state, and single-CLI scope lacks `Refinery` or blind holdouts. |

### Sharbh Counter-GTM Playbook

* **Kernel-isolation and `ACP` displacement wedge:** Target terminal devs who assume `--sandbox <NAME>` confines shell tools or who hit `Issue #2968` when attaching external IDEs and orchestrators.
* **Crash-isolated and `HolisticCheckpoint` migration:** Convert `.forge/agents/` configs into `SKILL.md` and `srx-agent` roles inside `<50 MB` `srxd` sealed by `srx-sandbox` (`Landlock`/`seccompiler`/Seatbelt/microVM) and Z3-analyzable `Cedar` (`ApprovalReceipt`). Upgrade `fs_undo` to two-phase `HolisticCheckpoint` plus non-rewindable `5` circuit breakers in `srx-kernel.db` and `srx-audit.db`.
* **Multi-surface counter-messaging:** Match `ForgeCode` Rust workspace speed and shell ergonomics, then ship native `ACP`/`MCP`, `Refinery` queues, and six-surface parity under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes ForgeCode Effective Today

* Clean `Apache-2.0` Rust workspace separation (`domain`/`services`/`infra`/`repo`), `300+` model routing, resumable `task` subagents (`Muse`/`Forge`/`Sage`), compaction with doom-loop detection, and `forge_snaps` undo.

### How Sharbh Outperforms or Uses It

* **Multi-process crash-isolated workers:** Extends layered crate design into `<50 MB` idle `srxd`, crash-isolated `srx-pty`, and `8` lazy disposable workers enforced by `cargo tree` boundary gates and a Resource Lease Broker.
* **Kernel confinement + `Cedar` policies:** Replaces worktree-only `--sandbox` and `Allow`/`Deny`/`Confirm` enums with Z3-analyzable `Cedar` (`forbid`-overrides-`permit`) plus `srx-sandbox` (`Landlock`/`seccompiler`/Seatbelt/microVM) and host egress proxy.
* **Two-phase `HolisticCheckpoint`:** Binds `{checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch_ref, phase}` while keeping `srx-audit.db`, 5 circuit breakers, and `srx-oracle` counts non-rewindable.
* **Native `ACP`/`MCP` planes:** Eliminates the `#2968` interoperability gap from Day 1.

### Structural Weaknesses Sharbh Refuses to Inherit

* Treating Git worktrees and app-layer `Allow`/`Deny`/`Confirm` enums as OS kernel sandboxing.
* Missing native `ACP` server mode limiting IDE and orchestrator attachment.
* File-only undo snapshots drifting out of sync with conversation history and SQLite state.

---

## Primary Sources

* [tailcallhq/forgecode GitHub repository](https://github.com/tailcallhq/forgecode)
* [ForgeCode ACP Feature Request (Issue #2968)](https://github.com/tailcallhq/forgecode/issues/2968)
* [ForgeCode Releases (`v2.14.0`)](https://github.com/tailcallhq/forgecode/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
