# jcode

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [1jehuang/jcode](https://github.com/1jehuang/jcode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** single daemon, **`Ratatui`** TUI, `crates/jcode-harness-api` (NDJSON socket API), companion **`agentgrep`**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`jcode`** (`1jehuang/jcode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `1jehuang/jcode` | SPDX `MIT` | release `v1.11.7` | stars `23,274` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Fast ~`14 ms` cold-boot CLI and NDJSON socket control surface. |
| **TUI** | Full | Lightweight `Ratatui` TUI attached to the shared background daemon. |
| **Desktop GUI** | None | No native graphical desktop client ships upstream. |
| **IDE** | None | No integrated code editor, LSP panel, or visual diff workbench exists. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Programmatic NDJSON API:** `crates/jcode-harness-api` exposes socket-based NDJSON control for scripts, swarms, and SDKs.
* **Companion `agentgrep`:** Combines lexical search with structural function context without a heavy background vector daemon.
* **Native swarm messaging:** Supports agent-to-agent messaging and vector-backed semantic memory across parallel sessions.
* **Live self-modification:** Can edit, rebuild, test, and hot-reload its own running binary across attached sessions.

---

## Core Concepts & Technical Mechanisms

`jcode` (`1jehuang/jcode`, `22,829` stars) is an `MIT` high-performance Rust single-daemon coding agent harness (`v1.11.7`) designed for heavy local multi-agent swarms with ~`14 ms` reported startup and ~`10–30 MB` RSS per session.

* **Low-RSS shared daemon:** One Rust daemon hosts dozens of concurrent agent sessions at roughly `10–30 MB` RSS each on a single laptop.
* **Sub-50 ms cold boot:** Native Rust startup reaches ~`14 ms` (reported), removing sequential boot lag during swarm fan-out.
* **Shared-repo conflict alerts:** Tracks files read and modified across concurrent sessions, warning when parallel edits risk stale diffs.
* **Compact retrieval (`agentgrep`):** Pairs lexical search with structural function context adaptively without running a separate vector daemon.
* **Agent-to-agent swarm messaging:** Enables peer messaging and semantic vector memory tracking across parallel swarm roles.
* **Live self-modification & hot reload:** Rebuilds and hot-reloads its own binary in place while keeping attached sessions alive.
* **NDJSON socket API (`crates/jcode-harness-api`):** Exposes typed streaming automation hooks over local sockets.
* **Self-modification risk:** Unbounded live binary self-edits raise supply-chain and stability hazards without signed builds and rollback gates.
* **Reactive conflict warnings only:** Alerts after concurrent touches inside one shared checkout rather than isolating CoW worktrees upfront.
* **Terminal-only & sandbox gaps:** Omits Desktop/IDE/Web/Mobile/Tablet/TV, default kernel sandboxes (`Seatbelt`/`Landlock`), `Cedar`, and blind `srx-oracle`.

```mermaid
flowchart LR
    TUI["Ratatui TUI / CLI (~14 ms boot)"] --> API["crates/jcode-harness-api (NDJSON Socket)"]
    API --> Daemon["jcode Shared Rust Daemon (10-30 MB/session)"]
    Daemon --> Grep["agentgrep + Vector Memory + Swarm Messaging"]
    Daemon -.self-edit / hot-reload risk.-> Self["Live Binary Rebuild"]
    Sharbh["Sharbh srxd (Signed Immutable Binary + CoW + Cedar + 6 Surfaces)"] -.supersedes.-> Daemon
```

---

## Release Notes and Feature Evolution

* **`v1.11.7` (verified `2026-12-20`, `22,829` stars):** Fast-moving `MIT` Rust release pushed `2026-12-20` supporting heavy local swarm density.
* **Swarm momentum:** High star growth driven by ~`14 ms` startup and multi-session RAM efficiency vs Node.js harnesses.
* **Ecosystem tooling:** Pairs closely with companion `agentgrep` and `crates/jcode-harness-api`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Shared daemon | Runtime | ~`10–30 MB` RSS per session | `<15 MB` base `srxd` + lazy workers |
| `crates/jcode-harness-api` | IPC | Local NDJSON socket API | `SO_PEERCRED` + `ACP v2` / `srx-proto` |
| `agentgrep` | Retrieval | Lexical + structural function context | `srx-index` (`SCIP` + Tree-sitter + BM25) |
| Conflict alerts | Concurrency | Tracks overlapping file reads/edits | Isolated CoW worktrees + intent guards |
| Hot-reload self-edit | Lifecycle | Rebuilds own binary in place | **Rejected:** immutable signed binaries |
| `Ratatui` TUI | UI | Lightweight terminal client | `srx-tui` + Desktop/Web/Mobile/Tablet/TV |

---

## Developer Workflow Analysis

1. **Instant swarm launch:** Developer starts multiple `jcode` `Ratatui` sessions attached to the shared ~`14 ms` daemon.
2. **Parallel coding:** Agents coordinate through swarm messaging and `agentgrep` while watching shared-repo conflict warnings.
3. **Self-upgrade path:** Operators can prompt `jcode` to patch and hot-reload its own harness binary live.
4. **Sharbh upgrade:** Immutable signed `srxd` keeps `<15 MB` base RSS, isolates every swarm worker inside its own CoW worktree plus `Seatbelt`/`Landlock`/`Cedar` sandbox, and spans CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `22,829` GitHub stars on `1jehuang/jcode`, release `v1.11.7`, pushed `2026-12-20`, SPDX `MIT`.
* **Reported boot & RAM:** ~`14 ms` cold boot and ~`10–30 MB` RSS per session reported upstream; independent Sharbh benchmark remains `Unmeasured`.
* **Swarm contention:** Conflict-alert false-positive rate on large monorepos remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Critical self-modification risk (pain point):** Allowing an active agent daemon to edit, compile, and hot-reload its own trusted binary undermines integrity without `Cedar` gates and signed rollback.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `1jehuang/jcode` `v1.11.7` as of `2026-12-20`.
* **Shared checkout collisions (pain point):** Conflict warnings detect clashes after edits touch files instead of isolating CoW worktrees upfront.
* **Missing OS sandbox core (pain point):** Heavy local swarms lack default `Seatbelt`/`Landlock`/`seccompiler` confinement and blind `srx-oracle` checks.
* **Terminal-only blind spot (pain point):** No GUI editor, visual diff review, Web client, Mobile approvals, or TV wallboard.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proven Rust swarm efficiency (`22,829` stars, `v1.11.7`, `MIT`); ~`14 ms` reported boot; ~`10–30 MB`/session RSS; `agentgrep` compact retrieval; swarm messaging; NDJSON socket API. |
| **Weaknesses** | Dangerous live binary self-modification/hot-reload; terminal-only (no Desktop/IDE/Web/Mobile/TV); reactive shared-tree warnings instead of CoW worktrees; lacks default kernel sandboxes, `Cedar`, and `ChangeId` diffs. |
| **Opportunities** | Matching `jcode`-class startup speed and swarm density inside hardened `srxd` with immutable signed binaries, CoW worktrees, and six-surface reach. |
| **Threats** | Compromised prompt triggering malicious self-rebuild/hot-reload; Node-based harnesses still dominating graphical diff UX unless Rust ADEs deliver both. |

### Strategic Takeaways

* **SO:** Keep `<15 MB` base RSS and sub-50 ms CLI attach speed inside `srxd` while running dozens of lazy workers cleanly.
* **WO:** Pair `agentgrep`-style compact lexical+structural snippets with `SCIP` symbol links inside `srx-index`.
* **ST:** Prohibit live daemon self-modification strictly; ship reproducible signed binaries with automatic rollback.
* **WT:** Isolate parallel swarm workers in CoW worktrees and kernel sandboxes rather than relying on post-hoc conflict alerts.

---

## Competitive Positioning and TCO

| Dimension | `jcode` (`v1.11.7`) | `Codewhale` (`v0.10.5`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | `10–30 MB`/session (reported) | Rust CLI/TUI/desktop | `<15 MB` base `srxd` | High swarm density |
| **Offline / Air-Gap** | Local daemon + `agentgrep` | Local + `Ollama` | Full `AirgapLocal` default | Zero cloud needed |
| **Binary Integrity** | Live self-edit / hot-reload | Signed desktop builds | Immutable signed builds | Zero self-modify |
| **Surfaces** | CLI + `Ratatui` TUI | CLI, TUI, Desktop, Web | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Swarm Power User** | Run 20+ agents simultaneously on one laptop. | Shared-tree conflict alerts & no GUI diffs. | Low; NDJSON/TUI ergonomics. | `<15 MB` `srxd` + CoW worktrees. |
| **Security Engineer** | Block agents from modifying their own harness. | Live self-rebuild/hot-reload risk. | Zero; immutable binaries. | Signed builds + `Cedar` jail. |
| **Remote Operator** | Monitor swarm progress away from terminal. | Terminal-only (`Ratatui`), no mobile/web. | Low; open `ACP v2` streams. | Six-surface `iroh` P2P clients. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local script drives NDJSON socket API unauth. | Local socket file perms. | Enforce `SO_PEERCRED` + token auth in `srxd`. |
| **Tampering** | Prompt injection triggers malicious self-edit reload. | Tests run before reload. | Forbid live daemon self-edits; require signatures. |
| **Repudiation** | Disputed swarm message or binary mutation. | Session logs only. | Hash-chained `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Swarm agent reads sibling secrets or host keys. | Minimal process separation. | `srx-sandbox` FS deny + `srx-proxy --broker`. |
| **Denial of Service** | 30 parallel sessions saturate CPU/RAM/quota. | Low per-session RSS. | Hard `srxd` Broker CPU/RAM/token breakers. |
| **Elevation of Privilege** | Hot-reloaded binary inherits full host daemon rights. | User-level process execution. | Immutable signed daemon + `Cedar` worker caps. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Faulty self-edit crashes live daemon** | Critical | Medium | All attached swarm sessions drop | Panic / crash | Immutable signed binaries + rollback. |
| **Concurrent edits silently corrupt file** | High | Medium | Broken build across swarm | Conflict warning | Isolated CoW worktree per worker (`srx-vcs`). |
| **Vector memory returns stale fix** | Low | Medium | Wasted turn | Test failure | Pair recall with `ChangeId` & `SCIP` freshness. |
| **Swarm message loop burns API quota** | Medium | Medium | Rapid spend spike | Usage meter | Hard `srx-llm` 5-breaker cap. |
| **No visual diff review for large swarm** | Low | High | Slow human triage | UX friction | Six-surface `ChangeId` stacked diffs. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-native Rust and swarm power users who run 20 or more parallel agent sessions on one laptop and reject slow `Node.js` CLI harnesses. |
| **Positioning & Messaging** | Ultra-fast `MIT` Rust single-daemon coding agent (`v1.11.7`) with ~`14 ms` reported boot, ~`10–30 MB` session RSS, `agentgrep` retrieval, and live self-reload. |
| **Distribution & Acquisition Channels** | Viral GitHub growth (`1jehuang/jcode`, `23,274` stars), Rust developer social proof, `crates/jcode-harness-api` NDJSON integrations, and `Ratatui` terminal ergonomics. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source repository (`$0`). Users supply own model API keys or local backends; commercial support or hosted tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Instant terminal install: launch shared daemon, fan out `Ratatui` swarm sessions over NDJSON, and let the agent inspect conflicts or hot-reload itself. |
| **Ecosystem, Partnerships & Moats** | Companion `agentgrep` lexical-structural search, native swarm messaging with vector memory, and sub-50 ms cold attach create strong terminal speed loyalty. |
| **Retention, Expansion & Risks** | Multi-session speed builds habit. Risks include dangerous live binary self-modification, reactive shared-tree conflict warnings, missing OS sandboxes, and terminal-only reach. |

### Sharbh Counter-GTM Playbook

* Target swarm power users and AppSec reviewers hit by `jcode`'s reactive shared-checkout collisions, missing `Seatbelt`/`Landlock` sandboxes, and live binary self-edit risk.
* Deliver matching `<15 MB` base `srxd` attach speed and migrate swarms onto isolated CoW worktrees (`srx-vcs`) and `srx-index` (`SCIP` + Tree-sitter + BM25). Add `Cedar` + `srx-sandbox` confinement, blind `srx-oracle` gates, and six-surface `iroh` P2P control (`ADR-0001`, `ADR-0006`, `ADR-0007`).
* Counter-message on immutable integrity and full-surface reach: Sharbh ships signed, non-self-modifying `MIT` binaries with `ChangeId` stacked diffs across CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV.

---

## How Sharbh Surpasses or Uses This

### What Makes jcode Effective Today

* Proves one shared Rust daemon holds dozens of parallel agents at ~`10–30 MB` RSS and ~`14 ms` boot (`22,829` stars, `v1.11.7`).
* Tracks concurrent file touches to flag stale edits early across swarm sessions.
* Combines compact lexical+structural retrieval (`agentgrep`) with native swarm messaging and an NDJSON socket API.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Hardened `<15 MB` `srxd` daemon:** Runs every agent inside disposable workers confined by `Seatbelt`, `Landlock`, and `Cedar` policies (`ADR-0007`).
* **CoW worktrees + immutable signed binaries:** Isolates parallel edits inside APFS/Btrfs/ZFS CoW worktrees with `ChangeId` stacked diffs and strictly rejects live daemon self-edits.
* **Full six-surface ADE:** Extends daemon-backed swarms across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV over `iroh` P2P (`ADR-0001`, `ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Live daemon self-edits lacking reproducible signature gates.
* Shared working-tree collision warnings in place of isolated CoW worktrees and OS sandboxes.
* Terminal-only scope omitting graphical editors, Web, Mobile, Tablet, and TV clients.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from `jcode`.

---

## Primary Sources

* [1jehuang/jcode GitHub repository](https://github.com/1jehuang/jcode)
* [jcode Releases (`v1.11.7`)](https://github.com/1jehuang/jcode/releases)
* [Ratatui Rust TUI Framework](https://ratatui.rs/)

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [Pi Dossier](../pi/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
