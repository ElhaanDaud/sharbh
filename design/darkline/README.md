# Darkline

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/darkline](https://github.com/anomalyco/darkline)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`rune` UI framework) + programmatic CLI + MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Darkline** (`anomalyco/darkline`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/darkline` | SPDX `Apache-2.0` | release `v1.2.0` | stars `973` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Darkline is a native cross-platform PDF reader and editor from Anomaly (`anomalyco`) built in Rust using `rune`, designed around the `anomalyco` dual CLI + MCP agent-first pattern.

* **Native Document Capabilities:** Supports text selection, full-text search, annotations, form filling, e-signatures, and OCR inside a native Rust GUI without Electron or browser PDF viewers.
* **`anomalyco` MCP-First Design Pattern:** Exposes the same core document operations programmatically through both a standalone CLI and an MCP server, letting human users and coding agents operate on identical structured state instead of scraping screenshots or brittle UI automation.
* **Headless Automation Friendly:** Agents can search PDFs, inspect form fields, apply annotations, and extract structured text directly over CLI/MCP without driving GUI clicks.

---

## Architectural Trade-offs & Limitations

* **Specialized Document Scope:** PDF reading, form filling, OCR, and e-signing sit outside Sharbh's core software-engineering ADE loop; embedding PDF rendering and OCR dependencies in `srxd` would bloat binary size and build time.
* **`rune` Pre-1.0 Dependency Churn:** Building on `anomalyco/rune` introduces pre-1.0 API churn and long fat-LTO build times (25–60 minutes reported for `rune` workloads), reinforcing keeping Darkline as a separate compiled binary.
* **External Binary Availability:** Document workflows requiring Darkline depend on users installing the external binary separately.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust native PDF reader/editor with OCR, annotations, forms, and e-signatures, free from webview/Electron overhead.
* Clean `anomalyco` dual CLI + MCP design pattern giving agents first-class structured access to document reading and mutation alongside human review.
* Permissive `Apache-2.0` licensing matching Sharbh's permissive ecosystem boundary.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh invokes Darkline strictly as an external CLI or MCP server when an agent task involves PDFs (specs, compliance reports, RFCs, design docs) — maintaining zero Cargo or UI coupling inside `srxd`.
* **Policy-gated file & mutation access:** Invocations cross explicit `MCP` / CLI boundaries behind `Cedar` policies, `AgentPolicyGate`, and OS sandboxing (`Landlock`/microVM), allowing read-only PDF extraction while gating form edits, e-signatures, or filesystem writes.
* **Pattern adoption for Sharbh's own panes:** Sharbh applies the same `anomalyco` CLI + MCP parity principle natively across its own core ADE surfaces (diffs, worktrees, diagnostics, verification artifacts), ensuring every human-visible surface has an equivalent structured agent contract.

### Structural Weaknesses Sharbh Refuses to Inherit
* Pulling specialized PDF rendering, OCR engines, or pre-1.0 UI framework fat-LTO builds into Sharbh's `<50 MB` idle `srxd`.
* Relying on GUI screenshot scraping instead of dual CLI + MCP structured contracts.
* Allowing offline solo coding workflows to fail when Darkline is absent.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
