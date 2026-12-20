# Serena

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** `https://github.com/oraios/serena` (`uv tool install serena-agent`; MCP server)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Python** (`SolidLSP` wrapper over 40+ language servers; optional JetBrains plugin)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oraios/serena` | SPDX `NOASSERTION` | release `v2.1.0` | stars `32,387` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `serena init` and `serena start-mcp-server` manage projects and language servers. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | Partial | Integrates through MCP into Claude Code, Cursor, Windsurf, Cline, and optional JetBrains plugin. |
| **Web** | None | No standalone web IDE client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Symbol-level MCP toolkit:** Serena replaces raw regex grep and whole-file reads with typed semantic tools. Agents operate on classes, functions, methods, and variables directly.
* **Precision retrieval:** `find_symbol` locates definitions by name and AST hierarchy. This shrinks context tokens on large repositories.
* **Cross-file reference map:** `find_referencing_symbols` traces callers and dependents before refactors. Agents assess blast radius without blind full-repo scans.
* **Atomic structural edits:** Operations such as symbol body replace, global rename, and `insert_after_symbol` update files cleanly in one call. Line-number drift breaks fewer patches.
* **Polyglot `SolidLSP` backend:** A Python abstraction manages LSP child processes across more than 40 programming languages. Optional JetBrains bridges reuse IDE indexes directly.

---

## Architectural Trade-offs and Limitations

* **Python and multi-LSP RAM bloat:** A Python MCP daemon plus separate language server processes consume large idle memory per worktree.
* **Cold index latency:** Fresh LSP backends for each parallel agent worktree stall first-turn symbol lookups.
* **No sandboxed edit guard:** Symbol tools mutate files directly without `Cedar` capability checks, CoW worktrees, or pre-write intent leases.
* **External MCP coupling:** Serena operates as an add-on server separate from the editor buffer, VCS graph, and test oracle.
* **No human UI surface:** Teams cannot inspect Serena symbol graphs or review edits inside a native visual viewer.

---

## How Sharbh Surpasses or Uses This

### What Makes Serena Effective Today

* Proves symbol-level retrieval and atomic edits cut wasted tokens and reduce patch failures.
* Supports more than 40 languages through a unified `LSP` and optional JetBrains backend.
* Fits standard MCP clients with minimal JSON setup.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Shared Rust index daemon:** `srx-index` shares incremental `tree-sitter`, `SCIP`, and pooled `LSP` indexes across all parallel worktrees inside `srxd`.
* **Zero-copy `ropey` edits:** Atomic symbol transforms mutate `srx-editor` buffers directly with `ChangeId` rollback checkpoints.
* **Policy-gated symbol writes:** Every refactor checks `Cedar` permissions and pre-write intent leases before disk changes occur.
* **No Python daemon overhead:** Pure-Rust MCP and `ACP v2` endpoints eliminate Python startup latency and reduce idle RSS sharply.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python MCP wrappers that duplicate heavy language-server instances for each agent worktree.
* Unsandboxed symbol mutation tools detached from `ChangeId` diffs and intent leases.
* Disconnected CLI servers with no shared `ropey` buffer or interactive call-graph UI.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
