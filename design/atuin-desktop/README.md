# Atuin Desktop (`atuinsh/desktop`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **Apache-2.0** *(note: upstream repository **archived read-only on September 30, 2026**)*
* **Language / Stack:** **Rust** execution engine (Tauri backend) + TypeScript/web frontend
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Atuin Desktop** (`atuinsh/desktop`)

---

## Core Concepts & Technical Mechanisms

Atuin Desktop turned Markdown documents into local-first **executable runbooks** combining prose with runnable shell blocks, SQL queries, HTTP requests, and inline metrics visualizations.

---

## Architectural Trade-offs & Limitations

* **Archived upstream (Sep 30, 2026):** Read-only repository with no ongoing maintenance, security patches, or feature roadmap.
* **Tauri/web UI coupling:** Wraps a Rust execution engine in web-view frontend chrome incompatible with Sharbh's native GPU UI (`ade-ui`) and terminal block architecture.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved the developer ergonomics of mixing Markdown narrative with typed, stateful, runnable shell/SQL/HTTP/metrics blocks inside one local-first artifact.

### How Sharbh Outperforms or Uses It
* **Native typed executable runbook blocks inside Sharbh (`Supersede`):** Builds executable runbooks natively into Sharbh's block/pane engine over `ade-pty-shim`, `ade-sandbox`, and `ade-telemetry`—attaching `Cedar` policy approvals, `TrustRank` tagging, and reproducible `ade-audit.db` logs to every executed block without Tauri/webviews or depending on an archived upstream repo.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never takes a runtime dependency on an archived upstream repository (Sep 30, 2026).
* Never embeds Tauri webviews into Sharbh's native workspace or runs shell/SQL blocks outside `ade-sandbox`.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
