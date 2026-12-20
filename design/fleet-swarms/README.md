# Multi-Agent Fleet Swarms and Loop Orchestrators

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 46 fleet orchestrators, multi-agent swarm coordinators, autonomous loop runners, and ticket-to-PR engines
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, Go, TypeScript, and Python orchestrators over worktrees, `tmux`, containers, MCP, and ACP
* **Sharbh Verdict:** **Supersede**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Strong | Most swarm coordinators, loop runners, and ticket dispatchers expose CLI drivers. |
| **TUI** | Partial | `ralph-tui`, `ccswarm`, `neosh`, `contrabass`, and `yylo` offer terminal boards. |
| **Desktop GUI** | Partial | `orkas`, `aperant`, `automaker`, `dorothy`, `wsp`, and `ralph-desktop` ship GUIs. |
| **IDE** | None | Entries orchestrate external CLIs instead of native code editors. |
| **Web** | Partial | Self-hosted web boards (`delegatus`, `yao`, `paperclip`, `open-swe`) monitor fleets. |
| **Mobile** | Minimal | `yao` and `delegatus` expose responsive web or chat bridges for remote review. |
| **Tablet** | None | No entry provides a dedicated tablet split layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

---

## Core Concepts and Technical Mechanisms

This cluster groups 46 swarm coordinators, autonomous retry loops, and ticket-to-PR runners. Every entry informs Sharbh's native `srx-orchestrate` DAG scheduler, Refinery merge queue, and `srx-oracle` verification loop.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Orkas** | `orkas-ai/orkas` | Unstated | Desktop | Commander agent splits goals across specialists with separate memory and skills. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Aperant** | `andymik90/aperant` | Unstated | Desktop | Runs up to 12 agent terminals with QA loops and merge conflict resolution. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **automaker** | `automaker-org/automaker` | Unstated | Desktop | Converts Kanban cards into isolated worktree runs with tests and commits. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **dorothy** | `charlie85270/dorothy` | Unstated | Desktop | Combines agent orchestration with automations, Kanban boards, and MCP servers. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **WSP** | `wsp-labs/wsp` | Unstated | Desktop / CLI / MCP | Syncs memory, skills, MCPs, and configs across local and cloud workspaces. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **ordewell** | `ordewell/ordewell` | `Apache-2.0` | TypeScript | Turns a goal into editable task plans and checks completion evidence outputs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-agent-orchestrator.json` |
| **Delegatus** | `latand/delegatus` | `MIT` | TypeScript | Local web board drives build and fresh read-only review stages per worktree. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **ivy-tendril** | `ivy-interactive/ivy-tendril` | Unstated | Orchestrator | Drives plan-based lifecycles with verification gates and human checkpoints. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Navide** | `navide-dev/navide` | `MIT` | Python | Orchestrates AI software teams across workflows, context, and human reviews. | `topic-ade.json` |
| **Atlas ADE** | `the-anthropocene/atlas-ade` | `MIT` | Python | Runs each card through worktree, build, separate review, and graph tests. | `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **rookery** | `cchuyong/rookery` | `Apache-2.0` | TypeScript | Coordinates memory-backed agents across worktrees, CLI, desktop, and Slack. | `topic-ade.json` |
| **brainswat-beta** | `brainswat/brainswat-beta` | `Apache-2.0` | Python | Runs three agent CLIs as one cross-host team gated by local test suites. | `topic-ade.json` |
| **Alook** | `alookai/alook` | `Apache-2.0` | TypeScript | Gives local agents persistent handles, inboxes, and shared rooms with people. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-coding-agent.json` |
| **Sno Station** | `sno-ai/sno-station` | `Apache-2.0` | TypeScript | Shares encrypted memory and a mailbox with limit-based cross-vendor handoff. | `awesome-agent-orchestrators.md`, `topic-agentic-coding.json`, `topic-ai-coding-agent.json` |
| **claude_codex_bridge** | `seemseam/claude_codex_bridge` | `NOASSERTION` | Python | Combines multiple vendor CLI agents in one visible collaboration session. | `awesome-agent-orchestrators.md`, `awesome-cli-agents.md`, `topic-coding-agent.json` |
| **ACRYL** | `acryldev/acryl` | `MIT` | TypeScript | Builds plugin-based agentic apps packaged as Blends across desktop and web. | `topic-ade.json`, `topic-agentic-coding.json` |
| **yao** | `yaoapp/yao` | `NOASSERTION` | Go | Self-hosted task board and workspace accessible from desktop, web, and phone. | `topic-coding-agent.json` |
| **ccswarm** | `nwiizo/ccswarm` | Unstated | TUI | Runs role-specialized agent teams inside separate Git worktrees. | `awesome-ade.md` |
| **neosh** | `neoswarm/neosh` | `MIT` | Rust | Lightweight TUI agent orchestrator for terminal power users. | `topic-git-worktree-agent.json` |
| **Concord MCP** | `get-concord-ai/concord-mcp` | `MIT` | TypeScript | Shared MCP protocol for work claims, collision checks, and review handoffs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-agentic-coding.json` |
| **hcom** | `aannoo/hcom` | Unstated | CLI | Lets agents message, observe, and start peer agents across terminal panes. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **buzz** | `block/buzz` | Unstated | Nostr Relay | Gives agents keys and audit trails on a self-hosted Nostr relay channel. | `awesome-agent-orchestrators.md` |
| **crewvela** | `token-hunter/crewvela` | `MIT` | Rust | Desktop multi-agent room with bot chat, templates, Feishu, and handoffs. | `topic-git-worktree-agent.json` |
| **agent-swarm** | `desplega-ai/agent-swarm` | `MIT` | TypeScript | Lead agent delegates work to container workers with schedules and gates. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |
| **ClawTeam** | `hkuds/clawteam` | Unstated | `tmux` / P2P | Agents start teammates and coordinate through file or P2P inboxes. | `awesome-agent-orchestrators.md` |
| **multi-agent-shogun** | `yohey-w/multi-agent-shogun` | Unstated | `tmux` | Three-tier hierarchy runs up to 10 agents over `tmux` without API overhead. | `awesome-agent-orchestrators.md` |
| **NXTG-Forge** | `nxtg-ai/forge-orchestrator` | Unstated | Rust | Single binary runs adversarial verify pipeline with file locks and drift checks. | `awesome-agent-orchestrators.md` |
| **paperclip** | `paperclipai/paperclip` | Unstated | Web / Server | Heartbeat platform assigns tickets to agents under budgets and org charts. | `awesome-agent-orchestrators.md` |
| **Raven** | `evermind-ai/raven` | Unstated | DAG Engine | Plans tasks as DAGs across built-in and third-party ACP or CLI agents. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **ralph-tui** | `subsy/ralph-tui` | Unstated | TUI | Drives one agent through a task list with live terminal progress views. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **ralph-orchestrator** | `mikeyobrien/ralph-orchestrator` | Unstated | Loop Runner | Role-based loop runner repeats tasks until exit criteria pass. | `awesome-agent-orchestrators.md`, `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **ralphex** | `umputun/ralphex` | Unstated | Loop Runner | Runs each plan step in a fresh session with retries, review, and commits. | `awesome-agent-orchestrators.md` |
| **LoopTroop** | `looptroop-ai/looptroop` | Unstated | Web / Worktree | Uses a model council to plan and fresh-context loops to retry failed units. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **YYLO** | `yylo-dev/yylo` | Unstated | CLI / TUI | Enforces typed task boundaries and a risk-based merge queue with receipts. | `awesome-agent-orchestrators.md` |
| **MartinLoop** | `keesan12/martin-loop` | Unstated | Loop Runner | Caps spend, enforces policy, verifies output, rolls back errors, saves receipts. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **nightshift** | `orwa-mahmoud/nightshift` | `MIT` | Rust | Runs autonomous shifts with recovery and per-item evidence receipts. | `topic-agentic-coding.json` |
| **Ralph Desktop** | `liuxiaopai-ai/ralph-desktop` | Unstated | Rust | Visual desktop controller drives iterative brainstorm-to-code agent loops. | `topic-ai-coding-agent.json` |
| **ralph-starter** | `rubenmarcus/ralph-starter` | `MIT` | TypeScript | Pulls project specs from Figma, Linear, Notion, and GitHub into loops. | `topic-ai-coding-agent.json` |
| **.ralph** | `mhwebdevelopment/.ralph` | `MIT` | ADE | Minimal repository listed as an agentic development environment starter. | `topic-ade.json` |
| **open-swe** | `langchain-ai/open-swe` | Unstated | Web / Cloud | Runs Slack, Linear, or GitHub tasks in cloud sandboxes to open draft PRs. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-code-agents.md` |
| **cyrus** | `cyrusagents/cyrus` | Unstated | Issue Runner | Watches tracker issues and starts one isolated Git worktree per ticket. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **no_human** | `no-human-ai/no_human` | Unstated | Issue Runner | Fresh reviewer model refutes completion; tamper guard blocks test deletion. | `awesome-agent-orchestrators.md` |
| **symphony** | `openai/symphony` | Unstated | Task Runner | Converts project work items into isolated autonomous execution runs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Contrabass** | `junhoyeo/contrabass` | Unstated | TUI / Headless | Pulls Linear, GitHub, or local board issues into worktree runs with dashboard. | `awesome-agent-orchestrators.md` |
| **sortie** | `sortie-ai/sortie` | Unstated | Go / SQLite | Single Go binary turns tracker tickets into agent sessions with SQLite state. | `awesome-agent-orchestrators.md` |
| **sentinel** | `axonel/sentinel` | `Apache-2.0` | Rust | Runs agents in isolated worktrees with separate checks and gated merges. | `topic-git-worktree-agent.json` |

---

## Architectural Trade-offs and Limitations

* **Coordination without containment:** Swarm tools coordinate parallel agents over shared repositories yet rarely enforce kernel sandboxes or secret proxies.
* **Noisy token burn:** Unbounded retry loops (`Ralph` variants) inflate spend unless paired with hard budget caps and deterministic stop criteria.
* **Weak evidence integrity:** Most task boards trust self-reported agent prose instead of blind holdout tests and anti-tamper guards (`no_human`).
* **External wrapper dependency:** Almost all entries delegate execution to external CLIs. Crash recovery and PTY lifecycles remain fragile.
* **License opacity:** Twenty-five of 46 repositories lack clear SPDX license declarations in harvest metadata.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Fresh-context build-and-refute stages (`Delegatus`, `no_human`, `ralphex`, `Atlas ADE`) catch regressions that single-pass loops miss.
* File-claim and collision protocols (`Concord MCP`) plus receipt-backed merge queues (`YYLO`, `nightshift`, `MartinLoop`) stabilize parallel merges.
* Budget caps and org-chart gates (`paperclip`, `MartinLoop`) stop runaway retry loops before costs spike.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `srx-orchestrate` DAG:** Executes durable task graphs in pure `MIT` Rust with crash recovery, spend caps, and zero script overhead.
* **Anti-tamper `srx-oracle` gate:** Pairs every task with blind holdout tests, fresh-context critique, and hard blocks on net test reductions.
* **Native file claims and Refinery queue:** Prevents edit collisions across CoW worktrees and merges verified stacks deterministically.
* **Cross-vendor limit failover:** Adapts `Sno Station` style handoffs natively over `ACP v2` with signed `ChangeId` receipts.
* **One daemon across six surfaces:** Exposes fleet boards, approvals, and receipts on CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded autonomous loops without hard token caps, rollback rules, or tamper checks.
* Plain-text agent-to-agent coordination over unauthenticated sockets or untrusted relays.
* Fragile `tmux` hierarchies for swarm state instead of typed SQLite/CRDT DAG state.
* Separate web servers or Python daemons disconnected from the local ADE workspace.

---

## Cross-References

* [Gas Town and Beads Dossier](../gas-town-beads/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [EGM Dossier](../egm/README.md)
* [Verify Specification](../../specs/verify.md)
* [Agent Specification](../../specs/agent.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
