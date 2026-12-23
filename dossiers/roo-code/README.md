# Roo Code

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [RooCodeInc/Roo-Code](https://github.com/RooCodeInc/Roo-Code)
* **Access & License:** Open-source, **Apache-2.0** *(official VS Code extension archived May 15, 2026; community forks such as `ZooCode` continue)*
* **Language / Stack:** TypeScript VS Code extension (forked historically from Cline)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Roo Code** (`RooCodeInc/Roo-Code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `RooCodeInc/Roo-Code` | SPDX `Apache-2.0` | release `v3.54.0` | stars `24,221` | pushed `2026-05-15` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | VS Code extension only; CLI variants moved to downstream forks (`Kilo Code`). |
| **TUI** | None | No standalone terminal interface. |
| **Desktop GUI** | Indirect | Rendered inside the VS Code desktop workbench. |
| **IDE** | Full | Primary VS Code extension (`Apache-2.0`, archived May 15, 2026). |
| **Web** | None | Cloud pivot (`Roomote`) moved outside this archived extension repo. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No TV display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Role definitions (`.roomodes`):** Defines custom modes with distinct prompts, tool allowlists, and file-regex write scopes (`Architect`, `Code`, `Ask`, `Debug`).
* **Downstream continuation:** Community forks such as `ZooCode` and `Kilo Code` (`cp .roomodes .kilocodemodes`) carried forward `.roomodes` concepts after archival.

---

## Core Concepts and Technical Mechanisms

Roo Code extended Cline's VS Code agent loop with explicit role-scoped editing modes and automatic shadow-Git checkpointing.

* **Core task loop (`src/core/task/Task.ts`):** Orchestrates prompt assembly, LLM API requests, and tool execution inside the `VS Code` extension host.
* **System prompt assembly (`src/core/prompts/system.ts`):** Builds role-aware instructions, workspace trees, and tool rules before each turn.
* **Tool-call parsing (`NativeToolCallParser.ts`):** Extracts structured tool invocations and file edits from `TypeScript` provider responses.
* **Custom role modes (`.roomodes`):** Defines `YAML` profiles for `Architect`, `Code`, `Ask`, and `Debug` with per-role prompts, tool allowlists, and file-regex write rules.
* **Workspace access filter (`.rooignore`):** Applies `.gitignore` syntax to block reads, writes, and `@directory` context mentions on secret or build paths.
* **MCP server hub (`src/services/mcp/McpHub.ts`):** Manages external `MCP` servers over `stdio`, `SSE`, and `HTTP` transports and exposes tool schemas to `Task.ts`.
* **Shadow-Git checkpoints:** Snapshots workspace files into a hidden Git repository before each file write or shell command so users inspect diffs and undo turns.
* **Model-agnostic routing:** Connects `OpenRouter`, cloud vendor APIs, and local inference endpoints with per-mode model selection in `JSON` settings.
* **Context mention resolution:** Expands `@directory` and file tokens into prompt attachments filtered through `.rooignore` rules.
* **Downstream fork compatibility:** Preserves `.roomodes` schema portability across `Kilo Code` (`.kilocodemodes`) and `ZooCode` after the `v3.54.0` archive event.
* **Extension host boundary:** Runs role gates, diff views, and shell tools inside `TypeScript` extension APIs rather than OS namespaces or `Cedar` policies.

```mermaid
flowchart LR
    Vsc["VS Code Host (TS Extension)"] --> Mode["Role Engine (.roomodes)"]
    Mode --> Roles["Architect / Code / Ask / Debug"]
    Roles --> Ckpt["Shadow Git Checkpoints"]
    Roles --> Mcp["MCP Servers + Multi-Provider LLM"]
```

---

## Release Notes and Feature Evolution

* **`v3.54.0` (`pushed 2026-05-15`, `24,218` stars, `ARCHIVED`):** Final official VS Code extension release before Roo Code, Inc. archived the repo to pivot toward hosted `Roomote` tooling.
* **Fork ecosystem:** Downstream projects (`Kilo Code`, `ZooCode`) kept the `.roomodes` workflow active outside the archived upstream repo.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Custom role modes** | `.roomodes` | `Architect`, `Code`, `Ask`, `Debug`, file-regex write scopes, tool lists | Compiled `Cedar` role policies |
| **Checkpoints** | Shadow-Git toggle | Automatic pre-mutation hidden Git snapshots | `srx-vcs` CoW + `HolisticCheckpoint` |
| **MCP configuration** | Extension MCP JSON | Registers local `stdio` and remote MCP servers | `srx-mcp` lazy server registry |
| **Provider routing** | BYOK / OpenRouter / local settings | Model-agnostic endpoint selection per mode | `srx-llm` local-first routing |

---

## Developer Workflow Analysis

1. **Role configuration:** Developer defines `.roomodes` with restricted file regexes for planning, coding, and debugging roles.
2. **Plan in `Architect`:** Agent inspects repository context and proposes edits without touching implementation files.
3. **Implement in `Code` / `Debug`:** Developer switches roles so the agent patches files and runs terminal tests within allowed regex scopes.
4. **Turn-level rollback:** Developer inspects diffs from automatic shadow-Git snapshots and rolls back faulty turns without altering real Git history.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `24,218` GitHub stars (`RooCodeInc/Roo-Code`, `v3.54.0`, archived `2026-05-15`).
* **Shadow-Git I/O cost:** Monorepo staging latency and disk overhead remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** `.roomodes` write restrictions run inside TypeScript application code and regex filters rather than OS filesystem namespaces or `Cedar` policies.
* **Archived maintenance risk (pain point):** Upstream archival on `2026-05-15` leaves unpatched bugs and fragmented forks.
* **Large-repo slowdown (pain point):** Shadow-Git staging degrades on monorepos containing large binary or build directories.

---

## Architectural Trade-offs and Limitations

* **Archived upstream:** Roo Code, Inc. archived the official VS Code extension on May 15, 2026 while pivoting to cloud tooling (`Roomote`). Depending on an archived extension or fragmented forks risks unpatched bugs.
* **Shadow-Git I/O overhead:** Full-tree staging inside a shadow Git repository slows down on large monorepos or trees containing sizable binary/build artifacts.
* **Application-level role checks only:** `.roomodes` file/tool restrictions execute inside TypeScript prompt/extension code rather than OS-enforced filesystem namespaces or formally analyzable authorization policies.
* **VS Code host lock-in:** Coupled to VS Code extension APIs and Electron restarts.

---

## SWOT Analysis

* **Strengths:** Popularized `.roomodes` role-scoped prompts (`Architect`, `Code`, `Ask`, `Debug`), pre-mutation shadow-Git checkpoints, model-agnostic routing, `Apache-2.0`, and `24,218` stars (`v3.54.0`).
* **Weaknesses:** **Official repo `ARCHIVED` `2026-05-15`** (pivoted toward cloud `Roomote`); JS/regex role checks only; slow shadow-Git staging on monorepos; VS Code Electron lock-in.
* **Opportunities:** Compiles role-scoped write rules into Z3-analyzable `Cedar` policies and CoW `clonefile`/`FICLONE` snapshots ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Teams staying on the archived extension or fragmented forks (`ZooCode`, legacy `.roomodes`) face unpatched bugs and API drift.

---

## Competitive Positioning and TCO

| Dimension | Roo Code (`v3.54.0`, `ARCHIVED`) | Sharbh `srx-agent` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | `Apache-2.0` (archived) | Active clean-room `MIT` core |
| Idle footprint | VS Code Electron extension | Pure Rust `srx-agent` (`<40 MB` target) |
| Role enforcement | JS regex in extension code | `Cedar` + OS namespaces (`ADR-0007`) |
| Turn checkpoints | Shadow-Git full-tree staging | CoW `clonefile`/`FICLONE` + `jj op undo` |
| Maintenance status | `ARCHIVED` `2026-05-15` | Active `MIT` development |
| Host dependency | VS Code required | Standalone 6-surface ADE |

* **Operational TCO:** Moving off archived extensions onto CoW worktrees removes monorepo shadow-Git stalls and fork-fragmentation maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Role-driven engineer:** Wants strict `Architect`/`Code`/`Ask`/`Debug` write boundaries so planners never patch source files.
* **Monorepo team:** Wants fast turn-level undo without full-tree shadow-Git copies over binary build dirs.
* **Security engineer:** Wants kernel-enforced write scopes instead of TypeScript regex checks.
* **Switching costs:** Low; teams migrating off `.roomodes` map role rules into `Cedar` policies and `SKILL.md` playbooks with zero VS Code lock-in.

---

## STRIDE Threat Model

| Category | Risk in Roo Code (`v3.54.0`) | Mitigation in Sharbh (`srx-sandbox` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Fragmented fork impersonates archived upstream | Official signed `srx` releases |
| **Tampering** | Regex bypass lets `Architect` edit code | Kernel `Landlock`/microVM + `Cedar` deny-wins |
| **Repudiation** | Turn rollback hides pre-fix security failure | Keep `srx-audit.db` strictly append-only |
| **Information Disclosure** | Archived extension exposes unpatched secrets | Active `srx-llm` + host secret proxy |
| **Denial of Service** | Shadow-Git stalls on huge binary trees | CoW `clonefile`/`FICLONE` + size budgets |
| **Elevation of Privilege** | App-level TS check bypassed by shell tool | Enforce OS sandbox above all tools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Archived repo unpatched bug | Security or editor failure | High | `ARCHIVED` status flag | Migrate to active `srx-agent` (`ADR-0006`) |
| Monorepo shadow-Git stall | Slow every-turn snapshot | Medium | Snapshot latency spike | Use CoW worktrees + ignore/size caps |
| JS regex write-scope bypass | Planner edits source code | High | Path policy audit fail | Enforce `Cedar` + OS namespaces (`ADR-0007`) |
| Fork divergence across team | Inconsistent `.roomodes` behavior | Low | Config mismatch | Canonical `.srx/` + `AGENTS.md` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | VS Code developers who want custom `.roomodes` agent roles (`Architect`, `Code`, `Ask`, `Debug`), BYOK/OpenRouter flexibility, and turn-level undo. |
| **Positioning & Messaging** | Role-scoped `Apache-2.0` VS Code agent forked from Cline with pre-mutation shadow-Git checkpoints and model-agnostic MCP routing. |
| **Distribution & Acquisition Channels** | VS Code Marketplace installs, `RooCodeInc/Roo-Code` GitHub (`24,221` stars, `v3.54.0`), and community downstream forks (`Kilo Code`, `ZooCode`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` extension with BYOK LLM spend; Roo Code, Inc. archived the extension on `2026-05-15` to pivot toward commercial hosted `Roomote`. |
| **Sales Motion & Adoption Loop** | Marketplace adoption spread via team `.roomodes` files until upstream archival fragmented users into forks and commercial `Roomote` funnels. |
| **Ecosystem, Partnerships & Moats** | `.roomodes` convention (`cp .roomodes .kilocodemodes`) and broad OpenRouter/MCP compatibility gave strong workflow stickiness across Cline-lineage tools. |
| **Retention, Expansion & Risks** | `ARCHIVED` `2026-05-15` status leaves unpatched bugs, fork drift, slow shadow-Git monorepo runs, Electron/VS Code lock-in, and bypassable TypeScript regex role checks. |

### Sharbh Counter-GTM Playbook

* **Archival and kernel-security wedge:** Target teams stranded on `ARCHIVED` `Roo-Code` (`v3.54.0`) or fragmented forks (`ZooCode`). Eliminate unpatched Electron bugs, shadow-Git monorepo stalls, and JS regex role bypasses.
* **Migration and PoV path:** Translate `.roomodes` files into Z3-analyzable `Cedar` policies and CAS-pinned `SKILL.md` playbooks in `srx-agent` (`<40 MB` target, `ADR-0006`, `ADR-0007`). Replace shadow-Git copies with APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`), `HolisticCheckpoint`, and `jj op undo`.
* **Counter-messaging:** Deliver active `MIT` pure-Rust multi-role agents enforced by `Landlock`/microVM OS sandboxes across 6 native surfaces with zero VS Code dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Role-scoped `.roomodes` cleanly limit what tools and file paths a planning or debugging agent should touch.
* Pre-mutation shadow-Git snapshots give users turn-level undo without contaminating real Git history.
* Model-agnostic configuration avoids vendor lock-in.

### How Sharbh Outperforms or Uses It
* **Z3-analyzable `Cedar` role policies:** Sharbh compiles role definitions (analogous to `Architect`, `Code`, `Ask`, `Debug`) into `cedar-policy` rules enforced inside the single `AgentPolicyGate` hop in `srx-sandbox` — backed by OS-level `Landlock`/microVM path confinement rather than prompt compliance or JS regex checks ([ADR-0007](../../adr/0007-sandbox.md)).
* **CoW worktrees + `HolisticCheckpoint`:** Instead of copying large monorepos into shadow Git objects on every turn, Sharbh accelerates isolated agent worktrees with APFS `clonefile` / Linux `FICLONE` CoW cloning (`srx-vcs`) and layers a fast shadow-tree `File/Turn Snapshot` beneath two-phase `HolisticCheckpoint` manifests and `jj op undo`.
* **First-party Rust runtime with `SKILL.md`:** Replaces `.roomodes` + archived TypeScript extensions with `srx-agent`, `AGENTS.md`, `.srx/`, and CAS-pinned `SKILL.md` playbooks — zero VS Code dependency ([ADR-0006](../../adr/0006-transport.md)).

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on an archived extension codebase or unverified downstream forks.
* Enforcing role write scopes purely in TypeScript application code instead of kernel-enforced sandboxes and `Cedar` deny-wins policies.
* Unbounded shadow-Git staging over binary trees without CoW filesystems or ignore/size budgets.

---

## Primary Sources

* [RooCodeInc/Roo-Code GitHub Repository](https://github.com/RooCodeInc/Roo-Code)
* [Roo Code Releases (`v3.54.0`)](https://github.com/RooCodeInc/Roo-Code/releases)
* [Apache-2.0 License text](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [Kilo Code Dossier](../kilo-code/README.md)
* [Cline Dossier](../cline/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
