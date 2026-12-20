# Tabby

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [Eugeny/tabby](https://github.com/Eugeny/tabby)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript, Electron, Angular
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Tabby**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Eugeny/tabby` | SPDX `MIT` | release `v1.0.238` | stars `75,923` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Multi-Protocol Connection Manager:** Bundles SSH, serial port, and Telnet connection profiles, saved vault credentials, and YAML configuration inside a tabbed desktop client.
* **Web-Technology Plugin Architecture:** Built on TypeScript, Electron (Chromium), Angular, and native C++ addons with a JavaScript plugin system extending themes, shells, and protocol handlers.

---

## Architectural Trade-offs & Limitations

* **Electron / Angular Memory & Latency Footprint:** Bundling Chromium, Node.js, Angular, and native C++ addons pushes baseline RSS and startup time far beyond Sharbh's native Rust reference budgets (`<50 MB` idle `srxd`, `<15 MB` base `srx-pty`, `<500 MB` active baseline).
* **No Agentic or ADE Primitives:** Lacks crash-isolated daemon persistence surviving UI restarts, semantic command blocks (`OSC 133`/`7501`/`7577`), multi-agent CoW worktree orchestration, integrated code editing, and OS-level sandboxing or `Cedar` policy gates.
* **JS Plugin Supply-Chain Surface:** Unrestricted in-process JavaScript plugins carry full host Node.js/Electron privileges rather than fuel-capped, default-deny `WASI 0.3` isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines everyday SSH, serial, and Telnet profile management with cross-platform tabs and YAML configuration under a permissive MIT license.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Despite permissive MIT licensing, Tabby's Electron/Angular/C++ addon runtime conflicts directly with Sharbh's pure-Rust performance, startup, and idle RSS budgets and offers no reusable Rust crate or differentiating protocol.
* **No direct integration or bundling:** Sharbh excludes Tabby from its Cargo graph, release archives, and default workflows. SSH session management and remote attachment run natively via Sharbh's pure-Rust `srx-pty`, `Ratatui` SSH/CLI client, and static remote SSH shim (keeping local workflows operational offline).
* **Sandboxed extensibility:** Extensions run as signed `SKILL.md` playbooks, out-of-process `MCP` tools, or capability-bounded `WASI 0.3` modules inside `srx-wasm` — never unrestricted in-process Node.js plugins.

### Structural Weaknesses Sharbh Refuses to Inherit
* Electron/Chromium + Angular runtime memory overhead and sluggish startup incompatible with `<50 MB` daemon / `<15 MB` PTY-shim budgets.
* Unsandboxed JavaScript plugin execution with full host filesystem and network access.
* Terminal-only connection-manager scope lacking persistence daemons, semantic agent protocols, and worktree verification workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
