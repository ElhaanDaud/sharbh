# bacon

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [Canop/bacon](https://github.com/Canop/bacon)
* **Access & License:** **AGPL-3.0** *(strong copyleft)*
* **Language / Stack:** **Rust** TUI background code-checker CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`bacon`** (`Canop/bacon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canop/bacon` | SPDX `AGPL-3.0` | release `v3.27.0` | stars `3,488` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`bacon` (`Canop/bacon`) is a Rust terminal UI utility that watches project files and continuously re-runs `cargo check`, `clippy`, `test`, or custom jobs in the background, presenting deduplicated diagnostics in a live terminal pane.

---

## Architectural Trade-offs & Limitations

* **Strong Copyleft (`AGPL-3.0`):** While running an unmodified `bacon` binary as a standalone user tool does not taint a user's own project, embedding, linking, modifying, redistributing, or adapting `bacon` source triggers **`AGPL-3.0`**, violating Sharbh's `MIT` license requirement.
* **Redundant Interactive TUI:** `bacon` renders its own standalone interactive TUI pane, duplicating the diagnostics, file-watcher, and build-status surfaces that Sharbh already owns inside `srxd` and its native GPU/TUI panes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Responsive background `cargo check` / `clippy` feedback loop with clean diagnostic deduplication and minimal configuration for terminal-only Rust developers.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** `AGPL-3.0` copyleft prohibits embedding, vendoring, or adapting `bacon` source inside Sharbh's `MIT` core.
* **No direct integration or bundling:** Sharbh excludes `bacon` from its Cargo graph, release archives, and default workflows.
* **Clean-room native Rust replacement:** Sharbh builds background diagnostic watching directly in permissive Rust using standard filesystem notifications + `cargo check --message-format=json` (and `clippy`), streaming structured diagnostics directly to both human UI panes and coding agents inside `VerificationEnvelope` without an extra TUI wrapper or `AGPL-3.0` code.

### Structural Weaknesses Sharbh Refuses to Inherit
* `AGPL-3.0` copyleft exposure inside a pure `MIT OR Apache-2.0` Rust workspace.
* Separate standalone TUI diagnostics loops detached from Sharbh's unified `srxd`, agent context, and `VerificationEnvelope`.
* Scraping ANSI terminal output instead of consuming structured `--message-format=json` compiler diagnostics.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
