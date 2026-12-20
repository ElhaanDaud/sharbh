# Darkline

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/darkline](https://github.com/anomalyco/darkline)
* **Access & License:** Open-source, **Apache-2.0** (upstream notes dual `MIT` / `Apache-2.0` licensing; GitHub API reports `Apache-2.0`)
* **Language / Stack:** Pure Rust (`rune` UI framework) native PDF reader/editor with decoupled headless CLI (`darkline`, `darkline batch`, `darkline schema`) and `stdio` `MCP` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Darkline** (`anomalyco/darkline`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/darkline` | SPDX `Apache-2.0` | release `v1.2.0` | stars `973` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Darkline (`v1.2.0`) is a native, pure-Rust PDF reader, editor, and workflow tool built by `anomalyco` with zero built-in AI bloat and zero third-party telemetry. It exemplifies the `anomalyco` headless-first dual `CLI` + `MCP` contract so coding agents manipulate PDFs over structured interfaces instead of fragile UI clicks.

* **Native Rust rendering:** Uses modern GPU pipelines for instant open times, fluid scrolling, and low memory usage without `Electron` or browser PDF viewers.
* **True in-place PDF editing:** Modifies PDF text, vector objects, annotations, and page layouts directly in place.
* **Permanent verifiable redaction:** Strips glyphs, vectors, pixels, and hidden metadata permanently rather than merely drawing black rectangles over live text.
* **Offline local `OCR`:** Performs text recognition locally on-device with zero cloud document uploads.
* **Forms, signing, and scanning:** Supports interactive form filling, e-signatures, and local scanner capture using `JBIG2` compression.
* **Workspace tabs and split views:** Offers horizontal/vertical tabs, resizable side rails, split panes, and collapsible color-coded tab groups.
* **Zero built-in AI bloat:** Ships no embedded chatbots, summary wrappers, or outbound LLM API keys inside the PDF reader itself.
* **Headless-first CLI parity:** Every GUI capability runs headlessly through `darkline`, including parallel JSON Lines streaming (`darkline batch`) and versioned JSON schemas (`darkline schema`).
* **Native `stdio` `MCP` server:** Exposes structured PDF inspection, search, redaction, form, and editing tools directly to `Claude Desktop`, `Cursor`, `Codex`, `OpenCode`, and `Sharbh`.
* **Zero telemetry posture:** Local-first execution with no analytics SDKs or mandatory cloud uploads.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `darkline` headless CLI including `darkline batch` (JSONL) and `darkline schema`. |
| TUI | None | Headless JSON/JSONL CLI and native desktop GUI. |
| Desktop GUI | Full | Native cross-platform Rust GUI (`rune`) with tabs, splits, annotations, forms, OCR, and redaction. |
| IDE | Partial | Connects to coding agents/IDEs via built-in `stdio` `MCP` server. |
| Web | None | Native local desktop/CLI binary; no cloud web viewer. |
| Mobile | None | No mobile client documented here. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Batch automation:** `darkline batch` streams parallel JSON Lines jobs headless for CI/document pipelines.
* **Schema discovery:** `darkline schema` prints versioned JSON schemas allowing coding agents to validate payloads cleanly before execution.
* **`rune` build-time note:** Building from source against pre-1.0 `anomalyco/rune` entails heavy fat-LTO compile times (25–60 min reported for `rune` workloads), reinforcing consuming Darkline strictly as a separate compiled binary.
* **License dual note:** Upstream site highlights `MIT` / `Apache-2.0` dual permissive terms while GitHub API reports `Apache-2.0`.

---

## Architecture

```mermaid
flowchart LR
  Human["Human Desktop GUI (rune Tabs / Split Views)"] --> Core["Darkline Pure-Rust PDF Core"]
  Agent["Coding Agent / Sharbh srx-mcp"] --> Gate["AgentPolicyGate (Cedar Read vs Mutate)"]
  Gate --> MCP["darkline stdio MCP / batch JSONL"]
  MCP --> Core
  Core --> Ops["In-Place Edit / Redact / Offline OCR / JBIG2 Scan"]
```

* Decoupling the pure-Rust PDF core from both GUI and `MCP`/`batch` surfaces keeps zero AI bloat inside the document engine while giving agents exact structured operations.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `973` GitHub stars, release `v1.2.0`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Compile trade-off:** Existing Sharbh notes record long 25–60 minute fat-LTO build times for `rune`-based Rust GUIs—making out-of-process prebuilt binary interop far cleaner than Cargo embedding.
* **Benchmark note:** Sharbh contains no local PDF render-time or OCR throughput benchmark run against Darkline `v1.2.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Domain outside core ADE:** PDF rendering, `JBIG2` scanning, `OCR`, and e-signatures belong outside Sharbh's core software-engineering crates to keep `srxd` small and builds fast.
* **Pre-1.0 `rune` dependency churn:** Embedding `darkline` or `rune` directly into Sharbh would pull pre-1.0 UI churn and extreme LTO link times.
* **External binary availability:** Tasks needing PDF processing require users to install the external `darkline` binary separately.
* **Document mutation safety:** Permanent redaction, form fills, and e-signatures are irreversible operations requiring explicit policy gates before autonomous agent execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, zero-telemetry native PDF suite with real in-place editing, permanent metadata/pixel redaction, offline OCR, and `JBIG2` scanning.
* Clean `CLI` + `batch` JSONL + `schema` + `MCP` parity gives coding agents reliable structured access without screenshot scraping.
* Permissive `Apache-2.0` (`MIT`/`Apache-2.0`) licensing fits open-source enterprise toolchains cleanly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invokes user-installed `darkline` strictly over CLI or `stdio` `MCP` when tasks touch PDFs (specs, RFCs, compliance reports)—zero Cargo or UI coupling inside `srxd`.
* **Read vs mutate `Cedar` gating:** Allows read-only text/layout extraction freely under `AgentPolicyGate` while gating edits, permanent redactions, and signatures behind explicit approval and `srx-sandbox`.
* **Architectural pattern reuse:** Adopts the same dual `CLI` + `MCP` parity principle across Sharbh's own panes (diffs, worktrees, diagnostics, verification artifacts).

### Structural Weaknesses Sharbh Refuses to Inherit
* No PDF rendering, OCR, or pre-1.0 `rune` fat-LTO builds inside `<50 MB` idle `srxd`.
* No GUI screenshot scraping when structured `CLI`/`MCP` contracts exist.
* Offline coding workflows remain 100% functional when `darkline` is not installed.

---

## Primary Sources

* [anomalyco/darkline GitHub repository](https://github.com/anomalyco/darkline)
* [Darkline official product page](https://anoma.ly/)
* [anomalyco/darkline releases (v1.2.0)](https://github.com/anomalyco/darkline/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
