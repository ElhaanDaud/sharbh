# LSP 3.18 and DAP (Language Server & Debug Adapter Protocols)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [LSP 3.18 Specification](https://microsoft.github.io/language-server-protocol/) | [DAP Specification](https://microsoft.github.io/debug-adapter-protocol/) | [microsoft/language-server-protocol](https://github.com/microsoft/language-server-protocol)
* **Access & License:** Open specifications, **MIT** / **CC-BY-4.0** docs *(protocol specs only; individual language servers carry their own licenses)*
* **Language / Stack:** JSON-RPC 2.0 over `stdio` / sockets (`Content-Length` framed); capability-negotiated client/server contracts
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/language-server-protocol` | spec `LSP 3.18 / DAP` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Headless agents invoke LSP diagnostics and DAP stepping over `stdio` JSON-RPC 2.0. |
| **TUI** | Full | Powers Neovim, Helix, Emacs, and Sharbh `srx-tui` code intelligence and debugging. |
| **Desktop GUI** | Full | Standard backbone across VS Code, Zed, RSCode, and Sharbh `srx-ui`. |
| **IDE** | Full | Universal decoupling between editor buffers and language/runtime analyzers. |
| **Web** | Partial | Bridged over WebSockets for browser IDEs and remote workspaces. |
| **Mobile** | Indirect | Accessed via remote host daemons (`srxd`). |
| **Tablet** | Indirect | Same remote host path. |
| **TV** | None | Protocol layer only. |

### Hidden Flags, Environment Variables, and Wrappers

* **LSP `3.18` headline capabilities:** Formalizes `inlineCompletionProvider` (ghost text / AI edits), dynamic text document content, folding range refreshes, multi-range formatting, and snippets inside workspace edits.
* **Capability negotiation (`initialize`):** Both sides advertise exact `ClientCapabilities` and `ServerCapabilities` during handshake; unsupported requests degrade cleanly.
* **Headless agent DAP usage:** Autonomous coding agents increasingly drive DAP (`scopes`, `variables`, conditional breakpoints, `restartFrame`) headlessly to verify runtime behavior beyond static compiler checks.

---

## Core Concepts and Technical Mechanisms

* **LSP static intelligence (`3.18`):** Decouples editors from compilers via JSON-RPC 2.0 (`textDocument/didChange`, `definition`, `references`, `diagnostic`, `codeAction`, `inlineCompletion`). Supports UTF-8/UTF-16/UTF-32 position encodings negotiated at startup.
* **DAP runtime debugging:** Decouples debug UIs from debuggers (`launch`, `attach`, `setBreakpoints`, `stackTrace`, `scopes`, `variables`, `evaluate`) so one client controls `lldb-dap`, `codelldb`, `delve`, `debugpy`, and `js-debug`.
* **Document version tracking:** Monotonic document `version` counters keep asynchronous language-server diagnostics synchronized with fast local buffer edits.
* **Push + pull diagnostics:** Supports both server-pushed `publishDiagnostics` and client-pulled `textDocument/diagnostic` to avoid stale diagnostic storms.
* **Synergy with AI agents:** Static LSP checks catch type/borrow errors immediately after edits; headless DAP sessions inspect live runtime stack state to test competing root-cause hypotheses.

```mermaid
flowchart LR
    Ed["srx-editor / srx-agent"] --> Lsp["LSP 3.18 Client (stdio JSON-RPC)"]
    Ed --> Dap["DAP Client (stdio JSON-RPC)"]
    Lsp --> Ls["rust-analyzer / tsserver / pyright / harper-ls"]
    Dap --> Da["lldb-dap / delve / debugpy"]
    Ls --> Diag["Diagnostics / Inline Completions / Edits"]
    Da --> State["Breakpoints / Stacks / Runtime Scopes"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption:** Universal IDE standard across VS Code, Zed, Helix, Neovim, JetBrains (partial/ACP), and Emacs.
* **Position-encoding cost:** Negotiating `positionEncoding: "utf-8"` avoids repeated `UTF-16` surrogate-pair conversion overhead on large Rust `ropey` buffers.
* **Sharbh RPC latency:** Exact `srx-index` LSP/DAP multiplexing latency and per-worktree RSS remain `Unmeasured` until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** LSP servers and DAP adapters execute repository build scripts, proc-macros, and target binaries with caller privileges. Never launch untrusted repo language servers outside `srx-sandbox`.
* **CVEs and advisories:** Protocol specs carry zero standalone CVEs; real exploits target malicious repo configs (for example `.vscode/settings.json` pointing `serverPath` at attacker binaries) or unconfined proc-macros/debuggers.
* **Heavy per-worktree RAM (pain point):** Spawning separate `rust-analyzer` or `tsserver` instances across 10 parallel Git worktrees exhausts laptop RAM quickly unless managed by a `ResourceLeaseBroker`.
* **UTF-16 offset mismatch (pain point):** Legacy servers assuming UTF-16 code units cause off-by-one/panic bugs when editors pass raw Rust UTF-8 byte offsets.
* **Missing LSP in OpenCode `v2.6.4` (pain point):** Many lightweight CLI agents omit real LSP runtimes entirely, forcing blind grep/edit retry loops.

---

## Architectural Trade-offs and Limitations

* **Memory-heavy per-worktree servers:** Needs lazy spawn, idle hibernation, and shared lease caps for parallel multi-agent worktrees.
* **Asynchronous drift:** Background diagnostics lag rapid keystrokes unless gated by monotonic `BufferRev` / document version checks.
* **Untrusted build execution:** Proc-macros and debug launches require full `srx-sandbox` confinement.
* **JSON-RPC framing verbosity:** Fine for external peer boundaries (`stdio`), unsuitable as Sharbh's high-frequency internal daemon-to-UI bus (`srx-proto` uses binary `postcard`).

---

## How Sharbh Surpasses or Uses This

### What Makes LSP 3.18 and DAP Effective Today

* Universal `MIT` specs giving one ADE access to every compiler, linter (`harper-ls`), and debugger (`lldb-dap`, `delve`, `debugpy`) without writing bespoke language plugins.
* `LSP 3.18` `inlineCompletionProvider` and UTF-8 position negotiation align directly with Rust `ropey` editors and AI coding flows.

### How Sharbh Outperforms or Uses It

* **Native first-class LSP 3.18 + DAP (`srx-index` + `srx-debug`):** Unlike OpenCode `v2.6.4` (schema-only LSP stubs), Sharbh binds real LSP/DAP sessions per worktree behind `ResourceLeaseBroker` RAM limits and idle hibernation (`ADR-0002`, `ADR-0004`, `FF-014`).
* **Typed offset conversions (`srx-editor`):** Enforces explicit `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` newtypes to eliminate UTF-16 panics permanently.
* **Sandboxed servers & headless agent DAP:** Confines every spawned language server and debug adapter inside `srx-sandbox` (blocking malicious repo `serverPath`/proc-macro RCE) and exposes structured DAP probes (`W-08`) to `srx-agent`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded parallel LSP instances exhausting host RAM across worktrees.
* Launching repo-configured LSP/DAP binaries outside OS sandboxes.
* Mixing raw UTF-8 byte offsets with UTF-16 LSP column coordinates.

---

## Primary Sources

* [LSP 3.18 Official Specification](https://microsoft.github.io/language-server-protocol/)
* [LSP GitHub Repository](https://github.com/microsoft/language-server-protocol)
* [DAP Official Specification](https://microsoft.github.io/debug-adapter-protocol/)
* [DAP GitHub Repository](https://github.com/microsoft/debug-adapter-protocol)

---

## Cross-References

* [SCIP Dossier](../scip/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [Harper Dossier](../harper-core/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
