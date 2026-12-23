# Orca (`stablyai/orca`)

* **Category:** Track 2 — Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [stablyai/orca](https://github.com/stablyai/orca)
* **Source / Distribution:** [stablyai/orca](https://github.com/stablyai/orca)
* **Source Repository:** Local checkout `./orca/` (`git@github.com:stablyai/orca.git`, commit `b7b7932d24177adf96a6442899034959602ab2e5`, version `1.4.214`; live upstream release `v1.4.315`) — *distinct from `VirtusLab/orca` and GNOME Orca*
* **Access & License:** Open-source, **MIT** (`LICENSE`: `Copyright (c) 2026 Lovecast Inc.`, d/b/a Stably AI; `cloud/` also covered by root `MIT`; private connector servers live in `stablyai/orca-cloud`)
* **Language / Stack:** Electron `45.6.1`, Node `24`, Bun `1.5.0` AOT, React `19.3.1`, Monaco `0.55.1`, `@xterm/xterm` `6.1.0-beta.340` (`34,030` non-test TS/TSX files in `src/`), `30` `.rs` files and `80` C/Obj-C/Swift/Python/PowerShell files in `native/`, `mobile/` (React Native `0.88.2` / Expo `~58.1.3`), `cloud/` (relay, push, wake)
* **Sharbh Verdict:** **Supersede** (clean-room reverse-engineer Orca's worktree, CoW clone, terminal handover, orchestration, and pairing mechanics inside pure-Rust `srxd` + `srx-pty` + `srx-ui` without Electron, Node, or 32 patched npm dependencies)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stablyai/orca` | SPDX `MIT` | release `v1.4.321` | stars `207,599` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Orchestration CLI (`run-create`, `task-create`, `worker-start`, `dispatch`, `gate-create`); renamed `orca-ide` on Linux. |
| **TUI** | None | Desktop/server-first orchestrator; no standalone SSH TUI. |
| **Desktop GUI** | Native (Electron) | Electron `45.6.1` + React `19.3.1` + Monaco + `@xterm/xterm` across macOS, Linux, and Windows. |
| **IDE** | Partial | Embedded Monaco editor, diff comments, and per-worktree Chromium preview; not a full LSP IDE. |
| **Web** | Companion | Remote Orca Server (`RUNTIME_PROTOCOL_VERSION = 3`) and browser relay access. |
| **Mobile** | Companion | `mobile/` React Native `0.88.2` / Expo `~58.1.3` with QR E2EE v2 pairing and push alerts. |
| **Tablet** | Companion | Shares React Native/Expo mobile codebase. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Nested worker depth:** `src/shared/orchestration/workers/nested-worker-depth.ts` caps nested helper fan-out at depth `4` by default.
* **Federated dispatch:** `--on <server>` routes workers onto paired Remote Orca Servers (`RUNTIME_PROTOCOL_VERSION = 3`).
* **Linux binary collision:** Ships CLI alias `orca-ide` on Linux to avoid colliding with GNOME Orca (`/usr/bin/orca`).
* **Hybrid `SKILL.md` stubs:** Checked-in stubs execute `orca skills get <topic>` dynamically against the live binary to prevent flag drift.

---

## Core Concepts and Technical Mechanisms

### Multi-Agent Worktree Isolation & CoW Cloning
* Treats isolated Git worktrees as the primary workspace unit (separate from plain folder workspaces per `AGENTS.md`), pairing each with scoped terminals, browser tabs, diff comments, and card status (`todo | in-progress | in-review | completed`).
* **`native/worktree-cow-clone/main.c`** (`orca-worktree-cow-clone`): accelerates checkout via APFS `clonefile` (macOS) and `FICLONE` reflinks (Linux), rejecting initialized submodules, patching Git index stat fields in place, recomputing the index checksum, and falling back to Git on exit codes `10`/`12`.

### Coordinator / Worker Orchestration & Lifecycle Proof
* Defined across `src/shared/orchestration/`, `src/cli/orchestration/`, and `docs/site/content/docs/cli/orchestration.mdx`:
  * **Run** (`run-create`): durable namespace and coordinator inbox.
  * **Task** (`task-create`/`task-update`): spec, dependencies, and status (`pending | ready | dispatched | completed | failed | blocked`).
  * **Dispatch** (`worker-start`, `dispatch --inject`): requires both `taskId` and `dispatchId` to settle `worker_done`.
  * **Message** (`send`/`check`/`ask`): FIFO mailbox supporting `@all`, `@idle`, `@claude`, `@codex`, `@worktree:<id>`.
  * **Decision gate** (`gate-create`/`gate-resolve`): blocks tasks until resolved (`first-wins`, emitting `answer_conflict` on disagreement).
* Nested workers spawn helpers up to default depth `4` (`src/shared/orchestration/workers/nested-worker-depth.ts`). Lifecycle distinguishes **Settled** (outcome recorded), **Ended** (dormant/resumable), and **Destroyed** (confirmed process exit). Federated `--on <server>` routes workers to paired Remote Orca Servers.
* **Notable omission:** No first-party local worktree merge queue exists — `src/main/github/client/merge/` integrates only with GitHub PR auto-merge metadata.

### Terminal Handover, Sidecar Watcher & Idle Hibernation
* **Two-tier terminal split:** Rust `native/orca-terminal-host` (`v0.2.0`: `serde`, `serde_json`, `libc`) owns raw OS PTYs, 16 MiB write queues, `CMD_FENCED_WRITE` foreground-pgid fences, and `prepareHandover` causal-freeze controller swaps (4 MiB/PTY buffer). Session IDs, `@xterm/headless` VT emulation, and scrollback stay in TypeScript `DaemonServer` (`PROTOCOL_VERSION = 75`) across a `pty-bridge-v1` framed IPC hop.
* **Lockless socket ownership (`src/main/daemon/AGENTS.md`):** bind private `.p<hex>` -> exclusive `link` -> on `EEXIST`, prove incumbent dead by connecting -> atomic `rename` (no sweeper).
* **`native/orca-sidecar`:** Rust FS watcher (`notify` on macOS/Windows, direct `inotify` + `eventfd` on Linux, 50 ms coalescing, shallow `.git` allowlist, delivery-health canary).
* **Two hibernation layers:** idle agent PTY resume (default 30 min) and daemon headless emulator suspend (`60_000 ms`, custom in-memory LZ4 block codec, `25 ms` yield pacer so bulk suspends do not stall Node).

### Pairing, Cloud Relay, Browser, Computer Use & Skills
* **Four modes (`docs/site/content/docs/ways-to-run.mdx`):** local desktop, SSH target, Remote Orca Server (`RUNTIME_PROTOCOL_VERSION = 3`), and `orca.yaml` VM recipes.
* **Pairing & relay (`cloud/`):** QR pairing with revocable per-client device keys (`pairing.device-key.v1`), E2EE v2 (`pairing.e2ee-v2-aes256gcm.v1`), outbound WebSocket relay director/cells, and APNs/FCM push gateway.
* **Browser & Computer Use:** per-worktree Chromium pane with Design Mode + Memory Saver; computer-use sidecar across Swift (macOS), Python (Linux), and 151 KB PowerShell (Windows) offering accessibility-tree snapshot/diff.
* **Hybrid skills (`skills/*/SKILL.md`):** checked-in discovery stubs call `orca skills get <topic>` against the running binary to prevent CLI flag drift (using `orca-ide` on Linux to avoid GNOME Orca `/usr/bin/orca` collision).
* **Dual-channel status (`src/main/agent-hooks/README.md`):** push HTTP hooks + `OSC 7501` PTY fallback.

```mermaid
flowchart LR
    Ui["Electron 45 Desktop + Mobile (Expo)"] --> Daemon["TS DaemonServer (PROTOCOL_VERSION 75)"]
    Daemon --> Pty["Rust orca-terminal-host (prepareHandover)"]
    Daemon --> Watch["Rust orca-sidecar (50 ms coalesce)"]
    Daemon --> Cow["C worktree-cow-clone (clonefile / FICLONE)"]
    Daemon --> Cloud["Relay / E2EE v2 (pairing.e2ee-v2-aes256gcm.v1)"]
```

---

## Release Notes and Feature Evolution

* **Local audited snapshot (`v1.4.214`, `b7b7932d...`):** Shipped Electron `45.6.1`, Node `24`, Bun `1.5.0` AOT, React `19.3.1`, Monaco `0.55.1`, `@xterm/xterm` `6.1.0-beta.340`, `PROTOCOL_VERSION = 75`, `RUNTIME_PROTOCOL_VERSION = 3`, and `orca-terminal-host` `v0.2.0`.
* **Live upstream line (`v1.4.315`, `pushed 2026-12-20`):** Reached `197,486` GitHub stars while keeping `cloud/` relay, push, and wake support under root `MIT`.
* **Multi-mode runtime expansion:** Supports local desktop, SSH target, Remote Orca Server (`--on <server>`), and `orca.yaml` VM recipes alongside React Native `0.88.2` / Expo `~58.1.3` mobile companion apps.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **VM recipes** | `orca.yaml` | Declarative remote/VM execution environment | `srx` sandbox / microVM recipe |
| **Repo rules & skills** | `AGENTS.md`, `skills/*/SKILL.md` | Dynamic stubs execute `orca skills get <topic>` | Canonical `.agents/skills/` + `srx` CLI help |
| **Linux CLI alias** | `orca-ide` | Avoids GNOME Orca `/usr/bin/orca` collision | Collision-free `srx` / `srxd` prefix |
| **Nested worker depth** | `nested-worker-depth.ts` | Default max fan-out depth `4` | `srx-orchestrator` DAG depth limit |
| **Hibernation timers** | Idle PTY resume / emulator suspend | `30 min` PTY resume; `60,000 ms` suspend (`25 ms` pacer, `4 MiB`/PTY handover) | `srx-pty` Rust-native hibernate + handover |
| **Default chat permission** | Bot/chat permission mode | **Full access** default (fail-open POSIX Claude hook) | Fail-closed `Cedar` default (`AirgapLocal`) |
| **Device pairing & E2EE** | `pairing.device-key.v1`, `pairing.e2ee-v2-aes256gcm.v1` | Revocable QR device keys over outbound relay | `iroh` Ed25519 `NodeId` + `srx-relay` |

---

## Developer Workflow Analysis

1. **Worktree-first workspace setup:** Developer creates an isolated Git worktree card (`todo | in-progress | in-review | completed`) backed by APFS `clonefile` or Linux `FICLONE` CoW cloning and in-place index stat patching.
2. **Coordinated worker dispatch:** Coordinator calls `run-create`, `task-create`, and `worker-start` (or `dispatch --inject` and `--on <server>` for remote hosts), enforcing `taskId` + `dispatchId` on `worker_done`.
3. **Mailbox and gate review:** Workers exchange FIFO messages (`@all`, `@idle`, `@claude`, `@codex`, `@worktree:<id>`) and pause at `gate-create` / `gate-resolve` (`first-wins`) until decisions settle.
4. **Crash-safe attach and mobile check:** Daemon suspends idle headless emulators after `60,000 ms`, hands over live PTYs via `prepareHandover`, and sends push alerts to paired mobile apps over E2EE v2 relay.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `197,486` GitHub stars (`stablyai/orca`, live release `v1.4.315`, pushed `2026-12-20`).
* **Bundle/codebase scale:** `34,030` non-test TS/TSX files in `src/`, `30` `.rs` files, `80` C/Obj-C/Swift/Python/PowerShell native files, `32` `patchedDependencies` (`38` patch files), `2,041` lines of blocking-FS allowlists.
* **macOS helper footprint:** `Orca Agents.app` adds `~124 MiB` solely for TCC attribution.
* **Hibernation timers:** Idle agent PTY resume default `30 min`; daemon emulator suspend `60,000 ms` with `25 ms` yield pacer and `4 MiB`/PTY handover buffer.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Default chat permission mode is **Full access**. Prompt-based bot rules lack hard OS enforcement. Plugin `agent.tool.before` blocking works only for Claude Code on POSIX and fails open (`{}`) on timeout/error.
* **CVEs and advisories:** No standalone NVD CVE assigned in local checkout audit (`v1.4.214`) as of `2026-12-20`. Audit flagged plaintext `0600` stdio MCP secret fallback files, `--value-stdin` touching disk briefly on Linux/Windows computer-use, and opt-out PostHog CI telemetry.
* **User/builder pain points:** Linux Electron `--headless` segfaults (forcing Xvfb); Linux `/usr/bin/orca` collides with GNOME Orca; zero local merge queue (`Refinery`).

---

## Architectural Trade-offs & Limitations

1. **Electron + Node footprint & event-loop debt:** Ships Electron `45.6.1`, Node `24`, React `19.3.1`, Monaco, and `@xterm/*` betas across `34,030` non-test TS/TSX files. macOS `Orca Agents.app` adds ~124 MiB solely for TCC attribution. Maintaining responsiveness required 35 `check:*-ratchet` scripts, `2,041` lines of blocking-FS allowlists (`config/main-sync-fs-baseline.txt`, `main-blocking-helper-baseline.txt`, `main-sync-spawn-baseline.txt`), ASCII-only bundle hacks, and Xvfb on Linux because Electron `--headless` segfaults.
2. **Split native/JS terminal & multi-language patch burden:** Keeps PTYs in Rust and VT emulation in TS across 75 wire protocol versions and 32 `patchedDependencies` (38 patch files in `config/patches/`), spanning Rust, C, 4 C++ Windows N-API addons, Obj-C, Swift, Python, and 151 KB PowerShell.
3. **Security & fail-open gaps (`docs/site/content/docs/bots/security.mdx`, `src/main/agent-hooks/README.md`):** Default chat permission mode is **Full access**. Prompt-based bot rules lack hard runtime enforcement. Plugin `agent.tool.before` blocking works only for Claude Code on POSIX and fails open (`{}`) on timeout/error. Stdio MCP secrets fall back to unencrypted `0600` files; `--value-stdin` briefly touches disk on Linux/Windows computer-use.
4. **No local merge queue:** Lacks a sequential verify-before-merge Refinery queue for parallel worktrees.
5. **Private cloud coupling & telemetry:** Connector routing (Slack/Linear/GitHub) and Terraform live in private `stablyai/orca-cloud`; CI builds include opt-out PostHog telemetry.
6. **Binary collision:** Linux `/usr/bin/orca` collides with GNOME Orca screen reader.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Git-worktree-first isolation accelerated by APFS `clonefile` and Linux `FICLONE` CoW cloning; crash-surviving `prepareHandover` PTY swaps and lockless socket ownership; `MIT` client license with `197,486` stars and active `v1.4.315` releases; mobile Expo companion with E2EE v2 QR pairing (`pairing.e2ee-v2-aes256gcm.v1`). |
| **Weaknesses** | Electron `45.6.1`, Node `24`, and `34,030` non-test TS/TSX files inflate memory (`~124 MiB` macOS `Orca Agents.app` helper alone); `32` `patchedDependencies` across 6 native languages; split JS-VT / Rust-PTY IPC across `75` protocol versions; default `Full access` chat permissions and fail-open POSIX-only `agent.tool.before` hook; no local merge queue (`Refinery`); Linux `/usr/bin/orca` name collision. |
| **Opportunities** | Strong developer demand for multi-worktree orchestration with remote/mobile steering; clean-room adoption of CoW clone stat patching, `OSC 7501` dual-channel status hooks, and dynamic `SKILL.md` discovery stubs inside pure-Rust `srxd`. |
| **Threats** | Rapid convergence from Anysphere/Cursor Cloud Agents, Codex App Server, and OpenCode Desktop; private `stablyai/orca-cloud` connector repo limits self-hosted parity; upstream Electron/Chromium security churn and Linux `--headless` segfaults; growing enterprise scrutiny of plaintext `0600` stdio MCP secret fallbacks and PostHog CI telemetry. |

### Strategic Takeaways

* **SO:** Preserve Orca's CoW worktree UX and `prepareHandover` PTY survival while collapsing its multi-language stack into pure Rust (`srxd` + `srx-pty`).
* **WO:** Add the missing sequential local `Refinery` merge queue and single-active-lease SQLite DAG on top of worktree isolation.
* **ST:** Replace default `Full access` and fail-open hooks with fail-closed `Cedar` policies and host credential-injecting egress proxies.
* **WT:** Eliminate private cloud connector dependency and opt-out telemetry via self-hostable `iroh` + `srx-relay` and off-by-default `AdeSpanEvent`.

---

## Competitive Positioning and TCO

| Dimension | Orca (`stablyai/orca`) | Direct Category Rivals (`Conductor`, `Vibe Kanban`, `OpenCode`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `MIT` client; cloud connector pricing `Undisclosed` (`orca-cloud` private) | Mix of free OSS and commercial hosted relays (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | Electron `45.6.1` + `~124 MiB` macOS helper (full RSS `Unmeasured`) | Electron/TS rivals carry heavy runtime overhead (`Unmeasured`) | `<50 MB` `srxd` + `<15 MB` `srx-pty` target |
| **Offline / Air-Gap** | Local worktrees work offline; connectors rely on private `orca-cloud` | Local-first varies; several rely on cloud sync | `AirgapLocal` default + local `srx-relay` option |
| **Extensibility** | Dynamic `SKILL.md` stubs, MCP, `orca.yaml` VM recipes, `32` npm patches | Skills/MCP/ACP vary across orchestrators | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `MIT` root (`cloud/` included); private `stablyai/orca-cloud` | Mixed `MIT`, `Apache-2.0`, and `AGPL-3.0`/`FSL` | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Operator** | Run 5-15 isolated Git worktree agents with reliable terminals and decision gates. | No local merge queue; Electron `--headless` crashes on Linux; multi-language patch drag. | `orca.yaml` VM recipes, mobile QR pairing, and Run/Task/Gate muscle memory. | Native CoW worktrees + `Refinery` merge queue + `<15 MB` crash-surviving `srx-pty`. |
| **Security-Conscious Team** | Steer parallel coding agents across local and remote servers without secret exposure. | Default `Full access` permissions, fail-open Claude hooks, plaintext `0600` MCP secret files. | Private `stablyai/orca-cloud` Slack/Linear/GitHub connector setup. | Fail-closed `Cedar` policy, host egress proxy, and self-hostable `srx-relay`. |
| **Mobile-Assisted Developer** | Monitor blocked workers and approve gates away from the desk. | Requires bundled PostHog opt-out and Expo companion bound to Orca relay. | Paired mobile device keys and push notification wiring. | `srx-mobile` over `iroh` Ed25519 `NodeId` and blind encrypted mailboxes. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue client attaches to daemon Unix socket or pairs with remote server. | Lockless `.p<hex>` `link -> probe -> rename` ownership; `pairing.device-key.v1` revocable QR keys. | Shared-UID local processes without capability tokens can probe sockets. |
| **Tampering** | Malicious repo script or patch modifies worktree index or computer-use stdin payload. | CoW clone rejects initialized submodules; patches Git index stat fields and checksum. | `--value-stdin` briefly touches disk on Linux/Windows computer-use. |
| **Repudiation** | Dispatched worker executes destructive shell steps without tamper-evident log. | Run/Task/Dispatch requires `taskId` + `dispatchId` on `worker_done`. | No append-only hash-chained local audit ledger like `srx-audit.db`. |
| **Information Disclosure** | Agent reads plaintext stdio MCP secrets or CI telemetry sends metadata. | E2EE v2 (`pairing.e2ee-v2-aes256gcm.v1`) encrypts relay traffic. | Plaintext `0600` MCP secret fallback files; opt-out PostHog CI telemetry. |
| **Denial of Service** | Bulk emulator suspend stalls Node event loop or runaway nested helpers spawn infinitely. | `25 ms` yield pacer during `60,000 ms` suspend; default nested depth cap `4`; `16 MiB` PTY write queue. | Electron `--headless` segfaults on Linux; `2,041` lines of blocking-FS allowlists. |
| **Elevation of Privilege** | Bot or plugin runs unsafe tool calls outside expected policy scope. | POSIX-only `agent.tool.before` hook for Claude Code. | Default `Full access` chat mode; hook fails open (`{}`) on timeout or error. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **TS `DaemonServer` crash or restart** | High | Medium | All attached GUI/mobile views | Socket disconnect + `PROTOCOL_VERSION = 75` check | `orca-terminal-host` keeps raw PTYs alive; `prepareHandover` swaps `4 MiB`/PTY buffers. |
| **CoW clone fails on submodules or FS** | Medium | Medium | New worktree creation | `orca-worktree-cow-clone` exit codes `10`/`12` | Automatic fallback to standard `git worktree add`. |
| **Linux Electron `--headless` segfault** | High | Medium | Headless CI or remote server runs | Process SIGSEGV exit | Requires Xvfb wrapper workaround. |
| **Fail-open hook timeout** | High | Low | Host workspace and credentials | Hook timeout/error returns `{}` | Manual recovery; no built-in fail-closed rollback. |
| **Parallel worktree merge conflict** | Medium | High | Landing branch integration | External GitHub PR check only | Manual rebase or PR resolution (no local `Refinery`). |
| **Blocked-FS event-loop stall** | Medium | Medium | UI responsiveness across panes | `35` `check:*-ratchet` scripts and `50 ms` canary | Restart client or wait for Node event loop flush. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Parallel agent operators running `5-15` concurrent Git worktrees, remote devbox engineers, and mobile-assisted leads. Teams also evaluate connectors inside private `stablyai/orca-cloud`. |
| **Positioning & Messaging** | Markets Orca as a worktree-first multi-agent orchestrator with CoW cloning (`clonefile`/`FICLONE`), crash-surviving PTY handover, and E2EE v2 QR mobile pairing. Positions `orca.yaml` for local, SSH, remote server, and VM modes. |
| **Distribution & Acquisition Channels** | Anchored by `200,872` GitHub stars (`stablyai/orca`, `v1.4.316`), Electron desktop installers, and Expo mobile apps. Linux users encounter the `orca-ide` alias due to GNOME Orca collisions. |
| **Pricing, Packaging & Monetization** | Root client and `cloud/` relay ship free under `MIT` (`Lovecast Inc.`, d/b/a Stably AI). Hosted connector pricing for private `stablyai/orca-cloud` remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download starts with local worktree cards (`todo`, `in-progress`, `in-review`, `completed`). Teams expand via `--on <server>` federation, Slack/Linear/GitHub connectors, and mobile push alerts. |
| **Ecosystem, Partnerships & Moats** | Dynamic `SKILL.md` stubs (`orca skills get <topic>`), `OSC 7501` status hooks, and Run/Task/Gate orchestration build operator muscle memory. Private connector integrations lock in team workflows. |
| **Retention, Expansion & Risks** | Mobile QR device keys and `orca.yaml` VM recipes retain users. Electron `45.6.1` overhead (`~124 MiB` macOS helper), `32` npm patches, Linux `--headless` segfaults, fail-open hooks, and missing local `Refinery` create churn risk. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams hit by Linux Electron `--headless` segfaults, missing local merge queues, `/usr/bin/orca` collisions, or default `Full access` security reviews. Position zero-Electron stability and fail-closed defaults as the upgrade trigger.
* **Migration & proof-of-value:** Migrate `orca.yaml` workflows onto `srxd` (`<50 MB` target) and `srx-pty` (`<15 MB` target, `ADR-0002`, `FF-004`) with `srx-orchestrator` DAGs. Pair CoW worktrees with sequential `Refinery` queues, `srx-mobile`, and self-hosted `srx-relay` (`iroh`).
* **Counter-messaging:** Deliver Orca's worktree speed and `prepareHandover` survival without Electron bloat, `32` patched dependencies, or private connector repos. Enforce `Cedar`, `srx-audit.db`, and off-by-default `AdeSpanEvent` under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Orca Effective Today
* Git-worktree-primary workspace model accelerated by APFS `clonefile` / Linux `FICLONE` CoW cloning and in-place Git index stat patching.
* Crash-surviving PTY handover (`prepareHandover` + `CMD_FENCED_WRITE` + lockless `link -> probe -> rename` socket ownership), `orca-sidecar` 50 ms coalesced watcher, Run/Task/Dispatch/Gate orchestration with `Settled`/`Ended`/`Destroyed` proof, dual-channel hooks + `OSC 7501`, and binary-queried hybrid `SKILL.md` discovery stubs.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **One pure-Rust daemon & terminal engine:** Collapses Orca's split JS `DaemonServer` (`@xterm/headless`) + Rust `orca-terminal-host` + ~124 MiB `Orca Agents.app` + `node-pty` into a single crash-isolated Rust `srx-pty` (`portable-pty` + `alacritty_terminal` / optional `libghostty-vt`) with `prepareHandover`, `CMD_FENCED_WRITE`, and lockless socket ownership (`ADR-0002`, `FF-004`) — zero Electron, zero Node, zero 32 npm patches. Core Sharbh code stays `MIT`.
* **Native local Refinery merge queue + Task DAG IR:** Goes beyond Orca's GitHub-only PR metadata with sequential verify-before-merge queues, single-active-lease SQLite claiming, and blind-holdout `srx-oracle` gating.
* **Fail-closed `Cedar` policy instead of default Full Access:** Enforces capability, path, secret, and egress rules uniformly across all agents, OSes, SSH, and WSL via `cedar-policy` + host credential-injecting egress proxy (zero fail-open hooks, zero plaintext `0600` secret files).
* **Pure-Rust cross-platform helpers & `iroh` pairing:** Replaces 6-language native stack (C/C++ addons/Swift/Python/151 KB PowerShell) with shared Rust crates (`srx-computer` in `v0.4.0`, `srx-webview` + `srx-bots` in `v0.2.0`) and uses `iroh` QUIC P2P + self-hostable `srx-relay` (`v0.1.0` `0E` pairing bridge + push) instead of private connector clouds.
* **Three-tier BYO CLI interop & `FencedSessionPivot`:** `v0.1.0` ships ORCA-core desktop, mobile (`srx-mobile`), and relay (`srx-relay`) parity across macOS, Linux, Windows, iOS, and Android (`25` crates). Native `srx-agent` uses `NativeCedar`. API-key CLIs use `ByoProxyInjected` (badged `ToolGate: OsSandboxOnly`). OAuth CLIs require explicit `ByoOAuthEscrow`. Turn-boundary `FencedSessionPivot` switches between structured Chat-UI and interactive `srx-pty`.
* **Zero naming collision & zero default telemetry:** Ships as `sharbh` with local-only `AdeSpanEvent` / OTLP telemetry (off-by-default egress).

### Structural Weaknesses Sharbh Refuses to Inherit
* Electron/Node/React/Monaco/`@xterm` beta footprint and 2,041 lines of blocking-FS debt.
* Split JS-VT / Rust-PTY IPC hop across 75 protocol versions.
* Default `Full access` agent permissions, fail-open POSIX-only tool hooks, and plaintext `0600` secret storage.
* Dependency on private cloud connector repos or bundled PostHog telemetry.

---

## Primary Sources

* [Orca GitHub Repository](https://github.com/stablyai/orca)
* [Orca Releases (`v1.4.315`)](https://github.com/stablyai/orca/releases)
* [Orca Orchestration CLI Docs](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/cli/orchestration.mdx)
* [Orca Bot Security Docs](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/bots/security.mdx)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
