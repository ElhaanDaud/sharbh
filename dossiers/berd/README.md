# Berd

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [block/berd](https://github.com/block/berd)
* **Access & License:** Open-source, **Apache-2.0** (Block)
* **Language / Stack:** **TypeScript** (**Tauri 2** + **React 19**) desktop workspace wrapping a pinned **Goose** backend sidecar (`goose serve`) over WebSocket **ACP**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Berd** (`block/berd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `block/berd` | SPDX `Apache-2.0` | release `v0.6.5` | stars `1,102` | pushed `2026-12-09` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Delegates runtime execution to the bundled/pinned `Goose` backend sidecar (`goose serve`). |
| **TUI** | None | No native terminal UI ships upstream. |
| **Desktop GUI** | Native (Webview) | Tauri 2 + React 19 desktop app organizing project chats, worktrees, skills, and connections. |
| **IDE** | None | No first-party IDE extension ships upstream. |
| **Web** | None | No standalone web thin client ships upstream. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Pinned sidecar lockfile (`goose-backend.lock.json`):** Bundles an exact revision of `goose serve` inside Tauri instead of relying on whatever `goose` sits on user `PATH`.
* **Worktree directory layout:** Places isolated worktrees cleanly beside the repo checkout as `<repo>-worktrees/<name>` to avoid polluting the primary directory.
* **WebSocket `ACP` bridge:** Speaks **Agent Client Protocol (`ACP`)** over WebSocket to drive `Goose` (plus multi-agent support targeting `Claude Code`, `Codex`, `GitHub Copilot`, `Cursor Agent`, `Amp`).
* **Local-only storage:** Keeps session histories and configs on disk supporting BYOK providers and local `Ollama` models with no mandatory cloud UI proxy.

---

## Core Concepts & Technical Mechanisms

Berd (`block/berd`) is Block's `Apache-2.0`, desktop-first AI agent workspace built on **Tauri 2** and **React 19**, wrapping a pinned `Goose` backend sidecar via **ACP** over WebSocket.

* **Pinned `goose serve` sidecar:** Uses `goose-backend.lock.json` so every desktop build ships a tested, version-locked `Goose` server rather than drifting with global installs.
* **Structured chat stream:** Replaces raw scrolling terminal text with nested tool calls, model thoughts, changesets, incoming commit counts, and file-tracking widgets.
* **Sibling Git worktree isolation:** Provisions `<repo>-worktrees/<name>` directories per branch/task so concurrent agent streams never overwrite each other's uncommitted changes.
* **Unified skills & connections pane:** Bundles agent definitions, reusable skills, and external `MCP` connections inside one graphical workspace view.
* **Multi-harness direction:** Primarily pairs with `Goose` while supporting workflows alongside `Claude Code`, `Codex`, `GitHub Copilot`, `Cursor Agent`, and `Amp`.
* **Shareable agent configs:** Lets teams export and share configured agents and skill bundles across developers.
* **Local-first provider choice:** Supports `OpenAI`, `Anthropic`, and local `Ollama` endpoints without routing prompts through a proprietary intermediary cloud UI.
* **Tauri WebView / React overhead:** Carries higher idle RAM and startup latency than native pure-Rust `gpui` (`<= 180 MiB` PSS target).
* **Single-backend architecture anchor:** Locks core desktop assumptions around `Goose`'s backend rather than a daemon-native engine-agnostic kernel.
* **Security/verification gap:** Omits `Cedar` taint tracking, `srx-proxy --broker` secret custody, `srx-sandbox` OS confinement, and blind `srx-oracle` holdouts.

```mermaid
flowchart LR
    UI["Berd Desktop (Tauri 2 + React 19)"] -->|"WebSocket ACP"| Sidecar["Pinned goose serve (goose-backend.lock.json)"]
    Sidecar --> WT["Sibling Worktrees (<repo>-worktrees/<name>)"]
    Sidecar --> MCP["MCP Connections + Skills"]
    Sidecar --> LLM["Cloud APIs / Local Ollama"]
    Sharbh["Sharbh gpui srx-ui + Engine-Agnostic srxd"] -.supersedes.-> UI
```

---

## Release Notes and Feature Evolution

* **`v0.6.5` (verified `2026-12-20`, `1,102` stars):** Active Block `Apache-2.0` desktop releases advancing structured chat widgets, worktree modes, and pinned `Goose` sidecar management.
* **Sidecar lockfile discipline:** Introduced `goose-backend.lock.json` to eliminate version drift against globally installed `Goose` binaries.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `goose-backend.lock.json` | Build lockfile | Pins exact `goose serve` sidecar rev | Unified versioned `srxd` binary |
| `<repo>-worktrees/<name>` | Git layout | Places isolated worktrees beside repo | CoW worktrees under `srx-vcs` |
| WebSocket `ACP` | Transport | Bridges React UI to `goose serve` | Framed `postcard` UDS + `ACP` `Interop` |
| Skills & `MCP` pane | UI config | Manages reusable skills & tool servers | CAS-pinned `SKILL.md` + `.srx/mcp.yaml` |
| Share agent export | Team flow | Exports agent definitions & skills | `TrustRank`-checked signed manifests |
| Local `Ollama` provider | Model config | Connects offline local inference | `srx-llm` (`mistral.rs` / `llama-server`) |

---

## Developer Workflow Analysis

1. **Project & worktree creation:** Developer selects a repo and target branch inside Berd; app creates `<repo>-worktrees/<name>` for isolated execution.
2. **Structured session:** Developer interacts via React 19 chat surfacing nested tool calls, thoughts, incoming commit counts, and file changesets over WebSocket `ACP`.
3. **Skills & sharing:** Team packages and shares agent configs, skills, and `MCP` connections locally without intermediary cloud UI proxies.
4. **Sharbh upgrade:** Engine-agnostic `srxd` + native `gpui` `srx-ui` serve all 6 surfaces with `TrustRank`-verified shared manifests, `Cedar` taint policies, and `srx-proxy --broker` secret custody.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,102` GitHub stars on `block/berd`, release `v0.6.5`, pushed `2026-12-09`, SPDX `Apache-2.0`.
* **Idle RAM & cold start:** Exact Tauri 2 + React 19 + `goose serve` sidecar PSS compared with Sharbh `gpui` (`<= 180 MiB` PSS target) and `<50 MB` `srxd` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unverified shared-agent imports (pain point):** Sharing/importing third-party agent configs and `MCP` connections risks widening tool permissions silently unless checked against `TrustRank` and `HEAD` rules.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `block/berd` `v0.6.5` as of `2026-12-20`; track Tauri WebView, React/npm, and bundled `goose serve` sidecar CVEs.
* **Single-backend coupling (pain point):** Tightly anchors desktop state to `goose serve` rather than an engine-agnostic daemon with native multi-CLI `ACP`.
* **Desktop-only reach (pain point):** Lacks SSH `Ratatui` TUI, `wasm32` Web, Mobile, Tablet, and TV surfaces.
* **Missing `Cedar` & blind oracle (pain point):** Omits per-tool taint tracking, `srx-proxy --broker` secret custody, and isolated hidden holdouts.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Official Block `Apache-2.0` project (`1,102` stars, `v0.6.5`); pinned `goose-backend.lock.json` sidecar; crisp sibling worktree UX (`<repo>-worktrees/<name>`); structured chat + changeset widgets; local-only storage supporting `Ollama`. |
| **Weaknesses** | Tauri 2 + React 19 WebView overhead; tight `Goose` backend coupling; desktop-only (no TUI/Web/Mobile/TV); lacks `Cedar` taint tracking, `srx-sandbox`, `srx-proxy --broker`, and blind `srx-oracle`. |
| **Opportunities** | Demonstrates strong sidecar-pinning and structured-chat UX that Sharbh delivers natively in `gpui` (`<= 180 MiB` PSS) across all 6 surfaces. |
| **Threats** | Sidecar CVE lag if `goose-backend.lock.json` lags upstream patches; native pure-Rust ADEs outpacing WebView memory efficiency. |

### Strategic Takeaways

* **SO:** Match Berd's structured chat, changeset widgets, and sibling worktree isolation natively inside `srx-ui` (`gpui`) and `srx-vcs` (`ADR-0001`).
* **WO:** Serve all 6 surfaces (CLI, TUI, Desktop, Web, Mobile, Tablet, TV) from one engine-agnostic `srxd` daemon—no WebView tax.
* **ST:** Validate every imported/shared `SKILL.md` and workflow manifest against `TrustRank` and committed `HEAD` rules so imports cannot widen privileges.
* **WT:** Enforce `srx-sandbox`, `Cedar` taint policies, and `srx-proxy --broker` secret custody across every `MCP` connection.

---

## Competitive Positioning and TCO

| Dimension | `Berd` (`v0.6.5`) | `VelaTerm` (`v0.3.10`) | `srx-ui` + `srxd` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) + API | `MIT` (`$0`) + API | `MIT` (`$0`) | `MIT` core, zero cloud proxy |
| **Idle Footprint** | Tauri 2 + React 19 + `goose` | Tauri 2 + React 19 + `xterm.js` | `<= 180 MiB` PSS / `<50 MB` `srxd` | Native GPU efficiency |
| **Offline / Air-Gap** | Local storage + `Ollama` | Local SQLite + HTTPS | Fully offline | `AirgapLocal` default |
| **Backend Coupling** | Pinned `goose serve` sidecar | Hook-wrapped CLIs | Engine-agnostic `srx-agent` + `ACP` | Multi-agent native |
| **Surfaces** | Desktop GUI only | Desktop + Web + Mobile | CLI/TUI/Desktop/Web/Mobile/TV | Full 6-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Goose Desktop User** | Manage branch worktrees, skills, and structured chats visually. | WebView RAM cost and desktop-only reach. | Low; `ACP` + `MCP` + `SKILL.md` migrate cleanly. | Native `gpui` + optional `Goose` `ACP` `Interop`. |
| **Team Lead** | Share preconfigured agent setups safely across teammates. | Unverified imports risk widening tool permissions. | Low; declarative manifest files. | Signed `TrustRank`-checked `SKILL.md` bundles. |
| **Remote / SSH Engineer** | Supervise active worktree chats from terminal or phone. | Berd ships zero TUI, Web, or Mobile client. | Zero; native `srxd` RPC across devices. | Unified `Ratatui` TUI + `iroh` mobile/web apps. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local rogue process attaches to `goose serve` WebSocket port. | Local loopback binding. | Use `0600` UDS with `SO_PEERCRED` / `LOCAL_PEERCRED`. |
| **Tampering** | Shared agent bundle alters `MCP` commands to hijack execution. | User-initiated import flow. | Verify `TrustRank` and signatures before activating imports. |
| **Repudiation** | Bundled sidecar executes edits without immutable audit trail. | Local session histories. | Log actions inside append-only `srx-audit.db`. |
| **Information Disclosure** | `MCP` server or sidecar leaks API keys from host `environ`. | Local-first config storage. | Enforce `srx-proxy --broker` secret custody. |
| **Denial of Service** | Multiple React chat WebViews + sidecars spike laptop RAM. | Pinned single backend sidecar. | Native `gpui` + lazy disposable `srx` workers. |
| **Elevation of Privilege** | Imported skill enables broad host shell execution. | Sidecar permissions only. | Enforce deny-wins `Cedar` + `srx-sandbox` tiers. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Shared agent import widens rights** | High | Medium | Silent tool/MCP privilege escalation | `TrustRank` import check | Block auto-activation; require signed review. |
| **Stale `goose-backend.lock.json` CVE** | High | Medium | Vulnerable bundled sidecar binary | Lockfile advisory scan | Update pinned rev promptly; audit via `osv-scanner`. |
| **WebSocket `ACP` desync on crash** | Medium | Medium | Hung chat pane or lost status | WS disconnect handler | Reconnect to authoritative `srxd` session state. |
| **Worktree dir collision on same branch** | Low | Medium | Failed workspace creation | Git worktree check | Generate unique CoW worktree IDs (`srx-vcs`). |
| **High idle RAM across WebViews** | Low | High | Laptop memory/battery drain | PSS telemetry | Replace WebView shell with native `gpui` `srx-ui`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and small engineering teams using `Goose` who want a desktop GUI for branch worktrees, structured tool chats, and local `MCP` connections. |
| **Positioning & Messaging** | Block's open-source (`Apache-2.0`) desktop AI agent workspace pairing structured changeset chats and sibling worktree isolation with a pinned `goose serve` sidecar. |
| **Distribution & Acquisition Channels** | GitHub releases (`block/berd`, `1,102` stars, `v0.6.5`), Block `Goose` ecosystem cross-promotion, and shareable agent/skill export bundles across developer teams. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` desktop binary with zero intermediary cloud proxy. Users bring `OpenAI`, `Anthropic`, or local `Ollama` endpoints (`Undisclosed` commercial roadmap). |
| **Sales Motion & Adoption Loop** | Zero-cost desktop install creates `<repo>-worktrees/<name>` workspaces around `goose-backend.lock.json`, spreading organically when teams share exported agent definitions and `MCP` configs. |
| **Ecosystem, Partnerships & Moats** | Official Block backing, tight `Goose` WebSocket `ACP` integration, and multi-harness parity targeting `Claude Code`, `Codex`, `GitHub Copilot`, `Cursor Agent`, and `Amp`. |
| **Retention, Expansion & Risks** | Tauri 2 + React 19 WebView memory overhead, tight `Goose` sidecar coupling, absent TUI/Web/Mobile/TV surfaces, and unverified shared-agent imports widening host permissions. |

### Sharbh Counter-GTM Playbook

* Target desktop `Goose` users hitting Tauri 2 WebView memory pressure. Address SSH and mobile supervision gaps where `block/berd` ships zero TUI, `wasm32` Web, or Mobile clients.
* Migrate `<repo>-worktrees/<name>` layouts and `MCP`/skill bundles onto native `gpui` `srx-ui` (`<= 180 MiB` PSS target) and `<50 MB` `srxd` (`ADR-0001`). Add `srx-vcs` CoW worktrees and `TrustRank`-checked `SKILL.md` manifests, keeping `Goose` optional via `ACP`.
* Emphasize engine-agnostic multi-agent control. Pair `Cedar` taint policies with `srx-sandbox` OS confinement, `srx-proxy --broker` secret custody, and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Berd Effective Today

* Clean Block `Apache-2.0` desktop UX (`1,102` stars, `v0.6.5`) featuring pinned `goose-backend.lock.json` sidecar management, `<repo>-worktrees/<name>` isolation, structured tool/changeset chats, and local-only `Ollama`/BYOK storage.

### How Sharbh Outperforms or Uses It

* **Engine-agnostic pure-Rust stack:** `srxd` and `gpui` `srx-ui` (`<= 180 MiB` PSS target) serve native `srx-agent` plus optional `Goose`/BYO CLIs via `ACP` without binding to one backend (`ADR-0001`).
* **Signed shareable configs:** Exports declarative `SKILL.md` and workflow manifests validated via `TrustRank` and committed `HEAD` rules.
* **Hardware isolation & all 6 surfaces:** Enforces `srx-sandbox`, `Cedar` taint policies, and `srx-proxy --broker` secret custody across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy TypeScript/WebView desktop packaging anchored to one backend sidecar.
* Unverified shared agent imports capable of widening permissions on load.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Berd.

---

## Primary Sources

* [block/berd GitHub repository](https://github.com/block/berd)
* [Berd Releases (`v0.6.5`)](https://github.com/block/berd/releases)
* [Goose Documentation (Block)](https://goose-docs.ai/)

---

## Cross-References

* [Goose Dossier](../goose/README.md)
* [VelaTerm Dossier](../velaterm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
