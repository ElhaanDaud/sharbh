# Emdash

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [generalaction/emdash](https://github.com/generalaction/emdash)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** desktop ADE, local **SQLite** (**Drizzle ORM**), **Monaco** diffs, **SSH/SFTP** remote hosts, **Git worktrees**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`emdash`** (`generalaction/emdash`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `generalaction/emdash` | SPDX `Apache-2.0` | release `v1.2.21` | stars `6,388` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Spawns external agent CLIs inside isolated worktrees; no standalone scriptable daemon CLI focus. |
| **TUI** | None | No SSH or headless terminal-based multiplexer UI ships upstream. |
| **Desktop GUI** | Native | Local-first desktop ADE managing parallel runs across local and SSH-connected repos. |
| **IDE** | Partial | Embeds Monaco diff reviews for inspection and inline feedback; not a full LSP IDE. |
| **Web** | None | No standalone browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Issue-tracker adapters:** Syncs tickets from `Linear`, `GitHub`, `Jira`, `GitLab`, and `Asana` into agent worktree context.
* **Remote SSH/SFTP links:** Drives parallel CLI agents on remote development boxes over SSH and SFTP connections.
* **Provider-agnostic CLIs:** Launches `Claude Code`, `Codex`, `Cursor`, `OpenCode`, and `Amp` using user-supplied accounts.
* **Local-first SQLite state:** Persists workspace metadata, history, and host definitions via Drizzle ORM with zero external backend.

---

## Core Concepts & Technical Mechanisms

Emdash (`generalaction/emdash`, YC W26) is an `Apache-2.0` local-first TypeScript desktop ADE (`6,385` stars) built to run concurrent CLI coding agents in isolated Git worktrees with ticket-to-PR sync and embedded Monaco diffs.

* **Ticket-to-PR pipeline:** Pulls issues directly from `Linear`, `GitHub`, `Jira`, `GitLab`, and `Asana` into isolated agent tasks.
* **Git worktree isolation:** Assigns each ticket and agent run to a dedicated Git branch and worktree to avoid directory overwrites.
* **Embedded Monaco diff review:** Displays side-by-side diffs with inline human feedback before merging changes.
* **Local SQLite (`Drizzle ORM`):** Stores workspace metadata, task history, and remote host configs strictly on disk.
* **Remote SSH/SFTP execution:** Extends parallel worktrees onto remote dev machines over SSH and SFTP links.
* **Provider-agnostic CLI runner:** Drives `Claude Code`, `Codex`, `Cursor`, `OpenCode`, and `Amp` side by side.
* **Zero cloud telemetry requirement:** Keeps chats, diffs, and metadata local without requiring third-party SaaS relays.
* **Single-user SQLite lock-in:** Local SQLite lacks CRDT multiplayer sync across devices or peer reviewers.
* **Tracker token sprawl:** Direct OAuth/API tokens for `5` issue trackers widen host secret exposure without a scoped vault.
* **No sandbox or proof core:** Executes third-party CLIs with ambient permissions and omits `Cedar` policies and blind `srx-oracle` checks.

```mermaid
flowchart LR
    Trackers["Linear / GitHub / Jira / GitLab / Asana"] --> App["Emdash Desktop (TypeScript + Monaco Diff)"]
    App --> DB["Local SQLite (Drizzle ORM)"]
    App --> Local["Local Git Worktrees (Claude / Codex / Cursor / OpenCode / Amp)"]
    App --> Remote["Remote Hosts (SSH / SFTP)"]
    Sharbh["Sharbh srxd (srx-store Loro CRDT + russh/iroh + Cedar)"] -.supersedes.-> App
```

---

## Release Notes and Feature Evolution

* **`v1.2.19` (verified `2026-12-20`, `6,385` stars):** Active `Apache-2.0` YC W26 release with Monaco diff inspection, SSH/SFTP remotes, and `5` tracker adapters.
* **Rapid release cadence:** Pushed `2026-12-20`, adding refinements across multi-agent ticket orchestration.
* **Local-first focus:** Emphasizes zero third-party code hosting while bridging popular cloud issue trackers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Subsystem | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Issue trackers | Integration | `Linear`, `GitHub`, `Jira`, `GitLab`, `Asana` | Least-privilege `Cedar` + keychain adapters |
| SQLite + Drizzle ORM | Persistence | Local single-device DB | `srx-store` durable logs + `loro` CRDT sync |
| Git worktrees | Isolation | One branch/worktree per ticket | CoW worktrees (`srx-vcs`) + `ChangeId` |
| Monaco diff viewer | Review UI | Embedded side-by-side inline notes | Native `srx-editor` + `srx-review` |
| SSH/SFTP hosts | Remote | Runs CLIs on remote boxes | Native `russh` + `iroh` P2P (`srx-net`) |
| External CLIs | Agents | `Claude`, `Codex`, `Cursor`, `OpenCode`, `Amp` | First-party `srx-agent` + optional `ACP v2` |

---

## Developer Workflow Analysis

1. **Ticket selection:** Developer pulls an issue from `Linear`, `GitHub`, `Jira`, `GitLab`, or `Asana` into Emdash.
2. **Worktree dispatch:** Emdash creates a dedicated Git worktree locally or over SSH/SFTP and launches the selected CLI agent.
3. **Monaco review:** Developer inspects embedded Monaco diffs, adds inline notes, and approves PR creation.
4. **Sharbh upgrade:** `srx-store` syncs state across devices via `loro` CRDTs, `srx-net` replaces ambient SSH wrappers with `russh`/`iroh`, and `srx-oracle` validates every ticket fix before merge (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `6,385` GitHub stars on `generalaction/emdash`, release `v1.2.19`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Tracker and CLI breadth:** `5` issue trackers and `5` named CLI agent runners.
* **Desktop idle RSS:** Exact TypeScript plus embedded Monaco memory footprint remains `Unmeasured`.
* **Remote SSH latency:** Concurrent multi-worktree sync latency over SFTP remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Local-first data posture:** Keeps code and SQLite metadata off third-party vendor clouds.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `generalaction/emdash` `v1.2.19` as of `2026-12-20`.
* **Credential sprawl (pain point):** Holding tokens for `Linear`, `GitHub`, `Jira`, `GitLab`, and `Asana` locally widens blast radius without `Cedar` scoping.
* **Ambient host execution (pain point):** Local and SSH worktrees run external CLIs with full user permissions and zero OS sandbox.
* **Single-device lock-in (pain point):** Local SQLite lacks multi-device sync, peer CRDT rooms, TUI, Web, Mobile, Tablet, or TV access.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`6,385` stars, `v1.2.19`, YC W26); `Apache-2.0` license; smooth ticket-to-PR pipeline (`5` trackers); embedded Monaco diffs; local SQLite privacy; SSH/SFTP remote support. |
| **Weaknesses** | Single-user SQLite lacks CRDT multiplayer sync; desktop-only reach (no TUI/Web/Mobile/Tablet/TV); tracker token sprawl; zero OS sandbox, `Cedar` policy, or blind `srx-oracle` proofs. |
| **Opportunities** | Delivering ticket-to-verified-PR ergonomics atop `loro` CRDT sync, `russh`/`iroh` P2P, and `Cedar`-scoped keychain tracker vaults. |
| **Threats** | Native pure-Rust ADEs absorbing ticket-to-worktree flows with lower RSS and full cross-surface parity. |

### Strategic Takeaways

* **SO:** Connect issue trackers to CoW worktrees (`srx-vcs`) and `ChangeId` stacked diffs while syncing task state via `loro` CRDTs (`srx-store`).
* **WO:** Add `russh` and `iroh` P2P transport (`srx-net`) so remote runs work identically on CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0006`).
* **ST:** Isolate tracker OAuth tokens inside OS keychain vaults and enforce `Cedar` taint rules on incoming ticket descriptions.
* **WT:** Never execute ticket-triggered agents directly on ambient host SSH permissions without sandboxes and blind `srx-oracle` checks.

---

## Competitive Positioning and TCO

| Dimension | `Emdash` (`v1.2.19`) | `Orca` / `Vibe Kanban` | `Sharbh` (`srx-store` + `srx-vcs`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | Mixed OSS | `MIT` core (`$0`) | Pure permissive stack |
| **State Sync** | Single-user SQLite | Local DB / server | Durable log + `loro` CRDT | Multi-device E2E sync |
| **Remote Transport** | SSH / SFTP | Local / web | Native `russh` + `iroh` QUIC | Zero-port P2P |
| **Diff Review** | Embedded Monaco | Git diff panels | `srx-editor` + `ChangeId` stacks | Full LSP + proofs |
| **Surfaces** | Desktop GUI + partial CLI | Desktop / Web | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Product Engineer** | Turn a Jira/Linear ticket straight into a reviewed PR. | Must stay on desktop; no SSH TUI or mobile check. | Low; standard Git worktrees. | Six-surface ticket-to-PR + `ChangeId`. |
| **Remote Dev** | Fan worktrees out to beefy SSH servers. | Ambient SSH execution lacks sandboxes. | Low; standard SSH keys. | Native `russh` + `srx-sandbox`. |
| **Security Team** | Bound tracker token exposure across agents. | Five separate OAuth tokens sit in local scope. | Zero; OS keychain integration. | `Cedar`-scoped `srx-proxy --broker`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious public GitHub issue triggers agent task. | Human selects ticket inside UI. | Mark ticket text `TrustRank::UntrustedExternal`. |
| **Tampering** | Compromised agent alters sibling worktree branch. | Dedicated Git worktree per task. | Isolate worktrees inside `srx-sandbox` namespaces. |
| **Repudiation** | Disputed ticket-to-PR edit provenance. | Local SQLite task history. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Agent reads stored Linear/Jira/GitHub tokens. | Local app config scope. | Keep all tracker tokens inside `srx-proxy --broker`. |
| **Denial of Service** | Unbounded parallel CLIs overwhelm SSH host. | Manual user concurrency control. | `srxd` Broker CPU/RAM/worktree lease caps. |
| **Elevation of Privilege** | Prompt injection in ticket runs arbitrary SSH cmds. | Standard user SSH permissions. | Default-deny `Cedar` policies before command exec. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Ticket body injects hostile prompt** | High | High | Unauthorized repo/PR action | Taint tag alert | Require explicit human approval for tainted ops. |
| **Local SQLite corruption loses history** | Medium | Low | Lost task metadata across runs | DB integrity check | Append-only WAL + `loro` CRDT multi-device sync. |
| **SSH drop interrupts active remote agent** | Medium | Medium | Orphans worktree mid-turn | Heartbeat timeout | Crash-isolated remote `srxd` keeps session alive. |
| **Tracker API rate-limit breaks sync** | Low | Medium | Stale ticket status board | HTTP `429` log | Backoff queue with local offline cache. |
| **Ambient token leaked in commit diff** | Critical | Low | External credential compromise | Push secret check | Brokered keys + pre-write `srx-redact`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual product engineers and remote-SSH developers who orchestrate multiple coding CLIs (`Claude Code`, `Codex`, `Cursor`, `OpenCode`, `Amp`) across isolated Git worktrees. |
| **Positioning & Messaging** | Markets Emdash (`generalaction/emdash`, YC W26) as a local-first `Apache-2.0` desktop ADE with zero vendor cloud and direct ticket-to-PR workflows. |
| **Distribution & Acquisition Channels** | Distributes via GitHub releases (`v1.2.21`, `6,388` stars), YC W26 community visibility, and direct `emdash.com` downloads. |
| **Pricing, Packaging & Monetization** | Ships free `Apache-2.0` desktop software (`$0`); users bring their own CLI subscriptions and tracker tokens; commercial ARR and funding remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Product-led self-serve adoption: connect `Linear`, `GitHub`, `Jira`, `GitLab`, or `Asana`, spawn worktrees locally or over SSH/SFTP, and review Monaco diffs. |
| **Ecosystem, Partnerships & Moats** | Integrates five issue trackers and five rival CLI runners atop local SQLite (`Drizzle ORM`). Stored remote host definitions add switching inertia. |
| **Retention, Expansion & Risks** | Desktop-only reach (no TUI, Web, Mobile, Tablet, or TV), single-device SQLite lock-in, and ambient host token risk drive team churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target multi-device engineers and security teams who hit Emdash single-device SQLite lock-in, ambient SSH execution, and five-tracker OAuth token sprawl.
* **Migration & proof-of-value:** Import Git worktrees into `srx-vcs` (`ChangeId` stacks) and sync state via `srx-store` (`loro` CRDT, `ADR-0001`). Move remote runs to `srx-net` (`russh` and `iroh`, `ADR-0006`), and gate merges with `srx-oracle` and `srx-proxy --broker`.
* **Counter-messaging:** Keep ticket-to-PR speed across all six surfaces with `MIT` pure-Rust `srxd`, OS keychain `Cedar` vaults, and zero TypeScript or Monaco bloat.

---

## How Sharbh Surpasses or Uses This

### What Makes Emdash Effective Today

* Connects everyday issue trackers (`Linear`, `GitHub`, `Jira`, `GitLab`, `Asana`) straight to isolated Git worktrees (`6,385` stars).
* Keeps state local-first in SQLite with embedded Monaco diff inspection and zero mandatory vendor cloud.
* Extends parallel agent runs to remote machines over SSH and SFTP.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **CRDT multi-device state (`srx-store`):** Replaces single-user SQLite lock-in with durable logs and `loro` CRDT sync across devices (`ADR-0001`).
* **Native `russh` + `iroh` P2P (`srx-net`):** Handles remote hosts and zero-port E2E access across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV (`ADR-0006`).
* **Capability-scoped trackers and proofs:** Routes tracker tokens through `Cedar` policies and keychain vaults while closing the ticket-to-PR loop with `srx-vcs` CoW worktrees, `srx-editor`, `ChangeId` stacked diffs, and blind `srx-oracle` checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-device SQLite storage preventing multi-device and peer CRDT collaboration.
* Ambient host permissions for issue-tracker tokens and remote SSH agent processes.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Emdash.

---

## Primary Sources

* [generalaction/emdash GitHub repository](https://github.com/generalaction/emdash)
* [Emdash Releases (`v1.2.19`)](https://github.com/generalaction/emdash/releases)
* [Emdash Website](https://emdash.com/)

---

## Cross-References

* [Orca Dossier](../orca/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
