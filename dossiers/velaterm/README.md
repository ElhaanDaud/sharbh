# VelaTerm (`vlinx-io/VelaTerm`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [vlinx-io/VelaTerm](https://github.com/vlinx-io/VelaTerm)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** + **Tauri 2** (optional Electron Linux shell) + **React 19** / TypeScript / Zustand + **xterm.js** + **SQLite** + embedded HTTPS web server
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vlinx-io/VelaTerm` | SPDX `MIT` | release `v0.3.11` | stars `381` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Bundled helper commands (`vopen`, `vrefer`, `vsearch`, `vstat`, `vtell`, `vkb`) bridge agents and sessions. |
| **TUI** | None | Desktop WebView GUI + remote web/mobile wrappers; no standalone SSH TUI. |
| **Desktop GUI** | Native (Webview) | Tauri 2 across macOS, Windows, and Linux (optional Electron shell for certain Linux setups). |
| **IDE** | Partial | Inline diff review comments, Git PR panel, local symbol graph (`vkb`), and file previews. |
| **Web** | Native | Embedded HTTPS web server provides remote browser access to active desktop sessions. |
| **Mobile** | Companion | Mobile companion wrappers for iOS and Android connect over the embedded web server. |
| **Tablet** | Companion | Responsive web/mobile wrapper layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent bridge tools:** Exposes `vkb` (local knowledge wiki and symbol graph), `vrefer` / `vsearch` (cross-session transcript lookup), `vtell` (inter-session messaging), `vflow` (plan/execute workflows), and `vcron` (scheduled tasks).
* **Strict i18n gate:** English acts as canonical message source; missing translation keys fail type-checking.
* **No-`rustfmt` repo rule:** Hand-formatted Rust avoids noisy formatting diffs across PRs.
* **Orchestration bindings:** Added explicit Antigravity, Claude Code, Codex, OpenCode, Cline, Cursor, Copilot CLI, and Pi hooks (`v0.3.x`).

---

## Core Concepts and Technical Mechanisms

* **Hierarchical project and session tree:** Replaces flat terminal tabs with nested collections, project groups, isolated Git worktrees, and parent-child sub-sessions backed by SQLite transcripts.
* **Async Rust PTY supervisor:** Confines process spawning, persistent PTYs, and agent-state detection inside async Rust tasks (zero blocking FS/network calls on UI threads).
* **Official-hook agent state tracking:** Tracks `working`, `waiting`, and `finished` states across `9+` coding agents via official hooks rather than brittle raw stdout scraping.
* **Cross-session memory (`vkb`):** Converts historical agent chats into a local searchable knowledge wiki paired with a symbol-indexing code graph (`v0.1.107+`).
* **Built-in HTTPS remote access:** Serves encrypted browser and mobile views straight from the desktop process without mandatory SaaS relays.
* **Machine resource metrics panel:** Displays live host resource usage alongside parallel agent sessions (`v0.1.106+`).
* **Bundled agent helper suite:** Ships `vopen`, `vrefer`, `vsearch`, `vstat`, `vtell`, `vkb`, `vflow`, and `vcron` commands to connect agents across transcripts, messages, workflows, and schedules.
* **Multi-agent official hooks (`v0.3.x`):** Binds lifecycle hooks for Antigravity, Claude Code, Codex, OpenCode, Cline, Cursor, Copilot CLI, and Pi instead of relying on fragile stdout parsing.
* **Optional Linux Electron fallback:** Targets Tauri 2 on macOS, Windows, and Linux with an optional Electron shell for certain Linux desktop environments.
* **Strict i18n and formatting rules:** Enforces English as canonical i18n source (missing keys fail type-checking) and uses manual Rust formatting with a no-`rustfmt` repo rule.

```mermaid
flowchart LR
    Ui["React 19 + xterm.js (Tauri 2)"] --> Core["Async Rust Backend + PTY Manager"]
    Web["Embedded HTTPS Server (Web / Mobile)"] --> Core
    Core --> Db["SQLite Transcripts + vkb Wiki"]
    Core --> Agents["Claude / Codex / OpenCode / Antigravity / Pi"]
    Core --> Git["Worktree Tree + Inline Diff Comments"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.91` (`2026-07-09`):** Initial open-source `MIT` release pairing Tauri 2 + Rust async PTY management with React 19, Zustand, and `xterm.js`.
* **`v0.1.106+`:** Added the machine resource metrics panel beside parallel agent sessions to expose host CPU and RAM pressure.
* **`v0.1.107+`:** Added `vkb`, converting historical SQLite transcripts into a local knowledge wiki paired with a symbol-indexing code graph.
* **`v0.3.x` – `v0.3.10` (`2026-12-20`):** Shipped official-hook orchestration bindings for `9+` coding agents (Antigravity, Claude Code, Codex, OpenCode, Cline, Cursor, Copilot CLI, and Pi).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Session hierarchy** | SQLite store | Nested collections, project groups, Git worktrees, parent-child sub-sessions | `srxd` SQLite DAG + worktree tree |
| **Agent state hooks** | Official CLI hook bindings | `working`, `waiting`, `finished` across `9+` agents | Dual-channel hooks + `OSC 7501` |
| **Helper CLI suite** | `vopen`, `vrefer`, `vsearch`, `vstat`, `vtell`, `vkb`, `vflow`, `vcron` | Cross-session lookup, messaging, wiki graph, workflows, schedules | First-party `srx` subcommands |
| **Remote web access** | Embedded HTTPS server | Browser and iOS/Android companion view over local HTTPS | `iroh` QUIC P2P + `srx-web` / `srx-mobile` |
| **Desktop shell** | Tauri 2 (optional Electron Linux shell) | macOS, Windows, and Linux WebView UI | Native `gpui` desktop (`srx-ui`) |
| **Repo guardrails** | Canonical English i18n check, no-`rustfmt` rule | Type-check fails on missing translation keys; manual Rust formatting | `cargo xtask` checks + strict workspace style |

---

## Developer Workflow Analysis

1. **Collection and worktree setup:** Developer groups repositories into nested collections and isolated Git worktrees inside the SQLite-backed tree instead of flat terminal tabs.
2. **Parallel agent supervision:** Developer launches Claude Code, Codex, OpenCode, Antigravity, or Pi inside managed PTYs and watches `working`, `waiting`, and `finished` badges alongside the machine resource metrics panel.
3. **Cross-session recall and messaging:** Developer queries prior runs with `vrefer` / `vsearch`, updates shared context through `vkb`, schedules jobs with `vcron`, and sends notes across sessions via `vtell`.
4. **Diff review and mobile check:** Developer leaves inline diff review comments in the Git PR panel and checks active desktop sessions from a browser or mobile companion over the embedded HTTPS server.

---

## Empirical Metrics and Benchmarks

* **Adoption and release velocity:** `382` GitHub stars (`vlinx-io/VelaTerm`, `v0.3.10`, pushed `2026-12-20`; initial OSS release `v0.1.91` on `2026-07-09`).
* **Multi-PTY strain note:** Users running `30+` concurrent agent PTYs report noticeable host CPU/memory pressure inside Tauri + `xterm.js` rendering loops. Exact idle RSS vs. Sharbh `srxd` (`<50 MB`) + `srx-pty` (`<15 MB`) remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Spawns external agent CLIs directly inside host PTYs with ambient user privileges. Exposes an embedded HTTPS web server and inter-agent messaging helpers (`vtell`/`vkb`) without `Cedar` capability policies or microVM isolation.
* **CVEs and advisories:** No public NVD CVE assigned to `vlinx-io/VelaTerm` as of `2026-12-20`.
* **Scaling `30+` PTYs (pain point):** Rendering dozens of live `xterm.js` instances inside a WebView stresses memory and frame budgets.
* **Per-session proxy routing (pain point):** GitHub issues request cleaner environment-variable binding for local AI routers (LiteLLM / OmniRoute) per session.
* **External session adoption (pain point):** Agents started outside VelaTerm's supervisor tree lack automatic state tracking and hook registration.

---

## Architectural Trade-offs and Limitations

* **Tauri WebView + `xterm.js` ceiling:** Reaches browser DOM/WebView rendering overhead far earlier than native GPU terminal grids when running dozens of panes.
* **No `Cedar` policy or OS sandbox:** Wrapped CLIs share host credentials, dotfiles, and network egress unrestrictedly.
* **Knowledge wiki poisoning risk:** Indexing raw agent transcripts into shared `vkb` memory without `TrustRank` tagging risks propagating prompt injections across sessions.
* **No blind verification oracle:** Lacks isolated `srx-oracle` holdout tests and sequential `Refinery` merge verification.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `MIT` Tauri 2 + async Rust backend (`v0.3.10`) with zero mandatory SaaS relay and active updates. | Rendering `30+` concurrent `xterm.js` instances inside Tauri WebView stresses CPU and frame budgets. |
| Hierarchical collection, project, worktree, and parent-child session tree backed by SQLite transcripts. | Indexing raw transcripts into shared `vkb` wiki memory lacks `TrustRank` taint tags across sessions. |
| Official-hook state detection across `9+` agents plus helper commands (`vrefer`, `vsearch`, `vtell`, `vkb`, `vflow`, `vcron`). | Spawns external agent CLIs unsandboxed with ambient host privileges and no `Cedar` egress proxy. |
| Built-in HTTPS remote web server serves browser and iOS/Android companion wrappers straight from desktop. | No standalone SSH TUI, native GPU terminal grid, CoW worktrees, `Refinery` queue, or blind oracle. |

| Opportunities | Threats |
| :--- | :--- |
| Reuse hierarchical session trees, cross-session recall, and inline diff comments inside native `gpui` `srx-ui`. | Cross-session prompt-injection poisoning can propagate through unranked `vkb` wiki entries. |
| Replace embedded desktop HTTPS serving with end-to-end encrypted `iroh` QUIC pairing across six surfaces. | External agents started outside VelaTerm miss automatic state tracking and hook registration. |
| Add per-session AI router env bindings (LiteLLM / OmniRoute) requested in upstream issues. | Larger competitors (`orca`, `zellij`, `paradev`) compete with bigger ecosystems and desktop momentum (`382` stars). |
| Layer `TrustRank` provenance and `srx-dream` compaction over searchable SQLite transcript stores. | Embedded HTTPS server plus inter-agent messaging helpers (`vtell`) widen local attack surface without `Cedar`. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt VelaTerm's nested project/worktree tree, inline diff comments, and `vrefer`/`vsearch` recall inside `MIT` pure-Rust `srxd` + `srx-ui`.
* **WO (Weaknesses + Opportunities):** Replace Tauri WebView + `xterm.js` with pure-Rust `gpui` and crash-isolated `srx-pty` (`<15 MB` base RSS) to scale cleanly past `30+` panes.
* **ST (Strengths + Threats):** Keep zero-SaaS local-first ownership while upgrading embedded HTTPS remote access to Ed25519-paired `iroh` QUIC across Web, Mobile, Tablet, and TV.
* **WT (Weaknesses + Threats):** Never index raw agent transcripts into shared memory without `TrustRank` (`UserGlobal`, `RepoUnverified`, `ToolOutput`) and OS sandboxing.

## Competitive Positioning and TCO

| Dimension | VelaTerm (`v0.3.10`) | Direct Rivals (`rex` / `orca`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source core; \$0 license with zero mandatory SaaS relay. User pays BYO agent subscriptions. | `rex`: proprietary free binary (future terms `Undisclosed`). `orca`: Rust/desktop orchestrator. | `MIT` pure-Rust core; \$0 license with local `srx-llm` routing or BYO cloud keys. |
| **Idle Footprint** | `Unmeasured` vs. `srxd` (`<50 MB`) + `srx-pty` (`<15 MB`); users report strain at `30+` `xterm.js` PTYs. | `rex`: closed `libghostty` client (`Unmeasured`). | `<50 MB` idle `srxd` + `<15 MB` `srx-pty` with native `gpui` rendering (zero `xterm.js`). |
| **Offline / Air-Gap** | Local UI, SQLite transcripts, `vkb`, and HTTPS LAN access work offline; wrapped CLIs vary. | `rex`: local daemon works offline. | Full air-gapped local + `iroh` P2P remote + local `srx-llm` inference. |
| **Extensibility** | `vopen`, `vrefer`, `vsearch`, `vstat`, `vtell`, `vkb`, `vflow`, `vcron`, plus `9+` CLI hooks. | `rex`: `rex run`/`wait`/`capture` + `OSC 7501`. | Open `srx` CLI, `MCP`, `ACP` v2, `.agents/` rules, and `WASI 0.3` plugins. |
| **Governance / License** | `MIT` open-source (`vlinx-io/VelaTerm`, `382` stars). | `rex`: proprietary closed binary. | `MIT` pure-Rust core with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Supervisor** | Organize `10–30+` agent sessions by project and worktree instead of flat tabs, with hook-based status badges. | `xterm.js` inside Tauri WebView strains CPU/RAM at `30+` live PTYs. | Low: Git worktrees and standard CLI hooks transfer directly. | Native `gpui` terminal grid + crash-isolated `srx-pty` (`<15 MB` base RSS). |
| **Cross-Session Power User** | Search old agent transcripts, reuse a local code graph, and message peer sessions from helper CLIs. | Raw transcript indexing into `vkb` risks cross-session prompt-injection taint. | Low: SQLite transcripts and Markdown wiki entries export cleanly. | `TrustRank`-tagged `srx-dream` memory + `srx-index` AST/SCIP symbol graph. |
| **Remote Mobile Reviewer** | Inspect active desktop sessions, leave inline diff comments, and check metrics from a phone or browser. | Embedded HTTPS server lacks `iroh` hole-punching and native SSH TUI fallback. | Low: zero proprietary cloud account to leave behind. | Zero-SaaS `iroh` QUIC pairing across `srx-web`, `srx-mobile`, Tablet, and TV. |

## STRIDE Threat Model

| Threat Category | Attack Vector in VelaTerm | Current Mitigation (`v0.3.10`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized LAN client reaches embedded HTTPS server or rogue session sends `vtell` message. | Encrypted HTTPS transport; no `Cedar` capability layer. | Mutual Ed25519 `iroh` `NodeId` pairing and authenticated `srx-proto` session tokens. |
| **Tampering** | Prompt-injected agent writes poisoned instructions into shared `vkb` wiki or triggers peer via `vtell`. | Local SQLite storage without `TrustRank` provenance rules. | Tag all transcripts `TrustRank::ToolOutput`; gate `vtell`-class dispatch with `Cedar`. |
| **Repudiation** | Parallel agent sessions run edits and `vcron` tasks with fragmented helper logs. | SQLite transcripts and helper lookup (`vrefer` / `vsearch`). | Hash-chained `srx-audit` WAL binding lease IDs, diffs, `OTLP` spans, and oracle receipts. |
| **Information Disclosure** | External agent CLIs share host credentials, dotfiles, and unrestricted outbound network egress. | No per-session egress proxy or OS sandbox wrapper inside VelaTerm. | Host `ByoProxyInjected` proxy redacts secrets and enforces `Cedar` egress allowlists. |
| **Denial of Service** | `30+` concurrent `xterm.js` panes saturate WebView CPU/RAM and freeze desktop UI. | Machine resource metrics panel exposes pressure manually. | Native `gpui` virtualized panes + `ResourceLeaseBroker` CPU/RAM/PTY caps. |
| **Elevation of Privilege** | Wrapped CLI inside host PTY runs arbitrary commands with ambient user UID. | Official hooks track state only; zero OS confinement around shells. | Default `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` jail on every session. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`30+` `xterm.js` PTYs stall Tauri WebView** | Medium | High | High CPU/RAM usage and sluggish input across all sessions. | Machine resource metrics panel spike and dropped frames. | Replace `xterm.js` WebView with native `gpui` renderer and detached `srx-pty`. |
| **Tainted transcript poisons `vkb` wiki memory** | High | Medium | Future unrelated sessions ingest malicious or bad guidance. | `TrustRank` audit check or anomalous tool call lineage. | Quarantine tainted entries; block `ToolOutput` promotion into executable rules. |
| **Embedded HTTPS server exposed on untrusted LAN** | High | Medium | Local network peers probe active session endpoints. | Unexpected remote client connection log or TLS warning. | Replace open desktop HTTPS listener with Ed25519-pinned `iroh` QUIC pairing. |
| **Per-session proxy env var misroutes API traffic** | Medium | Medium | Agents hit wrong router endpoint or fail authentication. | HTTP `401`/`403` errors inside session logs. | Bind explicit immutable egress profiles per worker lease in `srxd`. |
| **External agent bypasses VelaTerm hook tracking** | Low | High | Active background agent runs invisible to status tree. | Process visible in OS monitor but absent from UI badges. | Fuse official hooks with `OSC 7501` status parsing inside `srx-pty`. |
| **Unsandboxed agent edits host files outside repo** | Critical | Medium | User dotfiles, SSH keys, or sibling repos corrupted. | Unexpected file modifications outside worktree path. | Confine every session to disposable CoW worktrees inside `srx-sandbox`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-agent supervisors and cross-session power users organize `10` to `30+` agent PTYs in hierarchical trees. Buyers are technical individual developers who prefer local-first OSS without mandatory SaaS relays. |
| **Positioning & Messaging** | VelaTerm positions as an open-source `MIT` agentic terminal workspace built on Tauri 2 and async Rust. Messaging emphasizes official-hook state tracking across `9+` coding agents, `vkb` transcript wikis, and zero-SaaS HTTPS remote access. |
| **Distribution & Acquisition Channels** | Distribution centers on GitHub (`vlinx-io/VelaTerm`, `381` stars, `v0.3.11`, initial OSS release `v0.1.91` on `2026-07-09`). Helper CLI wrappers (`vopen`, `vrefer`, `vsearch`, `vtell`, `vkb`, `vflow`, `vcron`) embed directly into agent workflows. |
| **Pricing, Packaging & Monetization** | License cost is \$0 under `MIT` with zero mandatory SaaS relay or paid cloud tier (`Undisclosed` commercial plans). Users fund their own external agent CLI subscriptions and local AI routers. |
| **Sales Motion & Adoption Loop** | Self-serve OSS adoption starts by grouping repos into nested SQLite collections and launching `Claude Code`, `Codex`, `OpenCode`, `Antigravity`, or `Pi` inside managed PTYs. Users adopt `vkb` memory and inline diff review once transcripts accumulate. |
| **Ecosystem, Partnerships & Moats** | Official lifecycle hooks cover `9+` agents (Antigravity, Claude Code, Codex, OpenCode, Cline, Cursor, Copilot CLI, Pi). A strict English i18n check enforces translation parity. |
| **Retention, Expansion & Risks** | Accumulated SQLite transcripts and `vkb` code graphs create modest local stickiness. Risks include `xterm.js` WebView strain at `30+` live PTYs, small `381`-star community reach, unranked `vkb` taint exposure, and missing SSH TUI support. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Engage users facing WebView strain at `30+` live `xterm.js` PTYs or missing SSH TUI support. Address security concerns over unranked `vkb` transcript indexing.
* **Migration and proof-of-value:** Move SQLite transcripts and Git worktrees into `srxd` with `srx-pty` (`<15 MB` base RSS) and `srx-ui` (`gpui`). Add `TrustRank` `srx-dream`, `srx-index`, and `iroh` sync (`ADR-0001`, `ADR-0002`, `ADR-0003`, `FF-004`).
* **Counter-messaging:** Keep VelaTerm's zero-SaaS `MIT` ownership and hierarchical project tree while removing `xterm.js` ceilings, adding `Cedar` egress proxies, and blocking cross-session prompt injection.

---

## How Sharbh Surpasses or Uses This

### What Makes VelaTerm Effective Today

* Proves hierarchical collection/project/worktree trees, cross-session transcript search (`vrefer`/`vsearch`), and inline diff comments dramatically improve multi-agent supervision.
* Clean `MIT` Tauri 2 + Rust foundation with zero mandatory SaaS relay.

### How Sharbh Outperforms or Uses It

* **Native GPU terminal (`srx-pty` + `srx-ui`):** Replaces `xterm.js` inside Tauri WebView with pure-Rust `gpui` rendering and crash-isolated `srx-pty` (`<15 MB` base RSS) surviving UI restarts (`ADR-0001`, `ADR-0002`, `FF-004`).
* **`TrustRank` memory & `srx-dream`:** Tags cross-session knowledge items with provenance (`UserGlobal`, `RepoUnverified`, `ToolOutput`) to block indirect prompt-injection poisoning across sessions (`ADR-0003`).
* **`iroh` P2P remote + `Cedar` sandbox:** Replaces embedded desktop HTTPS serving with end-to-end encrypted `iroh` QUIC pairing across Web, Mobile, Tablet, and TV while confining every session inside `srx-sandbox`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `xterm.js` WebView rendering loops struggling at `30+` concurrent agent panes.
* Unranked transcript-to-wiki memory indexing vulnerable to cross-session taint.
* Unsandboxed agent sessions with no per-session egress proxy or `Cedar` policy gate.

---

## Primary Sources

* [VelaTerm GitHub Repository](https://github.com/vlinx-io/VelaTerm)
* [VelaTerm Releases (`v0.3.10`)](https://github.com/vlinx-io/VelaTerm/releases)
* [VelaTerm Issues (Proxy Routing & Scaling)](https://github.com/vlinx-io/VelaTerm/issues)
* [VelaTerm Overview (Miraheze)](https://miraheze.org)

---

## Cross-References

* [Herdr Dossier](../herdr/README.md)
* [Rex Dossier](../rex/README.md)
* [Orca Dossier](../orca/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
