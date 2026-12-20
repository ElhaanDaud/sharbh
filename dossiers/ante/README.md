# Ante

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** `https://github.com/AntigmaLabs/ante` (`antigmalabs/ante`, ~2,396 GitHub stars; GitHub Releases single ~15 MB binary)
* **Access & License:** **Split License — Source `Apache-2.0`; Prebuilt Binaries Restricted (`BINARY-TERMS.md` Preview Terms — Binaries Disqualified)**
* **Language / Stack:** **Rust** single binary (~15 MB), **MCP**, embedded local inference (`llama.cpp`), 12+ cloud LLM providers
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AntigmaLabs/ante` | SPDX `Apache-2.0` | release `v0.4.11` | stars `2,398` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs headless scripts, CI mode, `ante mcp add/list`, and `ante serve`. |
| **TUI** | Full | Interactive fullscreen terminal UI inside the single binary. |
| **Desktop GUI** | None | No native graphical desktop client. |
| **IDE** | Partial | Exposes `ante serve` for external editor plugins; no built-in editor. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Compact single-binary distribution:** Ante compiles to roughly 15 MB with zero external runtime dependencies for local or container installs.
* **Multi-provider and offline inference:** Ante connects to 12+ cloud providers (`Anthropic`, `OpenAI`, `Gemini`) and supports local offline execution via `llama.cpp`.
* **First-class `MCP` management:** Built-in commands (`ante mcp add`, `ante mcp list`) register external tool servers directly from the CLI.
* **Three execution modes:** Operators switch between interactive TUI, headless CI automation, and `ante serve` server mode for editor clients.

---

## Architectural Trade-offs and Limitations

* **Split-license binary trap:** Source crates use `Apache-2.0`, but prebuilt release binaries fall under custom `BINARY-TERMS.md` alpha preview terms. Those terms let the vendor alter or discontinue preview terms without notice, so prebuilt binaries are **Disqualified** under Sharbh policy.
* **Narrow UI scope:** Ante ships a terminal agent and server mode. It omits a native editor, Desktop GUI, Web, Mobile, Tablet, and TV.
* **No unified ADE orchestration:** Ante lacks CoW worktree DAGs, `ChangeId` stacked diffs, blinded `srx-oracle` proofs, and P2P collaboration.
* **Opaque binary provenance:** Custom preview binary terms complicate reproducible open-source distribution and air-gapped enterprise audits.

---

## How Sharbh Surpasses or Uses This

### What Makes Ante Effective Today

* Packages an interactive TUI, headless runner, server mode, and `MCP` client inside one ~15 MB Rust binary.
* Pairs 12+ cloud LLM providers with offline local inference through `llama.cpp`.
* Keeps startup fast and dependency-free on constrained machines.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Uniform `MIT` license:** Sharbh ships source crates and signed binaries under one `MIT` license with zero preview-term carve-outs.
* **Auditable supply chain:** Release builds ship SLSA attestations, SBOMs, and SSH-signed tags instead of restricted preview binaries.
* **Full multi-surface stack:** One `srxd` daemon powers all six device surfaces with `srx-editor` and CoW worktrees.
* **Hardened local inference and policy:** `srx-model` routes `llama.cpp` / `mistral.rs` safely behind `Cedar` tool gates and `srx-oracle` checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Split source-versus-binary licensing (`Apache-2.0` source paired with custom `BINARY-TERMS.md` preview binaries).
* Disqualified preview binary terms that break pure open-source redistribution guarantees.
* Terminal-only scope with zero native editor, stacked-diff VCS, or cross-device sync.

---

## Cross-References

* [llama.cpp Dossier](../llama-cpp/README.md)
* [MCP Dossier](../mcp/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
