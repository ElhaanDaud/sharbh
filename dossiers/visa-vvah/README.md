# Visa VVAH

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [visa/visa-vulnerability-agentic-harness](https://github.com/visa/visa-vulnerability-agentic-harness)
* **Access & License:** Open-source, **Apache-2.0** (released by Visa building on learnings from Anthropic's Project Glasswing to cut Mean Time to Adapt)
* **Language / Stack:** Python `3.11+` CLI (`vvaharness`), 17+ language symbol extraction, deep taint detectors (Python, Java, C#, JS/TS), model-agnostic LLM endpoints (patch/validation tuned for Anthropic)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Visa VVAH** (`visa/visa-vulnerability-agentic-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `visa/visa-vulnerability-agentic-harness` | SPDX `NOASSERTION` | release `v1.7.0` | stars `3,307` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Visa Vulnerability Agentic Harness (**VVAH**, `v1.7.0`) organizes automated security auditing into a **12-stage / 4-phase pipeline (`S0–S11`)** uniting code-graph construction, specialist skills, adversarial filtering, `SARIF 2.1.0` output, and patch validation.

* **Phase 1 (`S0–S3`, Prep & Threat Model):** Preprocesses files, applies auto-excludes, builds a pluggable code graph (17+ languages), generates STRIDE/OWASP threat models, and maps trust boundaries.
* **Phase 2 (`S4–S6`, Deep Dive & Verify):** Dispatches specialist subagents loaded with security skills (IDOR/BOLA, batch-ETL, OWASP Top 10, client-side), runs language detectors, and executes independent adversarial verification (with optional live HTTP exploit confirmation).
* **Phase 3 (`S7–S10`, Triage, Report & Patch):** Deduplicates findings, chains multi-step exploits, emits Markdown, JSON, and **`SARIF 2.1.0`** reports, and runs automated in-place source patching (`S10`).
* **Phase 4 (`S11`, Patch Validation):** Runs an independent adversarial validation panel checking generated patches for completeness and regressions.
* **Destructive default hazard:** Bare `vvaharness` runs through `S10`/`S11` and **mutates target repo files in place**; detection-only audits require **`--stop-after s9`** or **`--mode report-only`**.
* **Active network probing (`S6`):** Optional live HTTP exploit confirmation fires real attack payloads; must stay disabled outside strictly egress-isolated sandboxes.
* **Model-agnostic endpoints:** Routes analysis across configurable LLM providers (with patch/validation tuned primarily for Anthropic models).
* **Deterministic code-graph anchor:** Builds a single shared call/symbol graph across 17+ languages in Phase 1 before dispatching LLM reviewers.
* **Deduplicated exploit chains:** Merges overlapping alerts across detectors and chains multi-step paths inside `S7–S9` before reporting `SARIF 2.1.0`.
* **Independent patch panel:** Re-evaluates remediation patches separately inside `S11` to block incomplete or regressive automated fixes.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `vvaharness` Python CLI supporting `--stop-after s9`, `--mode report-only`, and `SARIF` output. |
| TUI | None | Standard CLI progress logs and summary reports; no full-screen TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | Emits `SARIF 2.1.0` consumed externally by IDE diagnostic and PR review tools. |
| Web | None | No bundled web dashboard. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Mandatory read-only flag:** `--stop-after s9` halts before automated patching (`S10`) and validation (`S11`), keeping scans detection-only.
* **Alternative read-only switch:** `--mode report-only` enforces non-mutating output generation inside CI security lanes.
* **Hash attestation check:** Sharbh records pre- and post-scan worktree hashes; any unexpected write flags `read_only_verified = false` and quarantines the run.
* **SPDX caveat:** GitHub API reports `NOASSERTION`, yet repository terms license VVAH under `Apache-2.0`.
* **Artifact directory layout:** Writes intermediate threat models, deduplicated findings, Markdown summaries, JSON outputs, and `SARIF 2.1.0` reports into a structured run directory per scan.
* **Auto-exclude filtering:** `S0` filters build outputs, lockfiles, vendored trees, and binary assets upfront to cut wasted LLM token spend on non-source files.

---

## Architecture

```mermaid
flowchart LR
  Repo["Target Worktree (Pre-Scan Hash)"] --> Gate["Cedar Gate (Block Live HTTP Probes by Default)"]
  Gate --> SB["Tier 1 / Tier 2 srx-sandbox + Host Egress Proxy"]
  SB --> CLI["vvaharness (--stop-after s9 / --mode report-only)"]
  CLI --> Hash["Post-Scan Hash Check (read_only_verified)"]
  Hash --> SARIF["SARIF 2.1.0 to srx-audit.db"]
```

* Forcing `--stop-after s9` plus pre/post worktree hashing ensures an external security scanner can never silently edit source files inside Sharbh.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,307` GitHub stars, release `v1.7.0`, pushed `2026-12-18`, SPDX `NOASSERTION` (`visa/visa-vulnerability-agentic-harness`, `Apache-2.0`).
* **Language breadth:** Symbol extraction spans 17+ languages; deep taint focus covers Python, Java, C#, and JS/TS.
* **Benchmark note:** Sharbh contains no measured false-positive or recall comparison between `vvaharness` and native `ast-grep-core` + `EGM` Goldfish security lenses on Rust crates.

---

## Architectural Trade-offs, Security & User Pain Points

* **Python `3.11+` runtime surface:** Adds external Python environments and supply-chain upkeep compared with pure-Rust binaries.
* **High token burn and cloud egress:** Full `S0–S11` passes transmit substantial source context to remote LLM APIs with run-to-run variance.
* **Uneven Rust analysis depth:** Deep taint detectors target Python/Java/C#/JS/TS — leaving complex Rust macros and `unsafe` blocks under-covered.
* **Mutating default execution:** Bare `vvaharness` violates read-only-first security scanning unless forced to `--stop-after s9`.
* **Active probe blast radius:** Optional `S6` live HTTP probes threaten unintended staging or production endpoints without egress locks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `Apache-2.0` staged architecture separating threat modeling, specialist skill scans, adversarial verification (`S6`), exploit chaining, `SARIF 2.1.0`, and patch validation (`S11`).
* Proves independent verifier passes sharply filter single-pass scanner noise.

### How Sharbh Outperforms or Uses It
* **Out-of-process `Interop` wrapper:** Discovered via `srx doctor` (never bundled in Sharbh's `MIT` archives) and executed inside Tier 1/2 `srx-sandbox`.
* **Hard-enforced read-only mode:** Adapter always injects `--stop-after s9` / `--mode report-only`, disables live HTTP probes unless explicitly approved by `Cedar`, and verifies pre/post worktree hashes (`read_only_verified`).
* **Clean-room pure-Rust pipeline (`srx-verify`):** Mirrors staged graph + adversarial review natively using `ast-grep-core` (Tier 0), `srx-index` `SCIP`/`LSP` graphs, fresh-context EGM Goldfish verifiers, and `srx-oracle` blind holdouts.
* **Proxy-only credentials:** Routes remote model calls strictly through Sharbh's host credential-injecting egress proxy — zero API keys in child env vars.

### Structural Weaknesses Sharbh Refuses to Inherit
* No security scanner permitted to mutate the user's primary worktree by default.
* No Python runtimes or active HTTP exploit probes embedded inside `srxd`.
* No unverified LLM exploit narratives reported as confirmed without sandboxed reproduction or `EvidenceTier` tags.

---

## Primary Sources

* [visa/visa-vulnerability-agentic-harness GitHub repository](https://github.com/visa/visa-vulnerability-agentic-harness)
* [VVAH pipeline stages documentation](https://github.com/visa/visa-vulnerability-agentic-harness#readme)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
