# Semgrep CE / Pro

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [semgrep/semgrep](https://github.com/semgrep/semgrep)
* **Access & License:** **CE engine: LGPL-2.1**; **Pro engine & Multimodal AI: Proprietary**; maintained rules: **Semgrep Rules License v1.0** *(prohibits competing vendor packaging)*
* **Language / Stack:** **OCaml** engine + **Python** CLI + optional proprietary cloud
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Semgrep CE / Pro**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `semgrep/semgrep` | SPDX `LGPL-2.1` | release `v1.190.0` | stars `18,390` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Semgrep pairs fast syntactic/semantic pattern rules with optional commercial interprocedural taint analysis and OWASP Agentic Top 10 rule packs:

* **Taint & dataflow tracking:** Tracks untrusted sources through sanitizers to dangerous sinks (strongest in proprietary Semgrep Pro across files).
* **Broad rule ecosystem:** Large catalog of community/maintained rules emitting standardized **SARIF 2.1.0**.

### Critical License Hazard (`LGPL-2.1` + `Semgrep Rules License v1.0`)

* Linking or bundling the **LGPL-2.1** OCaml engine creates copyleft compliance obligations incompatible with Sharbh's permissive `MIT` core.
* Bundling maintained rules under **Semgrep Rules License v1.0** is explicitly restricted for competing developer/security tools.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature multi-language rule ecosystem and proven interprocedural taint capabilities (in Pro) outputting standard SARIF 2.1.0.

### How Sharbh Outperforms or Uses It
* **User-installed external CLI `Interop` only:** `srx doctor` detects an already-installed `semgrep` binary; `srx-verify` invokes it strictly out-of-process inside `srx-sandbox` and ingests its **SARIF 2.1.0** output. **Zero binaries and zero Rules License v1.0 packs are ever bundled.**
* **Permissive native Tier 0 engine:** Built-in structural rules ship cleanly in Rust using **MIT `ast-grep-core`**, owned and authored in-house under `MIT OR Apache-2.0` with zero OCaml/Python runtime dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles LGPL-2.1 Semgrep binaries or Semgrep Rules License v1.0 rule packs inside Sharbh release archives (Section 17.2).
* Never relies on proprietary Semgrep Pro cloud services for baseline local static scanning.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
