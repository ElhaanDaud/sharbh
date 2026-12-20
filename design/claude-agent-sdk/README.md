# Anthropic Claude Agent SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anthropics/claude-agent-sdk-python](https://github.com/anthropics/claude-agent-sdk-python)
* **Access & License:** **Mixed / Proprietary core** — `claude-agent-sdk-python` wrapper repo is **MIT**, but the TypeScript package and bundled **Claude Code CLI runtime** fall under **Anthropic Commercial Terms (Proprietary)**
* **Language / Stack:** Python / TypeScript wrappers spawning a closed-source bundled Claude Code binary
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Agent SDK** (`anthropics/claude-agent-sdk-python`, `anthropics/claude-agent-sdk-typescript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-agent-sdk-python` | SPDX `MIT` | release `v0.2.200` | stars `8,828` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Exposes programmatic bindings over the Claude Code harness (file editing, bash tool loop, subagents, hooks, context compaction, permission modes).

---

## Architectural Trade-offs & Limitations

* **Proprietary core binary & vendor lock-in:** Wraps a closed-source Claude-only runtime incompatible with Sharbh's `MIT` core, multi-provider routing, and offline local-first architecture.
* **License confusion trap:** The MIT wrapper label on Python obscures that the actual executing engine is governed by proprietary commercial terms.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested ergonomics for Claude-backed headless editing and permission-mode hooks.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Never embedded or bundled as an SDK dependency.
* Sharbh builds its own `MIT OR Apache-2.0` pure-Rust harness (`srx-agent`). Users wanting to spend an existing Claude subscription may optionally connect their user-installed CLI via an out-of-process **`ACP` escape hatch** (Section 4).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never hides a proprietary closed-source binary behind an MIT SDK wrapper inside Sharbh's core.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 4, Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
