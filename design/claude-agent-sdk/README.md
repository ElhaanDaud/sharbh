# Anthropic Claude Agent SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **Mixed / Proprietary core** — `claude-agent-sdk-python` wrapper repo is **MIT**, but the TypeScript package and bundled **Claude Code CLI runtime** fall under **Anthropic Commercial Terms (Proprietary)**
* **Language / Stack:** Python / TypeScript wrappers spawning a closed-source bundled Claude Code binary
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Agent SDK** (`anthropics/claude-agent-sdk-python`, `anthropics/claude-agent-sdk-typescript`)

---

## Core Concepts & Technical Mechanisms

Exposes programmatic bindings over the Claude Code harness (file editing, bash tool loop, subagents, hooks, context compaction, permission modes).

---

## Architectural Trade-offs & Limitations

* **Proprietary core binary & vendor lock-in:** Wraps a closed-source Claude-only runtime incompatible with Sharbh's `MIT OR Apache-2.0` core, multi-provider routing, and offline local-first architecture.
* **License confusion trap:** The MIT wrapper label on Python obscures that the actual executing engine is governed by proprietary commercial terms.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested ergonomics for Claude-backed headless editing and permission-mode hooks.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Never embedded or bundled as an SDK dependency.
* Sharbh builds its own `MIT OR Apache-2.0` pure-Rust harness (`ade-agent-worker`). Users wanting to spend an existing Claude subscription may optionally connect their user-installed CLI via an out-of-process **`ACP` escape hatch** (Section 4).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never hides a proprietary closed-source binary behind an MIT SDK wrapper inside Sharbh's core.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4, Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
