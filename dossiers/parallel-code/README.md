# Parallel Code

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [johannesjo/parallel-code](https://github.com/johannesjo/parallel-code)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript**, **Electron**, **SolidJS**, **Git worktrees**, wrapped CLI agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`parallel-code`** (`johannesjo/parallel-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `johannesjo/parallel-code` | SPDX `MIT` | release `v6.0.1` | stars `1,137` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-driven orchestration of external agent CLIs only. |
| **TUI** | None | No SSH or headless terminal multiplexer UI ships upstream. |
| **Desktop GUI** | Native (Electron) | Cross-platform macOS and Linux desktop app; no Windows focus noted. |
| **IDE** | None | Offers inline diff review and change tours, not a full code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Attention-sorted lanes:** Sorts active tasks automatically into `Needs you`, `Stopped`, `Working`, and `In pull request`.
* **Keyboard switching:** Uses `Ctrl+Tab` to jump rapidly across parallel agent sessions.
* **Auto-symlinked ignored dirs:** Symlinks shared ignored folders such as `node_modules` into worktrees to save disk space.
* **Multi-CLI roster:** Runs `Claude Code`, `Codex CLI`, `Gemini CLI`, `OpenCode`, and `Copilot CLI` side by side.

---

## Core Concepts & Technical Mechanisms

Parallel Code (`johannesjo/parallel-code`, `1,131` stars) is an `MIT` Electron and SolidJS desktop orchestrator (`v6.0.1`) that pairs isolated Git worktrees, an attention-sorted task board, inline diff comments, change tours, and one-click merge/PR/discard controls.

* **Isolated Git worktrees:** Provisions a dedicated branch and worktree folder per task automatically.
* **Auto-symlinked `node_modules`:** Links ignored dependency folders across worktrees to cut disk usage and install wait time.
* **State-sorted attention board:** Groups tasks into `Needs you`, `Stopped`, `Working`, and `In pull request` for fast human triage.
* **Rapid keyboard switching (`Ctrl+Tab`):** Cycles directly between live agent sessions without mouse hunting.
* **Inline diff review & change tours:** Reviews base-branch diffs with line comments sent back to agents plus guided change tours.
* **One-click merge / PR / discard:** Finishes completed branches locally, opens pull requests, or deletes worktrees in one action.
* **Multi-CLI support:** Launches `Claude Code`, `Codex CLI`, `Gemini CLI`, `OpenCode`, and `Copilot CLI` concurrently.
* **Electron RAM overhead:** Bundled Chromium and Node.js add heavy memory cost for a worktree and diff manager.
* **Mutable symlink risk:** Symlinking shared `node_modules` lets parallel agents mutate shared packages and break sibling builds.
* **No daemon, sandbox, or parity:** Window-bound lifecycle lacks headless persistence, Windows focus, TUI/Web/Mobile/TV, `Cedar`, and `srx-oracle`.

```mermaid
flowchart LR
    Board["Attention Board (Needs you / Stopped / Working / In PR)"] --> WT["Git Worktree + Shared Symlink (node_modules)"]
    WT --> CLI["Wrapped CLIs (Claude / Codex / Gemini / OpenCode / Copilot)"]
    WT --> Rev["Inline Diff Comments + Change Tours (Ctrl+Tab)"]
    Rev --> Act["One-Click Merge / PR / Discard"]
    Sharbh["Sharbh srxd (CoW Reflink + No Mutable Symlinks + 6 Surfaces)"] -.supersedes.-> Board
```

---

## Release Notes and Feature Evolution

* **`v6.0.1` (verified `2026-12-20`, `1,131` stars):** Active `MIT` release pushed `2026-12-19` across `8` curated agent-tooling lists.
* **Ergonomic focus:** Polished attention-sorted queues, `Ctrl+Tab` switching, and inline change tours.
* **Platform reach:** Targets macOS and Linux Electron desktops.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Ctrl+Tab` | Navigation | Cycles active agent sessions | Unified switcher across 6 surfaces |
| Attention states | Board | `Needs you`, `Stopped`, `Working`, `In PR` | Typed `srx-kernel` DAG lanes |
| Symlinked `node_modules` | Cache | Shared mutable folder link | Isolated `APFS`/`btrfs`/`XFS` CoW clone |
| Inline diff comments | Review | Routes line notes back to agent | `ChangeId`-anchored `srx-review` |
| Change tours | Walkthrough | Explains diff hunks sequentially | Guided tours across all surfaces |
| Merge / PR / discard | Lifecycle | One-click finish or delete | `srx-oracle`-gated Refinery action |

---

## Developer Workflow Analysis

1. **Create task:** Developer opens Parallel Code, picks a CLI (`Claude Code`, `Codex`, `Gemini`, `OpenCode`, or `Copilot`), and spawns a worktree.
2. **Triage by attention:** `Needs you` rises to the top while `Ctrl+Tab` hops rapidly across running sessions.
3. **Review and finish:** Developer inspects diffs, asks for a change tour, leaves line comments, and clicks Merge, PR, or Discard.
4. **Sharbh upgrade:** `<15 MB` `srxd` replaces Electron and mutable symlinks with true CoW clones (`reflink`/APFS), keeps sessions alive across UI crashes, and gates merges with `Cedar` + blind `srx-oracle` across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,131` GitHub stars on `johannesjo/parallel-code`, release `v6.0.1`, pushed `2026-12-19`, SPDX `MIT` (`8` curated lists).
* **CLI coverage:** `5` named coding CLIs (`Claude Code`, `Codex CLI`, `Gemini CLI`, `OpenCode`, `Copilot CLI`).
* **Electron idle RSS:** Exact memory footprint running SolidJS/Chromium plus `5` worktrees remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Mutable symlink contamination (pain point):** One agent updating a package inside symlinked `node_modules` silently breaks or compromises sibling worktrees.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `johannesjo/parallel-code` `v6.0.1` as of `2026-12-20`.
* **Window-bound lifecycle (pain point):** Closing or crashing the Electron window risks interrupting active task state without a decoupled daemon.
* **Unsandboxed host execution (pain point):** External CLIs execute with full ambient host rights and zero `Cedar` policy enforcement.
* **Platform & surface gaps (pain point):** Omits Windows focus, SSH TUI, Web, Mobile, Tablet, and TV.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Crisp attention-sorted task board (`1,131` stars, `v6.0.1`, `MIT`); fast `Ctrl+Tab` session switching; inline diff comments and change tours; one-click merge/PR/discard; `5` CLIs. |
| **Weaknesses** | Electron/Chromium RAM overhead; mutable symlinked `node_modules` cross-contamination; window-bound lifecycle; no Windows focus, TUI, Web, Mobile, TV, sandboxes, or `srx-oracle`. |
| **Opportunities** | Adopting attention-sorted queues and guided change tours atop zero-copy CoW clones (no mutable symlinks) inside `<15 MB` Rust `srxd`. |
| **Threats** | Parallel cache corruption from symlinked dependency folders eroding developer trust in multi-agent builds. |

### Strategic Takeaways

* **SO:** Make attention-sorted lanes (`Needs you`, `Stopped`, `Working`, `In PR`) and `Ctrl+Tab` switching first-class inside `srx-ui`.
* **WO:** Replace mutable `node_modules` symlinks with true copy-on-write reflinks (`APFS`/`btrfs`/`XFS`) inside `srx-vcs`.
* **ST:** Isolate live agent lifetimes inside crash-proof `srxd` + `srx-pty` and gate merges with blind `srx-oracle` proofs.
* **WT:** Never bundle Electron/Chromium simply to manage local worktrees and inline diff comments.

---

## Competitive Positioning and TCO

| Dimension | `Parallel Code` (`v6.0.1`) | `Sculptor` (`v0.50.0`) | `Sharbh` (`srxd` + `srx-vcs`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Electron + SolidJS | Electron + Python | `<15 MB` `srxd` + native UI | Minimal base RSS |
| **Offline / Air-Gap** | Local worktrees | Local + Docker | Full `AirgapLocal` default | Zero Docker needed |
| **Dependency Sharing** | Mutable symlinks | Cached Docker layers | Isolated CoW reflinks | Zero cross-mutation |
| **Surfaces** | Desktop (macOS/Linux) | Desktop (macOS/Linux) | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Multitasker** | Focus only on agents marked `Needs you`. | Electron RAM + no remote mobile check. | Low; standard Git worktrees. | Attention board on 6 surfaces. |
| **Frontend Team Dev** | Reuse `node_modules` cleanly across tasks. | Symlinks corrupt sibling agent builds. | Zero; native CoW reflinks. | Isolated `srx-vcs` CoW clones. |
| **Code Reviewer** | Walk diffs fast with guided change tours. | No blind `srx-oracle` proof check. | Low; standard `ChangeId`/Git. | Tours + `srx-oracle` Refinery. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue task alters symlinked package executable. | None across shared symlink. | Isolated CoW reflinks prevent cross-writes. |
| **Tampering** | One worker mutates shared `node_modules` cache. | Separate source directories only. | Per-worktree CoW isolation + `srx-sandbox`. |
| **Repudiation** | Disputed inline comment or one-click merge. | Local Git history only. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | External CLI reads host credentials. | Standard host permissions. | `Cedar` FS deny + `srx-proxy --broker`. |
| **Denial of Service** | Unbounded Electron tabs exhaust laptop RAM. | Manual discard action. | Pure-Rust `srx-ui` + Broker lease caps. |
| **Elevation of Privilege** | Symlinked postinstall script hits sibling worktree. | None beyond OS user perms. | Disposable `srx-sandbox` per agent worker. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent A upgrades pkg breaking Agent B** | High | High | Corrupted sibling test runs | Build failure | Replace mutable symlinks with CoW clones. |
| **Desktop window crash stops agents** | Medium | Medium | Active sessions interrupted | Exit event | Decoupled `srxd` keeps PTYs alive. |
| **Electron RAM bloat with 8+ tasks** | Low | High | Slow workstation swap | RSS monitor | Pure-Rust `<15 MB` daemon + native UI. |
| **One-click merge ships unverified bug** | High | Medium | Broken `main` branch | CI failure | Blind `srx-oracle` gate ahead of merge. |
| **Windows developer lacks support** | Low | Medium | Platform unavailable | Missing build | Cross-OS pure-Rust `srx` builds. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo multitasking developers and frontend team engineers on macOS or Linux running parallel coding CLIs across Git worktrees. |
| **Positioning & Messaging** | Positions as a fast `MIT` Electron + SolidJS desktop cockpit (`Ctrl+Tab` switching, `Needs you` attention lanes, inline diff comments, and change tours). |
| **Distribution & Acquisition Channels** | Distributes `MIT` desktop releases (`v6.0.1`, `1,137` stars, `8` curated lists) via `johannesjo/parallel-code` and `parallelcode.app`. |
| **Pricing, Packaging & Monetization** | Free `$0` `MIT` open-source Electron desktop app wrapping BYO CLI subscriptions; no paid tier or revenue reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-config desktop pull: select `Claude Code`, `Codex CLI`, `Gemini CLI`, `OpenCode`, or `Copilot CLI`, spawn a worktree with symlinked `node_modules`, and triage `Needs you`. |
| **Ecosystem, Partnerships & Moats** | Supports `5` major coding CLIs and lowers disk churn via auto-symlinked ignored dependency folders plus one-click merge, PR, or discard buttons. |
| **Retention, Expansion & Risks** | Crisp `Ctrl+Tab` ergonomics hook users, while mutable `node_modules` symlinks corrupt sibling builds, Electron crashes kill sessions (`Unmeasured` RSS), and Windows/TUI/Web are absent. |

### Sharbh Counter-GTM Playbook

* Target Parallel Code users hit by sibling `node_modules` symlink corruption, Electron RAM bloat across 8+ tasks, crashed window session loss, or missing Windows, TUI, and Mobile surfaces.
* Migrate worktree fleets into `<15 MB` `srxd` and `srx-pty` (`ADR-0001`), pairing attention lanes (`Needs you`, `Stopped`, `Working`, `In PR`) with crash-proof sessions and `reflink`/`APFS` `srx-vcs` CoW clones.
* Counter Electron worktree wrappers with `ChangeId`-anchored `srx-review` change tours, `srx-sandbox` plus `srx-proxy --broker`, blind `srx-oracle` merge gates, `DSSE` receipts, and an `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes Parallel Code Effective Today

* Makes parallel Git worktrees approachable with one-click merge/PR/discard and `Ctrl+Tab` switching (`1,131` stars, `v6.0.1`, `MIT`).
* Sorts work clearly by human attention (`Needs you`, `Stopped`, `Working`, `In pull request`).
* Closes the review loop with inline diff comments and guided change tours across `5` coding CLIs.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Sub-15 MB daemon + true CoW worktrees:** `srxd` and `srx-vcs` replace Electron and mutable `node_modules` symlinks with instant `reflink`/APFS CoW clones (`ADR-0001`).
* **Crash-isolated lifetimes:** `srx-pty` preserves live agents across UI closes, crashes, and upgrades.
* **Six-surface review + blind proofs:** Delivers attention lanes, `ChangeId` stacked diffs, change tours, `Cedar` policies, and blind `srx-oracle` checks across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron/Chromium overhead for local worktree management and diff inspection.
* Mutable shared symlink caches risking race conditions across parallel agent builds.
* Desktop-locked architecture omitting TUI, Web, Mobile, Tablet, TV, and Windows parity.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Parallel Code.

---

## Primary Sources

* [johannesjo/parallel-code GitHub repository](https://github.com/johannesjo/parallel-code)
* [Parallel Code Releases (`v6.0.1`)](https://github.com/johannesjo/parallel-code/releases)
* [Parallel Code Website](https://parallelcode.app/)

---

## Cross-References

* [dmux Dossier](../dmux/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Orca Dossier](../orca/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
