# ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)

* **Category:** Track 14 — Formal Verification, Proof Assistants, and Static Analysis (Domain F)
* **Source / Distribution:** [ASD-STE100](https://www.asd-ste100.org) | [Vale](https://github.com/errata-ai/vale) | [HyperSTE](https://www.etteplan.com/services/technical-documentation/hyperste/)
* **Access & License:** Mixed — ASD-STE100 Issue 9 text/dictionary copyrighted by ASD (EU Trademark `017966390`); `Vale` **MIT** (Go); `ste_checker` **BlueOak-1.0.0** (Rust, excluded from Sharbh Cargo allowlist); `HyperSTE` **Proprietary**
* **Language / Stack:** Go CLI (`Vale`), Rust crate on `harper-core` (`ste_checker`), commercial enterprise suite (`HyperSTE`, `Acrolinx`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)**
<!-- srx:research:start -->
* **Verified Snapshot:** standard `ASD-STE100 Issue 9` (published `2025-01-15`, EU Trademark `017966390`) | tools `Vale (MIT) / ste_checker (BlueOak-1.0.0) / HyperSTE (Proprietary)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Vale` runs fast prose linting in CI and local terminals; `ste_checker` offers Rust library/CLI hooks. |
| **TUI** | None | Diagnostics emit line/column text rather than interactive terminal views. |
| **Desktop GUI** | Partial | `HyperSTE` and `Acrolinx` integrate with enterprise authoring suites and desktop editors. |
| **IDE** | Full | `Vale` provides VS Code/LSP extensions (`vale-ls`); commercial checkers integrate with FrameMaker and Word. |
| **Web** | Partial | `HyperSTE` and `Acrolinx` expose cloud dashboards and hosted rule administration. |
| **Mobile** | None | No native mobile authoring clients ship. |
| **Tablet** | None | No native tablet clients ship. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Issue 9 rule revisions (`2025-01-15`):** ASD transitioned STE from a specification to an international standard, revising 31 of 53 writing rules and updating over 555 dictionary entries (including ISO-aligned terms "technical noun" and "technical verb (term)").
* **`Vale` YAML rule packs:** Custom styles such as `vale-llm-slop` approximate banned vocabulary and style rules without part-of-speech AST disambiguation.
* **Official dictionary distribution:** Organizations request the official ASD-STE100 Issue 9 copy directly from `asd-ste100.org` under STEMG licensing rules; redistribution inside open-source repos violates copyright.
* **`BlueOak-1.0.0` allowlist gap:** Although `ste_checker` builds on `harper-core`, its license falls outside Sharbh's strict `Cargo.toml` allowlist.

---

## Core Concepts and Technical Mechanisms

* **Controlled natural language rules:** Enforces 53 rules including 20-word procedural sentences, 25-word descriptive sentences, active voice, simple tenses, short noun clusters, and one meaning per word.
* **Regex/YAML linting (`Vale`):** Scans Markdown, AsciiDoc, and prose comments with declarative YAML matchers, but lacks deep Rust part-of-speech tagging.
* **POS-backed rule checking (`harper-core` / `ste_checker`):** Parses English tokens with syntactic categories to flag `-ing` participles, passive constructions, and noun stacks accurately.
* **Commercial dictionary engines (`HyperSTE`, `Acrolinx`):** Bundles proprietary or licensed ASD dictionary databases with enterprise terminology workflows and review scoring.

```mermaid
flowchart LR
    Doc["Markdown, Help Text, UI Labels"] --> Mode{"Linter Engine"}
    Mode --> Vale["Vale (Go YAML Regex)"]
    Mode --> SteC["ste_checker (BlueOak-1.0.0)"]
    Mode --> Comm["HyperSTE / Acrolinx (Proprietary)"]
    Vale --> Diag["Line/Column Diagnostics"]
    SteC --> Diag
    Comm --> Cloud["Enterprise Scoring Portal"]
```

---

## Empirical Metrics and Benchmarks

* **Standard revision scope:** Issue 9 updates 31 of 53 writing rules and revises over 555 dictionary entries (`asd-ste100.org`).
* **Inner-loop latency vs. `srx-lint`:** Exact p95 latency across 450 Markdown files for `Vale` versus Sharbh's pure-Rust `srx-lint` remains `Unmeasured` inside Sharbh harnesses; Sharbh targets `<200 ms` in `VerifyLane 0`.
* **Precision/recall on Issue 9 rules:** Standardized false-positive rates comparing regex YAML styles against POS-tagged `harper-core` checks remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **IP and trademark infringement risk:** Committing or bundling copyrighted ASD-STE100 Issue 9 text or official dictionary files breaches ASD copyright and EU Trademark `017966390`.
* **License allowlist rejection:** Linking `BlueOak-1.0.0` (`ste_checker`) breaks Sharbh's strict permissive `Cargo.lock` boundary.
* **External runtime drift:** Requiring a separate Go binary (`Vale`) or Python scripts splits CI and local developer environments.
* **Commercial lock-in:** Per-seat licensing in `HyperSTE` and `Acrolinx` blocks zero-config offline contributors and open-source PR gates.
* **Noisy regex false positives:** YAML-only linters misclassify declared Technical Names (`TN`) and code spans as prose violations without AST context.

---

## Architectural Trade-offs and Limitations

* **Missing workspace glossary binding:** External tools do not share `.srx/ste-glossary.toml` directly with Sharbh's `srx-docgen` and UI label checks.
* **Zero agent-turn integration:** Generic linters lack structured `VerificationEnvelope` diagnostics with exact `ByteOffset` spans for in-turn agent repairs.
* **No clean-room dictionary boundary:** Commercial suites assume bundled dictionary assets rather than optional user-supplied runtime paths.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Short, active sentences cut ambiguity for both human readers and coding agents.
* Deterministic lint gates catch banned adverbs, passive voice, contractions, and noun clusters before human review.
* Explicit glossaries maintain one consistent term per concept across docs, CLI help text, and errors.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-lint`:** Built clean-room atop `Apache-2.0` [`harper-core`](../harper-core/README.md) with zero Go binaries (`Vale`), zero `BlueOak-1.0.0` crates (`ste_checker`), and zero commercial gates (`HyperSTE`) (`ADR-0001`, `ADR-0004`, `FF-VRF-002`).
* **Synchronous `VerifyLane 0` (`<200 ms`):** Executes `srx-lint` alongside `cargo check` and `ast-grep-core` inside `srx-verify`, emitting `VerificationEnvelope` spans with `ByteOffset` ranges for immediate agent fixes (`ADR-0007`).
* **Single glossary and IP-safe runtime import:** Reads declared `TN`/`TV` terms from `.srx/ste-glossary.toml` and loads an optional user-supplied local ASD dictionary path outside Git with zero redistribution (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never commit, bundle, or redistribute copyrighted ASD-STE100 Issue 9 text or official ASD dictionary files.
* Never add `BlueOak-1.0.0` crates (`ste_checker`) to Sharbh's `Cargo.lock` allowlist.
* Never mandate Go binaries, Python regex scripts, or commercial cloud checkers for core documentation gates.

---

## Primary Sources

* [ASD-STE100 Official Site (Issue 9, EU Trademark 017966390)](https://www.asd-ste100.org)
* [errata-ai/vale Repository](https://github.com/errata-ai/vale)
* [Etteplan HyperSTE Overview](https://www.etteplan.com/services/technical-documentation/hyperste/)
* [Harper Core Dossier](../harper-core/README.md)

---

## Cross-References

* [Harper Core Dossier](../harper-core/README.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
