# just

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [casey/just](https://github.com/casey/just) *(`just.systems`)*
* **Access & License:** Open-source, **CC0-1.0** (public domain dedication)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.89.0`) command runner (`Cargo.toml`, `src/`, `crates/`, `GRAMMAR.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **just** (`casey/just`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `casey/just` | SPDX `CC0-1.0` | release `1.60.0` | stars `37,181` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `just` Rust binary (`clap 4`, `clap_complete`, `clap_mangen`, `justfile` runner). |
| **TUI** | Partial | Interactive chooser / command selection UX when invoked with recipe listing workflows. |
| **Desktop GUI** | None | Headless CLI command runner. |
| **IDE** | Partial | Editor syntax and LSP integrations exist in the community; no first-party GUI IDE. |
| **Web** | Partial | Documentation book at `just.systems/man/en/` (`book/`, `www/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Formal grammar spec:** `GRAMMAR.md` documents the `LL(k)` recursive-descent parser and context-sensitive tokenizer (`BACKTICK`, `INDENTED_BACKTICK`, `INDENT`, `DEDENT`, `LINE_PREFIX = @-|-@|@|-`).
* **Built-in caching modules:** `src/` includes `cache.rs`, `cache_entry.rs`, `cache_key.rs`, `cache_lock.rs`, `cache_output.rs`, and `cache_status.rs`, backed by `blake3` (`mmap`, `rayon`, `serde`).
* **Recent CLI flags:** `1.59.0` allows `--working-directory` without `--justfile` and `--usage` with module paths; `1.58.0` accepts multiple comma-separated values in `--justfile-name`.
* **Agent skills folder:** Root directory ships a `skills/` folder alongside `crates/action-versions` and `crates/generate-book`.

---

## Core Concepts and Technical Mechanisms

* **Command runner, not a build system:** Executes project-specific recipes from a `justfile` while skipping `make`'s file-timestamp dependency quirks.
* **Custom recursive-descent `dotenv` parser:** Release `1.60.0` replaces the external `dotenvy` crate with an internal recursive-descent parser (`src/dotenv.rs`, `src/dotenv/`).
* **Unicode path enforcement:** Release `1.59.0` requires Unicode paths (`#3708`), using `camino` (`UTF-8` paths) for cross-platform consistency.
* **Context-sensitive `justfile` grammar:** Tokenizes indented strings, raw strings, backtick expressions, and `@-` / `-@` line prefixes while ignoring comments inside `()`, `[]`, `{}`, and `{{}}` delimiters (`GRAMMAR.md`).
* **Content-addressed recipe helpers:** Ships `blake3` and `digest-io` dependencies in `Cargo.toml` alongside `cache_key.rs` and `cache_lock.rs` for locked cache access.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `cargo xtask` (`crates/srx-xtask`) for its own build and automation, and invokes `just` optionally inside `srx-sandbox` when target repos define workflows in a `justfile`.

```mermaid
flowchart LR
    Repo["Target Repo (justfile)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Just["just 1.60.0 (Rust CLI)"]
    Just --> Parse["LL(k) Parser + Dotenv"]
    Parse --> Run["Recipe Execution + blake3 Cache"]
```

---

## Release Notes and Feature Evolution

* **`1.60.0` (`2026-12-20`, pushed `2026-12-22`, `37,181` stars, `910` forks, `CC0-1.0`):** Replaces `dotenvy` with a recursive-descent parser (`#3807`) and preserves trailing comments on attributes (`#3776`) and recipes (`#3775`).
* **`1.59.0` (`2026-10-15`):** Requires Unicode paths (`#3708`), allows `--working-directory` without `--justfile` (`#3720`), and supports `--usage` with module paths.
* **`1.58.0` (`2026-08-03`):** Surrounds interpolation expressions with spaces when formatting (`#3685`) and accepts multiple comma-separated values in `--justfile-name` (`#3676`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Crate manifest (`Cargo.toml`):** Rust Edition `2024`, MSRV `1.89.0`, `CC0-1.0`, workspace members `[".", "crates/*"]`, core deps include `blake3`, `camino`, `chrono`, `clap`, `clap_complete`, `clap_mangen`, `digest-io`, `dirs`, `heck`, `hex`, and `is_executable`.
* **Key source modules (`src/`):** `analyzer.rs`, `ast.rs`, `attribute.rs`, `cache.rs`, `compiler.rs`, `completer.rs`, `config.rs`, `dotenv.rs`, `dry_run.rs`, `dump_format.rs`, and `evaluator.rs`.
* **Project config discovery:** Discovers `justfile` files by name (supporting comma-separated `--justfile-name` values) and `--working-directory`.

---

## Developer Workflow Analysis

1. **Author recipes:** Engineer writes project tasks, module imports, and recipe attributes in a `justfile`.
2. **Discover tasks:** Operator or agent inspects available commands using `--usage` or `dump_format.rs` output.
3. **Run recipes safely:** Sharbh executes `just` recipes inside `srx-sandbox` (using `dry_run.rs` / preview flags when untrusted).
4. **Format cleanly:** Formatter preserves trailing comments on attributes and recipes (`1.60.0`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `37,181` stars, `910` forks, and `168` open issues on `casey/just` (`CC0-1.0`), release `1.60.0`; `Unmeasured` runtime latency inside Sharbh's harness.
* **Maintenance cadence:** Active multi-year release train (`2016`–`2026`) shipping clean Rust `2024` Edition releases every 1–2 months.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary shell execution by design:** A `justfile` invokes shell commands and backtick evaluations during parsing/execution, so untrusted repos must always run inside `srx-sandbox`.
* **Dotenv injection risk:** Loading `.env` files automatically (now parsed by internal recursive-descent `dotenv.rs` in `1.60.0`) can expose or override environment variables unless scrubbed.
* **Unicode path breaking change:** Release `1.59.0` rejects non-Unicode paths, which can affect legacy POSIX environments.
* **User pain points:** `168` open issues; not a DAG build system (no incremental file graph like `bazel`/`buck2` or Cargo); relies on the host shell for recipe bodies.

---

## SWOT Analysis

* **Strengths:** Public-domain `CC0-1.0` license, mature pure-Rust codebase (`37,181` stars, `1.60.0`, Edition `2024`), formal `GRAMMAR.md`, internal `dotenv` parser, and `blake3` cache primitives.
* **Weaknesses:** Executes arbitrary shell snippets rather than typed Rust tasks; non-UTF-8 paths rejected since `1.59.0`; no built-in sandboxing.
* **Opportunities:** Gives Sharbh a clean `Interop` recipe runner for external repos that already maintain a `justfile`.
* **Threats:** Modern repos increasingly adopt typed task runners (`cargo xtask`, `mise`, `dagger`) for reproducible CI execution.

---

## Competitive Positioning and TCO

| Dimension | just (`1.60.0`) | Sharbh `cargo xtask` (`srx-xtask`) |
| --- | --- | --- |
| Primary license | `CC0-1.0` | Clean-room `MIT` core |
| Language | Rust (`2024` Edition, MSRV `1.89.0`) | Pure Rust (`2024` Edition, MSRV `1.92.0+`) |
| Task definition | `justfile` DSL + shell lines | Typed Rust modules in `crates/srx-xtask` |
| Sandboxing | None (runs host shell) | Enforced by `srx-sandbox` |
| Dotenv handling | Internal recursive-descent parser | Explicit scrubbed env policy |
| Execution role | Optional external repo `Interop` | First-party Sharbh automation |

* **Operational TCO:** Reusing `just` optionally on external repos avoids translating existing `justfile` recipes into Sharbh configs while keeping Sharbh's own automation 100% typed Rust.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Repository engineer:** Wants a readable cross-platform command runner replacing fragile `Makefile` tab rules and `.PHONY` boilerplate.
* **CI operator:** Wants `--working-directory`, `--justfile-name`, and `--usage` flags to discover and run recipes consistently across runners.
* **Review team:** Wants `justfile` formatting that preserves trailing comments and deterministic `dry_run.rs` previews before executing unfamiliar recipes.
* **Switching costs:** Low; `justfile` recipes are plain shell commands that convert easily to `cargo xtask` or CI workflow steps.

---

## STRIDE Threat Model

| Category | Risk in just (`1.60.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Repo `.env` overrides `PATH` or auth env vars | Scrub env before running untrusted `justfile` |
| **Tampering** | Backtick expression mutates files during evaluation | Inspect recipes before approval inside `srx-sandbox` |
| **Repudiation** | Shell commands run without structured receipts | Log recipe name, args, and exit code in `srx-audit.db` |
| **Information Disclosure** | Recipe prints secret loaded by `dotenv.rs` | Redact secrets and restrict env allowlist |
| **Denial of Service** | Recursive recipe or runaway shell command hangs CI | Enforce timeout and process-group kill guards |
| **Elevation of Privilege** | Recipe invokes host `sudo` or writes outside repo | Block privilege escalation inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted `justfile` runs backtick eval | Arbitrary code execution | High | Static recipe scan | Always isolate inside `srx-sandbox` |
| Non-UTF-8 path passed (`1.59.0+`) | Command exits with error | Low | Exit code | Surface UTF-8 path diagnostic clearly |
| `.env` silently injects unexpected vars | Wrong target or leak | Medium | Env diff check | Disable auto-dotenv on untrusted repos |
| Host shell differs across OS runners | Recipe syntax fails | Low | CI exit code | Pin explicit shell directive in recipes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Repository engineers, CI operators, and polyglot teams replacing brittle `Makefile` tab rules with readable cross-platform recipes. |
| **Positioning & Messaging** | Markets a public-domain (`CC0-1.0`) pure-Rust command runner (`Edition 2024`, `1.60.0`) with an `LL(k)` grammar and zero Make timestamp quirks. |
| **Distribution & Acquisition Channels** | Distributed via `casey/just` (`37,181` stars, `910` forks, `1.60.0`), OS package managers, Cargo, and `just.systems/man/en/`. |
| **Pricing, Packaging & Monetization** | Free public-domain `CC0-1.0` binary (`$0`). Commercial tiers, paid support, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Bottom-up viral PLG adoption across developer repos via single-file `justfile` readability, shell completions, and `--usage` discovery. |
| **Ecosystem, Partnerships & Moats** | Wide community editor syntax plugins, `blake3` caching primitives, and `skills/` support; low lock-in keeps recipes plain shell lines. |
| **Retention, Expansion & Risks** | Arbitrary shell/backtick execution, auto-loaded `.env` exposure, and competition from typed runners (`cargo xtask`, `mise`, `dagger`) shape churn risk. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke existing target-repo `justfile` recipes optionally as `Interop` commands confined inside `srx-sandbox` without forcing repo rewrites.
* **Zero-lock-in land-and-expand path:** Let teams keep `just` for external repos while Sharbh runs its own build, sync, and packaging gates in typed pure-Rust `crates/srx-xtask` under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Scrub `.env` and `PATH` overrides before running untrusted `justfile` recipes, and log recipe exit codes inside `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes just Effective Today

* Offers a `CC0-1.0` pure-Rust command runner (`37,181` stars, `1.60.0`, Edition `2024`) with a documented `LL(k)` grammar, `blake3` cache primitives, custom `dotenv` parsing, and clean formatting that replaces brittle `Makefile` tasks.

### How Sharbh Outperforms or Uses It

* **Optional `justfile` `Interop`:** Executes existing target-repo recipes inside `srx-sandbox` without rewriting user workflows.
* **Typed pure-Rust automation:** Sharbh runs its own build, sync, verification, and packaging via `crates/srx-xtask` instead of shell-backed recipes.
* **Fail-closed env hygiene:** Scrubs `.env` and `PATH` overrides before running untrusted `justfile` commands.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing shell snippets embedded in backticks with host privileges.
* Automatically loading untrusted repository `.env` files into agent environments.
* Relying on untyped shell strings for first-party build and verification gates.

---

## Primary Sources

* [casey/just Repository (CC0-1.0)](https://github.com/casey/just)
* [just Manual Book](https://just.systems/man/en/)
* [just `GRAMMAR.md`](https://github.com/casey/just/blob/master/GRAMMAR.md)
* [just `1.60.0` Release Notes](https://github.com/casey/just/releases/tag/1.60.0)

---

## Cross-References

* [mise Dossier](../mise/README.md)
* [uv Dossier](../uv/README.md)
* [Dagger Dossier](../dagger/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
