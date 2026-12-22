# Harper (`Automattic/harper`)

* **Category:** Section 14. Documentation, Prose & ASD-STE100 Quality Engines
* **Source / Distribution:** [Automattic/harper](https://github.com/Automattic/harper) | [writewithharper.com](https://writewithharper.com)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`harper-core`, `harper-tree-sitter`, `harper-ls` LSP, `harper-cli`, `FstDictionary`, `Weir` rule engine, `harper.js` WASM)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Automattic/harper` | SPDX `Apache-2.0` | release `v3.4.0` | stars `18,545` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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
* **Async daemon compatibility (`concurrent`):** Switches internal handles from `Rc` to `Arc` behind the optional `concurrent` Cargo feature for `Tokio` multi-threaded services.
* **Five English dialects (`v3.4.0`):** Bundles US, British, Canadian, Australian, and Indian English spelling and punctuation rules under `Apache-2.0`.
* **Low-noise suppression controls:** Supports custom workspace dictionaries and inline `harper-ignore` comments so technical identifiers stop producing false flags.
* **Offline CLI and companion apps:** Ships `harper-cli` for CI doc gates alongside an official macOS app and Obsidian plugin with zero network calls.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Roughly `1/50th` the RAM of Java LanguageTool with millisecond local latency (`v3.4.0`, `18,528` stars). | English-only scope — lacks multilingual grammar engines outside five English dialects. |
| Pure-Rust `Apache-2.0` (`harper-core`, `FstDictionary`, `Weir` rules) with zero cloud uploads. | Not an ASD-STE100 checker — misses `20`/`25`-word caps, `3`-word noun clusters, and banned-term lists. |
| `harper-tree-sitter` parses prose inside Markdown and source comments without flagging code syntax. | Technical jargon and acronyms trigger false positives without custom dictionaries or `harper-ignore`. |
| Ships `harper-ls` LSP, `harper-cli`, `concurrent` (`Arc`) flag, and offline `harper.js` WASM bundle. | Default `Rc` handles need opt-in `concurrent` feature for `Tokio` async runtimes. |

| Opportunities | Threats |
| :--- | :--- |
| Wrap `harper-core` (`concurrent`) inside `srx-lint` behind `ProseLintEngine` for offline base grammar. | Packaging drift across Neovim/Mason and VS Code extension updates adds LSP setup friction. |
| Layer clean-room ASD-STE100 Issue 9 rules and `.srx/ste-glossary.toml` directly atop `harper-core`. | Rule-based engines miss subtle semantic ambiguity compared to targeted local LLM review passes. |
| Allow users to supply their own external ASD dictionary path at runtime with zero repo copyright risk. | Cloud writing assistants compete on deep stylistic rewrites despite privacy and latency costs. |
| Check CLI help text, UI labels, comments, and Markdown docs in CI before every commit. | Overly noisy default rules cause teams to disable linters globally instead of tuning dictionaries. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Embed `harper-core` (`concurrent`) as Sharbh's `Foundation` spelling/grammar base inside `srx-lint` (`ADR-0002`).
* **WO (Weaknesses + Opportunities):** Add clean-room ASD-STE100 rules, `.srx/ste-glossary.toml` Technical Names, and user-supplied dictionary paths above `harper-core`.
* **ST (Strengths + Threats):** Keep 100% offline millisecond checks to guarantee proprietary code comments and specs never leave developer laptops.
* **WT (Weaknesses + Threats):** Never bundle copyrighted ASD-STE100 dictionary files in Git or force heavy JVM LanguageTool installs inside Sharbh.

## Competitive Positioning and TCO

| Dimension | Harper (`v3.4.0`) | Direct Rivals (LanguageTool / cloud APIs) | Sharbh (`srx-lint` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` pure-Rust crate; \$0 license with zero API spend. | LanguageTool: JVM + `16 GB` n-grams or paid API. Cloud: per-seat fees. | `MIT` pure-Rust `srx-lint` wrapping `harper-core` + STE-100 rules. |
| **Idle Footprint** | `~1/50th` RAM of LanguageTool; millisecond full-doc lints locally. | LanguageTool: multi-GB JVM. Cloud: network RTT per check. | Embedded lean `srx-lint` binary with zero JVM or daemon bloat. |
| **Offline / Air-Gap** | 100% offline (`CLI`, `LSP`, `WASM`, native crate). | Cloud APIs require internet; LanguageTool needs local `16 GB` packs. | 100% offline spelling, grammar, and ASD-STE100 Issue 9 checks. |
| **Extensibility** | `Weir` rule DSL, `FstDictionary`, `harper-tree-sitter`, `harper-ignore`, dictionaries. | Heavy XML/Java rules or closed cloud prompt models. | `ProseLintEngine` trait + `.srx/ste-glossary.toml` + optional ASD dict path. |
| **Governance / License** | `Apache-2.0` (`Automattic/harper`, `18,528` stars). | Mixed GPL/LGPL/proprietary terms. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Technical Docs Author** | Catch typos, passive clutter, and STE-100 violations inside specs and READMEs offline. | General grammar linters omit `20`/`25`-word caps and controlled-vocabulary bans. | Low: Markdown files and `harper-ignore` tags stay portable plain text. | Unified `srx-lint` running `harper-core` + clean-room STE-100 rules in CI. |
| **Privacy-Focused Developer** | Lint source-code comments inside an IDE without sending proprietary code to cloud servers. | Technical identifiers cause false flags until workspace dictionaries get tuned. | Low: standard `harper-ls` LSP works across Neovim, Helix, Zed, and VS Code. | Zero-egress `srx-lint` pre-loaded with project Technical Names glossary. |
| **CI / Pre-Commit Maintainer** | Gate docs, CLI help text, and UI labels in milliseconds without JVM setup. | LanguageTool consumes multi-GB RAM and slow container pulls in CI. | Low: single Rust binary replaces heavy Java containers cleanly. | Built-in `cargo xtask docs check` + `srx-lint` pre-commit integration. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Harper | Current Mitigation (`v3.4.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo supplies fake dictionary or rule pack overriding defaults. | Local explicit config and built-in `FstDictionary`. | Pin rule packs and treat repo glossaries as additive non-security data. |
| **Tampering** | Crafted Markdown/code input triggers unexpected parser panic in `harper-tree-sitter`. | Memory-safe Rust `harper-core` + bounded token matching. | Enforce file-size cutoffs and catch errors gracefully in `srx-lint`. |
| **Repudiation** | Contributor suppresses real lint defects silently using broad `harper-ignore`. | Scoped inline suppression comments visible in Git diffs. | Require review visibility on inline suppressions during PR/pre-commit checks. |
| **Information Disclosure** | Proprietary docs or comments leave machine via cloud grammar checkers. | Zero outbound network egress; 100% offline processing. | Maintain strict air-gapped `srx-lint` execution with zero telemetry uploads. |
| **Denial of Service** | Giant generated file or adversarial comment stalls pre-commit linting. | Millisecond FST lookups and linear `Weir` rule scans. | Skip generated artifacts and cap max scanned file bytes in `srx-lint`. |
| **Elevation of Privilege** | Unsafe external plugin or dictionary loader executes arbitrary code. | Pure text-analysis library with zero shell execution. | Keep `srx-lint` read-only with zero shell calls or network sockets. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **False positives on domain jargon annoy authors** | Low | High | Developers disable linter or sprinkle broad ignores. | High diagnostic noise rate on identifiers/acronyms. | Register project Technical Names in `.srx/ste-glossary.toml`. |
| **Missing STE-100 rules let passive/long prose land** | Medium | High | Specs drift outside ASD-STE100 Issue 9 standard. | Missing `20`/`25`-word or banned-term check failures. | Layer Sharbh's clean-room STE-100 engine atop `harper-core`. |
| **Copyrighted ASD dictionary committed accidentally** | Critical | Low | Legal/IP violation of ASD trademark and copyright. | CI policy scan blocking bundled ASD dictionary assets. | Remove immediately; support user-supplied runtime dictionary path only. |
| **`Rc` type fails to compile inside `Tokio` service** | Low | Medium | Build failure when embedding `harper-core` async. | Rust `Send`/`Sync` compiler error. | Enable the `concurrent` (`Arc`) Cargo feature inside `srx-lint`. |
| **LSP version mismatch breaks Neovim/VS Code** | Low | Medium | Diagnostics vanish inside editor after plugin bump. | LSP initialization error notification. | Ship version-matched `srx-lint` LSP binary alongside `srx-editor`. |
| **Non-English docs trigger spam diagnostics** | Low | Medium | False spelling flags across localized doc files. | Locale tag or high unknown-token ratio warning. | Skip English-only grammar rules when file metadata marks non-English. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused developers, technical writers, and CI maintainers who replace multi-GB JVM LanguageTool setups or cloud grammar APIs with offline millisecond checks. |
| **Positioning & Messaging** | Automattic positions `Harper` (`v3.4.0`) as a private, pure-Rust offline grammar checker that uses roughly `1/50th` the RAM of LanguageTool with zero cloud uploads. |
| **Distribution & Acquisition Channels** | GitHub (`Automattic/harper`, `18,545` stars), `crates.io` (`harper-core`), `harper-ls` editor packages (VS Code, Neovim, Helix, Zed, Emacs), `harper.js` extensions, macOS app, and Obsidian plugin. |
| **Pricing, Packaging & Monetization** | Pure open-source `Apache-2.0` (`$0`) across CLI, LSP, WASM, and macOS app. Commercial monetization or support revenue is `Undisclosed` (`None` reported). |
| **Sales Motion & Adoption Loop** | Individual developers install `harper.js` or `harper-ls` for instant zero-egress feedback, then pull `harper-cli` or `harper-core` into CI doc gates and Rust products. |
| **Ecosystem, Partnerships & Moats** | Automattic backing, `FstDictionary`, declarative `Weir` rules, `harper-tree-sitter` comment extraction, and five English dialects (`US`, `UK`, `CA`, `AU`, `IN`) create a strong permissive moat. |
| **Retention, Expansion & Risks** | Custom workspace dictionaries and `harper-ignore` tags lock in daily authors. False positives on jargon, English-only scope, and LSP packaging drift risk churn. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Credit `Automattic/harper` (`Apache-2.0`) directly and wrap `harper-core` (`concurrent` feature) behind Sharbh's `ProseLintEngine` trait inside `MIT` `srx-lint` (`ADR-0002`).
* **Permissive fallback & supply-chain hedge:** Pin `harper-core` inside `Cargo.lock` with offline-only execution and zero network sockets. Keep a clean permissive fork path if upstream shifts direction.
* **Wrap-vs-fork boundary messaging:** Reuse `harper-core` for base spelling and `FstDictionary` lookups. Build clean-room ASD-STE100 Issue 9 rules, `.srx/ste-glossary.toml`, and `cargo xtask docs check` in `srx-lint` without copyrighted ASD dictionaries.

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
