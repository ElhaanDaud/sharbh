# VelaTerm (`vlinx-io/VelaTerm`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [vlinx-io/VelaTerm](https://github.com/vlinx-io/VelaTerm)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** + **Tauri 2** (optional Electron Linux shell) + **React 19** / TypeScript / Zustand + **xterm.js** + **SQLite** + embedded HTTPS web server
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vlinx-io/VelaTerm` | SPDX `MIT` | release `v0.3.10` | stars `382` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

```mermaid
flowchart LR
    Ui["React 19 + xterm.js (Tauri 2)"] --> Core["Async Rust Backend + PTY Manager"]
    Web["Embedded HTTPS Server (Web / Mobile)"] --> Core
    Core --> Db["SQLite Transcripts + vkb Wiki"]
    Core --> Agents["Claude / Codex / OpenCode / Antigravity / Pi"]
    Core --> Git["Worktree Tree + Inline Diff Comments"]
```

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
* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
