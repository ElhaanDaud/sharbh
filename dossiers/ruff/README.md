# Ruff

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [astral-sh/ruff](https://github.com/astral-sh/ruff) *(transferred from `charliermarsh/ruff`; `docs.astral.sh/ruff`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** Python linter and code formatter (`Cargo.toml`, `crates/`, `pyproject.toml`, `fuzz/`, `playground/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ruff** (`astral-sh/ruff`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `astral-sh/ruff` | SPDX `MIT` | release `0.17.8` | stars `52,112` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ruff` linter and formatter binary (`pip`, `uv`, standalone release, `crates/`). |
| **TUI** | None | Fast diagnostic terminal output; no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI / LSP tool. |
| **IDE** | Full | First-party editor integrations (`ruff-vscode` and LSP server via `docs.astral.sh/ruff/editors`). |
| **Web** | Partial | Interactive browser playground at `play.ruff.rs` (`playground/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Consolidated rule parity:** Reimplements `900+` built-in rules covering `Flake8` (plus plugins like `flake8-bugbear`), `Black`, `isort`, `pydocstyle`, `pyupgrade`, and `autoflake` in one Rust binary.
* **Python `3.15` readiness:** Tracks cutting-edge Python syntax compatibility alongside hierarchical cascading `pyproject.toml` monorepo configs.
* **Fuzz-tested parser and cache:** Repository ships a dedicated `fuzz/` suite, incremental disk caching, `BREAKING_CHANGES.md`, `hawk.toml`, `_typos.toml`, `.agents`, `.claude`, `AGENTS.md`, and `CLAUDE.md`.
* **License notice:** Root `LICENSE` is `MIT` carrying copyrights for Charles Marsh (`2022`), Astral Software Inc. (`2025–2026`), and OpenAI (`2026`).

---

## Core Concepts and Technical Mechanisms

* **Custom Python parser:** The `ruff_python_parser` crate converts Python source files into a typed AST without spawning a Python interpreter.
* **Unified lint engine:** The `ruff_linter` crate implements `900+` built-in rules across `Flake8`, `isort`, `pydocstyle`, `pyupgrade`, `autoflake`, and `flake8-bugbear`.
* **Black-compatible formatter:** The `ruff_formatter` and `ruff_python_formatter` crates render an intermediate representation via `ruff format` with `Black` parity.
* **Primary CLI commands:** The `ruff` binary exposes `ruff check` for static diagnostics and `ruff format` for deterministic code layout.
* **Native LSP server:** The `ruff_server` crate runs through `ruff server` to stream inline diagnostics and code actions to `ruff-vscode` and editors.
* **Incremental disk cache:** Local runs store file hashes in `.ruff_cache` so `ruff check` skips unchanged files across rapid edit loops.
* **Safe versus unsafe fixes:** The `--fix` flag writes safe AST edits automatically, while `--unsafe-fixes` requires explicit user approval.
* **Monorepo config hierarchy:** Hierarchical discovery merges nested `pyproject.toml`, `ruff.toml`, and `.ruff.toml` files across multi-package workspaces.
* **Python version target:** The `target-version` setting aligns syntax rules and parser grammar up to Python `3.15`.
* **Fuzz-tested parser:** Automated parser tests inside `fuzz/` and browser checks on `play.ruff.rs` verify resilience on malformed inputs.
* **Machine-readable diagnostic output:** Output flags such as `--output-format` emit structured diagnostics for CI checks, `BREAKING_CHANGES.md` audits, and editor clients.
* **Sharbh Interop boundary:** Sharbh invokes `ruff` optionally inside `srx-sandbox` as an `Interop` Python check gate and logs receipts in `srx-audit.db`.

```mermaid
flowchart LR
    Py["Target Python Repo (pyproject.toml)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Ruff["ruff 0.17.8 (Rust CLI / LSP)"]
    Ruff --> Cache["Incremental Rule Cache (900+ Rules)"]
    Cache --> Fix["Diagnostics + Safe Auto-Fixes"]
```

---

## Release Notes and Feature Evolution

* **`0.17.8` (`2026-12-17`, pushed `2026-12-21`, `52,112` stars, `2,824` forks, `MIT`):** High-velocity Astral release train supporting `900+` lint rules, Python `3.15` syntax, drop-in `Black`/`Flake8`/`isort` parity, `fuzz/` hardening, and `play.ruff.rs`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `crates/`, `docs/`, `fuzz/`, `playground/`, `assets/`, `changelogs/`, `Cargo.toml`, `Cargo.lock`, `dist-workspace.toml`, `clippy.toml`, `hawk.toml`, `mkdocs.yml`, `BREAKING_CHANGES.md`, `AGENTS.md`, and `CLAUDE.md`.
* **Project config:** Discovers cascading `pyproject.toml` / `ruff.toml` settings across monorepos.

---

## Developer Workflow Analysis

1. **Install binary:** Operator installs `ruff` via `uv`, `pip`, OS package manager, or standalone release archive.
2. **Configure rules:** Repo defines target rules and formatter settings in `pyproject.toml` or `ruff.toml`.
3. **Run check/format:** Developer or Sharbh agent runs `ruff` check and format inside `srx-sandbox` with incremental caching.
4. **Apply auto-fixes:** Safe automated fixes clean diffs before human review and commit hooks.

---

## Empirical Metrics and Benchmarks

* **Upstream claim:** `10–100x` faster than `Flake8` and `Black` (illustrated in README CPython benchmark graphic); `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `52,112` stars, `2,824` forks, and `2,347` open issues on `astral-sh/ruff` (`MIT`), release `0.17.8`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted repo config posture:** While `ruff` itself executes no arbitrary Python code from target files, unsafe auto-fix rules (`--unsafe-fixes`) can alter program semantics silently if enabled blindly by agents.
* **LSP surface:** Running `ruff` as an editor LSP server on untrusted repos should stay bounded by workspace path scoping inside `srx-sandbox`.
* **CVEs and advisories:** Monitor RustSec and `ruff` release advisories; fuzzing coverage (`fuzz/`) strengthens parser resilience against malformed Python syntax.
* **User pain points:** `2,347` open issues; pre-`1.0` (`0.17.8`) occasional rule-behavior adjustments documented in `BREAKING_CHANGES.md`; Python-only scope (does not replace Rust/JS linters or full type checkers).

---

## SWOT Analysis

* **Strengths:** Dominant Python linter/formatter (`52,112` stars, `MIT`, `0.17.8`), pure-Rust speed (`10–100x`), `900+` unified rules, fuzzing (`fuzz/`), and first-party LSP/VS Code integration.
* **Weaknesses:** Pre-`1.0` minor churn (`BREAKING_CHANGES.md`), `2,347` open issues, and Python-only scope.
* **Opportunities:** Fast, deterministic `Interop` verification gate inside `srx-sandbox` catching agent-introduced Python bugs and style drift instantly.
* **Threats:** None immediate inside Python linting; complements type checkers (`ty`, `pyright`) rather than replacing formal verification.

---

## Competitive Positioning and TCO

| Dimension | Ruff (`0.17.8`) | Sharbh `srx-verify` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Pure-Rust CLI / LSP (`ruff`) | Pure-Rust verification host |
| Language scope | Python (`900+` rules + formatter) | Rust/Shulni native + polyglot `Interop` |
| Auto-fix safety | Safe default vs explicit `--unsafe-fixes` | Fail-closed safe fixes + diff preview |
| Caching | Built-in incremental disk cache | Per-worktree verified receipts |
| Execution model | External binary invoked by repo | Optional `Interop` gate inside `srx-sandbox` |

* **Operational TCO:** Reusing `ruff` optionally on target Python repos removes maintenance of `Flake8`/`Black`/`isort` plugin stacks while keeping Sharbh's core binary small and focused.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Python engineer:** Wants sub-second linting, import sorting, and formatting replacing five slow Python tools with one `pyproject.toml`.
* **Monorepo maintainer:** Wants cascading configuration and incremental caching across large poly-package Python codebases.
* **Sharbh coding agent:** Wants a fast, deterministic `Interop` gate inside `srx-sandbox` verifying Python edits before proposing diffs.
* **Switching costs:** Low; `ruff` reads standard `pyproject.toml` configs and swaps cleanly with zero lock-in to Sharbh internals.

---

## STRIDE Threat Model

| Category | Risk in Ruff (`0.17.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Repo `ruff.toml` disables critical security rules | Surface config overrides in review summary |
| **Tampering** | `--unsafe-fixes` alters runtime semantics silently | Forbid `--unsafe-fixes` without explicit approval |
| **Repudiation** | Skipped lint step hides regression origin | Record `ruff` version + exit code in `srx-audit.db` |
| **Information Disclosure** | LSP/cache reads outside repo root | Scope paths strictly to CoW worktree in `srx-sandbox` |
| **Denial of Service** | Pathological Python file stalls parser | Run with strict timeout/memory caps (`fuzz/` backed) |
| **Elevation of Privilege** | Untrusted binary substituted on `PATH` | Pin verified tool path or run inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent invokes `--unsafe-fixes` automatically | Silent logic regression | High | Flag allowlist | Permit safe auto-fixes only unless user approves |
| Pre-`1.0` rule change breaks CI | Unexpected lint failures | Low | Version pin | Respect target repo's pinned `ruff` version |
| Crafted syntax triggers parser panic | Gate crash | Low | Exit code + timeout | Fail closed and report raw parser error |
| Missing `ruff` binary locally | `Interop` gate skipped | Low | PATH probe | Warn clearly without breaking non-Python repos |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python engineers, monorepo maintainers, and coding-agent teams replacing `Flake8`, `Black`, `isort`, `pydocstyle`, and `pyupgrade` with one tool. |
| **Positioning & Messaging** | Markets `10–100x` faster pure-Rust Python linting and formatting with `900+` unified rules, incremental caching, and Python `3.15` readiness. |
| **Distribution & Acquisition Channels** | Distributed via `astral-sh/ruff` (`52,112` stars, `2,824` forks, `0.17.8`), `uv`, `pip`, standalone binaries, `ruff-vscode`, LSP, and `play.ruff.rs`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source binary and LSP (`$0`, Astral Software Inc. / OpenAI copyrights noted in `LICENSE`). Commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Dominant bottom-up PLG adoption via drop-in `pyproject.toml` replacement, instant CI speedups, and first-party VS Code / LSP integrations. |
| **Ecosystem, Partnerships & Moats** | Tight synergy with Astral's `uv` ecosystem, `fuzz/`-tested parser resilience, and widespread `pyproject.toml` config gravity across Python repos. |
| **Retention, Expansion & Risks** | Pre-`1.0` (`0.17.8`) rule changes (`BREAKING_CHANGES.md`), `2,347` open issues, and silent `--unsafe-fixes` risks during agent loops require pinning. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke a repo's pinned `ruff` binary optionally as Sharbh's fastest `Interop` Python check and format gate inside `srx-sandbox`.
* **Zero-lock-in land-and-expand path:** Let Python teams keep cascading `pyproject.toml` configs while running `ruff` inside Sharbh's isolated CoW worktrees with receipt logging in `srx-audit.db` under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Block `--unsafe-fixes` during autonomous agent runs without explicit human approval, and keep Python linter crates outside Sharbh's minimal core binary.

---

## How Sharbh Surpasses or Uses This

### What Makes Ruff Effective Today

* Replaced a fragmented Python tool stack (`52,112` stars, `MIT`, `0.17.8`) with one fuzz-tested pure-Rust binary covering `900+` lint rules, formatting, incremental caching, monorepo config cascading, and LSP support.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` Python gate:** Calls `ruff` inside `srx-sandbox` on target Python repos for sub-second check/format verification without embedding Python or Ruff crates inside Sharbh's core.
* **Safe-fix guardrails:** Blocks `--unsafe-fixes` unless explicitly approved by the developer and logs exact rule versions in `srx-audit.db`.
* **Broader ADE verification:** Complements Ruff with Rust/Shulni static analysis, formal checks, and policy-gated diff review.

### Structural Weaknesses Sharbh Refuses to Inherit

* Silently applying `--unsafe-fixes` rewrites during autonomous agent loops.
* Trusting unpinned `PATH` binaries without workspace scoping.
* Bundling language-specific linter crates into the minimal core ADE binary.

---

## Primary Sources

* [astral-sh/ruff Repository (MIT)](https://github.com/astral-sh/ruff)
* [Ruff Official Documentation](https://docs.astral.sh/ruff/)
* [Ruff GitHub Releases](https://github.com/astral-sh/ruff/releases)
* [Ruff Root LICENSE](https://github.com/astral-sh/ruff/blob/main/LICENSE)
* [Ruff Playground](https://play.ruff.rs/)

---

## Cross-References

* [uv Dossier](../uv/README.md)
* [Oxc Dossier](../oxc/README.md)
* [Biome Dossier](../biome/README.md)
* [CodeQL Dossier](../codeql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
