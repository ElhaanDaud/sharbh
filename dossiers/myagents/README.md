# MyAgents (`hAcKlyc/MyAgents`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [hAcKlyc/MyAgents](https://github.com/hAcKlyc/MyAgents) | [MyAgents Official Site](https://myagents.io) | [MyAgents Releases](https://github.com/hAcKlyc/MyAgents/releases)
* **Access & License:** Open-source, **`Apache-2.0`** *(formally relicensed to `Apache-2.0` in `v0.6.0` on `2026-12-10`; `LICENSE`, `LICENSING.md`, `NOTICE`, `TRADEMARKS.md`, `THIRD_PARTY_NOTICES.md`; bundled third-party SDKs, runtimes, and skills keep their own terms)*
* **Language / Stack:** **Tauri 2 + Rust + TypeScript** (`24.9 MB` TypeScript, `9.8 MB` Rust, `1.7 MB` JavaScript; `tauri = "=2.11.2"`, `axum 0.8`, `tokio 1.49`, `rustls 0.23.45` + `ring`, `p256`, `jsonwebtoken 11.1`, `minisign-verify`, `tantivy 0.22` + `tantivy-jieba`, `portable-pty 0.8`, `cron 0.15`, plus `esbuild`/Vite/React/CodeMirror/`tsx` sidecar server)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **MyAgents** (`hAcKlyc/MyAgents`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hAcKlyc/MyAgents` | SPDX `Apache-2.0` | release `v0.6.3` | stars `603` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Bundled `myagents` CLI runs `session search`, `session get --around`, task scheduling, `Worker Agent` delegation, `AgentNet` calls, and opt-in token-authorized external CLI access. |
| **TUI** | None | Ships a desktop webview and bundled terminal drawer rather than a standalone multiplexer TUI. |
| **Desktop GUI** | Full | Native `Tauri 2` app for macOS `13+` (Apple Silicon / Intel, with transparent `NSPanel` floating companion via `macos-private-api`) and Windows `10+` (`-setup.exe` / NSIS); experimental Linux build scripts (`build_linux.sh`). |
| **IDE** | Partial | Built-in live Markdown editor (`CodeMirror`), terminal, browser preview, `@` fuzzy file mentions (`fuzzy-matcher`), and `/` Skills; no full LSP or SCIP code IDE. |
| **Web** | Partial | Optional `Space` cloud collaboration (Issues, Space Goals, shared Skills) while execution stays local; local `axum` / `esbuild` server bridge. |
| **Mobile** | Partial | Indirect IM continuity shares the primary chat over `Telegram`, `Feishu`, `DingTalk`, `QQ`, `WeCom`, `WeChat`, and `OpenClaw` npm plugins; no native mobile app ships. |
| **Tablet** | Partial | Same indirect IM continuity path; no dedicated tablet app ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **External Agent CLI guide:** Opt-in token-authorized CLI access lets external coding agents query and trigger MyAgents tasks (`bundled-guides/external-myagents-cli/SKILL.md`).
* **Bundled runtime & build scripts:** Ships `publish_managed_codex_runtime.sh`, `publish_speech_model_set.sh`, `build_linux.sh`, and runtime JS patches (`patch-codemirror-view.mjs`, `patch-react-virtuoso.mjs`, `patch-tauri-events.mjs`).
* **`macos-private-api` Tauri feature:** Enabled in `src-tauri/Cargo.toml` to render transparent `NSPanel` floating companion windows on macOS.
* **Optional `Cuse` desktop control:** Ships a global Skill and CLI for native macOS and Windows UI automation (`prepare:cuse`).
* **Bilingual UI:** Supports `en-US` and `zh-CN` interfaces across desktop screens and settings.

---

## Core Concepts & Technical Mechanisms

* **Zero-token conditional tasks (`Command Detector`):** Cron, interval, and one-shot tasks execute a local check script first and wake the LLM only when `activate` is returned.
* **Dual workspace modes:** Separates `Project workspace` (parallel sessions per folder) from `Agent assistant` (one primary chat shared across desktop and bound IM channels).
* **Sidebar `Worker Agents`:** Configures specialist sub-agents with custom prompts and models, dispatched from the main agent with centralized status tracking.
* **Multi-harness runtime & session handoff:** Runs bundled `Claude Agent SDK` (`0.3.341`), `DeepSeek Harness`, and `Managed Codex` (`0.177.3`), or local `Claude Code CLI`, `Codex CLI`, and `Antigravity CLI` with one-click session handoff.
* **Independent Codex speed control (`v0.6.3`):** Lets operators tune `Codex` speed tiers separately from reasoning effort on the launch page or per session.
* **`AgentNet` E2EE device mesh:** Links macOS and Windows machines under one account via `myagents-agent-network-protocol` (`rustls`, `p256`, `jsonwebtoken`, `minisign-verify`) without SSH tunnels.
* **Plain-file memory & heartbeat:** Stores preferences, proactive check-ins (`HEARTBEAT.md`), and long-term memory (`UPDATE_MEMORY.md`) as editable local workspace files.
* **Standalone `Record` page & local OCR/search:** Captures notes and meeting audio with offline transcription (`sherpa` extraction), offline Office/PDF OCR, and `tantivy` + `tantivy-jieba` full-text search (`Cmd+K` / `Ctrl+K`).
* **Skills, MCP & `OpenClaw` plugins:** Loads `SKILL.md` (`serde_yaml` frontmatter), Claude plugins, `MCP` servers over `STDIO`/`HTTP`/`SSE`, and npm IM channel plugins.
* **Hybrid Tauri + Node/TS stack:** Pairs a `9.8 MB` Rust `Tauri 2` shell with `24.9 MB` TypeScript, `esbuild`-bundled `server`/`bridge`/`cli`, and `portable-pty` terminal access.

```mermaid
flowchart LR
    Human["Desktop UI (Tauri 2) / IM Channels"] --> Core["MyAgents Hybrid Core (Rust + Node/TS)"]
    Core --> Detect["Command Detector (Zero-Token Cron/Interval)"]
    Detect -->|"activate"| Run["Runtimes (Claude SDK / Managed Codex / DeepSeek / CLIs)"]
    Core --> Mem["Plain-File Memory (HEARTBEAT.md / UPDATE_MEMORY.md)"]
    Core --> Search["tantivy + Record OCR / Offline Speech"]
    Core --> Net["AgentNet E2EE Mesh (p256 / rustls)"]
```

---

## Release Notes and Feature Evolution

| Release | Date | Observed Changes | Architectural Impact |
| :--- | :--- | :--- | :--- |
| **`v0.5.18`** | `2026-11-29` | Multi-directory workspace support and stabilized long-chat navigation. | Expanded workspace scope beyond single local folders. |
| **`v0.5.19`** | `2026-12-04` | Local Agent CLI management in runtime menu and tab restore on exit. | Improved desktop continuity across restarts and external CLIs. |
| **`v0.6.0`** | `2026-12-10` | `Agent assistant` unified primary chat, `Worker Agents`, task reporting, and formal switch to `Apache-2.0`. | Re-licensed cleanly to permissive `Apache-2.0` and added multi-agent coordination. |
| **`v0.6.1`** | `2026-12-12` | Updated `Managed Codex` (`0.177.3`), `Claude Agent SDK` (`0.3.341`), and cached Antigravity model-list fallback. | Hardened runtime version parity and degraded-network UX. |
| **`v0.6.2`** | `2026-12-13` | Standalone `Record` page, customizable sidebar, unified Task Center & Agent Settings. | Consolidated voice/note capture and background automation views. |
| **`v0.6.3`** | `2026-12-20` | `Cmd/Ctrl+K` search preview, quote past chats, `session search`/`get --around`, independent Codex speed; removed built-in `CLIProxy` for Antigravity subscriptions and experimental `tool-creator`. | Deepened cross-session recall while retiring risky proxy and toolbox surfaces. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact / Key | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `~/.myagents/` | User-local | Stores local API keys, runtime state, and user configuration (`SECURITY.md`). |
| `HEARTBEAT.md` / `UPDATE_MEMORY.md` | Workspace | Plain-file checklists and long-term memory evolved across sessions. |
| `SKILL.md` (`serde_yaml` frontmatter) | Global / Workspace | Defines reusable workflows, slash commands, and metadata. |
| `Cmd+K` / `Ctrl+K` | Global UI | Opens full-text history search with speaker filter and message preview. |
| `Space` + Arrow keys | Tab bar | Reorders open workspace tabs via keyboard accessibility flow (`v0.6.3`). |
| **Full config schema** | Global / Repo | Complete TOML/JSON preference schema keys remain `Undisclosed` outside source. |

---

## Developer Workflow Analysis

1. **Install native app:** User runs the macOS `.dmg` or Windows `-setup.exe` installer and signs in or configures BYO API keys.
2. **Choose workspace mode:** Operator marks a local folder as `Project workspace` (parallel sessions) or `Agent assistant` (unified desktop + IM chat).
3. **Define tasks and detectors:** User creates Cron/interval/one-shot tasks paired with a local `Command Detector` script that avoids idle LLM wakes.
4. **Handoff or delegate:** Main agent dispatches specialist `Worker Agents`, hands off sessions across `Claude`/`Codex`/`DeepSeek`/`Antigravity`, or calls remote machines over `AgentNet`.
5. **Search and reuse context:** Operator presses `Cmd+K` / `Ctrl+K` (or agents invoke `session search` and `session get --around`) to cite prior turns, notes, or offline recordings.

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `602` GitHub stars, `96` forks, release `v0.6.3`, pushed `2026-12-20` (`Apache-2.0` since `v0.6.0`).
* **Codebase composition (GitHub bytes):** `24.9 MB` TypeScript, `9.8 MB` Rust, `1.7 MB` JavaScript, plus CSS, Python, Shell, PowerShell, HTML, C++, and NSIS packaging scripts.
* **Idle RSS & startup latency:** Head-to-head idle RSS and cold-start measurements comparing hybrid `Tauri 2` + Node/TS sidecar against pure-Rust `gpui` `srx-ui` remain `Unmeasured`.
* **Token savings & benchmark scores:** Exact token savings of `Command Detector` loops and `SWE-bench` resolution scores remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Local credential storage & stale policy table:** API keys live locally in `~/.myagents/`, while `SECURITY.md` still lists only `0.1.x` as supported despite shipping `v0.6.3`.
* **Missing kernel confinement:** Omits OS-enforced `Landlock`/`seccomp`/Seatbelt/microVM sandboxing, Z3-analyzable `Cedar` policies, and a host credential-injecting egress proxy.
* **Expanded hybrid attack surface:** Combines `Tauri 2` webview, `24.9 MB` TypeScript, `esbuild`/Node sidecar, runtime JS patches, `macos-private-api`, and npm `OpenClaw` IM plugins.
* **Plain-file memory poisoning risk:** `v0.6.3` tightened group/DM history isolation, yet editable `HEARTBEAT.md` and `UPDATE_MEMORY.md` lack `TrustRank x ActionRisk` prompt-injection non-amplification.
* **No worktree DAG or blind oracle:** Lacks CoW Git worktree DAGs, `ChangeId` provenance, `HolisticCheckpoint` rollbacks, and `srx-oracle` verification gates.
* **CVE record:** No verified public CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Zero-token `Command Detector` tasks; clean `Apache-2.0` relicensing (`v0.6.0`); fast shipping cadence (`v0.6.3`); `AgentNet` E2EE mesh; `tantivy` search + offline `Record` audio/OCR; unified desktop + IM continuity. |
| **Weaknesses** | Heavy hybrid `Tauri 2` + `24.9 MB` TypeScript + Node/TS sidecar; no Linux GA release; lacks `Landlock`/`Cedar` sandboxing, CoW worktrees, `ChangeId` provenance, and `TrustRank` memory isolation. |
| **Opportunities** | Strong user demand for zero-token conditional triggers, cross-session citation search, and E2EE multi-device handoff outside terminal-only tools. |
| **Threats** | Native pure-Rust ADEs (`srx-ui` + `srxd` + `srx-relay`) deliver lower idle RSS, 3-OS parity (incl. Linux and SSH TUI), and kernel-enforced security without Node/webview overhead. |

### Strategic Takeaways

* Adopt zero-token local condition detectors, plain-file editable memory, and `Cmd+K` cross-session citation search natively in pure-Rust `MIT` crates.
* Replace the hybrid Tauri + Node/TS runtime and npm `OpenClaw` plugins with `gpui` + `Ratatui`, `iroh` E2EE relay, and `Cedar`-gated sandboxes.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **MyAgents (`v0.6.3`)** | `Apache-2.0` (`Tauri 2` + Rust + Node/TS) | Hybrid webview + Node sidecar (`Unmeasured` RSS); local-first with optional `Space` cloud | Free app; BYO API/subscription cost; third-party runtime terms apply |
| **OpenHuman (`openhuman`)** | `GPL-3.0` Rust desktop personal agent | Excluded from Sharbh code reuse due to copyleft | Copyleft licensing barrier for `MIT` products |
| **Sharbh (`srx-ui` + `srxd` + `srx-relay`)** | Pure-Rust **`MIT`** 6-surface ADE | `<50 MB` `srxd` target; native `gpui` + SSH `Ratatui`; full offline `Airgap-Local` | Zero license cost; zero Node/webview bloat; open Git/CRDT formats |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo builder / knowledge worker** | Run recurring background checks without burning idle LLM tokens and resume chats from mobile IM. | Low switching friction: export plain-file `HEARTBEAT.md` / `UPDATE_MEMORY.md` and `SKILL.md` files into `srx-memory`. |
| **Multi-machine operator** | Delegate local tasks between office desktop, laptop, and Windows box without SSH tunnels. | Moderate switching friction: migrate `AgentNet` device pairings to zero-SaaS `iroh` E2EE peers in `srx-relay`. |
| **Security-focused engineering team** | Confine coding agents behind OS sandboxes, `Cedar` rules, and auditable Linux/macOS/Windows builds. | Strong incentive to move off hybrid Node/npm plugins to `MIT` pure-Rust `srx-sandbox` and CoW worktrees. |

---

## STRIDE Threat Model

| Threat | Mechanism in MyAgents | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | External CLI tokens and `AgentNet` peers require careful rotation and key pinning. | Authenticate IPC via `SO_PEERCRED` sockets and E2EE `iroh` node IDs in `srx-relay`. |
| **Tampering** | Untrusted workspace `HEARTBEAT.md` or `UPDATE_MEMORY.md` edits steer future wakes. | Apply `TrustRank x ActionRisk` taint isolation inside `srx-memory`. |
| **Repudiation** | Session logs lack signed `ChangeId` Git provenance receipts. | Bind agent actions and approvals to `ChangeId` and `HolisticCheckpoint` manifests. |
| **Information Disclosure** | API keys in `~/.myagents/` sit outside a host credential-injecting egress proxy. | Strip secrets from child envs and inject only inside `srx-sandbox` egress proxy. |
| **Denial of Service** | Unbounded tasks, Node sidecar spikes, or `OpenClaw` npm plugins stall desktop host. | Enforce Task DAG step limits, SQLite spend breakers, and `wasmtime` fuel caps. |
| **Elevation of Privilege** | Optional `Cuse` desktop control and unsandboxed CLI hooks inherit host user privileges. | Require `Cedar` default-deny gates and OS confinement (`Landlock`/`seccomp`/Seatbelt). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Poisoned `UPDATE_MEMORY.md` hijacks cron wake** | High | Medium | Taint audit alert | Isolate repo-derived memory below user `TrustRank` in `srx-memory`. |
| **npm `OpenClaw` plugin supply-chain compromise** | Critical | Medium | Lockfile / integrity check | Ban unpinned npm plugins; run signed `srx-wasm` extensions. |
| **Stale `SECURITY.md` version scope confuses triage** | Low | Medium | Release checklist | Auto-sync security docs and version metadata via `cargo xtask docs sync`. |
| **Hybrid webview/Node memory spike slows laptop** | Medium | Medium | RSS telemetry | Use native pure-Rust `gpui` + `<50 MB` `srxd` with zero Node sidecar. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo builders, knowledge workers, and multi-machine macOS/Windows operators who run scheduled checks and resume agent chats from mobile IM apps. |
| **Positioning & Messaging** | Markets a local-first `Apache-2.0` desktop assistant (`v0.6.3`, `603` stars) with zero-token `Command Detector` triggers, `AgentNet` E2EE mesh, and IM bridges. |
| **Distribution & Acquisition Channels** | Distributes via `hAcKlyc/MyAgents` GitHub releases, `myagents.io`, macOS `.dmg`, Windows `-setup.exe`, experimental Linux build scripts, and `en-US`/`zh-CN` UI. |
| **Pricing, Packaging & Monetization** | Offers `Apache-2.0` desktop software (relicensed in `v0.6.0`) with BYO API or subscription runtimes; optional `Space` cloud pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Drives self-serve installs: bind `Claude`/`Codex`/`DeepSeek`, create `Command Detector` cron tasks, search history with `Cmd+K`, and pair devices over `AgentNet`. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via `HEARTBEAT.md`/`UPDATE_MEMORY.md` files, `OpenClaw` npm IM plugins (`Telegram`/`Feishu`/`WeCom`), `tantivy` search, and `Record` OCR. |
| **Retention, Expansion & Risks** | Retains users via desktop-to-IM continuity; `24.9 MB` TypeScript + Node sidecar weight, missing Linux GA, and missing `Landlock`/`Cedar` confinement limit team growth. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target Linux engineers, macOS/Windows users hit by hybrid `Tauri 2` + Node sidecar memory weight, and security teams auditing `OpenClaw` npm plugins.
* **Migration & proof-of-value motion:** Import `HEARTBEAT.md`, `UPDATE_MEMORY.md`, and `SKILL.md` into `srx-memory` (`TrustRank` + `SQLite FTS5`) and `srx-index` (`FF-MEM-001`). Pair hosts over `iroh` (`srx-relay`) with `<50 MB` `srxd` and `gpui` `srx-ui` (`ADR-0001`–`ADR-0008`, `FF-DAEMON-001`, `FF-AGT-002`).
* **Counter-messaging:** Hybrid webview apps and unpinned npm IM bridges widen attack surfaces and omit kernel confinement; Sharbh ships pure-Rust `MIT` 3-OS parity with `Cedar` and `srx-sandbox`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Zero-token local `Command Detector` scripts avoid wasteful polling wakes on scheduled agent tasks.
* Plain-file memory (`HEARTBEAT.md`, `UPDATE_MEMORY.md`), `Cmd+K` cross-session citation search, and E2EE `AgentNet` cross-device delegation work cleanly under `Apache-2.0`.

### How Sharbh Outperforms or Uses It

* **Zero-token triggers & pure-Rust kernel (`srx-kernel` + `srxd`):** Adopts local event/condition guards before waking LLMs, running inside a `<50 MB` idle pure-Rust `MIT` daemon with `SO_PEERCRED` sockets (`ADR-0001`, `ADR-0002`, `FF-DAEMON-001`).
* **Taint-safe memory & search (`srx-memory` + `srx-index`):** Combines editable Markdown memory with `TrustRank` non-amplification plus `SQLite FTS5` + `sqlite-vec` cross-session citation search (`ADR-0003`, `ADR-0005`, `FF-MEM-001`).
* **Zero-SaaS E2EE mesh & 3-OS native UI (`srx-relay` + `srx-ui`):** Replaces `AgentNet` and the hybrid Tauri + `24.9 MB` TypeScript + Node stack with `iroh` E2EE relay, native `gpui` desktop, and SSH `Ratatui` across macOS, Linux, and Windows (`ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`, `FF-AGT-002`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed a `24.9 MB` TypeScript + Node/esbuild sidecar or runtime JS monkey-patches inside the core desktop shell.
* Never rely on editable plain-file memory without `TrustRank x ActionRisk` prompt-injection isolation.
* Never pull unpinned npm IM channel plugins or `macos-private-api` hooks outside `Cedar`-gated sandboxes.

---

## Primary Sources

* [hAcKlyc/MyAgents GitHub Repository (`Apache-2.0`)](https://github.com/hAcKlyc/MyAgents)
* [MyAgents Official Site](https://myagents.io)
* [MyAgents Releases & `v0.6.3` Changelog](https://github.com/hAcKlyc/MyAgents/releases)
* [MyAgents `LICENSING.md` (`Apache-2.0`)](https://github.com/hAcKlyc/MyAgents/blob/main/LICENSING.md)

---

## Cross-References

* [Fleet Swarms & Loops Cluster Dossier](../fleet-swarms/README.md)
* [OpenHuman Dossier](../openhuman/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
