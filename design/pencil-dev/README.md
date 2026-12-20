# Pencil.dev

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Pencil.dev](https://www.pencil.dev)
* **Access & License:** **Proprietary** core desktop app, IDE extensions, and CLI (free with BYOK models; exact EULA text unverified); `.pen` JSON file format is open/accessible
* **Language / Stack:** Closed-source desktop/CLI runtime (implementation language unverified), local MCP server, Git-tracked `.pen` JSON files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pencil.dev (`pen.dev`)**

---

## Core Concepts & Technical Mechanisms

Pencil.dev (rebranded to `pen.dev`) places a local vector design canvas directly beside source code by storing designs as Git-tracked `.pen` JSON files.

* **Repo-Native `.pen` Storage:** Storing layouts as structured JSON inside the repository turns design changes into branchable, reviewable, mergeable Git diffs synchronized with feature branches and agent worktrees.
* **Bidirectional Local MCP:** A local MCP server lets coding agents read canvas hierarchy, tokens, and geometry from `.pen` files, mutate layout nodes, and generate React, Vue, Svelte, or HTML/CSS code.
* **BYOK Desktop & IDE Workflow:** Targets individual developers and agent workflows without mandating a separate cloud design workspace.

---

## Architectural Trade-offs & Limitations

* **Closed-Source Core:** The desktop app, IDE extensions, and CLI are proprietary, preventing source auditing, embedding, or security verification inside a pure `MIT OR Apache-2.0` Rust ADE.
* **Unverified Platform & Legal Details:** As of December 2026, the exact EULA terms, core implementation language, and native Linux desktop packaging status are unverified.
* **JSON Diff Noise:** Raw vector JSON diffs in Git can still produce noisy line-level conflicts across parallel agent worktrees without a semantic structure-aware diff renderer.
* **External Process Coupling:** Running Pencil.dev solely for `.pen` inspection requires shipping and maintaining an opaque proprietary runtime outside Sharbh's control.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Treats design files as first-class repository artifacts (`.pen` JSON) versioned alongside application code in Git branches and worktrees.
* Exposes bidirectional read/write MCP operations so coding agents can iterate directly on vector layouts and map them to frontend components.
* Avoids mandatory cloud-hosted design accounts for core single-user editing via local files and BYOK model access.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust `.pen` engine:** Sharbh clean-room implements `.pen` JSON parsing, validation, semantic structural diffing, visual GPU preview, and bidirectional layout editing natively in Rust inside the unified workspace pane — eliminating the proprietary desktop app.
* **Worktree-safe semantic diffs:** Integrated directly with `srx-vcs`, Sharbh diffs `.pen` nodes by identifier, layout constraint, and design token rather than raw serialized JSON line numbers, reducing merge conflicts across parallel agent worktrees.
* **Unified security & policy plane:** Local mutations execute behind `Cedar` policies, `AgentPolicyGate`, and `VerificationEnvelope` gates inside the `<50 MB` idle `srxd`, rather than granting an opaque closed-source binary unrestricted filesystem access.
* **Optional interop escape hatch:** Users who retain the `pen.dev` desktop app can connect to its local MCP server out-of-process during migration without creating any core dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, non-auditable core binaries with unverified EULA terms and unverified Linux desktop parity.
* Separate desktop/extension processes duplicating editor windows, filesystem watchers, and agent tool bridges.
* Raw text-only Git diffs for structured vector layouts when Sharbh can render semantic visual diffs directly.
* Sharbh follows strict clean-room boundaries: it reads open `.pen` JSON files from observable specs and never reverse-engineers or copies proprietary app binaries or EULA-restricted assets.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
