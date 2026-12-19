# Sharbh Workspace Rules

## 1. Product Posture — Clean-Room Reverse-Engineer & Supersede in Pure Rust

* Treat competing ADEs, terminals, multiplexers, editors, orchestrators, CLI coding agents, review bots, and local voice tools as targets to analyze and outperform with first-party pure-Rust implementations inside Sharbh. Never default to wrapping them as the primary runtime.
* Analyze public specifications, wire protocols, observable UX, benchmarks, and open-source designs to build lower-memory, faster, safer native Rust equivalents.
* **Clean-room license boundary:** Keep Sharbh's core `MIT OR Apache-2.0`. Never copy source code, prompts, templates, or verbatim schemas from proprietary, copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), source-available (`SUL-1.0`, `FSL`, `BSL`, `ELv2`, `Commons Clause`), `BSD-4-Clause`, or all-rights-reserved repositories (including `mycelium/`, `trinity/`, and `yantra/` until licensing changes).

## 2. Canonical Verdict & Architecture Boundary

Classify every external tool, crate, protocol, or infrastructure project into exactly one tier:

* **`Supersede` (Build First-Party in Rust):** Differentiating ADE product surfaces and agentic workflows where Sharbh reverse-engineers the concepts and builds a native Rust replacement (terminals, mux, editor, orchestrator, worktree DAG, memory, sidecar critique, diff/review, voice UX, local model router, collaboration UI).
* **`Foundation` (Reuse Permissive OSS / CNCF / Git / Open Protocols):** Commodity building blocks that are not product differentiators — permissive Rust crates (`tokio`, `rustls`, `ropey`, `tree-sitter`, `alacritty_terminal`, `wasmtime`, `cedar-policy`, `iroh`, `duckdb`, `llguidance`, `mistral.rs`), Git, Kubernetes/CNCF, OCI, and open wire specs (`MCP`, `ACP`, `LSP`, `DAP`, `SCIP`, `OTLP`, `SARIF`, `WASI`).
* **`Interop` (Optional External Targets Only):** External ecosystems Sharbh cannot replace (Xcode, Unity, Godot, Figma, Postgres/Dolt/Neon, Lean 4/Verus/Kani/Z3, remote K8s cluster runners) plus optional BYO-subscription `ACP` escape hatches — never Sharbh's primary engine.
* **`Disqualified`:** Incompatible licenses, compromised supply chains, or archived/sunset tools.

## 3. Design & Dossier Conventions (`design/`)

* Store all generated design Markdown files inside `design/`:
  * Landscape matrix: `design/ade_landscape_matrix.md`
  * Concept brief named after the concept (never `concepts_brief.md`): `design/sharbh_modular_rust_ade.md`
  * Per-tool dossiers: `design/<tool-slug>/README.md`
  * Master index: `design/INDEX.md`
* In every per-tool dossier, use `## How Sharbh Surpasses or Uses This` instead of `## Sharbh Integration Strategy`. Document:
  1. What makes the tool effective today.
  2. How Sharbh's native pure-Rust design outperforms or replaces it (or why it is reused as a `Foundation` / optional `Interop`).
  3. Structural weaknesses Sharbh refuses to inherit.
* Write design docs in plain English without ungrounded promotional adjectives or decorative adverbs.

## 4. Interaction Preference

* Present clarifying, alignment, and handoff questions in the native `ask_question` interface with `(Recommended)` prefixed on Option 0.
