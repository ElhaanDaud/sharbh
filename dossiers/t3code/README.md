# T3 Code

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/pingdotgg/t3code` (`https://t3.codes`, `brew install --cask t3-code`, `npx t3@latest`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript**, **Node.js** WebSocket server (`t3`), **Electron** desktop, **Web** UI, **iOS and Android** apps, **Git worktrees**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pingdotgg/t3code` | SPDX `MIT` | release `v0.1.17` | stars `107,109` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `t3` CLI starts the local WebSocket server and hosts the web client. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI client. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app for macOS, Windows, and Linux. |
| **IDE** | None | Diff viewer and PR actions only; no integrated code editor or LSP client. |
| **Web** | Full | Browser interface syncs identical threads against the host `t3` server. |
| **Mobile** | Native | iOS and Android apps connect over LAN, Tailscale, or T3 Connect. |
| **Tablet** | Partial | Mobile apps operate on tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Lifecycle CLI:** `t3 up [--connect] [--lan] [--yes]`, `t3 serve [--port] [--host 127.0.0.1] [--no-browser]`, `t3 status --json`, and `t3 connect --for <email>` manage local servers and remote pairing.
* **Port and host env vars:** `T3CODE_PORT` defaults to `3773`; `T3CODE_HOST`, `T3CODE_PORT_OFFSET`, and `T3CODE_DEV_INSTANCE` override bindings and multi-instance spacing.
* **Worktree hooks:** Repository `t3.json` defines `runOnWorktreeCreate` and `runOnSettle` hooks alongside isolated `<worktree>/.t3/userdata` state directories.

---

## Core Concepts and Technical Mechanisms

* **Multi-agent thread hub:** Wraps `Claude Code`, `Codex`, `Cursor`, `Grok Build`, and `OpenCode` in one workspace with mid-thread model swaps.
* **Backend server (`apps/server`):** Runs a `Node.js` `WebSocket` daemon (`t3`) that spawns agent CLIs over `JSON-RPC` on `stdio` and serves static assets.
* **Shared protocol contracts (`packages/contracts`):** Defines `Zod` schemas, `TypeScript` types, and `WebSocket` event payloads shared across all client surfaces.
* **Web and desktop clients (`apps/web`, `apps/desktop`):** Serves a `React` and `Vite` web UI directly in browsers or inside an `Electron` desktop shell.
* **Cross-device live sync:** Streams identical thread state from one `t3` host server to Desktop, Web, `iOS`, and `Android` clients.
* **Lifecycle CLI (`t3`):** Provides `t3 up`, `t3 serve`, `t3 status --json`, and `t3 connect` commands for foreground, daemon, and remote device control.
* **Port and service config:** Reads `T3CODE_PORT` (default `3773`), `T3CODE_HOST`, `T3CODE_PORT_OFFSET`, `T3CODE_DEV_INSTANCE`, and `~/.t3/service.env` overrides.
* **Per-thread Git worktrees:** Isolates threads in separate `Git` worktrees with inline diffs, commits, branch pushes, and `PR` creation.
* **Repository worktree hooks (`t3.json`):** Executes `runOnWorktreeCreate` and `runOnSettle` scripts and stores thread state under `.t3/userdata`.
* **BYO-subscription and telemetry:** Reuses local agent logins and tracks token counts, estimated API cost, cache hits, and provider quotas.
* **Remote transport options:** Connects mobile and remote clients over local `LAN`, `Tailscale`, or the optional `T3 Connect` relay bridge.

