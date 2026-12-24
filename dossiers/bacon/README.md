# bacon

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Canop/bacon](https://github.com/Canop/bacon)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong copyleft — incompatible with Sharbh's `Apache-2.0` core)
* **Language / Stack:** **Rust** TUI background code-checker CLI (`bacon.toml`, analyzer/transformer framework, companion `bacon-ls`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`bacon`** (`Canop/bacon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canop/bacon` | SPDX `AGPL-3.0` | release `v3.27.0` | stars `3,489` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Primary | `bacon`, `bacon --init`, and job selector flags (`cargo install --locked bacon`). |
| **TUI** | Primary | Dedicated interactive terminal pane with hotkeys (`c`, `t`, `d`, `f`). |
| **Desktop GUI** | Not shipped | No native desktop app. |
| **IDE** | Companion (`bacon-ls`) | External LSP bridge feeds diagnostics into `Neovim` or `VS Code`. |
| **Web** | Not shipped | No hosted web UI. |
| **Mobile** | Not shipped | No iOS or Android client. |
| **Tablet** | Not shipped | No tablet interface. |
| **TV** | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config & actions:** `bacon --init` creates `bacon.toml`; recent versions add `replace-job-with:` actions, custom job wrapping, and mouse-capture toggles.
* **Reporting format:** Internal analyzers adopt `BURP`-style output transforms for non-Rust tools (`ESLint`, Python tests).
* **Companion wrapper:** `bacon-ls` bridges background `bacon` diagnostics into external LSP clients.

---

## Core Concepts & Technical Mechanisms

`bacon` (`Canop/bacon`, `v3.27.0`, `3,488` stars) is an `AGPL-3.0` Rust terminal background code checker that watches source files and continuously runs `cargo check`, `clippy`, tests, or custom jobs inside a side pane.

* **Declarative `bacon.toml` jobs:** Configures project commands, env vars, summaries, and wrapping via `bacon --init` and custom job blocks.
* **Smart diagnostic ordering:** Places compiler errors before warnings and initial root errors first to eliminate upward scrolling.
* **Interactive single-key shortcuts:** Switches live between `c` (`clippy`), `t` (tests), `d` (docs), and `f` (isolate failing tests).
* **Chained actions (`replace-job-with:`):** Supports live doc refreshes (`doc-open`) alongside mouse-capture toggles.
* **Multi-ecosystem analyzers (`BURP`):** Extends beyond Rust with analyzer/transformer rules covering `ESLint` and Python test output.
* **Companion LSP (`bacon-ls`):** Bridges background diagnostics directly into `Neovim` or `VS Code` as a lightweight `rust-analyzer` supplement.
* **Deduplicated live terminal pane:** Re-renders compact diagnostic panes on every file save with zero manual re-runs.
* **Low-friction installation:** Installs via `cargo install --locked bacon` or precompiled GitHub release binaries.
* **Strong copyleft (`AGPL-3.0`):** Prohibits source embedding, linking, or redistribution inside Sharbh's `MIT` workspace.
* **Cargo `target/` lock contention:** Running beside `rust-analyzer` and agent builds competes for the same `target/` lock unless brokered.

```mermaid
flowchart LR
    FS["File Watcher"] --> Job["bacon.toml Job Runner (check / clippy / test)"]
    Job --> Ana["Analyzer & BURP Transformer"]
    Ana --> TUI["Standalone AGPL-3.0 TUI Pane"]
    Ana -. "Companion" .-> LS["bacon-ls LSP Bridge (Neovim / VS Code)"]
```

---

## Release Notes and Feature Evolution

* **`v3.27.0` (verified `2026-12-20`, `3,488` stars):** Mature `AGPL-3.0` Rust release pushed `2026-12-18` with `BURP` analyzers and `replace-job-with:` actions.
* **Non-Rust expansion:** Grew past `cargo` jobs to wrap `ESLint` and Python test outputs cleanly.
* **IDE ecosystem:** Companion `bacon-ls` feeds background diagnostics into `Neovim` and `VS Code`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `bacon.toml` / `bacon --init` | Config | Declarative job definitions | `.srx/config.toml` + `cargo xtask` |
| `c` / `t` / `d` / `f` | TUI keys | `clippy`, test, docs, failing tests | Native `srx-tui` / `srx-ui` diagnostic keys |
| `replace-job-with:` | Action | Chains job transitions (`doc-open`) | Typed `srx-kernel` task triggers |
| `BURP` analyzer | Parsing | Transforms `ESLint`/Python outputs | Structured JSON / `SARIF` parsers |
| `bacon-ls` | LSP bridge | Feeds `Neovim` / `VS Code` | Built-in `srxd` diagnostics stream |
| `cargo install --locked bacon` | Install | Standalone `AGPL-3.0` binary | Built into `MIT` `srxd` daemon |

---

## Developer Workflow Analysis

1. **Initialize jobs:** Developer runs `bacon --init` to generate `bacon.toml` inside a Rust workspace.
2. **Watch side pane:** Running `bacon` continuously re-executes `check`, `clippy`, or `test` on save, putting root errors at the top.
3. **Toggle checks:** Keys `c`, `t`, `d`, and `f` switch checks interactively while `bacon-ls` optionally pushes lines to editors.
4. **Sharbh approach:** Streams OS file events + `cargo check --message-format=json` (`clippy`/`nextest`) natively inside `MIT` `srxd`, feeding both human panes and agent `VerificationEnvelope` records while brokering `target/` locks with `sccache`.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v3.27.0` carries `3,488` GitHub stars with active commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes no quantitative idle-RSS or latency comparison against direct `cargo check --message-format=json` streaming (`Unmeasured` CPU/memory overhead per watched workspace).
* **License constraint:** `AGPL-3.0` yields `0` linkable crates permissible inside Sharbh's `MIT` workspace.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` strong copyleft:** Linking, modifying, vendoring, or adapting `bacon` source violates Sharbh's `Apache-2.0` core allowlist.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `Canop/bacon` `v3.27.0` as of `2026-12-20`.
* **ANSI vs. structured JSON (pain point):** Terminal-oriented display formatting forces extra parsing versus consuming `--message-format=json` directly.
* **`target/` lock contention (pain point):** Fighting `rust-analyzer` and agent builds over one `target/` lock stalls feedback loops.
* **No worktree awareness (pain point):** Watches one checkout blindly without coordinating parallel CoW worktrees.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Snappy error-first background `check`/`clippy`/`test` UX (`3,488` stars, `v3.27.0`); `c`/`t`/`d`/`f` hotkeys; `BURP` multi-language analyzers; `bacon-ls` LSP bridge. |
| **Weaknesses** | **`AGPL-3.0`** strong copyleft blocks `MIT` reuse; detached standalone TUI outside `srxd`; `target/` lock contention; ANSI display bias; no CoW worktree awareness. |
| **Opportunities** | Implementing clean-room `MIT` `--message-format=json` background watching inside `srxd` coupled with the Resource Lease Broker and `sccache`. |
| **Threats** | Accidental `AGPL-3.0` dependency or code borrowing polluting an `MIT` workspace. |

### Strategic Takeaways

* **SO:** Consume `cargo check --message-format=json` directly inside `srxd` to feed both human UI panes and agent `VerificationEnvelope` records.
* **WO:** Coordinate parallel background checks through the Resource Lease Broker and `sccache` to prevent `target/` lock deadlocks.
* **ST:** Exclude `Canop/bacon` and `bacon-ls` strictly via `cargo-deny` SPDX gates in CI.
* **WT:** Never scrape ANSI terminal panes when structured compiler JSON or `SARIF` output exists.

---

## Competitive Positioning and TCO

| Dimension | `bacon` (`v3.27.0`, `AGPL-3.0`) | `rust-analyzer` Flycheck | `Sharbh` (`srxd` Watcher) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` (excluded) | `MIT OR Apache-2.0` | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Extra TUI process | Part of LSP server | Built into `<15 MB` `srxd` | Zero duplicate watch |
| **Offline / Air-Gap** | Fully offline local | Fully offline local | Full `AirgapLocal` default | Zero cloud needed |
| **Lock Coordination** | Fights `target/` lock | Separate target option | Broker + `sccache` | Deadlock-free |
| **Sharbh Status** | **Disqualified** | `Interop` LSP | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Developer** | See root compiler errors instantly on save. | `target/` lock clashes with `rust-analyzer`. | Low; standard `cargo` flags. | Brokered `srxd` watcher + JSON. |
| **Agent Operator** | Feed live compiler diagnostics into agents. | ANSI TUI lacks `VerificationEnvelope`. | Zero; native JSON routing. | Structured `srxd` diagnostics. |
| **Compliance Lead** | Keep `AGPL-3.0` out of `MIT` distributions. | Strong copyleft license on `bacon`. | Zero; zero code reused. | `cargo-deny` SPDX allowlist. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted repo `bacon.toml` mimics benign check. | User starts `bacon` manually. | Committed-`HEAD` `.srx/` trust gate. |
| **Tampering** | Malicious build script runs on auto-watch save. | Standard user OS permissions. | Run checks inside `srx-sandbox` jail. |
| **Repudiation** | Disputed failing test vs pass before commit. | Transient terminal pane only. | Signed `VerificationEnvelope` in `srx-audit.db`. |
| **Information Disclosure** | Env vars or stderr leak secrets in TUI pane. | Local terminal display only. | Pre-display `srx-redact` masking. |
| **Denial of Service** | Rapid saves trigger endless `cargo` thrash. | File-watch debouncing. | Broker lease queue + debounce caps. |
| **Elevation of Privilege** | Custom job executes arbitrary command in repo. | User config execution. | Fail-closed `Cedar` + trust approval. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` code copied into `MIT` core** | Critical | Low | Legal license violation | `cargo-deny` / audit | Strict clean-room study only. |
| **`target/` lock deadlock with agent build** | Medium | High | Stalled diagnostics & CI | Lock wait warning | Resource Lease Broker + `sccache`. |
| **ANSI format change breaks parser** | Low | Medium | Garbled error list | Display glitch | Consume `--message-format=json` directly. |
| **Save storm burns laptop CPU/battery** | Low | Medium | Sluggish editor UI | CPU spike | Debounced file events + Broker cap. |
| **Detached TUI hides error from agent** | Medium | High | Agent repeats failed edit | Turn loop waste | Route structured JSON straight to agent. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual Rust developers and Neovim/VS Code terminal users who want an instant side-pane file watcher for `cargo check`, `clippy`, and tests. |
| **Positioning & Messaging** | Markets a zero-scroll, error-first background compiler TUI (`c`, `t`, `d`, `f` hotkeys) that puts root Rust compiler errors at the top on every save. |
| **Distribution & Acquisition Channels** | Spreads organically via `Canop/bacon` (`3,489` stars, `v3.27.0`), `crates.io` (`cargo install --locked bacon`), `dystroy.org/bacon`, and GitHub binary releases. |
| **Pricing, Packaging & Monetization** | `$0` `AGPL-3.0` open-source standalone binary and companion `bacon-ls` bridge; zero commercial SaaS tiers (`Undisclosed` maintainer donations). |
| **Sales Motion & Adoption Loop** | Single-command bottom-up adoption: developers run `bacon --init` for `bacon.toml`, keep a terminal pane open, and pair `bacon-ls` with `Neovim` or `VS Code`. |
| **Ecosystem, Partnerships & Moats** | Fast UX reputation in the Rust community, `replace-job-with:` chaining, `BURP` analyzers for `ESLint` and Python tests, and lightweight `bacon-ls` diagnostics. |
| **Retention, Expansion & Risks** | `AGPL-3.0` blocks permissive `MIT` linking (`0` usable crates); fights `rust-analyzer` over Cargo `target/` locks; ANSI panes lack `VerificationEnvelope` or CoW worktree awareness. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `Canop/bacon` and `bacon-ls` `Disqualified` under `cargo-deny` SPDX gates to keep `AGPL-3.0` copyleft code completely out of Sharbh's `MIT` workspace.
* **Migration to `MIT` pure-Rust Sharbh crates:** Stream OS events and `cargo check --message-format=json` (`clippy`/`nextest`) inside `MIT` `srxd` (`<15 MB`), `srx-tui`, and `srx-ui`. Coordinate `target/` locks with `sccache` and the Resource Lease Broker.
* **Auditability & governance counter-messaging:** Deliver error-first hotkeys alongside structured `SARIF` and `VerificationEnvelope` receipts in `srx-audit.db`, pre-display `srx-redact` masking, and `srx-sandbox` execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Snappy background `cargo check`/`clippy`/`test` feedback with smart error-first ordering and clean deduplication.

### How Sharbh Outperforms or Uses This

* **Verdict: `Disqualified`:** Sharbh excludes `Canop/bacon` completely from its `MIT` Cargo graph, release archives, and default workflows due to `AGPL-3.0`.
* **Clean-room native diagnostic watcher:** Streams OS file notifications + `cargo check --message-format=json` (`clippy`/`nextest`) directly inside `srxd` under `MIT`, feeding both human panes and agent `VerificationEnvelope` records simultaneously.
* **Brokered `target/` concurrency:** Coordinates background checks through the Resource Lease Broker and `sccache` so checks never deadlock parallel agent builds.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft exposure inside an `MIT` Rust workspace.
* Standalone TUI watchers detached from `srxd`, agent loops, and `VerificationEnvelope` state.
* Scraping ANSI text instead of consuming structured `--message-format=json` compiler output.

---

## Primary Sources

* [Canop/bacon GitHub repository](https://github.com/Canop/bacon)
* [bacon official documentation](https://dystroy.org/bacon/)
* [bacon on crates.io](https://crates.io/crates/bacon)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
