# agtx

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust TUI (~94%), SQLite, `tmux`, stdio MCP server
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **agtx** (`fynnfluegge/agtx`)

---

## Core Concepts & Technical Mechanisms

SQLite Kanban blackboard (*Backlog -> Planning -> Running -> Review -> Done*); per-task git worktree isolation; per-phase agent handovers; `agtx mcp-serve`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust TUI (~94%), SQLite, `tmux`, stdio MCP server.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Reuse Apache-2.0 Rust Kanban schema and phase-handover logic inside `ade-agent-worker`, swapping `tmux` for `ade-pty-shim`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: SQLite Kanban blackboard (*Backlog -> Planning -> Running -> Review -> Done*); per-task git worktree isolation; per-phase agent handovers; `agtx mcp-serve`.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Reuse Apache-2.0 Rust Kanban schema and phase-handover logic inside `ade-agent-worker`, swapping `tmux` for `ade-pty-shim`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Rust TUI (~94%), SQLite, `tmux`, stdio MCP server).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