```mermaid
flowchart LR
    Clients["Desktop (Electron) / Web / iOS / Android"] --> Relay["LAN / Tailscale / T3 Connect"]
    Relay --> Server["t3 Node.js WebSocket Server (Port 3773)"]
    Server --> Wt["Per-Thread Git Worktrees (t3.json Hooks)"]
    Wt --> Clis["Wrapped CLIs (Claude / Codex / Cursor / Grok / OpenCode)"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.17` (`pushed 2026-12-20`, `106,052` stars, `MIT`):** Active cross-platform release unifying Electron, Web, iOS, and Android clients over the `t3` WebSocket server (`3773`), `T3 Connect` remote pairing, and `t3.json` worktree hooks.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Env / File | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Server startup** | `t3 up`, `t3 serve --port --host --no-browser` | Foreground or daemon mode (`127.0.0.1` safe bind) | Sub-15 MB pure-Rust `srxd` |
| **Remote access** | `t3 up --connect`, `t3 up --lan`, `t3 connect --for <email>` | Enables `T3 Connect` relay or LAN pairing | Zero-SaaS `srx-net` (`iroh` QUIC) |
| **Status inspection** | `t3 status --json` | Prints active environments and daemon state | `srx status --json` |
| **Port overrides** | `T3CODE_PORT`, `T3CODE_HOST`, `T3CODE_PORT_OFFSET` | Default port `3773` | `PortLeaseRegistry` (`srx-vcs`) |
| **Worktree hooks** | `t3.json` (`runOnWorktreeCreate`, `runOnSettle`) | Runs setup/settle scripts per thread worktree | Trust-gated CoW clones (`srx-vcs`) |
| **Thread state** | `<worktree>/.t3/userdata` | Isolated per-worktree state snapshot | ACID `srx-kernel.db` leases |
| **Device policy** | `Require approval for new devices` | Gates new remote clients inside host settings | `Cedar` + signed passkey receipts |

---

## Developer Workflow Analysis

1. **Start host server:** Developer runs `t3 up` interactively or `t3 serve --host 127.0.0.1 --no-browser` over SSH.
2. **Spawn worktree thread:** Developer creates a thread in an isolated Git worktree and swaps between `5` wrapped agent CLIs mid-thread.
3. **Monitor and pair remotely:** Developer checks token/quota telemetry and approves mobile devices through `T3 Connect` verification codes.
4. **Diff and ship:** Developer reviews inline thread diffs, commits changes, pushes branches, and opens PRs from the hub.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `106,052` GitHub stars (`pingdotgg/t3code`, release `v0.1.17`, pushed `2026-12-20`).
* **Integration breadth:** Coordinates `5` external agent CLIs on default WebSocket port `3773`.
* **Runtime footprint:** Electron plus Node.js RSS comparisons against `<15 MB` `srxd` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Repo hook execution:** `t3.json` `runOnWorktreeCreate` and `runOnSettle` hooks lack OS sandbox and `Cedar` capability enforcement.
* **Hosted relay trade-off:** `T3 Connect` routes remote sessions through a hosted `t3.codes` relay instead of direct zero-SaaS P2P links.
* **CLI coupling (pain point):** Wrapping proprietary CLIs breaks when upstream flags or terminal output formats change.
* **Desktop RAM weight (pain point):** Electron and Node.js add high baseline memory overhead on developer laptops.

---

## Architectural Trade-offs and Limitations

* **Electron and Node.js footprint:** Bundled Chromium and a Node.js server incur high base memory cost and slow cold starts on developer laptops.
* **Thin wrapper over vendor CLIs:** Core execution relies on external agent logins and CLI output formats that break when vendor flags shift.
* **Optional hosted relay (`T3 Connect`):** Convenience remote access nudges users toward a hosted bridge instead of pure zero-SaaS P2P networking.
* **No TUI, IDE, or TV surface:** SSH-only work and direct code editing force users back into external editors and shells.
* **No sandbox or proof core:** Lacks default-deny `Cedar` capability policies, disposable worker isolation, and blind `srx-oracle` checks.

---

## SWOT Analysis

