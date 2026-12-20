# Harper (`Automattic/harper`)

* **Category:** Section 14. Documentation, Prose & ASD-STE100 Quality Engines
* **Source / Distribution:** [Automattic/harper](https://github.com/Automattic/harper) | [writewithharper.com](https://writewithharper.com)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`harper-core`, `harper-tree-sitter`, `harper-ls` LSP, `harper-cli`, `FstDictionary`, `Weir` rule engine, `harper.js` WASM)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Automattic/harper` | SPDX `Apache-2.0` | release `v3.4.0` | stars `18,528` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `harper-cli` lints prose, Markdown, and code comments offline for CI and debugging. |
| **TUI** | None | Library, CLI, and LSP server. |
| **Desktop GUI** | Companion | Official macOS desktop app plus Obsidian plugin. |
| **IDE** | Full (`harper-ls`) | Native LSP server integrates directly with VS Code, Neovim, Helix, Emacs, and Zed. |
| **Web** | Full (`WASM`) | `harper.js` WebAssembly bundle powers Chrome, Firefox, and Edge offline extensions. |
| **Mobile** | Library | Pure-Rust `harper-core` embeds cleanly on mobile targets. |
| **Tablet** | Library | Same crate/WASM path. |
| **TV** | None | Prose-linting engine only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Concurrent feature flag:** Optional `concurrent` Cargo feature switches internal handles from `Rc` to `Arc` for `Tokio` multi-threaded async daemons.
* **Multi-dialect English:** Supports US, British, Canadian, Australian, and Indian English dictionaries (`v3.x`).
* **Workspace ignore masks:** Supports custom workspace dictionaries and inline `harper-ignore` suppression comments for low-noise code linting.

---

## Core Concepts and Technical Mechanisms

* **Offline rule-based `harper-core`:** Avoids cloud LLM round trips and heavy neural models by matching declarative `Expr` / `Pattern` token rules via the **Weir** rule engine in pure Rust.
* **FST spelling dictionary (`FstDictionary`):** Stores lexical entries inside a compact Finite State Transducer enabling microsecond spelling lookups with minimal RAM.
* **Code-comment awareness (`harper-tree-sitter`):** Uses a unified `Parser` trait paired with Tree-sitter to isolate prose, Markdown, and source-code comments without flagging language keywords or syntax.
* **Embeddable `harper-ls` LSP:** Serves real-time grammar diagnostics and quick-fix code actions to any LSP-compliant editor (`Neovim`, `Helix`, `Zed`, `VS Code`, `Emacs`).
* **Privacy-first WASM delivery:** Compiles cleanly to WebAssembly (`harper.js`) so text never leaves local devices.

```mermaid
flowchart LR
    Input["Markdown / Code Comments / Plain Text"] --> Parse["harper-core Parser + harper-tree-sitter"]
    Parse --> Tok["Token Stream + FstDictionary (FST)"]
    Tok --> Rules["Expr / Pattern + Weir Rule Engine"]
    Rules --> Out["Diagnostics + Quick Fixes (LSP / CLI / WASM)"]
```

---

## Release Notes and Feature Evolution

* **`v3.4.0` (verified `2026-12-19`, `18,528` stars):** Expands rule precision across five English dialects (`US`, `UK`, `CA`, `AU`, `IN`) under permissive `Apache-2.0`.
* **Weir rule engine:** Introduces declarative `Expr` and `Pattern` rule matching to add new grammar checks without heavy imperative parsers.
* **Code-comment extraction (`harper-tree-sitter`):** Separates prose inside Markdown and source comments from syntax tokens across supported grammars.
* **Multi-surface distribution:** Ships `harper-cli`, `harper-ls`, macOS companion app, Obsidian plugin, and `harper.js` offline WebAssembly bundle.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Cargo feature `concurrent` | Rust build | Switches internal handles from `Rc` to `Arc` for `Tokio` daemons | Enabled inside `srx-lint` worker |
| Dialect selector (`US`/`UK`/`CA`/`AU`/`IN`) | Config / LSP | Selects regional spelling and punctuation rules | `.srx/lint.yaml` `dialect` key (default `US`) |
| Custom workspace dictionary | Repo / User | Allows project acronyms and domain jargon without warnings | `.srx/ste-glossary.toml` Technical Names |
| Inline `harper-ignore` comments | Source file | Suppresses false-positive grammar warnings on one block | Scoped inline suppression checked in PR review |
| `Weir` rule packs + `FstDictionary` | Engine | Offline FST lookup plus declarative pattern checks | Wrapped behind `ProseLintEngine` trait |
| `harper-ls` LSP actions | Editor | Serves diagnostics and quick-fix code actions locally | Integrated via `srx-lint` LSP mode |

---

## Developer Workflow Analysis

1. **In-editor prose check:** Developers write READMEs, specs, and docstrings with real-time `harper-ls` diagnostics and zero cloud uploads.
2. **CI Markdown gate:** `harper-cli` runs offline in pre-commit and CI jobs to catch typos and grammar errors inside changed docs.
3. **Comment-only code scan:** `harper-tree-sitter` extracts comments from source files so code keywords and identifiers stay quiet.
4. **Layered STE-100 audit:** Sharbh runs `harper-core` for spelling and base grammar, then layers `srx-lint` ASD-STE100 rules on top.

---

## Empirical Metrics and Benchmarks

* **Memory vs. LanguageTool:** Upstream documents roughly `1/50th` the RAM footprint of Java-based LanguageTool (no multi-GB JVM or `16 GB` n-gram data packs).
* **Lint latency:** Runs full document linting in **milliseconds** locally with zero network round trips.
* **Adoption:** `18,528` GitHub stars (`Automattic/harper`, `v3.4.0`, pushed `2026-12-19`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure offline text-analysis library with zero outbound network egress, zero shell execution, and zero cloud document uploads.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `Automattic/harper` as of `2026-12-20`.
* **False positives in technical prose (pain point):** Technical identifiers, acronyms, and domain jargon trigger false flags until added to workspace dictionaries or `harper-ignore` masks.
* **Not an ASD-STE100 checker (pain point):** General English grammar rules alone do not enforce controlled vocabulary, `20/25`-word sentence caps, `3`-word noun clusters, or `-ing` verb bans required by ASD-STE100 Issue 9.
* **LSP registry friction (pain point):** Users occasionally hit packaging mismatches across Neovim/Mason and VS Code extension updates.

---

## Architectural Trade-offs and Limitations

* **English-only scope:** Focuses on English dialects rather than multilingual grammar checking.
* **Deterministic rules vs. semantic nuance:** Fast rule matching cannot evaluate complex domain semantics or deep technical clarity like an LLM review pass.
* **No built-in ASD-STE100 Issue 9 rulepack:** Needs Sharbh's dedicated `srx-lint` engine for controlled technical English compliance (without bundling copyrighted ASD dictionary files).
* **Opt-in `concurrent` flag:** Default `Rc` types require enabling `concurrent` (`Arc`) before sharing across async `Tokio` tasks.

---

## How Sharbh Surpasses or Uses This

### What Makes Harper Effective Today

* `1/50th` the memory of LanguageTool, millisecond offline speed, `Apache-2.0` licensing, `FstDictionary`, and Tree-sitter code-comment awareness.
* Clean `harper-core` crate separation makes embedding inside `srx-lint` straightforward.

### How Sharbh Outperforms or Uses It

* **`Foundation` base layer (`srx-lint`):** Wraps `harper-core` (`concurrent` feature) behind Sharbh's `ProseLintEngine` trait (`ADR-0002`) for offline spelling/grammar checks inside docs, comments, UI labels, and CLI help text.
* **Adds ASD-STE100 Issue 9 engine (`srx-lint`):** Layers Sharbh's clean-room STE-100 rules (sentence length caps `20`/`25`, noun-cluster caps, banned filler terms, `.srx/ste-glossary.toml` Technical Names/Verbs, optional user-supplied external ASD dictionary path) on top of `harper-core`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Cloud grammar APIs sending proprietary source comments or docs off-machine.
* Multi-gigabyte JVM + n-gram datasets (LanguageTool) inside a lean Rust ADE.
* Bundling copyrighted ASD-STE100 dictionary files directly in Git.

---

## Primary Sources

* [Harper GitHub Repository](https://github.com/Automattic/harper)
* [Harper Official Site](https://writewithharper.com)
* [harper-core Crate Docs](https://docs.rs/harper-core)
* [Harper Releases (`v3.4.0`)](https://github.com/Automattic/harper/releases)

---

## Cross-References

* [ASD-STE100 Linters Dossier](../asd-ste100-linters/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [LSP / DAP Dossier](../lsp-dap/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
