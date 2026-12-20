# Roo Code

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [RooCodeInc/Roo-Code](https://github.com/RooCodeInc/Roo-Code)
* **Access & License:** Open-source, **Apache-2.0** *(official VS Code extension archived May 15, 2026; community forks such as `ZooCode` continue)*
* **Language / Stack:** TypeScript VS Code extension (forked historically from Cline)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Roo Code** (`RooCodeInc/Roo-Code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `RooCodeInc/Roo-Code` | SPDX `Apache-2.0` | release `v3.54.0` | stars `24,218` | pushed `2026-05-15` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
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

* **Multi-role modes (`.roomodes`):** Built-in `Architect`, `Code`, `Ask`, and `Debug` modes plus custom `.roomodes` files assign distinct prompts, file-regex write rules, and tool sets per role.
* **Shadow Git checkpoints:** Before file writes or commands, snapshots the workspace into a separate hidden Git repo so users diff and undo individual turns cleanly.
* **MCP and model-agnostic routing:** Connects MCP tool servers and routes requests across cloud APIs, OpenRouter-style gateways, and local endpoints.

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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Role-scoped `.roomodes` cleanly limit what tools and file paths a planning or debugging agent should touch.
* Pre-mutation shadow-Git snapshots give users turn-level undo without contaminating real Git history.
* Model-agnostic configuration avoids vendor lock-in.

### How Sharbh Outperforms or Uses It
* **Z3-analyzable `Cedar` role policies:** Sharbh compiles role definitions (analogous to `Architect`, `Code`, `Ask`, `Debug`) into `cedar-policy` rules enforced inside the single `AgentPolicyGate` hop in `srx-sandbox` — backed by OS-level `Landlock`/microVM path confinement rather than prompt compliance or JS regex checks.
* **CoW worktrees + `HolisticCheckpoint`:** Instead of copying large monorepos into shadow Git objects on every turn, Sharbh accelerates isolated agent worktrees with APFS `clonefile` / Linux `FICLONE` CoW cloning (`srx-vcs`) and layers a fast shadow-tree `File/Turn Snapshot` beneath two-phase `HolisticCheckpoint` manifests and `jj op undo`.
* **First-party Rust runtime with `SKILL.md`:** Replaces `.roomodes` + archived TypeScript extensions with `srx-agent`, `AGENTS.md`, `.srx/`, and CAS-pinned `SKILL.md` playbooks — zero VS Code dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on an archived extension codebase or unverified downstream forks.
* Enforcing role write scopes purely in TypeScript application code instead of kernel-enforced sandboxes and `Cedar` deny-wins policies.
* Unbounded shadow-Git staging over binary trees without CoW filesystems or ignore/size budgets.

---

## Primary Sources

* [RooCodeInc/Roo-Code GitHub Repository](https://github.com/RooCodeInc/Roo-Code)
* [Roo Code Releases (`v3.54.0`)](https://github.com/RooCodeInc/Roo-Code/releases)

---

## Cross-References

* [Kilo Code Dossier](../kilo-code/README.md)
* [Cline Dossier](../cline/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
