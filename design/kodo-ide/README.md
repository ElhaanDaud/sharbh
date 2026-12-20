# Kodo IDE

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ikamensh/kodo](https://github.com/ikamensh/kodo)
* **Access & License:** **Proprietary** / .NET
* **Language / Stack:** .NET desktop coding client
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodo IDE** *(distinct from MIT Python `ikamensh/kodo` orchestrator and `OpenKodo/openkodo` desktop IDE)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikamensh/kodo` | SPDX `MIT` | release `0.5.1` | stars `140` | pushed `2026-09-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* Proprietary .NET desktop coding client packaging editor and agent workflows for desktop environments.

---

## Architectural Trade-offs & Limitations

* **Closed-source proprietary license:** No source code, open wire protocol, or permissive crates available for auditing or embedding in an `MIT OR Apache-2.0` workspace.
* **Incompatible .NET runtime stack:** Requires a .NET desktop host misaligned with Sharbh's pure-Rust macOS/Linux target architecture and `<50 MB` idle daemon budget.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves desktop developers targeting its proprietary .NET ecosystem workflow.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, and interop list due to proprietary licensing and incompatible .NET desktop runtime.
* **Clean-room pure-Rust replacement:** Sharbh delivers unified IDE, terminal, and multi-agent worktree orchestration in pure Rust across macOS and Linux via `srxd`, `srx-pty`, and `srx-ui`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary licensing blocking audits and open redistribution.
* Heavy desktop runtime dependency disconnected from Rust/Unix-socket control planes and `Cedar`/`Landlock` isolation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 19)
* [Kodo Dossier](../kodo/README.md)
* [OpenKodo Dossier](../openkodo/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
