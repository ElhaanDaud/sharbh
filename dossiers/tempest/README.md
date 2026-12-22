# Tempest

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [tempestai-dev/tempest](https://github.com/tempestai-dev/tempest)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Tauri 2** (**Rust** + **React 19 / TypeScript**), **SQLite** (Atlas graph), **D3**, **`hephaestus`** sandbox crate
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`tempest`** (`tempestai-dev/tempest`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tempestai-dev/tempest` | SPDX `Apache-2.0` | release `v0.1.25` | stars `204` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external agent CLIs inside Git worktrees; no standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal UI exists. |
| **Desktop GUI** | Native (Tauri 2) | Desktop workspace combining parallel agent sessions, diffs, and D3 graph canvas. |
| **IDE** | Partial | Visual knowledge base and session viewer only; no full LSP code editor. |
| **Web** | None | No hosted or `wasm32` browser client exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Atlas SQLite graph:** Stores shared code-symbol relations inside `.tempest/atlas/atlas.db` to skip redundant scans across agents.
* **Skip-permission flag gate:** `allowSkipPermissions` (default `false`) controls passing `--dangerously-skip-permissions`, `--yolo`, or `--dangerously-bypass-approvals-and-sandbox`.
* **`hephaestus` isolation crate:** `src-tauri/crates/hephaestus` wraps Windows Job Objects, macOS `Seatbelt` (`sandbox-exec`), and Linux `bubblewrap`.
* **Document `describes` edges:** D3 force graph links Markdown, PDF, YAML, and JSON docs directly to code symbols.

---

## Core Concepts & Technical Mechanisms

Tempest (`tempestai-dev/tempest`, `204` stars) is an `Apache-2.0` Tauri 2 desktop orchestrator (`v0.1.25`) pairing isolated Git worktrees with a shared SQLite Atlas knowledge graph, D3 visual canvas, and the cross-OS `hephaestus` sandbox crate.

* **Parallel Git worktree isolation:** Assigns each agent session a dedicated branch and worktree to avoid edit collisions.
* **Shared Atlas knowledge graph (`.tempest/atlas/atlas.db`):** Indexes repository symbols once into SQLite so parallel agents query one graph instead of re-reading files redundantly.
* **D3 visual knowledge canvas:** Displays Atlas code nodes alongside Markdown, PDF, YAML, and JSON docs joined by `describes` edges.
* **`hephaestus` process isolation:** Cross-OS Rust crate (`src-tauri/crates/hephaestus`) applies Windows Job Objects, macOS `Seatbelt`, and Linux `bubblewrap`.
* **Wrapped CLI roster:** Drives `Claude Code`, `Codex CLI`, `Gemini CLI`, `Cline`, `Aider`, and `Goose` in parallel.
* **Gated auto-approve flags:** Supports skip-permission flags (`--dangerously-skip-permissions`, `--yolo`, `--dangerously-bypass-approvals-and-sandbox`) behind `allowSkipPermissions` (default `false`).
* **Permission-skipping hazard:** When enabled, auto-approve flags strip native CLI safety prompts, leaving `hephaestus` as the sole containment line.
* **Tauri 2 WebView overhead:** Pairing OS WebViews with React 19 adds IPC latency and platform rendering variance.
* **Desktop-only footprint:** Omits SSH TUI, Web (`wasm32`), Mobile, Tablet, and TV clients.
* **Missing proof & diff layer:** Lacks `ChangeId` stacked diffs, blind `srx-oracle` checks, and zero-SaaS P2P collaboration.

```mermaid
flowchart LR
    UI["Tempest Desktop (Tauri 2 + React 19 + D3 Canvas)"] --> Atlas["Atlas SQLite Graph (.tempest/atlas/atlas.db)"]
    UI --> Heph["hephaestus (Win Job Objects / Seatbelt / bwrap)"]
    Heph --> CLIs["Wrapped CLIs (Claude / Codex / Gemini / Cline / Aider / Goose)"]
    CLIs --> Atlas
    Sharbh["Sharbh srx-index (Native SCIP + Tree-sitter + Fail-Closed Cedar)"] -.supersedes.-> Atlas
```

---

## Release Notes and Feature Evolution

* **`v0.1.25` (verified `2026-12-20`, `204` stars):** Early `Apache-2.0` release pushed `2026-12-18` with Atlas SQLite indexing, D3 canvas, and `hephaestus`.
* **Cross-OS sandbox focus:** Ships Windows Job Objects, macOS `Seatbelt`, and Linux `bubblewrap` inside one Tauri crate.
* **Default safety posture:** Keeps `allowSkipPermissions` set to `false` by default.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Artifact | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.tempest/atlas/atlas.db` | Index | Shared SQLite symbol + doc graph | Native `SCIP` + Tree-sitter (`srx-index`) |
| `describes` edges | Graph | Links MD/PDF/YAML/JSON to symbols | Typed `srx-index` doc-symbol links |
| `hephaestus` crate | Sandbox | Win Job Objects / `Seatbelt` / `bwrap` | Unified `srx-sandbox` (+ `AppContainer`) |
| `allowSkipPermissions` | Policy | Default `false`; toggles `--yolo` flags | **Forbidden:** fail-closed `Cedar` only |
| D3 force canvas | UI | Visual knowledge graph view | Pure-Rust native graph inside `srx-ui` |
| Wrapped CLI list | Agents | `6` external CLI agent runners | First-party `srx-agent` + `ACP v2` |

---

## Developer Workflow Analysis

1. **Index once:** Tempest builds `.tempest/atlas/atlas.db`, linking code symbols and local docs via `describes` edges on the D3 canvas.
2. **Fan out agents:** Parallel `Claude Code`, `Codex`, `Gemini`, `Cline`, `Aider`, or `Goose` sessions start inside Git worktrees wrapped by `hephaestus`.
3. **Query shared graph:** All active agents read Atlas symbol relations instead of running redundant full-repo scans.
4. **Sharbh upgrade:** Pure-Rust `srx-index` replaces SQLite/D3/WebView overhead with incremental `SCIP` + Tree-sitter graphs, strictly forbids skip-permission flags, and serves CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, and TV from `srxd` (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `204` GitHub stars on `tempestai-dev/tempest`, release `v0.1.25`, pushed `2026-12-18`, SPDX `Apache-2.0`.
* **Wrapped CLI breadth:** `6` named CLIs (`Claude Code`, `Codex CLI`, `Gemini CLI`, `Cline`, `Aider`, `Goose`).
* **Token savings from Atlas:** Independent benchmark reduction in repeated file-read tokens remains `Unmeasured`.
* **Tauri + D3 RSS:** Exact combined WebView, React 19, and SQLite memory footprint remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Default-false skip gate:** Keeping `allowSkipPermissions: false` by default avoids silent opt-out.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `tempestai-dev/tempest` `v0.1.25` as of `2026-12-20`.
* **Skip-permission flag hazard (pain point):** Passing `--dangerously-skip-permissions`, `--yolo`, or `--dangerously-bypass-approvals-and-sandbox` removes defense-in-depth tool gates.
* **Windows Job Objects gap (pain point):** Job Objects cap processes/memory without full filesystem/network confinement like `AppContainer` + `WFP`.
* **WebView IPC overhead (pain point):** Tauri 2 + React 19 + D3 adds cross-OS rendering variance and memory cost.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Smart shared-graph premise (`Atlas` `.tempest/atlas/atlas.db` cuts redundant scans); links docs to symbols (`describes`); cross-OS `hephaestus` sandbox crate; `Apache-2.0` (`204` stars, `v0.1.25`). |
| **Weaknesses** | Optional skip-permission flag injection (`--yolo`); WebView/React 19 IPC overhead; Windows Job Objects lack full FS/net isolation; wrapped external CLIs; desktop-only reach; no `srx-oracle`. |
| **Opportunities** | Sharing one incremental `SCIP` + Tree-sitter + doc-link graph across all parallel workers natively inside pure-Rust `srxd` with zero skip-permission flags. |
| **Threats** | Users toggling `allowSkipPermissions: true` and hitting destructive actions through Windows Job Object gaps. |

### Strategic Takeaways

* **SO:** Share one incremental `SCIP` and Tree-sitter symbol-plus-doc graph (`srx-index`) across all parallel agent worktrees automatically.
* **WO:** Eliminate Tauri WebView and React 19 overhead with pure-Rust rendering across all six surfaces (`ADR-0001`).
* **ST:** Forbid `--yolo` / `--dangerously-skip-permissions` flag injection permanently; gate every tool call via `Cedar` and `srx-sandbox` (`ADR-0007`).
* **WT:** Never treat Windows Job Objects alone as full filesystem or network isolation without `AppContainer`/`WFP` diagnostics.

---

## Competitive Positioning and TCO

| Dimension | `Tempest` (`v0.1.25`) | `Hadron` (`v0.34.11`) | `Sharbh` (`srx-index` + `srx-sandbox`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Tauri 2 + React 19 + D3 | Rust/`gpui` | `<15 MB` `srxd` + native UI | Minimal base RSS |
| **Offline / Air-Gap** | Fully offline local | Fully offline local | Full `AirgapLocal` default | Zero cloud needed |
| **Shared Context** | SQLite Atlas graph | `blake3` AST edits | `SCIP` + Tree-sitter + doc links | Single live index |
| **Safety Policy** | Optional `--yolo` flags | Static Merge Gate | Zero skip flags + `Cedar` ABAC | Fail-closed default |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Monorepo Lead** | Index repo once for 5+ parallel agents. | WebView/SQLite limits & CLI wrappers. | Low; open `SCIP` graph format. | Native `srx-index` shared graph. |
| **Docs-First Dev** | Link specs/PDFs directly to code symbols. | Desktop-only D3 canvas. | Low; plain Markdown/YAML specs. | Six-surface doc-to-symbol graph. |
| **Security Engineer** | Keep agents safe without `--yolo` shortcuts. | Windows Job Objects miss FS/net caps. | Zero; native `Cedar` engine. | Fail-closed cross-OS `srx-sandbox`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | External CLI impersonates trusted Atlas query. | Local SQLite DB file. | Authenticate `srx-index` IPC via `SO_PEERCRED`. |
| **Tampering** | Compromised agent poisons `.tempest/atlas/atlas.db`. | Separate Git worktrees only. | Verify index hashes against `ChangeId`. |
| **Repudiation** | Disputed run under `allowSkipPermissions: true`. | Project config toggle. | Forbid silent skip flags; log grants in `srx-audit.db`. |
| **Information Disclosure** | Windows Job Object allows `.env`/`~/.ssh` read. | Job Objects cap processes only. | Add `AppContainer`/`WFP` + `srx-proxy --broker`. |
| **Denial of Service** | Huge PDF/doc ingestion stalls D3 canvas. | Local rendering bounds. | Debounced worker indexing + virtualized UI. |
| **Elevation of Privilege** | `--dangerously-skip-permissions` strips tool checks. | Default `false` flag. | Never emit skip-permission flags anywhere. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`allowSkipPermissions` enabled carelessly** | Critical | Medium | Destructive un-gated agent ops | Policy alert | Disallow skip flags; enforce `Cedar` rules. |
| **Atlas SQLite graph goes stale** | Medium | High | Agents rely on outdated symbols | Hash mismatch | Atomic incremental `srx-index` refresh. |
| **Windows Job Object leaks files/net** | High | Medium | Host secret exposure | Capability probe | Pair with `AppContainer`/`WFP` + clear warn. |
| **WebView crash kills D3 canvas** | Low | Medium | UI reset mid-session | Exit event | Decoupled `srxd` keeps sessions alive. |
| **Wrapped CLI updates flag syntax** | Medium | High | Launch fails unexpectedly | Exit code error | Native `srx-agent` + stable `ACP v2`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets monorepo leads and docs-first developers orchestrating parallel `Claude Code`, `Codex CLI`, `Gemini CLI`, `Cline`, `Aider`, and `Goose` worktrees. |
| **Positioning & Messaging** | Positions as an `Apache-2.0` `Tauri 2` desktop orchestrator (`v0.1.25`, `204` stars) cutting redundant file scans via a shared `SQLite` Atlas graph and `D3` canvas. |
| **Distribution & Acquisition Channels** | Distributes via `tempestai-dev/tempest` on `GitHub` (`v0.1.25` releases) and `tempestai.dev`. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` (`$0` desktop app; `Undisclosed` commercial plans while users fund external CLI subscriptions). |
| **Sales Motion & Adoption Loop** | Developers index a repo into `.tempest/atlas/atlas.db`, view `describes` doc-to-symbol edges on `D3`, and launch `6` wrapped CLIs inside `hephaestus` worktrees. |
| **Ecosystem, Partnerships & Moats** | Built on cross-OS `hephaestus` (`Job Objects`, `Seatbelt`, `bubblewrap`) and shared Atlas context across six existing terminal coding agents. |
| **Retention, Expansion & Risks** | Expands via shared-graph workflows; risks include `allowSkipPermissions` `--yolo` flag hazards, incomplete Windows `Job Objects` FS/net isolation, and WebView IPC overhead. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win `Tempest` users hitting `Tauri 2`/`React 19` WebView lag, `allowSkipPermissions` safety hazards, Windows `Job Objects` isolation gaps, or missing SSH `TUI`, `Web`, and `Mobile` surfaces.
* **Migration & proof-of-value:** Replace `.tempest/atlas/atlas.db` and `D3` views with native `srx-index` (`SCIP` + `Tree-sitter` doc links), pure-Rust `srx-ui` (`ADR-0001`), `srx-agent` over `ACP v2`, and `Cedar`-enforced `srx-sandbox` (`ADR-0007`).
* **Counter-messaging:** Share one incremental symbol-plus-doc graph across parallel worktrees inside `<15 MB` `srxd` under `MIT` while forbidding `--yolo` skip flags permanently and closing Windows `AppContainer`/`WFP` gaps.

---

## How Sharbh Surpasses or Uses This

### What Makes Tempest Effective Today

* Shares one local SQLite Atlas knowledge graph across parallel agents to cut redundant scans and token spend (`204` stars, `v0.1.25`).
* Links Markdown, PDF, YAML, and JSON docs directly to code symbols on a visual D3 canvas (`describes` edges).
* Packages cross-OS isolation adapters inside `src-tauri/crates/hephaestus` under `Apache-2.0`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party pure-Rust graph and UI (`srx-index`):** Shares incremental `SCIP` and Tree-sitter symbol-plus-doc graphs without React 19 or WebView shells (`ADR-0001`).
* **Fail-closed defaults everywhere:** Forbids silent skip-permission flags permanently and gates every tool call via `Cedar` policies and cross-OS `srx-sandbox` (`ADR-0007`).
* **Native harness and six surfaces:** Runs `srx-agent` over `srx-pty` across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV while keeping external CLIs strictly optional.

### Structural Weaknesses Sharbh Refuses to Inherit

* Optional skip-permission CLI flag injection stripping tool-level approval gates.
* WebView-based desktop overhead across React 19 and Tauri IPC boundaries.
* Primary reliance on third-party CLI wrappers rather than a native Rust runtime.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Tempest.

---

## Primary Sources

* [tempestai-dev/tempest GitHub repository](https://github.com/tempestai-dev/tempest)
* [Tempest Releases (`v0.1.25`)](https://github.com/tempestai-dev/tempest/releases)
* [Tempest Website](https://tempestai.dev/)

---

## Cross-References

* [Claude Squad Dossier](../claude-squad/README.md)
* [Orca Dossier](../orca/README.md)
* [SCIP Dossier](../scip/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