* **Strengths:** Unifies `5` popular CLIs with mid-thread model swaps, live Desktop/Web/iOS/Android sync, per-thread Git worktrees, quota telemetry, `MIT` license, and `106,052` stars (`v0.1.17`).
* **Weaknesses:** Heavy `Electron` + `Node.js` footprint; fragile wrapper around upstream CLI flags; unsandboxed `t3.json` hooks; optional hosted `T3 Connect` relay; no TUI/IDE/TV.
* **Opportunities:** Delivers the same multi-surface live hub and worktree workflow with `<15 MB` pure-Rust `srxd` and zero-SaaS `iroh` P2P ([ADR-0001](../../adr/0001-ui.md), [ADR-0006](../../adr/0006-transport.md)).
* **Threats:** Upstream CLI flag or terminal output changes break thin screen-scrape wrappers without warning.

---

## Competitive Positioning and TCO

| Dimension | T3 Code (`v0.1.17`) | Sharbh `srxd` + `srx-net` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `Apache-2.0` core (`ADR-0019`) |
| Idle footprint | `Electron` + `Node.js` server (`unmeasured`) | Target `<15 MB` pure-Rust `srxd` |
| Remote transport | LAN / Tailscale / hosted `T3 Connect` | Zero-SaaS `iroh` QUIC + passkeys |
| Hook security | Unsandboxed `t3.json` scripts | Trust-gated `Cedar` + `srx-sandbox` (`ADR-0007`) |
| Budget control | Passive usage/quota charts | Hard Task DAG spend breakers |
| Surface coverage | Desktop, Web, iOS, Android | All 6 surfaces incl. TUI, IDE, TV |

* **Operational TCO:** Eliminating Chromium/Node overhead and hosted connect bridges lowers laptop RAM pressure and removes external relay dependencies.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-CLI engineer:** Wants Claude Code, Codex, Cursor, Grok Build, and OpenCode inside one thread hub with mid-thread model swaps.
* **Mobile operator:** Wants live desktop thread diffs and device approvals on iOS and Android without complex VPN setup.
* **Security team:** Wants trust-gated worktree hooks and hard spend caps instead of passive charts and unsandboxed scripts.
* **Switching costs:** Low; migrating off `t3code` keeps BYO-provider freedom and worktree-per-thread ergonomics with zero SaaS lock-in.

---

## STRIDE Threat Model

