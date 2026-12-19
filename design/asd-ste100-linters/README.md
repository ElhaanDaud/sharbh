# ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)

* **Category:** Track 14 — Formal Verification, Proof Assistants, and Static Analysis (Domain F)
* **Standard Covered:** ASD-STE100 Issue 9 (released January 15, 2025; copyrighted by ASD, EU Trademark `017966390`)
* **Tools Analyzed:** `Vale` (`MIT`, Go CLI), `ste_checker` (`BlueOak-1.0.0`, Rust crate on `harper-core`), `HyperSTE` (`Proprietary`, commercial desktop/cloud suite)
* **Sharbh Verdict:** **`Supersede`**

---

## Overview

ASD-STE100 Issue 9 defines 53 writing rules and a controlled dictionary for unambiguous technical English. The standard limits procedural sentences to 20 words and descriptive sentences to 25 words. It requires active voice, simple tenses, one meaning per word, and short noun clusters.

Three external tool classes enforce STE-like rules today:

* **`Vale` (`MIT`, Go):** General prose linter with custom YAML styles such as `vale-llm-slop`. Requires an external Go binary and does not provide native Rust POS AST checks.
* **`ste_checker` (`BlueOak-1.0.0`, Rust):** Procedural STE checker built on `harper-core`. Its `BlueOak-1.0.0` license falls outside Sharbh's strict Cargo allowlist.
* **`HyperSTE` (`Proprietary`):** Commercial checker tied to enterprise licenses, vendor cloud options, and closed rule engines.

## Clean-Room IP Boundary

ASD owns copyright and EU Trademark `017966390` over ASD-STE100 Issue 9 text and its official dictionary (`asd-ste100.org`). Individuals and organizations can request the official copy free of charge from STEMG. Sharbh does not commit, bundle, or redistribute copyrighted ASD specification text or dictionary files.

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Short, active sentences cut ambiguity for human readers and coding agents alike.
* Deterministic lint loops catch banned adverbs, passive voice, contractions, and noun clusters before review.
* Project glossaries enforce one term per concept across specs, UI labels, and error messages.

### How Sharbh Outperforms or Uses It

* **First-party `ade-ste-lint` in pure Rust:** Sharbh builds `ade-ste-lint` clean-room on top of `Apache-2.0` [`harper-core`](../harper-core/README.md). This removes external Go binaries (`Vale`), non-allowlisted crates (`BlueOak-1.0.0` `ste_checker`), and commercial software (`HyperSTE`).
* **Tier 0 `<200 ms` integration:** `ade-sf-worker` executes `ade-ste-lint` in the synchronous inner loop alongside `cargo check` and `ast-grep-core`.
* **Single glossary source:** `ade-ste-lint` reads project Technical Names (`TN`) and Technical Verbs (`TV`) from `.ade/ste-glossary.toml`.
* **Optional runtime dictionary import:** Users who obtain the official dictionary from `asd-ste100.org` can configure a local path outside Git. `ade-ste-lint` reads it at runtime with zero redistribution.
* **Agent-facing feedback:** `ade-ste-lint` emits structured `VerificationEnvelope` diagnostics with exact `ByteOffset` spans. Agents can repair prose violations inside the same turn loop.

### Structural Weaknesses Sharbh Refuses to Inherit

* **Bundled copyrighted dictionaries:** Sharbh refuses to embed ASD dictionary words in source trees, crates, or release archives.
* **Non-allowlisted dependencies:** Sharbh excludes `BlueOak-1.0.0` crates (`ste_checker`) from its `Cargo.lock` allowlist.
* **External runtime dependency:** Sharbh refuses to mandate Go (`Vale`) or Python regex scripts for core documentation checks.
* **Opaque commercial gates:** Sharbh refuses proprietary per-seat review plugins (`HyperSTE`) in the local-first developer loop.

---

## References

* [Harper Core Dossier](../harper-core/README.md)
* [ADE Landscape Matrix](../ade_landscape_matrix.md)
* [Sharbh Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
