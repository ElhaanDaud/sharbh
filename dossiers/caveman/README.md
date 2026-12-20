# Caveman (`JuliusBrussee/caveman`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman)
* **Access & License:** Open-source **`Apache-2.0`** from `v3.0.0` onward (`LICENSING.md`; earlier versions mixed `MIT` and `BSL`)
* **Language / Stack:** Agent skill files (`SKILL.md`, `caveman-compress`) + local Node.js proxy CLI (`@caveman-ai/cli`), **`Trim-2`** local compressor, **SQLite** recovery store (`caveman_retrieve`)
* **Sharbh Verdict:** **`Supersede`**
* **Source Entry:** **Caveman** (`JuliusBrussee/caveman`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `JuliusBrussee/caveman` | SPDX `Apache-2.0` | release `v5.1.0` | stars `127,726` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Caveman (`JuliusBrussee/caveman`, `v5.1.0`) evolved from a viral terse-output prompt skill into a hybrid **input + output token-compression ecosystem** combining prompt constraints, a local proxy, and lossless span recovery (`caveman_retrieve`).

* **Three output compression tiers:** Provides `lite`, `full`, and `ultra` skill modes removing greetings, hedges, and filler prose while preserving code blocks, paths, commands, and errors exact.
* **Classical Chinese mode (`wenyan`):** Offers an optional ultra-dense semantic packing style for extreme output-token compression.
* **`caveman-compress` context skill:** Shrinks persistent session-start files (`CLAUDE.md`, task lists, preferences) while writing pre-edit backups.
* **Local v5 proxy (`@caveman-ai/cli`):** Intercepts oversized tool payloads (`400`-line logs, test traces, web pages) before repeated turn resends inflate cache-write costs.
* **`Trim-2` local compression model:** Filters verbose tool output locally down to lines relevant to the agent's immediate step.
* **Lossless SQLite recovery store (`ccr`):** Archives every omitted line or folded span in local SQLite (`Content-Addressed Recovery`) so agents pull exact raw slices via `caveman_retrieve`.
* **Template block reuse:** Tracks repeated scripts across turns inside smart blocks to cut redundant rewrites and cache misses.
* **Multi-agent skill compatibility:** Installs across `Claude Code`, `Codex`, `Cursor`, and `Gemini CLI` via `npx skills add JuliusBrussee/caveman -g`.
* **License transition (`v3.0.0+`):** Consolidated core under `Apache-2.0` (`LICENSING.md`) after earlier versions mixed `MIT` (`LICENSE-MIT`) and `BSL`.
* **Benchmark-driven v5 positioning:** Shifts focus from output prose brevity to cutting inflated input context and expensive prompt cache writes.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Local Node.js proxy CLI (`@caveman-ai/cli`, `v5.1.0` installer). |
| TUI | Not shipped | Runs transparently as a proxy/skill behind host CLIs. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Skill / plugin | Installs `SKILL.md` rules into `Claude Code`, `Cursor`, `Codex`, `Gemini CLI`. |
| Web | Docs only | Marketing/docs site (`caveman.so`); no hosted IDE workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Install commands:** `npx skills add JuliusBrussee/caveman -g` (skill-only) or full v5 CLI/proxy installer (`v5.1.0`).
* **Modes & recovery tool:** Output modes `lite`, `full`, `ultra`, `wenyan`; retrieval MCP/tool name `caveman_retrieve` (`ccr`).
* **License pin:** Always audit/pin `v3.0.0+` (`Apache-2.0`) to stay clear of historical `BSL` code paths.

---

## Architecture

```mermaid
flowchart LR
    Tool["Verbose Tool / Test Log (400+ lines)"] --> Proxy["@caveman-ai/cli Proxy (Node.js v5.1.0)"]
    Proxy --> Trim["Trim-2 Local Compressor"]
    Proxy --> Store["SQLite Recovery Store (ccr)"]
    Trim --> Agent["Host Agent (lite / full / ultra / wenyan)"]
    Agent -. "caveman_retrieve (Exact Span)" .-> Store
```

---

## Release Notes and Feature Evolution

* **`v5.1.0` (`pushed 2026-12-16`, `127,726` stars, `Apache-2.0` from `v3.0.0+`):** Expanded from terse prompt skills (after earlier `MIT`/`BSL` mix) into `@caveman-ai/cli` local proxy, `Trim-2` local tool-output compression, and SQLite `ccr` (`caveman_retrieve`) lossless span recovery.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mode / Command / Tool | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Output tiers** | `lite`, `full`, `ultra`, `wenyan` | Strips prose filler while keeping paths/code exact | Internal agent traffic only (`srx-lint` human prose) |
| **Context shrinker** | `caveman-compress` | Compresses `CLAUDE.md` with pre-edit backups | `<= 1,000`-token Zone 0 cap |
| **Local proxy CLI** | `@caveman-ai/cli`, `npx skills add JuliusBrussee/caveman -g` | Intercepts `400+`-line tool outputs | In-process pure-Rust `srx-agent` |
| **Local compressor** | `Trim-2` | Keeps lines relevant to the active step | Pure-Rust `OSC 133` + JSON reducers |
| **Lossless recovery** | SQLite `ccr`, `caveman_retrieve` | Restores exact raw archived spans on demand | Native `CAS` + `read_cas_span` |

---

## Developer Workflow Analysis

1. **Install `v3.0.0+`:** Developer pins `Apache-2.0` skill packs or `@caveman-ai/cli` to stay clear of historical `BSL` code paths.
2. **Select compression tier:** Developer picks `lite`, `full`, or `ultra` output mode to match task readability needs.
3. **Archive verbose logs:** Proxy filters `400+`-line logs with `Trim-2` and writes exact raw bytes into local SQLite `ccr`.
4. **Recover exact spans:** Agent invokes `caveman_retrieve` for full traces while keeping human specs and PR summaries in clear prose.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v5.1.0` holds `127,726` GitHub stars with active commits pushed `2026-12-16`.
* **Official 32-task v5 benchmark:** Reports **`~42.9%` total session cost cut**, **`16.3%`–`33.2%` input-token reduction**, **`65%`–`75%` output-token compression** (`full`/`ultra`), and **`32/32` pass rate** (upstream-published suite on `Claude Sonnet 5.5`; independent Sharbh Rust replay `unmeasured`).
* **Cache impact:** Highlights zero cache busts across the 32-task suite with minimal recovery round-trips.

---

## Architectural Trade-offs, Security & User Pain Points

* **Broken grammar leaks into human outputs:** Telegraphic prose degrades readability and audit precision inside PR reviews, specs, UI labels, and error messages.
* **Extra Node.js proxy hop:** Adds `@caveman-ai/cli` installation, latency, and token-inspection surface outside the ADE's host credential proxy.
* **Historical `BSL` license shadow:** Earlier pre-`v3.0.0` commits mixed `BSL` code paths requiring careful pin auditing.
* **Prompt-only output compliance:** Skill-only mode depends on LLM adherence rather than deterministic runtime byte budgets.
* **Shell bootstrap install:** Full v5 setup promotes a curl-to-bash installer from GitHub tags.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated the massive cost gain (`~42.9%` upstream) from pairing lossless local tool-output compression (`Trim-2` + SQLite `ccr`) with exact on-demand span recovery (`caveman_retrieve`).
* Separates removable prose filler from byte-exact paths, commands, and errors.

### How Sharbh Outperforms or Uses It

* **In-process pure-Rust CAS compaction (`Supersede`):** `srx-agent` compacts large tool logs and test outputs natively in Rust under `MIT`, archiving raw bytes in Content-Addressable Storage (`CAS`) with `read_cas_span`—zero Node.js proxy hop.
* **Deterministic byte & schema savings:** Combines `<1k`-token minimal prompt mode, `50`–`100`-token `SKILL.md` stubs, SHA-256 `instruction_blob` deltas, and `llguidance` constrained outputs.
* **Strict ASD-STE100 human boundary:** Keeps terse CAS compaction strictly on internal agent-to-tool traffic while enforcing clear ASD-STE100 Issue 9 prose on all human docs, PR summaries, UI labels, and errors via `srx-lint`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Shipping a Node.js compression proxy sidecar outside the host policy gate.
* Dropping grammar rules in human-facing specifications, PR summaries, or error messages.
* Pulling historical `BSL` artifacts instead of writing clean-room `MIT` Rust compaction.

---

## Primary Sources

* [JuliusBrussee/caveman GitHub repository](https://github.com/JuliusBrussee/caveman)
* [Caveman official site](https://caveman.so)
* [Caveman v5.1.0 benchmark and release notes](https://github.com/JuliusBrussee/caveman/releases/tag/v5.1.0)
* [Caveman LICENSING.md](https://github.com/JuliusBrussee/caveman/blob/main/LICENSING.md)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [ADEMark Dossier](../ademark/README.md)
* [ASD-STE100 Linters Dossier](../asd-ste100-linters/README.md)
* [Design Directory Index](../README.md)