| Category | Risk in T3 Code (`v0.1.17`) | Mitigation in Sharbh (`srx-net` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unauthorized client pairs via hosted relay | Passkey-signed device approval + `iroh` E2EE |
| **Tampering** | Malicious repo `t3.json` hook runs on create | Fail-closed repo trust gate + `srx-sandbox` |
| **Repudiation** | Disconnected CLI logs across 5 wrapped tools | Unified `blake3` ledger in `srx-audit.db` |
| **Information Disclosure** | Hosted `T3 Connect` metadata exposure | Direct zero-SaaS P2P `iroh` QUIC transport |
| **Denial of Service** | `Electron` + `Node.js` + runaway CLI spend | `<15 MB` `srxd` + hard Task DAG spend caps |
| **Elevation of Privilege** | `runOnWorktreeCreate` runs with host rights | Default-deny `Cedar` capability boundary |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Upstream CLI flag change | Wrapped thread fails mid-run | Medium | Subprocess parse error | Native `srx-llm` + `ACP` contracts (`ADR-0006`) |
| Malicious `t3.json` hook | Arbitrary code on worktree create | High | Untrusted repo hook check | Require signed trust grant + sandbox |
| Hosted relay outage | Remote mobile steering drops | Medium | WebSocket disconnect | Direct `iroh` QUIC P2P mesh |
| Heavy Electron RAM spike | Sluggish multi-thread laptop | Low | RSS monitor alert | Native `gpui` `srx-ui` (`ADR-0001`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets multi-agent power users and mobile-supervising developers running `Claude Code`, `Codex`, `Cursor`, `Grok Build`, and `OpenCode` in parallel worktrees. |
| **Positioning & Messaging** | Positions as a BYO-subscription, `MIT` multi-agent thread hub (`v0.1.17`, `107,109` stars) unifying Desktop, Web, iOS, and Android without new AI billing. |
| **Distribution & Acquisition Channels** | Distributes via `pingdotgg/t3code` on `GitHub`, `t3.codes`, `brew install --cask t3-code`, `npx t3@latest`, mobile app stores, and `Ping` community reach. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT` with BYO vendor logins; `T3 Connect` relay and commercial roadmap monetization remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers run `t3 up`, connect existing CLI logins on port `3773`, spin per-thread worktrees via `t3.json`, and pair phones with `t3 connect`. |
| **Ecosystem, Partnerships & Moats** | Built on fast `5`-CLI aggregation, mid-thread model switching, inline diff and PR workflows, and cross-device live thread sync over `LAN`, `Tailscale`, or `T3 Connect`. |
| **Retention, Expansion & Risks** | Expands across mobile companion supervision; risks include `Electron` plus `Node.js` RAM bloat, fragile upstream CLI flag breaks, and unsandboxed `t3.json` hooks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target multi-CLI developers hitting `Electron`/`Node.js` memory bloat, broken upstream CLI flags, or missing SSH `TUI` and `IDE` surfaces on `t3code`.
* **Migration & proof-of-value:** Move `t3.json` worktree workflows to trust-gated `srx-vcs` CoW clones, sub-15 MB `srxd`, `iroh` QUIC `srx-net` (`ADR-0006`), `Cedar` sandboxes (`ADR-0007`), and `gpui` `srx-ui` (`ADR-0001`).
* **Counter-messaging:** Deliver the same BYO freedom and six-surface live sync under `Apache-2.0`. Add hard `srx-kernel` spend breakers without `T3 Connect` relay exposure or `Electron` overhead. See [design/t3code.md](../../design/t3code.md).

---

## How Sharbh Surpasses or Uses This

### What Makes T3 Code Effective Today

* Unifies five popular agent CLIs (Claude Code, Codex, Cursor, Grok Build, OpenCode) with mid-thread model swaps.
* Keeps Desktop, Web, iOS, and Android synchronized to one host server with clean usage and quota metrics.
* Pairs per-thread Git worktrees with inline diffs and fast commit/PR buttons.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Checkpoint `0J` T3 Code parity (`FF-187`–`FF-194`):** Sharbh `v0.1.0` ships `srx up`/`serve`/`status`/`connect`, Thread Hub, mid-thread model swaps, prompt queues, turn checkpoints, worktree commit/push/PR drafts, fail-closed `t3.json` import, and default-on device approval.
* **Sub-15 MB pure-Rust daemon:** `srxd` and `srx-web` replace Electron and Node.js across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV ([ADR-0001](../../adr/0001-ui.md)).
* **Zero-SaaS P2P networking:** `srx-relay` uses `iroh` QUIC relays and passkeys. It removes external Tailscale setup and hosted connect bridges.
* **Typed usage and budget gates:** `srx-kernel` tracks token costs, cache hits, and quota caps as hard Task DAG budgets, not passive charts ([ADR-0006](../../adr/0006-transport.md)).
* **Full ADE and safety core:** `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` sandboxes, and `srx-oracle` replace thin CLI wrappers ([ADR-0007](../../adr/0007-sandbox.md)).

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron and Node.js runtime stacks for a multi-agent control hub.
* Fragile screen-scrape wrappers around proprietary agent CLIs that change frequently.
* Hosted remote-connect bridges as the default alternative to true P2P mesh links.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from T3 Code.

---

## Primary Sources

* [pingdotgg/t3code GitHub Repository](https://github.com/pingdotgg/t3code)
* [T3 Code Official Website](https://t3.codes)
* [T3 Code Releases (`v0.1.17`)](https://github.com/pingdotgg/t3code/releases)

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
