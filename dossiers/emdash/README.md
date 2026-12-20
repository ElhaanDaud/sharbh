# Emdash

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/generalaction/emdash` (`https://emdash.com`, YC W26)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** desktop ADE, local **SQLite** (Drizzle ORM), **SSH/SFTP** remote hosts, **Git worktrees**, issue-tracker adapters
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `generalaction/emdash` | SPDX `Apache-2.0` | release `v1.2.19` | stars `6,385` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs external agent CLIs inside isolated worktrees; no standalone scriptable daemon CLI focus. |
| **TUI** | None | No SSH or headless terminal-based multiplexer UI. |
| **Desktop GUI** | Native (desktop shell) | Local-first ADE for parallel agent runs across local and SSH-connected repos. |
| **IDE** | None | Focuses on tickets, worktrees, terminals, and diffs rather than a full code editor or LSP host. |
| **Web** | None | No standalone browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Ticket-to-PR pipeline:** Pulls issues from **Linear**, **GitHub**, **Jira**, **GitLab**, and Asana directly into agent task context.
* **Local SQLite state:** Persists workspace metadata, task history, and host connections in a local SQLite database via Drizzle ORM.
* **Git worktree isolation:** Assigns each ticket and agent session to a dedicated Git branch and worktree to prevent branch collisions.
* **Remote SSH/SFTP boxes:** Connects to remote development machines over SSH and SFTP to drive parallel agents on remote codebases.
* **Provider-agnostic CLIs:** Executes agents such as Claude Code, Codex, and Cursor across user-supplied model providers.

---

## Architectural Trade-offs and Limitations

* **Single-user SQLite lock-in:** Local SQLite with Drizzle ORM lacks CRDT multiplayer sync across devices or peer reviewers.
* **Desktop-only surface:** Users lack TUI, Web (`wasm32`), Mobile, Tablet, and TV access to active ticket runs.
* **External credential sprawl:** Direct OAuth/token adapters for Linear, GitHub, Jira, and GitLab widen local secret exposure without a scoped vault or `Cedar` policy.
* **No sandboxed execution core:** Remote SSH boxes and local worktrees execute third-party agent CLIs with ambient user permissions.
* **No integrated editor or proofs:** Lacks `ropey` editing, `ChangeId` stacked diffs, Task DAG IR budgets, and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Emdash Effective Today

* Connects everyday issue trackers (Linear, GitHub, Jira, GitLab) straight to isolated agent worktrees in one ticket-to-PR flow.
* Keeps app state local-first in SQLite with zero mandatory cloud account.
* Extends parallel worktrees beyond localhost through SSH and SFTP remote host links.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **CRDT and pure-Rust state:** `srx-store` pairs local durable logs with `loro` CRDT sync across devices. This removes single-machine SQLite lock-in.
* **Native `russh` plus `iroh` P2P:** `srx-net` handles remote SSH hosts and zero-port E2E P2P device access across all six surfaces.
* **Capability-scoped tracker adapters:** External Linear, GitHub, Jira, and GitLab sync runs through least-privilege `Cedar` policies and OS keychain vaults.
* **End-to-end Rust ADE:** `srx-vcs` CoW worktrees, `srx-editor`, `ChangeId` stacked diffs, and blind `srx-oracle` proofs close the loop from ticket to verified PR.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-device SQLite storage that prevents multi-device and peer CRDT collaboration.
* Ambient host permissions for issue-tracker tokens and remote SSH agent processes.
* Desktop-only reach with zero TUI, Web, Mobile, Tablet, or TV support.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Emdash.

---

## Cross-References

* [Orca Dossier](../orca/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
