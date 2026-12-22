# ty

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [astral-sh/ty](https://github.com/astral-sh/ty) *(`docs.astral.sh/ty/`; Rust implementation developed inside the `astral-sh/ruff` workspace)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** Python type checker and language server (docs, issues, and releases hosted in `astral-sh/ty`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ty** (`astral-sh/ty`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `astral-sh/ty` | SPDX `MIT` | release `1.5.0` | stars `20,732` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ty` type-checker CLI distributed via PyPI and Astral release builds. |
| **TUI** | None | Rich contextual diagnostic text output; no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI and LSP server. |
| **IDE** | Full | Language server (`docs/editors.md`) with navigation, completions, code actions, auto-import, inlay hints, and hover help. |
| **Web** | None | Docs website at `docs.astral.sh/ty/`; no dedicated playground noted in README head. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cross-repo development model:** Release notes in `astral-sh/ty` link directly to PRs in `astral-sh/ruff` (for example `#31811`, `#31675`).
* **PEP 723 script support:** Supports `# ty: ignore` and `# type: ignore` suppression comments inside inline PEP 723 script metadata (`1.5.0` fixes metadata scoping).
* **`uv` environment integration:** Release `1.4.0` requires `uv 0.13.2` or newer when `uv` integration is enabled for projects or PEP 723 scripts.
* **Django model inference:** Release `1.3.0` switches built-in Django inference to `django-stubs` `6.1.3+`, replacing `django-types`.

---

## Core Concepts and Technical Mechanisms

* **Rust-speed Python type checking:** Upstream README reports `10x - 100x` faster uncached type checking than `mypy` and `Pyright` (illustrated on `home-assistant/core`).
* **Fine-grained incremental analysis:** Designed for editor responsiveness so LSP diagnostics, completions, and hover info recompute only affected modules (`docs/features/language-server/`).
* **Gradual adoption semantics:** Supports variable redeclarations and partially typed Python codebases without requiring full annotations upfront (`docs/features/type-system/`).
* **Granular rule controls:** Exposes configurable rule levels (`docs/rules.md`), per-file overrides (`docs/configuration.md`), exclusions (`docs/exclusions.md`), and inline suppression comments (`docs/suppression.md`).
* **First-class Astral ecosystem tie-in:** Pairs directly with `uv` (`0.13.2+` required in `1.4.0`) and `ruff` for end-to-end Python project environments and lint/type pipelines.
* **Why Sharbh uses it as Interop:** Sharbh keeps Rust and Shulni verification native and invokes `ty` optionally inside `srx-sandbox` whenever agents edit external Python repositories that need static type checking.

```mermaid
flowchart LR
    Py["Target Python Repo (PEP 723 / uv)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Ty["ty 1.5.0 (Rust CLI / LSP)"]
    Ty --> Inc["Fine-Grained Incremental Type Engine"]
    Inc --> Diag["Diagnostics + LSP Navigation / Hints"]
```

---

## Release Notes and Feature Evolution

* **`1.5.0` (`2026-12-17`, pushed `2026-12-22`, `20,732` stars, `370` forks, `MIT`):** Keeps the LSP responsive when a directory is deleted mid-diagnostics (`astral-sh/ruff#31811`) and prevents trailing `# ty: ignore` / `# type: ignore` comments in PEP 723 metadata from suppressing diagnostics across the entire script.
* **`1.4.0` (`2026-12-10`):** Requires `uv 0.13.2` or newer for `uv` integration (`astral-sh/ruff#31675`) and renames `unused-awaitable` to `unused-coroutine`.
* **`1.3.0` (`2026-12-07`):** Switches built-in Django model inference to `django-stubs` `6.1.3+`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Documentation structure (`docs/`):** Covers `configuration.md`, `rules.md`, `suppression.md`, `exclusions.md`, `editors.md`, `modules.md`, `python-version.md`, `type-checking.md`, `scripts.md`, and `coming-from-mypy-or-pyright.md`.
* **Overrides and rules:** Supports rule-level severities, per-file `#overrides`, inline `# ty: ignore` comments, and `uv`-managed virtual environment discovery.
* **Repository license:** Root `LICENSE` is `MIT` (`Copyright (c) 2025 Astral Software Inc.`).

---

## Developer Workflow Analysis

1. **Install `ty`:** Operator installs `ty` via `uv` or PyPI alongside `ruff`.
2. **Configure rules:** Engineer tunes rule levels, exclusions, and per-file overrides in project config (`docs/configuration.md`).
3. **Run static checks:** Agent or CI invokes `ty` inside `srx-sandbox` to verify Python diffs before commit review.
4. **Consume LSP features:** Editor attaches to the `ty` language server for completions, auto-imports, inlay hints, and incremental diagnostics.

---

## Empirical Metrics and Benchmarks

* **Upstream claim:** `10x - 100x` faster than `mypy` and `Pyright` (README `home-assistant/core` uncached graphic); `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `20,732` stars, `370` forks, and `1,082` open issues on `astral-sh/ty` (`MIT`), release `1.5.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Rapid breaking-change pace:** Minor releases (`1.3.0` -> `1.4.0` -> `1.5.0` within 10 days) introduce breaking integration updates (`django-stubs` `6.1.3+`, `uv 0.13.2+`, renamed rules).
* **Suppression masking risk:** Misplaced `# ty: ignore` or `# type: ignore` comments (fixed in `1.5.0` for PEP 723 blocks) can silently hide real type bugs during autonomous agent edits.
* **Filesystem race edge cases:** Rapid directory deletions during agent refactoring previously stalled the LSP (`astral-sh/ruff#31811`).
* **User pain points:** `1,082` open issues; newer tool still expanding third-party stub parity compared to mature `Pyright` and `mypy` plugins.

---

## SWOT Analysis

* **Strengths:** Fast Rust engine (`10x - 100x` upstream claim), `MIT` license, strong Astral backing (`20,732` stars), incremental LSP, and native `uv`/PEP 723 workflows.
* **Weaknesses:** Frequent breaking minor releases (`1.3.0`–`1.4.0`), `1,082` open issues, and Python-only scope.
* **Opportunities:** Combines cleanly with `ruff` and `uv` as Sharbh's fast `Interop` Python verification stack inside `srx-sandbox`.
* **Threats:** Must maintain parity with `Pyright` and `mypy` plugin ecosystems (`django-stubs` churn).

---

## Competitive Positioning and TCO

| Dimension | ty (`1.5.0`) | Sharbh `srx-verify` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Implementation | Rust binary (in `astral-sh/ruff` workspace) | Pure-Rust verification host |
| Language scope | Python type checking + LSP | Rust/Shulni native + polyglot `Interop` |
| Incrementality | Fine-grained incremental analysis | Per-worktree verified receipts |
| Ecosystem tie-in | `uv 0.13.2+` and `ruff` | Optional external binary invocation |
| Release cadence | Rapid weekly minors | Controlled SemVer (`VERSION`) |

* **Operational TCO:** Replaces sluggish `mypy`/`Pyright` CI passes on external Python repos with one `MIT` Rust binary without bloating Sharbh's core.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Python engineer:** Wants fast uncached type checks and responsive LSP inlay hints across large Python repositories.
* **Migration team:** Wants gradual adoption (`docs/coming-from-mypy-or-pyright.md`), redeclarations, and per-file overrides without rewriting existing code.
* **CI operator:** Wants reproducible `uv`-integrated checking on both monorepos and PEP 723 scripts.
* **Switching costs:** Low; `ty` supports standard `# type: ignore` comments and gradual adoption alongside existing Python toolchains.

---

## STRIDE Threat Model

| Category | Risk in ty (`1.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unpinned `ty` binary substituted on `PATH` | Resolve pinned path inside `srx-sandbox` |
| **Tampering** | Agent inserts `# ty: ignore` to silence errors | Flag new suppression comments in diff review |
| **Repudiation** | Skipped type check hides regression | Record `ty` version and exit code in `srx-audit.db` |
| **Information Disclosure** | LSP reads stubs or files outside workspace | Scope `ty` LSP filesystem view to CoW worktree |
| **Denial of Service** | Directory delete or cycle stalls LSP | Enforce timeouts and pin `1.5.0+` (`#31811` fix) |
| **Elevation of Privilege** | Misconfigured `uv` integration runs untrusted script | Run `uv` and `ty` without network inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Older `uv` (< `0.13.2`) installed | Integration fails (`1.4.0+`) | Medium | CLI version probe | Report required `uv` floor in `srx doctor` |
| Agent adds broad `# type: ignore` | Type bug masked | High | Diff lint check | Require human approval for new suppressions |
| Rule rename (`unused-awaitable`) | Config error on upgrade | Low | Non-zero exit code | Pin `ty` version per target repository |
| Directory deleted mid-LSP scan | Stale diagnostics | Low | LSP timeout/restart | Recommend `1.5.0+` fixing `#31811` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python engineers, migration teams, and CI operators seeking `10x - 100x` faster static type checking and incremental LSP over `mypy` and `Pyright`. |
| **Positioning & Messaging** | Markets a pure-Rust Python type checker and language server (`1.5.0`) built by Astral with PEP 723 script support and native `uv` integration. |
| **Distribution & Acquisition Channels** | Distributed via `astral-sh/ty` (`20,732` stars, `370` forks, `1.5.0`), PyPI, `uv`, Astral releases, and `docs.astral.sh/ty/`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source binary and LSP (`$0`, Astral Software Inc.). Commercial plans and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Rapid bottom-up PLG adoption paired with Astral's `uv` and `ruff` user base, gradual redeclaration semantics, and `# type: ignore` parity. |
| **Ecosystem, Partnerships & Moats** | Tight co-development inside `astral-sh/ruff` and `uv 0.13.2+` coupling; `django-stubs` `6.1.3+` compatibility supports major web apps. |
| **Retention, Expansion & Risks** | Weekly breaking minor releases (`1.3.0` to `1.5.0`), `1,082` open issues, and stub/plugin parity gaps versus `Pyright`/`mypy` require version pinning. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `ty` alongside `ruff` optionally as an `Interop` Python type-check gate inside `srx-sandbox` on target Python repositories.
* **Zero-lock-in land-and-expand path:** Let Python teams keep gradual `ty` adoption and PEP 723 workflows while Sharbh adds CoW worktree isolation and `srx-audit.db` receipts under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Flag newly inserted `# ty: ignore` and `# type: ignore` comments during diff review, and keep Python type-checker crates outside Sharbh's core binary.

---

## How Sharbh Surpasses or Uses This

### What Makes ty Effective Today

* Delivers a `MIT`-licensed Rust Python type checker and incremental LSP (`20,732` stars, `1.5.0`) with `10x - 100x` upstream speed claims, PEP 723 script support, and deep `uv`/`ruff` integration.

### How Sharbh Outperforms or Uses It

* **Optional Python `Interop` gate:** Invokes `ty` alongside `ruff` inside `srx-sandbox` for fast static verification of external Python repositories.
* **Suppression auditability:** Highlights newly inserted `# ty: ignore` and `# type: ignore` comments during diff review.
* **Zero core bloat:** Keeps Sharbh's core binary focused on pure-Rust and Shulni workflows without embedding Python type-checker crates.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing autonomous agents to silence type errors with unscoped `# ty: ignore` comments.
* Breaking user configs silently across fast weekly minor releases without version pinning.
* Splitting docs/issues (`astral-sh/ty`) from implementation PRs (`astral-sh/ruff`) in first-party modules.

---

## Primary Sources

* [astral-sh/ty Repository (MIT)](https://github.com/astral-sh/ty)
* [ty Official Documentation](https://docs.astral.sh/ty/)
* [ty `1.5.0` Release Notes](https://github.com/astral-sh/ty/releases/tag/1.5.0)
* [ty `1.4.0` Release Notes](https://github.com/astral-sh/ty/releases/tag/1.4.0)

---

## Cross-References

* [Ruff Dossier](../ruff/README.md)
* [uv Dossier](../uv/README.md)
* [Oxc Dossier](../oxc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
