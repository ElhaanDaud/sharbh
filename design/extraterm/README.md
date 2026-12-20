# Extraterm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [sedwards2009/extraterm](https://github.com/sedwards2009/extraterm)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript, Electron, Qt
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Extraterm**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sedwards2009/extraterm` | SPDX `MIT` | release `v0.82.0` | stars `2,838` | pushed `2026-12-12` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Early Command-Frame Model:** Pioneered wrapping individual shell command executions and outputs into distinct visual "command frames" that can be selected, copied, popped out, searched, or manipulated as structured units inside scrollback.
* **Inline Output Viewers & Hybrid UI:** Supported inline image/file inspection inside TypeScript/Electron and Qt desktop shells with Python helper scripts for shell integration.

---

## Architectural Trade-offs & Limitations

* **Electron / Qt Runtime Weight:** Maintaining TypeScript alongside Electron (and Qt variants) plus Python integration scripts adds multi-runtime bloat, high idle memory usage, and rendering latency incompatible with a native Rust ADE.
* **Superseded Command-Block Architecture:** Newer semantic-block designs (standard `OSC 133` prompt marks, Contour's foldable gutter blocks, Warp's `SumTree` height index, WaveTerm's typed SQLite-backed blocks, and Rex's `OSC 7501`/`7577`) deliver structured outputs cleanly on top of native GPU renderers without Electron/Qt overhead.
* **Missing Persistence & Agent Infrastructure:** Provides no crash-isolated persistent PTY daemon, CoW worktree orchestrator, `Cedar` policy engine, OS sandbox, or blind holdout verifier.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated early that treating command outputs as addressable, copyable "command frames" with inline viewers improves log inspection and command reuse over raw flat line buffers.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Despite MIT licensing, Extraterm's aging Electron/Qt + TypeScript + Python stack conflicts with Sharbh's native pure-Rust architecture and memory budgets.
* **No direct integration or bundling:** Sharbh excludes Extraterm from its Cargo graph, release archives, and default workflows.
* **Native pure-Rust successor:** Sharbh delivers structured, foldable command blocks natively inside `srx-pty` (`<15 MB` base RSS) and `srx-ui` using standard `OSC 133` (`A`/`B`/`C`/`D`) markers, `OSC 7501` agent status badges, `OSC 7577` resume records, and a prefix-sum/B-tree height index — matching the historical command-frame intent at native GPU speeds and minimal RAM.

### Structural Weaknesses Sharbh Refuses to Inherit
* Heavy Electron/Qt + TypeScript/Python multi-runtime packaging and idle memory overhead.
* Proprietary/bespoke command-frame shell integration superseded by standard `OSC 133` / `7501` / `7577` wire protocols.
* Coupling between frame state and a single desktop GUI window with no crash-isolated daemon persistence.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
