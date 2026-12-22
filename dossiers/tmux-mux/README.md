# Terminal Multiplexers and Session Daemons

* **Category:** Section 1. Agentic Terminals, Multiplexers and Persistent Session Daemons
* **Cluster Scope:** 39 terminal multiplexers, session daemons, and agent-aware terminal frontends
* **Access & License:** Mixed permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, Go, TypeScript, Zig, and native macOS shells over `tmux` or custom PTY daemons
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [mixpeek/amux](https://github.com/mixpeek/amux) | [asheshgoplani/agent-deck](https://github.com/asheshgoplani/agent-deck) | [kbwo/ccmanager](https://github.com/kbwo/ccmanager) | [codeaholicguy/ai-devkit](https://github.com/codeaholicguy/ai-devkit)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mixpeek/amux` | SPDX `NOASSERTION` | release `v0.9.108` | stars `596` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Most tools expose session launch, attach, status, or JSON control commands. |
| **TUI** | Strong | Terminal tools dominate this cluster via `tmux` wrappers or native split panes. |
| **Desktop GUI** | Partial | Several entries add native macOS, cross-platform, or web-wrapped desktop clients. |
| **IDE** | None | No entry provides a full rope-based code editor with LSP and DAP diagnostics. |
| **Web** | Partial | A subset serves browser dashboards or PWA views over local daemon sockets. |
| **Mobile** | Partial | Companion phone apps and push alerts cover remote approvals on select tools. |
| **Tablet** | Minimal | Only `mixpeek/amux` and responsive web grids mention iPad or tablet views. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Checked-in workspace manifests:** Tools like `summon` (`.summon`) and `tmux-ide` (`ide.yml`) spin repeatable multi-agent split layouts from repository files.
* **Waiting-agent counters:** `agent-session-manager-desktop` and `agent-manager` surface live attention badges (`working`, `blocked`, `idle`) and allow sending prompts without attaching panes.
* **Opt-in MCP steering:** `ReevesAgents` exposes an MCP server letting one supervisor agent spawn, read, steer, and stop sibling `tmux` sessions.
* **Inline terminal diff comments:** `agent-manager` feeds line-level terminal diff review comments straight back into the active agent prompt.

---

## Core Concepts and Technical Mechanisms

This cluster groups 39 tools that supervise multiple terminal coding agents in parallel. Every entry informs the clean-room `srx-pty` daemon and `srx-ui` multiplexer design.

```mermaid
flowchart LR
    Layout[".summon / ide.yml Layout"] --> Mux["Multiplexer UI (TUI / GUI / Web)"]
    Mux --> Tmux["External tmux / PTY Sessions"]
    Tmux --> Scrape["Prompt / Escape State Scraper"]
    Scrape --> Badges["Status Counters (working / blocked / idle)"]
    Badges --> Steer["Prompt Inject / MCP Steer / Diff Comment"]
    Steer --> Tmux
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **agent-deck** | `asheshgoplani/agent-deck` | Unstated | TUI | Single TUI tracks live status and resume state across four agent CLIs. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `awesome-cli-coding-agents.md` |
| **agent-manager** | `yoanwai/agent-manager` | Unstated | TUI / `tmux` | Runs unmodified CLIs in optional worktrees and sends diff line comments back. | `awesome-ade.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **ccmanager** | `kbwo/ccmanager` | Unstated | TUI | Copies active session state into new Git worktrees on switch. | `awesome-ade.md` |
| **amux (andyrewlee)** | `andyrewlee/amux` | `MIT` | Go | Minimal TUI starts parallel coding agents inside separate Git worktrees. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **amux (mixpeek)** | `mixpeek/amux` | Unstated | Web / Native / `tmux` | Pairs `tmux` sessions with a task board, schedules, and Apple clients. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **repomon** | `alihamzaazam/repomon` | Unstated | Rust / `tmux` | Supervises fleets across many repositories with phone-side approvals. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **MulmoTerminal** | `receptron/mulmoterminal` | `MIT` | TypeScript / `tmux` | Serves a browser PTY grid with per-cell worktrees and separate attention states. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-agentic-coding.json`, `topic-git-worktree-agent.json` |
| **flowmux** | `grouzen/flowmux` | `MIT` | Rust | Starts multiple coding agents from one terminal dashboard. | `topic-git-worktree-agent.json` |
| **dsh-tui** | `ccch1mneyyy/dsh-tui` | `MIT` | TypeScript | Provides a mouse-enabled TUI plugin for DSH via single npm install. | `topic-coding-agent.json` |
| **Roamgate** | `powerfooi/roamgate` | `MIT` | Rust | Delivers a browser and PWA client for Herdr with mobile diff review. | `awesome-agent-orchestrators.md`, `topic-git-worktree-agent.json` |
| **Open Walnut** | `evanzhang008/open-walnut` | Unstated | Web / Daemon | Runs per-host daemons that survive SSH drops and show per-session file diffs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **termote** | `alisharjeell/termote` | Unstated | Rust / HTML | Provides a multi-pane workspace with one-click remote access from a phone. | `topic-ade.json` |
| **Calyx** | `yuuichieguchi/calyx` | Unstated | macOS / `libghostty` | Adds an approval inbox, attention sidebar, and in-terminal diff review. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Sikemux** | `nodelike/sikemux` | `MIT` (stated) | Rust | Runs five agent CLIs with per-chat worktrees, browser tabs, and mobile apps. | `awesome-agent-orchestrators.md` |
| **Verde** | `jonathanriche/verde` | `MIT` (stated) | Zig | Combines parallel agent panes with built-in terminal and browser views. | `awesome-agent-orchestrators.md` |
| **Prowl** | `onevcat/prowl` | Unstated | macOS | Shows vertical tabs, a live session canvas, and a command palette. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md` |
| **cornercase-terminal** | `usecornercase/cornercase-terminal` | `Apache-2.0` | Rust | Multiplexes projects, Git worktrees, and coding agents with mouse control. | `topic-git-worktree-agent.json` |
| **termloop** | `feritzcan2/termloop` | `NOASSERTION` | Rust | Lets agents ask peer agents for review and pass task context over worktrees. | `topic-git-worktree-agent.json` |
| **agent-session-manager** | `izll/agent-session-manager` | Unstated | TUI / `tmux` | Groups live `tmux` sessions with fork, diff review, and mobile push alerts. | `awesome-agent-orchestrators.md` |
| **agent-of-empires** | `agent-of-empires/agent-of-empires` | Unstated | TUI / Web | Mirrors TUI sessions into a paired web view for phone access. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `awesome-cli-agents.md` |
| **agent-console** | `buhuipao/agent-console` | Unstated | Rust | Discovers sessions from provider transcripts and resumes native agent UIs. | `awesome-agent-orchestrators.md` |
| **agterm** | `umputun/agterm` | Unstated | macOS | Provides named workspaces, live status dashboards, and a scriptable control API. | `awesome-agent-orchestrators.md` |
| **pando** | `xseman/pando` | Unstated | Go | Keeps per-worktree agents alive across TUI restarts with inline diff review. | `awesome-agent-orchestrators.md` |
| **pohunek** | `zajca/pohunek` | Unstated | Rust | Exposes a JSON CLI over NetBird or Tailscale for cross-host agent control. | `awesome-agent-orchestrators.md` |
| **Rove** | `sma1lboy/rove` | `MIT` | TypeScript | Links a Kanban board to detached worktree sessions and a `rove api` dispatcher. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **Termio** | `termio-sh/termio` | Unstated | Daemon / SSH | Reads agent hook events to mark attention states across local and VPS hosts. | `awesome-agent-orchestrators.md` |
| **tuios** | `gaurav-gosain/tuios` | Unstated | TUI / Daemon | Tiles panes across nine workspaces with remote daemon attach and agent states. | `awesome-agent-orchestrators.md` |
| **termany** | `thinkany-ai/termany` | Unstated | Terminal | Tags pane state from active jobs and tracks diffs, ports, and token cost. | `awesome-agent-orchestrators.md` |
| **thurbox** | `thurbeen/thurbox` | Unstated | TUI | Pairs SSH sessions with inter-session messages and a native review view. | `awesome-agent-orchestrators.md` |
| **Codeman** | `Ark0N/Codeman` | `MIT` | TypeScript | Self-hosted web dashboard that runs coding agent CLIs in persistent tmux sessions and streams the real terminals to any browser or phone: a tile grid... | `awesome-agent-orchestrators.md` (872 stars) |
| **pappardelle** | `chardigio/pappardelle` | `MIT` | TypeScript | TUI that turns a description into a Linear, Jira, or beads issue, a git worktree, a PR, and a Claude Code session beside a companion pane, wired... | `awesome-agent-orchestrators.md` (17 stars) |
| **ai-devkit** | `codeaholicguy/ai-devkit` | `Apache-2.0` | TypeScript | CLI control plane that runs agent sessions in managed tmux, sends prompts and logs to running agents from the terminal or a TUI console, and gives... | `awesome-agent-orchestrators.md` (1,683 stars) |
| **Tortie** | `gregce/tortie` | `Apache-2.0` | TypeScript | Native macOS agent multiplexer with familiar IDE features: all projects in one window, agents that survive restarts, and organized terminal sessions... | `awesome-agent-orchestrators.md` (97 stars) |
| **dev-3.0** | `h0x91b/dev-3.0` | `Apache-2.0` | TypeScript | Mission control for the one-person studio: kanban, git worktrees, and tmux running a fleet of AI coding agents in parallel. Claude Code, Codex, Gemini... | `awesome-agent-orchestrators.md` (341 stars) |
| **agent-session-manager-desktop** | `izll/agent-session-manager-desktop` | `MIT` | Go | Desktop GUI over tmux where each session holds agent and shell tabs with per-tab working directories; waiting agents raise a header counter you can... | `awesome-agent-orchestrators.md` (30 stars) |
| **summon** | `juan294/summon` | `MIT` | TypeScript | Opens a project's agent workspace with one command from a checked-in `.summon` file, as native Ghostty splits or a Rex session with one block per pane... | `awesome-agent-orchestrators.md` (70 stars) |
| **ReevesAgents** | `EschatiaLabs/reevesagents` | `Apache-2.0` | TypeScript | TUI, Web UI, and CLI that run coding CLIs side by side in tmux windows, plus an opt-in MCP server so one agent can spawn, read, steer, and stop the... | `awesome-agent-orchestrators.md` (411 stars) |
| **agent-manager** | `wainmann/agent-manager` | `Apache-2.0` | Go | Live-status tmux TUI with a prompt that lands in the pane without attaching, and in-terminal diff review that sends line comments back to the agent... | `awesome-agent-orchestrators.md` (742 stars) |
| **tmux-ide** | `wavyrai/tmux-ide` | `MIT` | TypeScript | Turns any project into a tmux IDE from a checked-in `ide.yml`, including preset agent-team layouts. | `awesome-agent-orchestrators.md` (587 stars) |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`tmux` supervisor wave (`agent-deck`, `ai-devkit`, `agent-manager`)** | Built live status dashboards (`working`/`blocked`/`idle`) over external `tmux` panes. | Validated fleet attention counters (`ai-devkit` `1,683` stars, `agent-manager` `742` stars). |
| **Checked-in layout manifests (`summon`, `tmux-ide`)** | Launched repeatable split layouts from `.summon` and `ide.yml` repo files. | Standardized onboarding while adding untrusted-script risk. |
| **MCP steering & mobile views (`ReevesAgents`, `Codeman`, `Roamgate`)** | Added MCP sibling steering (`411` stars), browser/PWA PTY grids, and phone approvals. | Proved demand for multi-surface attach beyond single terminals. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Manifest | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.summon` / `ide.yml` | Repo-local | Declares multi-pane split layouts and startup commands (must gate trust). |
| `tmux` socket / passthrough flags | Host env | Controls escape-sequence, Kitty graphics, and OSC marker forwarding. |
| MCP steering endpoints (`ReevesAgents`) | Local server | Lets supervisor agents spawn, read, steer, and stop sibling sessions. |
| **Unified config schema** | Cluster-wide | All `39` tools ship divergent layouts and keymap schemas. |

---

## Developer Workflow Analysis

1. **Boot workspace layout:** Developer runs `summon`, `tmux-ide`, or a TUI dashboard to spawn agent panes.
2. **Watch attention counters:** Operator scans `working`, `blocked`, and `idle` badges across parallel sessions.
3. **Steer without attaching:** User sends prompts or diff-line comments (`agent-manager`) directly into waiting panes.
4. **Supervise remotely:** Companion web/PWA/mobile views (`Codeman`, `Roamgate`, `amux`) relay diffs and approvals.
5. **Manage `tmux` drift:** Team debugs OS `tmux` version skew, dropped OSC markers, and orphaned sockets.

---

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `39` tracked multiplexer repositories (`ai-devkit` `1,683` stars, `agent-manager` `742` stars, `tmux-ide` `587` stars, `ReevesAgents` `411` stars in harvest data).
* **Idle daemon memory:** Sharbh targets `<15 MB` base RSS for `srx-pty` without an external `tmux` server (`Unmeasured` side-by-side matrix against all 39 tools).
* **State-detection error rate:** Heuristic prompt scraping produces false `idle`/`blocked` states whenever agent CLIs change spinner glyphs (`Unmeasured` vs. `OSC 133`/`7501` structured markers).

---

## Security Posture, CVEs, and User Pain Points

* **Unauthenticated local sockets:** Control sockets and web dashboards risk cross-process prompt injection or session hijacking without strong local auth and MLS encryption.
* **Fragile `tmux` version skew:** External `tmux` dependencies break escape-sequence passthrough, Kitty graphics, and OSC shell-integration markers across OS packages.
* **No per-pane sandboxing:** Sharing one host `tmux` server gives every agent pane equal access to SSH agents, keyrings, and repository siblings.
* **Untrusted `.summon` / `ide.yml` risk:** Executing checked-in workspace layout scripts automatically runs arbitrary shell commands unless gated by explicit trust confirmation.

---

## Architectural Trade-offs and Limitations

* **Fragile `tmux` coupling:** Many entries delegate persistence to external `tmux` servers. Escape-sequence drift and shell prompt heuristics cause false idle states.
* **Unverified initial entries:** Fourteen of the initial 29 entries lacked clear SPDX in harvest metadata; all 10 added tail entries carry verified permissive SPDX.
* **Narrow security boundary:** None of these multiplexers enforce default-deny `Cedar` policies, OS-level file confinement, or secret redaction per pane.
* **Fragmented surface coverage:** Most tools cover either SSH TUI or macOS GUI, not desktop, web, mobile, tablet, and TV together.
* **No blind verification or merge queue:** Diff review panels inspect text changes without deterministic holdout tests or conflict-safe merge trains.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Strong attention counters (`working`/`blocked`/`idle`); detached crash survival; checked-in layouts (`.summon`, `ide.yml`); diff-line comments (`agent-manager`); mobile/PWA views. |
| **Weaknesses** | Fragile external `tmux` coupling; heuristic prompt scraping errors; zero per-pane OS sandboxing; unauthenticated local sockets; `14/29` initial entries lacked clear SPDX. |
| **Opportunities** | Native `srx-pty` with `OSC 133`/`7501` and `ACP v2` markers eliminates every `tmux` version-skew and scraping flaw. |
| **Threats** | Single-daemon pure-Rust `srx-pty` + `srx-ui` projects identical live sessions across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV. |

### Strategic Takeaways

* Replace `tmux` and prompt scraping with `<15 MB` pure-Rust `srx-pty` emitting structured `OSC 133`, `OSC 7501`, and `ACP v2` lifecycle events.
* Require explicit user trust approval before running commands from checked-in `.summon` / `ide.yml` style layout manifests.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Mux cluster (`39` repos)** | `MIT`, `Apache-2.0`, `NOASSERTION`, unstated | External `tmux` + TS/Go/Rust UI (`Unmeasured` RSS); offline local | Zero license fee; high `tmux` skew & missing sandbox cost |
| **Standalone `tmux` / `Zellij`** | Permissive OSS | Low TUI overhead; zero built-in agent state or approvals | Extra plugin/bridge scripting overhead |
| **Sharbh (`srx-pty` + `srx-ui`)** | Pure-Rust **`MIT`** daemon | `<15 MB` base `srx-pty`, zero `tmux`; full `Airgap-Local` + `iroh` | Zero license cost; 6-surface attach + `Cedar` per pane |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Fleet operator** | Spot blocked agents fast across dozens of parallel sessions. | Low switching cost: adopt `OSC 133`/`7501` attention badges in `srx-ui`. |
| **SSH / remote engineer** | Detach and resume live sessions cleanly across drops and devices. | Strong pull off fragile `tmux` passthrough to `srx-pty` + `iroh`. |
| **Security-minded team** | Isolate sibling agent panes from SSH agents and host keyrings. | High push off shared `tmux` servers to per-pane `srx-sandbox` + `Cedar`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Mux Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated local sockets allow cross-process session hijack. | Authenticate IPC via `SO_PEERCRED` sockets and cap tokens. |
| **Tampering** | Prompt scraping errors misreport `idle`/`blocked` states silently. | Emit structured `OSC 133`/`7501` + `ACP v2` events in `srx-pty`. |
| **Repudiation** | Steered `tmux` keystrokes leave zero signed action trail. | Record steered actions and approvals in `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Shared `tmux` server exposes SSH agents and sibling repos to all panes. | Confine every pane in its own CoW worktree + `srx-sandbox`. |
| **Denial of Service** | Untrusted `.summon`/`ide.yml` scripts or MCP loops flood panes. | Gate layout commands on user trust + `Cedar` quota limits. |
| **Elevation of Privilege** | One compromised pane reaches all sibling panes and host sockets. | Enforce per-pane `Landlock`/`seccomp`/Seatbelt + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **OS `tmux` update breaks OSC / Kitty** | Medium | High | Terminal probe | Drop `tmux`; ship self-contained pure-Rust `srx-pty`. |
| **Spinner change breaks `idle` detector** | Medium | High | False badge alert | Use structured `OSC 133`/`7501` + `ACP v2` signals. |
| **Checked-in layout runs malicious shell** | Critical | Medium | Trust gate block | Require explicit human confirmation on repo layouts. |
| **One pane steals another pane's secrets** | Critical | Medium | Sandbox audit | Isolate each pane via `srx-sandbox` + host egress proxy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets fleet operators, SSH engineers, and solo studio builders supervising parallel coding agents across `tmux` panes, worktrees, and mobile companion views. |
| **Positioning & Messaging** | Positions across `39` tracked repositories (`ai-devkit` `1,683` stars, `Codeman` `872` stars, `agent-manager` `742` stars) as lightweight status dashboards (`working`/`blocked`/`idle`) over `tmux` or PTYs. |
| **Distribution & Acquisition Channels** | Distributes via individual `GitHub` repos, `npm`/`cargo`/`go` installs, checked-in `.summon` and `ide.yml` repo layouts, and `awesome-agent-orchestrators` lists. |
| **Pricing, Packaging & Monetization** | Ships almost entirely `$0` open-source (`MIT`, `Apache-2.0`, `NOASSERTION`, or unstated SPDX across the `39`-repo cluster; `Undisclosed` commercial tiers). |
| **Sales Motion & Adoption Loop** | Developers launch split panes via `.summon` or `ide.yml`, monitor waiting badges, inject prompts or diff comments without attaching, and open PWA/phone views. |
| **Ecosystem, Partnerships & Moats** | Built around existing `tmux` muscle memory, `Ghostty`/`Rex` splits, `MCP` sibling steering (`ReevesAgents`), and `Linear`/`Jira` issue wiring (`pappardelle`). |
| **Retention, Expansion & Risks** | Expands via shared layout files; risks include `tmux` version skew, spinner-scraping errors, unauthenticated sockets, shared-server SSH key leaks, and `14/29` unverified initial SPDX licenses. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target multi-agent terminal users tired of `tmux` OSC/Kitty passthrough breaks, false `idle` spinner scrapes, unauthenticated sockets, and missing per-pane OS sandboxes across the `39`-repo cluster.
* **Migration & proof-of-value:** Replace `.summon`/`ide.yml` scripts and `tmux` with `<15 MB` `srx-pty` (`FF-TRM-001`, `ADR-0005`) and `OSC 133`/`7501` plus `ACP v2` markers (`ADR-0002`, `ADR-0006`). Run each pane in CoW worktrees and `Cedar` `srx-sandbox` (`ADR-0007`).
* **Counter-messaging:** Project live sessions across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV via `iroh` P2P (`ADR-0001`, `ADR-0008`). Ship clean-room `MIT` code with `srx-audit.db` trails and zero unverified-SPDX baggage.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Per-session attention states (`working`, `blocked`, `idle`) reduce operator fatigue across large fleets.
* Detached daemons keep long agent runs alive after SSH disconnects, laptop sleep, or UI crashes.
* Transcript discovery (`agent-console`), diff-line comments (`agent-manager`), and approval inboxes (`Calyx`) speed daily supervision.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `srx-pty` daemon:** Replaces `tmux` with an `MIT` Rust daemon under `15 MB` base RSS and zero external runtime (`ADR-0005`, `FF-TRM-001`).
* **Structured lifecycle events:** Tracks exact `OSC 133`, `OSC 7501`, and `ACP v2` state transitions instead of fragile prompt scraping (`ADR-0002`, `ADR-0006`).
* **CoW worktrees and policy:** Gives each pane an instant CoW checkout inside a fail-closed `Cedar` and OS sandbox (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **Unified six-surface attach:** Reaches the same live session from CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV via `iroh` P2P (`ADR-0001`, `ADR-0008`).
* **Clean-room license hygiene:** Ships auditable `MIT` Rust code with zero dependency on unstated or custom-licensed repositories.

### Structural Weaknesses Sharbh Refuses to Inherit

* External `tmux` server requirements or shell-wrapper hacks for session persistence.
* Platform lock-in to macOS-only AppKit or single-OS terminal libraries.
* Unauthenticated local sockets or remote relays without end-to-end encryption.
* Review views detached from `ChangeId` stacked diffs and blind `srx-oracle` proofs.

---

## Primary Sources

* [mixpeek/amux](https://github.com/mixpeek/amux)
* [asheshgoplani/agent-deck](https://github.com/asheshgoplani/agent-deck)
* [codeaholicguy/ai-devkit (`Apache-2.0`)](https://github.com/codeaholicguy/ai-devkit)
* [EschatiaLabs/reevesagents (`Apache-2.0`)](https://github.com/EschatiaLabs/reevesagents)
* [wainmann/agent-manager (`Apache-2.0`)](https://github.com/wainmann/agent-manager)

---

## Cross-References

* [Canario Dossier](../canario/README.md)
* [cmux Dossier](../cmux/README.md)
* [dmux Dossier](../dmux/README.md)
* [Zellij Dossier](../zellij/README.md)
* [PTY Specification](../../specs/pty.md)
* [VT ADR](../../adr/0005-vt.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
