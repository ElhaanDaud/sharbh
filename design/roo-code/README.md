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

## Core Concepts & Technical Mechanisms

Roo Code extended Cline's VS Code agent loop with explicit role-scoped editing modes and automatic shadow-Git checkpointing.

* **Multi-Role Modes (`.roomodes`):** Built-in `Architect`, `Code`, `Ask`, and `Debug` modes plus custom user-defined `.roomodes` files assign distinct system prompts, file-regex write restrictions, and allowed tool sets per role.
* **Shadow Git Repository Checkpoints:** Before file writes or command execution, Roo Code snapshots the workspace into a separate hidden Git repository so users can diff and roll back individual turns without polluting the repo's real commit history.
* **MCP & Model-Agnostic Routing:** Integrates MCP tool servers and routes requests across cloud providers, OpenRouter-style gateways, and local endpoints.

---

## Architectural Trade-offs & Limitations

* **Archived upstream:** Roo Code, Inc. archived/shut down the official VS Code extension on May 15, 2026 while pivoting to cloud tooling (`Roomote`). Depending on an archived extension or fragmented forks risks unpatched bugs.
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
* **Z3-analyzable `Cedar` role policies:** Sharbh compiles role definitions (analogous to `Architect`, `Code`, `Ask`, `Debug`) into `cedar-policy` rules enforced inside the single `AgentPolicyGate` hop in `srx-sandbox`—backed by OS-level `Landlock`/microVM path confinement rather than prompt compliance or JS regex checks.
* **CoW worktrees + `HolisticCheckpoint`:** Instead of copying large monorepos into shadow Git objects on every turn, Sharbh accelerates isolated agent worktrees with APFS `clonefile` / Linux `FICLONE` CoW cloning (`srx-vcs`) and layers a fast shadow-tree `File/Turn Snapshot` beneath two-phase `HolisticCheckpoint` manifests and `jj op undo`.
* **First-party Rust runtime with `SKILL.md`:** Replaces `.roomodes` + archived TypeScript extensions with `srx-agent`, `AGENTS.md`, `.srx/`, and CAS-pinned `SKILL.md` playbooks—zero VS Code dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on an archived extension codebase or unverified downstream forks.
* Enforcing role write scopes purely in TypeScript application code instead of kernel-enforced sandboxes and `Cedar` deny-wins policies.
* Unbounded shadow-Git staging over binary trees without CoW filesystems or ignore/size budgets.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
