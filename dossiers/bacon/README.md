# bacon

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Canop/bacon](https://github.com/Canop/bacon)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong copyleft — incompatible with Sharbh's `MIT` core)
* **Language / Stack:** **Rust** TUI background code-checker CLI (`bacon.toml`, analyzer/transformer framework, companion `bacon-ls`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`bacon`** (`Canop/bacon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canop/bacon` | SPDX `AGPL-3.0` | release `v3.27.0` | stars `3,488` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`bacon` (`Canop/bacon`, `v3.27.0`) is a popular Rust terminal UI background code checker that watches source files and continuously runs `cargo check`, `clippy`, tests, or custom jobs inside a side terminal pane.

* **Declarative `bacon.toml` jobs:** Configures project-specific commands, env vars, summaries, and wrapping via `bacon --init` and custom job blocks.
* **Smart diagnostic ordering:** Prioritizes compiler errors ahead of warnings and initial root errors first so developers rarely scroll upward.
* **Interactive single-key shortcuts:** Switches live between jobs (`c` for `clippy`, `t` for tests, `d` for docs) and isolates failing tests with `f`.
* **Job replacement actions (`replace-job-with:`):** Supports chained workflows such as refreshing documentation live (`doc-open`) with toggled mouse capture.
* **Multi-ecosystem analyzer framework:** Extended past Rust using an internal analyzer/transformer model (adopting standardized `BURP` reporting) covering `ESLint` and Python test outputs.
* **Companion LSP (`bacon-ls`):** Bridges `bacon`'s background diagnostics directly into LSP editors (`Neovim`, `VS Code`) as a lighter alternative to `rust-analyzer`.
* **Deduplicated live terminal pane:** Re-renders compact diagnostic views automatically on every save without manual re-execution.
* **Low-friction installation:** Ships via `cargo install --locked bacon` and precompiled GitHub release binaries.
* **Strong copyleft (`AGPL-3.0`):** Permits standalone personal execution while prohibiting source embedding, linking, or redistribution inside `MIT` ADEs.
* **Standalone TUI duplication:** Duplicates file watching, build status, and diagnostic routing already owned inside `srxd`.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `bacon`, `bacon --init`, and job selector flags (`cargo install --locked bacon`). |
| TUI | Primary | Dedicated interactive terminal pane with hotkeys (`c`, `t`, `d`, `f`). |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Companion (`bacon-ls`) | External LSP bridge feeds diagnostics into `Neovim` or `VS Code`. |
| Web | Not shipped | No hosted web UI. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config & actions:** `bacon --init` creates `bacon.toml`; recent versions add `replace-job-with:` actions, custom job wrapping, and mouse-capture toggles.
* **Reporting format:** Internal analyzers adopt `BURP`-style output transforms for non-Rust tools (`ESLint`, Python tests).
* **Companion wrapper:** `bacon-ls` bridges background `bacon` diagnostics into external LSP clients.

---

## Architecture

```mermaid
flowchart LR
    FS["File Watcher"] --> Job["bacon.toml Job Runner (check / clippy / test)"]
    Job --> Ana["Analyzer & BURP Transformer"]
    Ana --> TUI["Standalone AGPL-3.0 TUI Pane"]
    Ana -. "Companion" .-> LS["bacon-ls LSP Bridge (Neovim / VS Code)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v3.27.0` carries `3,488` GitHub stars with active commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes no quantitative idle-RSS or latency comparison against direct `cargo check --message-format=json` streaming (`unmeasured` CPU/memory overhead per watched workspace).
* **License constraint:** `AGPL-3.0` yields `0` linkable crates permissible inside Sharbh's `MIT` workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **`AGPL-3.0` strong copyleft:** Linking, modifying, vendoring, or adapting `bacon` source triggers `AGPL-3.0`, violating Sharbh's `MIT` core allowlist (`AGENTS.md` Section 1).
* **Redundant standalone TUI:** Spawns a separate interactive terminal pane disconnected from `srxd`, agent context windows, and `VerificationEnvelope` receipts.
* **ANSI parsing vs. structured JSON:** Traditional job views focus on terminal display rather than feeding structured `rustc`/`clippy` JSON directly to coding agents.
* **Extra process & lock contention:** Running `bacon` beside `rust-analyzer` and agent builds fights over Cargo's `target/` directory lock.
* **No worktree lease awareness:** Watches one checkout blindly without coordinating CoW worktree jobs or Resource Lease Broker caps.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Snappy background `cargo check`/`clippy`/`test` feedback with smart error-first ordering and clean deduplication.

### How Sharbh Outperforms or Uses It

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

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
