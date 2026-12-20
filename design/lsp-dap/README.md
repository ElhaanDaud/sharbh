# LSP & DAP

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
* **Access & License:** Open specs (**MIT** / `CC-BY`)
* **Language / Stack:** JSON-RPC stdio/pipe
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **LSP & DAP**

---

## Core Concepts & Technical Mechanisms

LSP (Language Server Protocol) and DAP (Debug Adapter Protocol) are Microsoft-originated open wire protocols standardizing compiler-accurate language intelligence and interactive debugging across editors:

* **LSP (JSON-RPC 2.0, MIT SDKs / CC-BY-4.0 docs):** Exposes diagnostics, completions, hover, go-to-definition, references, rename, code actions, and semantic tokens across virtually every programming language.
* **DAP (JSON-RPC-like framed protocol, MIT SDKs / CC-BY-3.0–4.0 docs):** Standardizes breakpoints, stepping, stack frames, variable inspection, watch expressions, and launch/attach across debug adapters (`LLDB`, `GDB`, `debugpy`, `dlv`, `js-debug`).
* **Stateful sync & memory cost:** LSP tracks open buffers via `didOpen`/`didChange` and consumes **400 MB–2 GB RAM per running server instance** (with slow cold starts on large workspaces). Out-of-band agent edits on disk require explicit file-watcher synchronization so editor buffers and server state do not diverge.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External language/debug adapter child processes speaking JSON-RPC over stdio/pipes, orchestrated by `srx-index`.
* **Licensing & supply-chain posture:** Specifications and official SDK types are permissive (`MIT` / `CC-BY`). Note `lsp-types` (`0.97.x`, `MIT`) upstream maintenance occasionally lags newer LSP 3.17+ additions; isolate wire structs behind an internal Sharbh trait/fork if newer fields are needed.
* **Memory multiplication across parallel worktrees:** Spawning one LSP per agent worktree quickly exhausts a 16 GB laptop when 5–10 parallel worktrees are active (`5 × 1 GB = 5 GB`).
* **Adapter variance:** DAP feature parity varies widely across languages and runtimes.
* **Verdict rationale:** Primary code-intelligence and debugger protocols managed by `srx-index`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broadest compiler-accurate ecosystem coverage for diagnostics, type-aware refactoring, and multi-language debugging without writing custom compiler frontends inside the ADE.
* Standardizes both human editor tooling and agent verification/diagnostics queries over one open protocol pair.

### How Sharbh Outperforms or Uses It
* **Worktree-bound LRU eviction inside `srx-index`:** Binds LSP instances per worktree with strict LRU eviction governed by the `srxd` Resource Lease Broker (`Interactive > Foreground > Batch`). Idle worktree servers shut down automatically before hitting laptop memory ceilings.
* **Zero-RAM SCIP fast path:** Uses SCIP Protobuf graphs for cold cross-file navigation and read-only scans, spawning heavy LSP children only for live editing, unsaved-buffer diagnostics, and verification steps.
* **Unified buffer/disk sync & typed UTF-16 conversion:** Converts `ropey` (`ByteOffset`/`CharOffset`) cleanly into LSP `Utf16UnitOffset` and notifies active LSPs on disk updates from isolated agent worktrees so diagnostics never drift.
* **Phased DAP adoption:** Reuses existing stdio/TCP debug adapters behind `srx-index` after core editor/terminal/agent loops settle, exposing structured stack/variable snapshots to both humans and agents under `Cedar` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unbounded per-worktree LSP sprawl:** Enforces hard LRU caps and Resource Lease Broker eviction rather than letting idle `rust-analyzer`/`tsserver`/`clangd` processes consume all RAM.
* **No unisolated LSP crashes taking down the UI:** Child server crashes or OOM kills stay contained inside `srx-index` without dropping editor buffers or live PTY sessions.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
