# Caveman (`JuliusBrussee/caveman`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/JuliusBrussee/caveman`
* **Access & License:** Open-source **`Apache-2.0`** from `v3.0.0` onward (`LICENSING.md`). Earlier versions mixed `MIT` (`LICENSE-MIT`) and `BSL`.
* **Language / Stack:** Agent skill files (`SKILL.md` tiers + `caveman-compress`) and a local Node.js proxy CLI (`@caveman-ai/cli`) with Content-Addressed Recovery (`ccr`).
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `JuliusBrussee/caveman` | SPDX `Apache-2.0` | release `v5.1.0` | stars `127,726` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

Caveman cuts token use and response latency for coding agents such as Claude Code, Codex, and OpenCode. It removes conversational filler while keeping code blocks, file paths, errors, and commands byte-for-byte exact.

### Two Compression Layers

* **Output skill (`Lite` / `Full` / `Ultra`):** Prompts the agent to drop greetings, hedges, and prose filler. `Lite` fits PR reviews; `Full` fits agent loops; `Ultra` produces dense telegraphic replies.
* **`caveman-compress` skill:** Compresses persistent context files (`CLAUDE.md`, task lists, preferences) loaded at every session start. It stores backups before edits.
* **Local proxy (`@caveman-ai/cli`):** Intercepts verbose tool output, test logs, and web pages before the model reads them. Content-Addressed Recovery (`ccr`) stores raw text so the agent can fetch exact originals on demand.

---

## Architectural Trade-offs and Limitations

* **Broken grammar leaks into human outputs:** Dropping articles and verbs saves tokens. However, telegraphic text cuts clarity in specs, PR reviews, UI labels, and error messages.
* **Separate Node.js proxy process:** Adding `@caveman-ai/cli` introduces another runtime hop, install step, and token-inspection surface outside the host policy gate.
* **License history check:** Projects must pin `v3.0.0+` (`Apache-2.0`) to avoid historical `BSL` code paths documented in `LICENSING.md`.
* **Prompt-only compliance:** Skill instructions rely on model adherence rather than deterministic runtime byte budgets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Separates removable filler words from exact code, paths, commands, and error output.
* Combines input compression (`caveman-compress` for session files) with lossless tool-output recovery (`ccr`).
* Cuts repeated session-start token overhead measured by benchmarks such as `ADEMark`.

### How Sharbh Outperforms or Uses It

* **In-process CAS compaction in `srx-agent`:** Sharbh compacts large tool logs and test outputs natively in Rust and stores raw bytes inside Content-Addressable Storage (`CAS`). Agents call `read_cas_span` to inspect exact raw slices with zero Node.js proxy hop.
* **Deterministic token savings:** Sharbh pairs `<1k`-token minimal prompt mode, `50–100`-token `SKILL.md` stubs, SHA-256 `instruction_blob` deltas, and `llguidance` structured outputs. That cuts the `ADEMark` "hello tax" deterministically instead of relying on prompt discipline alone.
* **Strict ASD-STE100 boundary:** Sharbh applies terse CAS compression only to internal agent-to-tool traffic. All human-facing docs, specs, PR summaries, CLI help text, UI labels, and errors follow strict ASD-STE100 Issue 9 rules via `srx-lint`.

### Structural Weaknesses Sharbh Refuses to Inherit

* **Node.js proxy sidecar:** Sharbh ships zero Node.js compression proxies inside its runtime path.
* **Broken telegraphic prose for humans:** Sharbh refuses to drop grammar rules in human-facing documentation or error messages.
* **Historical `BSL` exposure:** Sharbh writes its native compaction logic clean-room in `MIT` Rust.

---

## References

* [ADE Landscape Matrix](../landscape.md)
* [ADEMark Dossier](../ademark/README.md)
* [ASD-STE100 Linters Dossier](../asd-ste100-linters/README.md)
* [Design Directory Index](../INDEX.md)
