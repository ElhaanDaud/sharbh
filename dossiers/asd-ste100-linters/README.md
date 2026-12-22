# ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)

* **Category:** Track 14 — Formal Verification, Proof Assistants, and Static Analysis (Domain F)
* **Source / Distribution:** [ASD-STE100](https://www.asd-ste100.org) | [Vale](https://github.com/vale-cli/vale) (formerly `errata-ai/vale`) | [HyperSTE](https://www.etteplan.com/services/technical-documentation/hyperste/)
* **Access & License:** Mixed — ASD-STE100 Issue 9 text/dictionary copyrighted by ASD (EU Trademark `017966390`); `Vale` **MIT** (Go); `ste_checker` **BlueOak-1.0.0** (Rust, excluded from Sharbh Cargo allowlist); `HyperSTE` **Proprietary**
* **Language / Stack:** Go CLI (`Vale`), Rust crate on `harper-core` (`ste_checker`), commercial enterprise suite (`HyperSTE`, `Acrolinx`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vale-cli/vale` | SPDX `MIT` | release `v3.32.0` | stars `6,559` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Vale` runs fast prose linting in CI and terminals; `ste_checker` offers Rust library and CLI hooks. |
| **TUI** | None | Diagnostics emit line/column text rather than interactive terminal views. |
| **Desktop GUI** | Partial | `HyperSTE` and `Acrolinx` integrate with enterprise authoring suites and desktop editors. |
| **IDE** | Full | `Vale` provides VS Code/LSP extensions (`vale-ls`); commercial checkers integrate with FrameMaker and Word. |
| **Web** | Partial | `HyperSTE` and `Acrolinx` expose cloud dashboards and hosted rule admin portals. |
| **Mobile** | None | No native mobile authoring clients ship. |
| **Tablet** | None | No native tablet clients ship. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Issue 9 rule revisions (`2025-01-15`):** ASD moved STE to an international standard, revising `31` of `53` rules and `555+` dictionary entries.
* **`Vale` YAML rule packs:** Custom styles such as `vale-llm-slop` approximate banned vocabulary without part-of-speech AST disambiguation.
* **Official dictionary distribution:** Organizations request ASD-STE100 Issue 9 directly from `asd-ste100.org` under STEMG terms; repo bundling violates copyright.
* **`BlueOak-1.0.0` allowlist gap:** Although `ste_checker` uses `harper-core`, its license falls outside Sharbh's strict `Cargo.toml` allowlist.

---

## Core Concepts & Technical Mechanisms

* **Controlled natural language rules:** Checks `53` rules: `20`-word procedural sentences, `25`-word descriptive sentences, active voice, and simple tenses.
* **Regex/YAML linting (`Vale`):** Scans `Markdown`, `AsciiDoc`, and prose comments with declarative `YAML` matchers without deep `POS` tagging.
* **`POS`-backed checking (`harper-core` / `ste_checker`):** Parses English tokens syntactically to flag `-ing` participles, passive voice, and noun stacks.
* **Commercial dictionary engines (`HyperSTE`, `Acrolinx`):** Bundles licensed `ASD` dictionary databases with enterprise review scoring portals.
* **EU Trademark `017966390` boundary:** Copyrighted `ASD-STE100` `Issue 9` text and dictionary files cannot be committed or bundled in `OSS`.
* **Technical Name (`TN`) / Verb (`TV`) glossaries:** Protects domain terms inside controlled-English checks to cut false-positive noise.
* **LSP editor diagnostics (`vale-ls`):** Streams inline prose warnings into `VS Code` and compatible editors during authoring.
* **In-turn agent repair gap:** External prose linters lack `VerificationEnvelope` diagnostics with exact `ByteOffset` spans for automated fixes.
* **Allowlist compliance (`BlueOak-1.0.0`):** Excludes `ste_checker` from `Cargo.lock` despite its `harper-core` foundation.
* **Multi-runtime drift:** Separate `Go` binaries (`Vale`) and commercial portals split local developer checks from `CI` gates.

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

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`ASD-STE100 Issue 9` (`2025-01-15`)** | Revised `31` of `53` writing rules and updated `555+` dictionary entries (ISO-aligned terminology). | Raised precision bar for automated controlled-English checkers. |
| **`Vale` YAML style packs** | Community packs (`vale-llm-slop`) targeted vague filler prose in `Markdown`. | Fast CI checks, still limited by regex-only false positives. |
| **`harper-core` & `ste_checker`** | Demonstrated fast pure-Rust `POS`-tagged grammar linting. | `ste_checker`'s `BlueOak-1.0.0` blocked direct linking; Sharbh uses `Apache-2.0` `harper-core` directly. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.srx/ste-glossary.toml` | Repo-local | Sharbh single-source glossary for declared `TN`/`TV` terms. |
| Optional local ASD dict path | User-local | Runtime-supplied outside Git to honor copyright and EU Trademark `017966390`. |
| `.vale.ini` + YAML styles | Repo-local | Configures `Vale` regex rule packs and severity levels. |
| **Commercial server configs** | Enterprise | `HyperSTE`/`Acrolinx` hosted policy schemas remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Draft prose or UI labels:** Developer or agent writes Markdown docs, CLI help text, or error messages.
2. **Run inner-loop check:** Checker parses tokens against `Issue 9` rules (`20`/`25`-word caps, active voice, glossary exemptions).
3. **Skip bundled copyrighted dicts:** User optionally supplies an authorized local ASD dictionary path outside Git.
4. **Apply inline fix:** Author or agent replaces flagged passive/filler spans using exact `ByteOffset` ranges.
5. **Enforce in CI gate:** Pre-commit and CI reject regressions across docs, specs, and UI text.

---

## Empirical Metrics and Benchmarks

* **Standard revision scope:** `Issue 9` updates `31` of `53` rules and revises `555+` dictionary entries (`asd-ste100.org`).
* **Inner-loop latency vs. `srx-lint`:** Exact p95 latency across 450 Markdown files for `Vale` vs. `srx-lint` remains `Unmeasured`; Sharbh targets `<200 ms` in `VerifyLane 0`.
* **Precision/recall on `Issue 9` rules:** False-positive rates comparing regex YAML styles against `POS`-tagged `harper-core` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **IP and trademark risk:** Committing copyrighted `ASD-STE100 Issue 9` text or dictionaries breaches copyright and EU Trademark `017966390`.
* **License allowlist rejection:** Linking `BlueOak-1.0.0` (`ste_checker`) violates Sharbh's strict permissive Cargo allowlist.
* **External runtime drift:** Requiring Go (`Vale`) or Python scripts splits CI and local developer setups.
* **Commercial seat lock-in:** Per-seat `HyperSTE`/`Acrolinx` licenses block zero-config offline OSS contributors.
* **Noisy regex false positives:** YAML-only linters misflag declared `TN` terms and inline code spans without AST masking.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Short active sentences cut ambiguity for humans and agents; deterministic gates block filler/contractions; `harper-core` (`Apache-2.0`) enables fast Rust `POS` checks. |
| **Weaknesses** | `Vale` lacks `POS` accuracy; `ste_checker` uses excluded `BlueOak-1.0.0`; `HyperSTE` is proprietary; copyrighted dictionaries cannot bundle in Git. |
| **Opportunities** | Pure-Rust `srx-lint` unifies docs, CLI help, UI labels, and errors inside `<200 ms` `VerifyLane 0`. |
| **Threats** | Bundling copyrighted ASD files or excluded licenses creates immediate legal/CI failure risk. |

### Strategic Takeaways

* Build `srx-lint` clean-room atop `Apache-2.0` `harper-core` with `.srx/ste-glossary.toml` and exact `ByteOffset` spans.
* Strictly allow optional user-supplied local ASD dictionary paths at runtime with zero redistribution.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **`Vale` (`vale`)** | `MIT` Go CLI | Separate Go binary (`Unmeasured` RSS); offline capable | Zero license fee; regex false-positive maintenance cost |
| **`ste_checker`** | `BlueOak-1.0.0` Rust crate | Excluded from Sharbh Cargo allowlist | License-compliance blocker for `MIT` core |
| **`HyperSTE` / `Acrolinx`** | Proprietary enterprise SaaS | Cloud portals + desktop plugins | High per-seat commercial license cost |
| **Sharbh (`srx-lint`)** | Pure-Rust **`MIT`** on `harper-core` | `<200 ms` `VerifyLane 0`; full `Airgap-Local` | Zero license cost; IP-safe optional local dict path |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Technical writer / maintainer** | Keep specs, ADRs, and help text crisp and unambiguous. | Low switching cost: move `.vale.ini` banned terms into `.srx/ste-glossary.toml`. |
| **Agentic ADE author** | Auto-repair prose violations inside one turn using exact spans. | Strong pull off line-based `Vale` toward `srx-lint` `VerificationEnvelope` spans. |
| **Legal / OSS compliance officer** | Enforce STE-100 style without redistributing copyrighted ASD files. | Zero friction with runtime-supplied local dict path and `cargo-deny` gates. |

---

## STRIDE Threat Model

| Threat | Mechanism in External Linters | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Unverified remote dictionary downloads risk tampered rule files. | Keep `srx-lint` offline with local hash-checked dict imports only. |
| **Tampering** | Malicious repo glossaries disable checks silently inside CI. | Fail closed on untrusted repo overrides in `srx-verify`. |
| **Repudiation** | Ad-hoc prose checks leave no auditable verdict inside PRs. | Emit SARIF / `VerificationEnvelope` receipts tied to `ChangeId`. |
| **Information Disclosure** | Commercial SaaS portals upload internal drafts to vendor clouds. | Run `srx-lint` 100% locally inside `Airgap-Local` mode. |
| **Denial of Service** | Catastrophic YAML regex backtracking stalls large doc trees. | Use `POS`-tagged `harper-core` parsing with `<200 ms` budgets. |
| **Elevation of Privilege** | External `Go`/`Python` wrapper scripts widen CI execution surface. | Run single pure-Rust `srx-lint` binary inside `cargo xtask`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Copyrighted ASD dict committed to Git** | Critical | Low | `dict.rs` / CI guard | Forbid ASD files in repo; accept runtime user path only. |
| **`BlueOak-1.0.0` crate enters `Cargo.lock`** | High | Low | `cargo-deny` gate | Build clean-room `srx-lint` directly on `Apache-2.0` `harper-core`. |
| **False positives inside code spans** | Medium | High | Masking unit test | Mask fenced blocks, inline code, and `TN`/`TV` glossary entries. |
| **Slow doc gate slows pre-commit hook** | Low | Medium | Latency metric | Target `<200 ms` in `VerifyLane 0` with pure-Rust incremental scans. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Aerospace, defense, and technical documentation teams (`HyperSTE`/`Acrolinx`), plus OSS maintainers and Rust teams (`Vale` / `ste_checker`) who enforce `Issue 9` rules. |
| **Positioning & Messaging** | `Vale` pitches fast `MIT` regex prose linting; `ste_checker` offers `POS` checks; `HyperSTE` sells enterprise compliance portals against `Issue 9` (`2025-01-15`). |
| **Distribution & Acquisition Channels** | `vale-cli/vale` (`v3.32.0`, `6,559` stars) spreads via Homebrew, CI actions, and `vale-ls`; `ste_checker` via Cargo; `HyperSTE` via direct enterprise sales. |
| **Pricing, Packaging & Monetization** | `Vale` is `$0` `MIT`; `ste_checker` is `BlueOak-1.0.0`; `HyperSTE` and `Acrolinx` charge `Undisclosed` per-seat SaaS fees; ASD requires STEMG dictionary requests. |
| **Sales Motion & Adoption Loop** | Bottom-up `.vale.ini` adoption in OSS CI (`Vale`) versus top-down compliance procurement (`HyperSTE`) for FrameMaker, Word, and cloud rule dashboards. |
| **Ecosystem, Partnerships & Moats** | `Vale` holds community YAML style packs (`vale-llm-slop`); `HyperSTE` holds ASD-aligned commercial dictionaries; `ste_checker` builds on `harper-core`. |
| **Retention, Expansion & Risks** | `Vale` regex false positives annoy writers; `ste_checker` (`BlueOak-1.0.0`) fails permissive Cargo allowlists; bundling copyrighted ASD dictionaries creates legal exposure. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target Rust and OSS teams frustrated by `Vale` Go-binary drift, `ste_checker` `BlueOak-1.0.0` rejections, and commercial `HyperSTE` seat walls.
* **Migration & proof-of-value motion:** Port `.vale.ini` rules into `.srx/ste-glossary.toml` and run pure-Rust `srx-lint` on `Apache-2.0` `harper-core` inside `<200 ms` `VerifyLane 0` (`FF-VRF-002`, `ADR-0001`, `ADR-0007`).
* **Counter-messaging:** Unify docs, CLI help, and UI error checks in one `MIT` `cargo xtask` gate with `VerificationEnvelope` `ByteOffset` spans and zero copyrighted dict bundling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Short, active sentences cut ambiguity for both human readers and coding agents.
* Deterministic lint gates catch banned adverbs, passive voice, contractions, and noun clusters before human review.
* Explicit glossaries keep one consistent term per concept across docs, CLI help text, and errors.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-lint`:** Built clean-room atop `Apache-2.0` [`harper-core`](../harper-core/README.md) with zero Go binaries (`Vale`), zero `BlueOak-1.0.0` crates (`ste_checker`), and zero commercial gates (`HyperSTE`) (`ADR-0001`, `ADR-0004`, `FF-VRF-002`).
* **Synchronous `VerifyLane 0` (`<200 ms`):** Runs `srx-lint` alongside `cargo check` and `ast-grep-core` inside `srx-verify`, emitting `VerificationEnvelope` spans with `ByteOffset` ranges for immediate fixes (`ADR-0007`).
* **Single glossary and IP-safe runtime import:** Reads declared `TN`/`TV` terms from `.srx/ste-glossary.toml` and loads an optional user-supplied local ASD dictionary path outside Git with zero redistribution (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never commit, bundle, or redistribute copyrighted `ASD-STE100 Issue 9` text or official ASD dictionary files.
* Never add `BlueOak-1.0.0` crates (`ste_checker`) to Sharbh's `Cargo.lock` allowlist.
* Never mandate Go binaries, Python regex scripts, or commercial cloud checkers for core doc gates.

---

## Primary Sources

* [ASD-STE100 Official Site (Issue 9, EU Trademark 017966390)](https://www.asd-ste100.org)
* [vale-cli/vale Repository](https://github.com/vale-cli/vale)
* [Etteplan HyperSTE Overview](https://www.etteplan.com/services/technical-documentation/hyperste/)
* [Harper Core Dossier](../harper-core/README.md)

---

## Cross-References

* [Harper Core Dossier](../harper-core/README.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
