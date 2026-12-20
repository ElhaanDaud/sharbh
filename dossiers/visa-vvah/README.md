# Visa VVAH

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [visa/visa-vulnerability-agentic-harness](https://github.com/visa/visa-vulnerability-agentic-harness)
* **Access & License:** Open-source, **Apache-2.0** (released by Visa following learnings from Anthropic's Project Glasswing to reduce Mean Time to Adapt)
* **Language / Stack:** **Python 3.11+** CLI (`vvaharness`), symbol extraction across 17+ languages, deep taint focus on Python/Java/C#/JS/TS, model-agnostic LLM endpoints (patch/validation stages tuned for Anthropic)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Visa VVAH** (`visa/visa-vulnerability-agentic-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `visa/visa-vulnerability-agentic-harness` | SPDX `NOASSERTION` | release `v1.7.0` | stars `3,307` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Visa Vulnerability Agentic Harness (`vvaharness`) structures automated security auditing into a **12-stage / 4-phase pipeline (`S0–S11`)** combining deterministic code-graph construction with specialist subagent analysis, adversarial verification, and SARIF 2.1.0 reporting.

### S0–S11 Pipeline Architecture

| Phase | Stages | Core Mechanism |
| :--- | :--- | :--- |
| **Phase 1: Prep & Threat Model** | `S0–S3` | Preprocesses files, applies auto-excludes, builds a single pluggable code graph (17+ language symbol extraction), produces STRIDE/OWASP threat models, and decomposes API/trust boundaries. |
| **Phase 2: Deep Dive & Verify** | `S4–S6` | Dispatches specialist subagents loaded with modular security skills (IDOR/BOLA, batch-ETL, OWASP Top 10, client-side), runs language detectors, and executes an independent adversarial verification pass (with optional live HTTP exploit confirmation). |
| **Phase 3: Triage, Report & Patch** | `S7–S10` | Deduplicates findings, chains multi-step exploits, emits Markdown + **SARIF 2.1.0** reports, and performs automated in-place source patching (`S10`). |
| **Phase 4: Patch Validation** | `S11` | Runs an independent adversarial validation panel reviewing generated patches for completeness and regressions. |

### Critical Operational & Safety Hazard

* **In-place mutation by default:** A bare `vvaharness` invocation runs through `S10`/`S11` and **modifies target repository files directly**. Read-only audits require passing **`--stop-after s9`** or **`--mode report-only`**.
* **Active network probing:** Optional live HTTP exploit confirmation in `S6` sends active attack payloads; running it outside an isolated egress-controlled sandbox risks hitting unintended staging or production endpoints.

---

## Architectural Trade-offs & Limitations

* **Python 3.11+ runtime & dependency surface:** Requires external Python environment management, increasing supply-chain and offline-installation friction compared to a pure-Rust binary.
* **High token burn & remote egress:** Full `S0–S11` runs transmit substantial repository context to remote LLM APIs; non-deterministic model outputs introduce run-to-run variance.
* **Uneven language depth:** Broad symbol extraction covers 17+ languages, while deep taint detectors focus on Python, Java, C#, and JS/TS—leaving complex Rust macros, `unsafe` blocks, and obfuscated bundles under-analyzed.
* **Destructive default flags:** Default behavior violates Sharbh's read-only-first security scan contract unless explicitly overridden.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 staged pipeline design cleanly separates threat modeling, specialist skill execution, adversarial false-positive filtering, exploit chaining, and patch validation.
* Emits standard **SARIF 2.1.0**, making findings directly ingestible by ADE diagnostics, CI gates, and provenance logs.
* Demonstrates the value of forcing an independent verifier pass (`S6`) and validation panel (`S11`) rather than trusting single-pass scanner output.

### How Sharbh Outperforms or Uses It
* **Strict out-of-process `Interop` wrapper:** Sharbh never bundles Python or `vvaharness` in its `MIT OR Apache-2.0` release archive (Section 17.2). `srx doctor` discovers user-installed `vvaharness` binaries and runs them inside a **Tier 1/2 `srx-sandbox`** container/namespace.
* **Forced read-only invocation + hash attestation:** Sharbh's adapter unconditionally injects **`--stop-after s9` / `--mode report-only`**, disables live HTTP exploit confirmation unless explicitly approved under `Cedar` policy, and computes **pre/post worktree content hashes**. Any unexpected file mutation sets `read_only_verified = false` and quarantines the run.
* **Clean-room pure-Rust replacement design inside `srx-verify`:** Adapts the staged graph + adversarial verifier + patch validation pattern natively using `ast-grep-core` (`Tier 0`), `srx-index` SCIP/LSP symbol graphs, fresh-context EGM Goldfish verifiers, and `srx-oracle` blind holdouts—preserving read-only-by-default semantics and keeping solo local scans usable offline with local models.
* **Single egress boundary:** All remote model calls route through Sharbh's host credential-injecting egress proxy; `vvaharness` receives no long-lived API keys in its process environment.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never allows a security scanner to mutate the user's primary worktree by default.
* Never links Python runtimes or external active-exploit HTTP probes into `srxd`.
* Never accepts unverified LLM exploit narratives as confirmed vulnerabilities without sandboxed reproduction or `EvidenceTier` qualification.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
