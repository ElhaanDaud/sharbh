# Crush (`charmbracelet/crush`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [charmbracelet/crush](https://github.com/charmbracelet/crush)
* **Access & License:** Source-available, non-OSI **FSL-1.1-MIT** (Functional Source License 1.1; prohibits competing commercial products or services; each release converts to MIT 2 years after release)
* **Language / Stack:** Go single binary (`Bubble Tea`, `Bubbles`, `Lip Gloss`, `Glamour`); continuation of the archived original Go `opencode-ai/opencode` repository after its mid-2025 transition to Charm
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crush** (`charmbracelet/crush`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `charmbracelet/crush` | SPDX `NOASSERTION` | release `v1.1.0` | stars `29,787` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Crush (`v1.1.0`) is Charmbracelet's Go terminal coding agent built on `Bubble Tea`, `Bubbles`, `Lip Gloss`, and `Glamour`, carrying forward the original Go `opencode-ai/opencode` lineage under **FSL-1.1-MIT** terms.

* **Multi-session Go TUI:** Provides reactive terminal panes, syntax-highlighted Markdown rendering (`Glamour`), and switchable coding sessions inside a single Go binary.
* **Granular interactive permission prompts:** Prompts users before shell commands or file edits, with optional allowlists and `--yolo` auto-approval bypass flags.
* **Multi-transport `MCP` client:** Connects to external `MCP` servers over `stdio`, HTTP, and SSE with OAuth support and Docker MCP Catalog integration.
* **Push `Channels` (experimental):** Allows `MCP` servers and webhooks to push CI failures or external events directly into active agent sessions without manual prompt entry.
* **Integrated `LSP` context:** Attaches language servers to retrieve diagnostics, definitions, symbols, and references inside the coding loop.
* **`SKILL.md` Agent Skills:** Loads structured reusable skill packages alongside workspace context rules.
* **Multi-provider model configuration:** Supports switching between hosted and OpenAI-compatible LLM endpoints through local JSON config files.
* **License conversion window:** Each `FSL-1.1-MIT` release restricts competing commercial use for 2 years before automatically converting to `MIT`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Single Go binary supporting interactive launch, config flags, and `--yolo` bypass mode. |
| TUI | Full | Flagship `Bubble Tea`, `Bubbles`, `Lip Gloss`, and `Glamour` multi-session terminal interface. |
| Desktop GUI | None | Terminal-only client; no native desktop GUI app. |
| IDE | Partial | Integrates with language servers as an `LSP` client; no official VS Code or JetBrains extension. |
| Web | None | No hosted or local browser workspace UI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auto-approval flag:** `--yolo` skips interactive edit and shell permission prompts during autonomous runs.
* **Transport config keys:** Local JSON settings declare `MCP` servers across `stdio`, `http`, and `sse` transports alongside OAuth credentials.
* **ACP feature gap:** Existing dossier records track open upstream requests (`#990`, `#2091`) for unimplemented native `ACP` server and client modes.
* **Lineage split:** Distinct from the separate TypeScript/Bun `opencode` fork created after the original Go repository transitioned to Charm in mid-2025.

---

## Architecture

```mermaid
flowchart LR
  User["Terminal User"] --> TUI["Crush Go TUI (Bubble Tea / Glamour)"]
  TUI --> Loop["Go Agent Loop + Interactive Prompts"]
  Loop --> MCP["MCP (stdio / HTTP / SSE / Channels)"]
  Loop --> LSP["External LSP Clients"]
  Loop --> License["FSL-1.1-MIT (Disqualified from Sharbh Core)"]
```

* Because **FSL-1.1-MIT** prohibits competing commercial products for 2 years post-release, Sharbh studies Crush strictly for observable UX and excludes it from code, prompt, and runtime linkage.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `29,787` GitHub stars, release `v1.1.0`, pushed `2026-12-20`, SPDX `NOASSERTION` (`charmbracelet/crush`, `FSL-1.1-MIT` custom license text).
* **Runtime class:** Single compiled Go binary with GC-managed terminal state and external `LSP`/`MCP` subprocesses.
* **Benchmark note:** Sharbh contains no measured idle-RSS or frame-latency comparison between Crush's `Bubble Tea` TUI and Sharbh's `Ratatui` TUI.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI `FSL-1.1-MIT` restriction:** Blocks immediate permissive redistribution, code reuse, and product embedding inside Sharbh's `MIT` codebase for 2 years after each release.
* **Go binary and GC mismatch:** Cannot link into Sharbh's pure-Rust crate graph or meet Rust zero-GC daemon invariants.
* **No native `ACP` stdio framing:** Prevents standardized external orchestration attachment without fragile PTY scraping.
* **Prompt-only permission boundary:** Interactive confirmations (`--yolo` bypassable) lack kernel-level `Landlock`, `seccomp`, or microVM confinement.
* **Push `Channels` injection surface:** Delivering external CI or webhook events into live agent context expands indirect prompt-injection risk without strict policy filtering.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Polished Go `Bubble Tea` terminal ergonomics combining multi-session management, `LSP` context, `MCP` OAuth/Catalog support, experimental push `Channels`, and `SKILL.md` packs.
* Fast single-binary Go install UX with clean Markdown rendering inside terminal panes.

### How Sharbh Outperforms or Uses It
* **Verdict (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, prompts, templates, and optional `Interop` list due to non-OSI **FSL-1.1-MIT** licensing.
* **Clean-room pure-Rust replacement:** Sharbh ships native `Ratatui` TUI and GPU desktop surfaces, `rmcp` `MCP` client/server, `ACP` v2 framing, `SKILL.md` stubs, LRU-bounded `LSP` indexing (`srx-index`), and `srx-kernel` push `EventBus` channels strictly under `MIT`.
* **Kernel-backed confinement:** Replaces bypassable interactive confirmations with fail-closed `Cedar` policies, OS-level `srx-sandbox` isolation, and a host credential-injecting egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* No source-available non-compete license (`FSL-1.1-MIT`) restricting open redistribution or derivative tooling.
* No interactive-only permission prompts unbacked by OS-level sandboxing or immutable policy evaluation.
* No unauthenticated external webhook push into active LLM context without policy sanitization.

---

## Primary Sources

* [charmbracelet/crush GitHub repository](https://github.com/charmbracelet/crush)
* [FSL-1.1-MIT license reference](https://fsl.software/)
* [Crush overview on The AI Agent Index](https://theaiagentindex.com/agents/crush)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
