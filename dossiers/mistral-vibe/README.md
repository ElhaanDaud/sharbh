# Mistral Vibe (`mistralai/mistral-vibe`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [mistralai/mistral-vibe](https://github.com/mistralai/mistral-vibe)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Hybrid **Python (~73%) + Rust (~27%)** — core loop in Python (`vibe/core/`); native Rust TUI binary **`vibe-rs`** built with **`Ratatui` + `Crossterm`** communicating newline-delimited JSON-RPC 2.0 over stdio to `vibe-app-server`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mistral Vibe**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mistralai/mistral-vibe` | SPDX `Apache-2.0` | release `v3.2.7` | stars `5,678` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Thin Rust TUI + Python server split:** Uses `Ratatui` + `Crossterm` (`vibe-rs`) as a native terminal frontend driving `vibe-app-server` over newline-delimited JSON-RPC 2.0 stdio.
* **MCP, ACP, subagents & compaction:** Native **MCP** (`stdio`/`SSE` in `config.toml` `[[mcp_servers]]` with tool-level permissions), native **ACP** entrypoint (`vibe/acp/entrypoint.py`), TOML subagent definitions (`.vibe/agents/`, default read-only `explore`), `/compact`, and approval/sandbox flags (`ask`, `accept-edits`, `smart-approve`, `auto-approve`; `--sandbox workspace-write` / read-only).

### Surfaces and Unofficial / Power-User Variations
* **CLI and TUI:** Ships the Python core alongside `vibe-rs`, a Rust TUI built with `Ratatui`.
* **Desktop and web:** Provides Vibe Desktop for macOS and Windows plus Vibe Code Web.
* **IDE integration:** Supplies a VS Code extension alongside the terminal and ACP entrypoints.

---

## Architectural Trade-offs & Limitations

* **Python backend required:** The Rust `vibe-rs` crate is only a thin UI client; the actual agent loop lives in Python, preventing pure-Rust embedding or single-binary deployment without Python.
* **Unverified local OS kernel sandbox primitive:** Hosted runs provide single-tenant cloud sandboxes, while local OS-level confinement (`Landlock`/`seccomp`/Seatbelt) is not publicly verified in detail.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 reference implementation of a `Ratatui` + `Crossterm` thin-client TUI speaking newline-delimited JSON-RPC 2.0 over stdio, paired with native ACP and TOML-defined read-only `explore` subagents.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Attached out of process through `vibe/acp/entrypoint.py` behind `srx-sandbox` and `AgentPolicyGate`, keeping Python outside Sharbh's core binary.
* **Pure-Rust frontend *and* backend:** Sharbh matches `vibe-rs`'s `Ratatui` SSH/CLI baseline *and* keeps the agent loop, `srxd`, and `srx-pty` in pure Rust with verified `Landlock`/`seccompiler`/microVM sandboxing.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python orchestration runtime required behind a Rust terminal frontend.
* Unverified local OS sandbox guarantees beneath CLI `--sandbox` flags.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
