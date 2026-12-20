# Harper Core (`harper-core`)

* **Category:** Track 14 — Formal Verification, Proof Assistants, and Static Analysis (Domain F)
* **Source / Distribution:** [automattic/harper](https://github.com/automattic/harper)
* **Source Repository:** `automattic/harper` (`crates.io/crates/harper-core`)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** Pure Rust (grammar, part-of-speech tagging, and dictionary lint engine)
* **Sharbh Verdict:** **`Foundation`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Automattic/harper` | SPDX `Apache-2.0` | release `v3.4.0` | stars `18,528` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

`harper-core` is an open-source Rust grammar and prose lint engine by Automattic. It parses Markdown and source-code comments into tokens, runs part-of-speech (`POS`) tagging, and applies custom lint rule groups. It uses finite-state transducer dictionaries (`FstDictionary`) to check words offline with zero network calls.

Sharbh links `harper-core` inside `srx-verify` (Tier 0 check) and `srx-editor` (live diagnostics) to power **`srx-lint`**. That first-party checker enforces Sharbh's ASD-STE100 Issue 9 rules across docs, ADRs, `SKILL.md` files, CLI help text, UI labels, and error messages.

## Core Capabilities

* **Offline pure-Rust engine:** Runs without Python, Node.js, JVM, or cloud APIs.
* **Custom rule framework:** Exposes `harper_core::linting` and `patterns` traits for project-specific grammar checks.
* **Markdown and code-comment parsing:** Separates prose spans from fenced code blocks, inline code, and URLs.
* **POS tagging and dictionary lookup:** Identifies nouns, verbs, adjectives, adverbs, and `-ing` forms locally.
* **Editor and LSP integration:** Maps lint spans directly to `ByteOffset` ranges for inline diagnostics.

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `Apache-2.0` license fits Sharbh's `MIT` core and Cargo allowlist.
* Pure-Rust design matches Sharbh's `<200 ms` Tier 0 verification target and offline-first posture.
* Explicit separation of code spans from prose prevents false positives on crate names, CLI flags, and Rust identifiers.

### How Sharbh Outperforms or Uses It

* **`Foundation` reuse in `srx-lint`:** Sharbh embeds `harper-core` inside a thin first-party crate (`srx-lint`) instead of shipping Go (`Vale`) or proprietary tools (`HyperSTE`).
* **Project glossary overlay:** `srx-lint` loads declared Technical Names (`TN`) and Technical Verbs (`TV`) from `.srx/ste-glossary.toml`.
* **Runtime dictionary boundary:** Sharbh ships zero copyrighted ASD-STE100 dictionary files. Users can point `srx-lint` at a local official dictionary path at runtime.
* **Shared Tier 0 and editor path:** `srx-verify` runs `srx-lint` in CI and pre-merge checks. `srx-editor` shows identical spans inline while developers write specs.

### Structural Weaknesses Sharbh Refuses to Inherit

* **General-purpose default rules:** Default Harper rules target casual English, not ASD-STE100 Issue 9 limits. Sharbh replaces default rule groups with strict STE-100 checks (word limits, active voice, simple tenses, no contractions, banned adverbs).
* **No official ASD dictionary:** `harper-core` does not include the copyrighted ASD vocabulary list. Sharbh enforces structural rules plus `.srx/ste-glossary.toml` without violating ASD intellectual property.
* **Heuristic POS limits:** Automated POS tagging can misclassify ambiguous domain words. `srx-lint` requires human review for edge cases and explicit `TN`/`TV` entries in `.srx/ste-glossary.toml`.

---

## References

* [ADE Landscape Matrix](../landscape.md)
* [ASD-STE100 Linters Dossier](../asd-ste100-linters/README.md)
* [Design Directory Index](../INDEX.md)
