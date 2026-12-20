# OMP / Oh-My-Pi (`can1357/oh-my-pi`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [can1357/oh-my-pi](https://github.com/can1357/oh-my-pi)
* **Access & License:** Open-source, **MIT** (`cargo-deny` enforced)
* **Language / Stack:** ~80k LOC **Rust** core + TypeScript / **Bun** harness (Stencil Labs; evolved from Mario Zechner's `Pi` framework); 60+ LLM providers
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMP / Oh-My-Pi** (`can1357/oh-my-pi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `can1357/oh-my-pi` | SPDX `MIT` | release `v19.8.6` | stars `41,511` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Hash-Anchored Edits (`hashline`)
* Replaces brittle whole-file rewrites and line-number search/replace blocks with **content-hash line anchors** emitted alongside file reads.
* Models address target lines by explicit short content hash rather than fragile line numbers or copied multi-line context blocks; edits fail closed if the file mutated concurrently. Reported benchmarks cut edit output token volume by up to ~61% while eliminating malformed-diff retry loops.

### Integrated LSP & DAP Tooling
* **LSP-wired editing:** Exposes semantic go-to-definition, reference tracking, diagnostics, and symbol renames (`workspace/willRenameFiles`), propagating updates across re-exports, barrel files, and aliased imports rather than relying on raw `grep` + text replacement.
* **DAP debugger hooks:** Integrates debug adapters (`dlv`, `debugpy`, `lldb-dap`/`lldb`) so the agent can attach to binaries, set breakpoints, step execution, inspect stack frames, and evaluate variables on hangs or segfaults.

### Subagents & Persistent Execution Kernels
* Spawns isolated subagents in separate Git worktrees returning schema-validated results to the parent.
* Runs persistent Python and Bun execution kernels capable of calling back into agent tools across turns.

### Surfaces and Unofficial / Power-User Variations
* **Terminal UI (TUI):** Provides the primary interactive interface for agent sessions and subagent worktrees.
* **31+ built-in tools:** Bundles an LSP client, DAP debugger, browser and web search, Python kernel, and hash-line edits.
* **External memory backends:** Connects optional memory systems such as `Hindsight` alongside the TUI.

---

## Architectural Trade-offs & Limitations

* **Hybrid TS/Bun + Rust split:** Keeping the outer agent loop and tool host in TypeScript on Bun retains JS runtime memory overhead, cross-FFI serialization, and Bun toolchain coupling alongside the ~80k LOC Rust core.
* **LSP/DAP RAM pressure under parallel worktrees:** Launching full language servers (400 MB–2 GB each) and debug adapters per subagent worktree quickly saturates 16 GB laptops without a centralized LRU/Resource Lease Broker.
* **Unconfined persistent kernels:** Persistent stateful kernels with direct callback access expand the blast radius of prompt injection unless tightly boxed inside OS namespaces/microVMs and `Cedar` capability policies.
* **Single-agent harness scope:** Lacks a unified desktop/TUI IDE shell, Task DAG IR, sequential Refinery merge queue, Git 3.0 `ChangeId` provenance, and blind holdout `srx-oracle`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Hash-anchored edits** cut output tokens and stop malformed-diff retries while failing closed against stale concurrent writes.
* First-class **LSP** semantic editing and **DAP** live debugging move coding agents from blind text manipulation to compiler- and runtime-grounded engineering.

### How Sharbh Outperforms or Uses It
* **100% pure-Rust implementation with zero TS/Bun runtime:** Reimplements hash-anchored edits (`BufferRev` / content-hash CAS), LSP semantic edit tools, and DAP debugging hooks natively inside `srx-agent` and `srx-index` — eliminating the hybrid Bun/TS split and keeping idle `srx-agent` RSS under `<40 MB`.
* **LRU-bounded LSP/DAP + Resource Lease Broker:** Manages heavy per-worktree language servers and debuggers centrally inside `srx-index` (`<30 MB` idle, explicit LRU eviction and memory accounting in `srx diag top`) instead of duplicating unbounded LSP/DAP trees across subagents.
* **Sandboxed PTC replacing ambient persistent kernels:** Offers multi-step tool chaining inside confined `psychoscript` / `WASI 0.3` (`wasmtime 48.0` LTS, `fuel`/memory caps, default-deny WIT) and OS-isolated `srx-sandbox` processes behind `Cedar` policies and `TrustRank × ActionRisk` memory non-amplification.
* **Full ADE integration:** Shares the same `ropey` + Tree-sitter + SCIP index, `srx-pty` terminal daemon, Task DAG IR, **Refinery** merge queue, and `srx-oracle` blind holdouts across both interactive editing and autonomous waves.

### Structural Weaknesses Sharbh Refuses to Inherit
* Carrying a Bun/TypeScript orchestration runtime in front of an 80k LOC Rust core.
* Spawning unmanaged per-worktree LSP/DAP processes with no host-wide RAM/LRU broker.
* Ambient-privilege persistent REPL kernels lacking `fuel`/memory limits, `Cedar` deny-wins policies, or OS egress tiers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Pi Dossier](../pi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
