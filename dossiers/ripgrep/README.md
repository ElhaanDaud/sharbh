# ripgrep

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [BurntSushi/ripgrep](https://github.com/BurntSushi/ripgrep)
* **Access & License:** Open-source, **Dual `Unlicense OR MIT`** (`Cargo.toml`, `UNLICENSE`, `LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.96`) line-oriented regex search CLI and reusable library workspace (`crates/grep`, `crates/ignore`, `crates/globset`, `crates/searcher`, `crates/matcher`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **ripgrep** (`BurntSushi/ripgrep`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BurntSushi/ripgrep` | SPDX `Unlicense` | release `16.0.0` | stars `71,287` | pushed `2026-11-24` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rg` binary (`crates/core/main.rs`) supporting macOS, Linux, and Windows plus JSON streaming (`serde_json`). |
| **TUI** | None | Streaming terminal/JSON output; embedded by external TUIs and coding agents. |
| **Desktop GUI** | None | Headless CLI and reusable library crates. |
| **IDE** | Full | Standard search engine embedded by major editors, IDEs, and terminal coding agents. |
| **Web** | None | Local filesystem search tool. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Clean 9-crate library workspace:** Exposes `crates/globset`, `crates/grep`, `crates/cli`, `crates/matcher`, `crates/pcre2` (optional feature `pcre2 = ["grep/pcre2"]`), `crates/printer`, `crates/regex`, `crates/searcher`, and `crates/ignore`.
* **Allocator tuning:** Targets `tikv-jemallocator` (`0.7.0`) automatically on `musl` 64-bit builds in `Cargo.toml`.
* **LTO release profile:** Ships `[profile.release-lto]` with `opt-level = 3`, `debug = "none"`, and `strip = "symbols"`.
* **Gitignore correctness fixes:** `15.2.0` (`2026-07-15`) fixed gitignore matching bugs and improved directory tree traversal; `15.1.0` (`2025-10-22`) fixed line buffering with `tail -f`.

---

## Core Concepts and Technical Mechanisms

* **Modular zero-exec Rust search crates:** `grep` (`0.4.2`) and `ignore` (`0.4.35`) let Sharbh embed gitignore-aware regex search in-process without spawning `rg` subprocesses.
* **Automatic `.gitignore` and binary skipping:** `crates/ignore` and `crates/globset` traverse trees while skipping ignored, hidden, and binary files cleanly.
* **Structured byte-safe output:** Uses `bstr` (`1.7.0`), `serde_json` (`1.0.23`), and `termcolor` (`1.4.0`) to emit non-UTF-8-safe machine-readable match streams.
* **Optional PCRE2 lookaround feature:** Keeps default builds pure Rust (`crates/regex`) while gating C `pcre2` behind the explicit `pcre2` Cargo feature.
* **Minimal CLI parser:** Uses `lexopt` (`0.3.0`) instead of heavier argument-parsing frameworks to keep binary startup tiny.
* **Why Sharbh uses it as Foundation:** Sharbh embeds `ignore` and `grep` (`Unlicense OR MIT`, zero copyleft) directly behind first-party search traits rather than shelling out to external search binaries, matching `AGENTS.md` Section 2.

```mermaid
flowchart LR
    Agent["Sharbh Agent Search Tool"] --> Trait["srx-index Search Trait (MIT)"]
    Trait --> Ig["ignore 0.4.35 (globset)"]
    Ig --> Gr["grep 0.4.2 (searcher + regex)"]
    Gr --> JSON["Bounded Match Spans + Line Numbers"]
```

---

## Release Notes and Feature Evolution

* **`16.0.0` (`2026-11-22`, pushed `2026-11-24`, `71,286` stars, `Unlicense OR MIT`):** Advances workspace to Rust `edition = "2024"` and `rust-version = "1.96"` with `grep 0.4.2` and `ignore 0.4.35`.
* **`15.2.0` (`2026-07-15`):** Fixes gitignore matching bugs and improves directory tree traversal speed.
* **`15.1.0` (`2025-10-22`):** Fixes line buffering affecting delayed output and `tail -f` streaming.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `name = "ripgrep"`, `version = "16.0.0"`, `license = "Unlicense OR MIT"`, `edition = "2024"`, `rust-version = "1.96"`, `[[bin]] name = "rg" path = "crates/core/main.rs"`.
* **Core dependencies:** `anyhow`, `bstr`, `grep`, `ignore`, `lexopt`, `log`, `serde_json`, `termcolor`, `textwrap`, and conditional `tikv-jemallocator` (`musl` 64-bit).
* **Note on MSRV alignment:** ripgrep `16.0.0` requires Rust `1.96`; Sharbh (`MSRV 1.92.0+`) pins compatible `grep`/`ignore` versions or advances MSRV per `AGENTS.md` rolling policy.

---

## Developer Workflow Analysis

1. **Reuse library crates:** Embed `ignore` and `grep` behind Sharbh's search trait rather than spawning shell pipelines.
2. **Disable `pcre2` by default:** Keep search 100% pure Rust with linear-time regex guarantees.
3. **Bound traversal and output:** Apply worktree root checks, symlink guards, max match counts, and timeout budgets inside `srx-sandbox`.
4. **Return exact spans:** Surface file path, line number, and match byte offsets for agent citation and editing.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `71,286` stars on `BurntSushi/ripgrep` (`Unlicense OR MIT`), release `16.0.0`.
* **Search benchmarks:** Repo omits `benchsuite/` from crate tarballs; `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **MSRV bump (`1.96`):** Upgrading directly to `ripgrep 16.0.0` workspace crates requires Rust `1.96+`, exceeding Sharbh's `1.92.0+` floor unless pinned.
* **Symlink escape risk:** Enabling symlink-following options on untrusted repos can traverse outside the CoW worktree; keep symlink following disabled by default.
* **C `pcre2` optional feature:** Enabling `pcre2` pulls C library attack surface and backtracking DoS risks; keep default builds pure Rust.
* **User pain points:** Unbounded match dumps can flood LLM context windows unless capped by agent wrappers; literal regex search complements (rather than replaces) AST/SCIP symbol indexes.

---

## SWOT Analysis

* **Strengths:** Gold-standard Rust search tool (`71,286` stars), dual `Unlicense OR MIT`, clean 9-crate architecture (`grep`, `ignore`, `globset`), `bstr` byte safety, and Edition `2024`.
* **Weaknesses:** Rust `1.96` MSRV on `16.0.0` exceeds older toolchains; optional `pcre2` introduces C FFI if enabled; regex-only (no AST/semantic awareness).
* **Opportunities:** Gives Sharbh blazing-fast in-process gitignore traversal and linear-time regex search directly inside `srx-index`.
* **Threats:** None immediate inside text search; complements `tantivy` and `tree-sitter`/`SCIP` rather than competing with them.

---

## Competitive Positioning and TCO

| Dimension | ripgrep (`16.0.0`) | Sharbh `srx-index` (`Foundation` Wrapper) |
| --- | --- | --- |
| Primary license | `Unlicense OR MIT` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.96` | `2024` / `1.92.0+` (pin compatible crate version) |
| Regex engine | Pure Rust default (`pcre2` opt-in) | Pure Rust only (no backtracking DoS) |
| Invocation | CLI (`rg`) or `grep`/`ignore` crates | In-process library behind trait |
| Symlink posture | Opt-in flag | Denied outside worktree root |
| Output control | Raw / JSON stream | Token-budgeted match slices |

* **Operational TCO:** Embedding `ignore` and `grep` eliminates subprocess spawning overhead and shell-quoting bugs across macOS, Linux, and Windows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Coding agent engineer:** Wants fast, deterministic `.gitignore`-aware regex search returning exact line/byte spans without overflowing context budgets.
* **ADE operator:** Wants zero external binary dependencies and consistent Windows/macOS/Linux traversal behavior (`ignore`).
* **Security team:** Wants linear-time pure-Rust regex evaluation (no `pcre2` backtracking) and disabled symlink following by default.
* **Switching costs:** Minimal; `grep` and `ignore` are standalone `Unlicense OR MIT` crates wrapped behind Sharbh traits.

---

## STRIDE Threat Model

| Category | Risk in ripgrep (`16.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Crafted `.gitignore` hides security files | Offer explicit `include_ignored` audit mode |
| **Tampering** | Malicious `rg` wrapper on untrusted `PATH` | Embed `grep`/`ignore` crates in-process |
| **Repudiation** | Truncated search omits matching lines silently | Flag truncation count in tool result metadata |
| **Information Disclosure** | Following symlinks reads `/etc` or `~/.ssh` | Disable symlink traversal outside CoW worktree |
| **Denial of Service** | `pcre2` backtracking or giant match dump | Keep `pcre2` off; cap match count and bytes |
| **Elevation of Privilege** | Unsafe preprocessor flags (`--pre`) | Never expose arbitrary command preprocessor flags |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `16.0.0` crate demands Rust `1.96` | Build failure on `1.92` | Medium | CI MSRV matrix | Pin compatible `grep`/`ignore` versions or bump MSRV |
| Agent enables symlink following | Out-of-tree file read | High | Option policy | Hard-block symlinks exiting worktree root |
| Match output overflows LLM context | Degraded agent quality | Low | Byte-budget check | Cap results and emit truncation summary |
| Crafted `.gitignore` excludes critical file | Missed audit hit | Medium | Security scan mode | Run secret/license audits ignoring `.gitignore` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Software engineers, terminal users, IDE makers, and coding-agent builders needing fast, `.gitignore`-aware recursive regex search across macOS, Linux, and Windows. |
| **Positioning & Messaging** | Markets the fastest general-purpose recursive search CLI (`rg`, `16.0.0`) and modular Rust crates (`grep`, `ignore`, `globset`) under `Unlicense OR MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `BurntSushi/ripgrep` (`71,286` stars, `16.0.0`), crates.io (`grep`, `ignore`, `globset`), Homebrew, OS packages, and bundled editor releases. |
| **Pricing, Packaging & Monetization** | Free public-domain/permissive `Unlicense OR MIT` tool and crates (`$0`), supported via optional GitHub Sponsors (`sponsors/BurntSushi`). |
| **Sales Motion & Adoption Loop** | Dominant bottom-up PLG adoption: developers install `rg` once and embed `grep`/`ignore` across IDEs and AI coding agents everywhere. |
| **Ecosystem, Partnerships & Moats** | Unmatched reliability, cross-OS parity, byte-safe `bstr` handling, and de facto standard status inside editors and CLI agent tools. |
| **Retention, Expansion & Risks** | Zero licensing friction; main maintenance consideration is tracking Rust MSRV bumps (`1.96` on `16.0.0`) and keeping optional `pcre2` isolated. |

### Sharbh Counter-GTM Playbook

* **Foundation reuse positioning:** Embed `grep` and `ignore` directly as `Foundation` crates (`Unlicense OR MIT`) inside Sharbh rather than rewriting traversal or regex search.
* **Zero-lock-in land-and-expand path:** Deliver in-process `.gitignore`-aware search with strict token-budget caps, exact spans, and zero subprocess shell-escaping risk.
* **Boundary messaging:** Keep `pcre2` disabled by default, disallow arbitrary `--pre` preprocessors, and block symlink traversal outside the CoW worktree (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes ripgrep Effective Today

* Sets the universal standard for fast recursive regex search (`71,286` stars, `Unlicense OR MIT`, `16.0.0`) with a clean 9-crate Rust workspace (`grep`, `ignore`, `globset`, `searcher`, `matcher`) and Edition `2024` polish.

### How Sharbh Outperforms or Uses It

* **In-process `Foundation` crates:** Calls `ignore` and `grep` behind first-party Sharbh traits with zero subprocess spawning or `PATH` spoofing.
* **Agent-safe guardrails:** Adds strict match-byte budgets, truncation reporting, and worktree-scoped symlink guards.
* **Pure-Rust regex only:** Leaves optional `pcre2` and CLI `--pre` hooks disabled by default.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spawning external `rg` binaries with unescaped shell strings.
* Following symlinks outside isolated workspace roots.
* Returning unbounded search dumps that blow up LLM context windows.

---

## Primary Sources

* [BurntSushi/ripgrep Repository (Unlicense OR MIT)](https://github.com/BurntSushi/ripgrep)
* [ripgrep `Cargo.toml`](https://github.com/BurntSushi/ripgrep/blob/master/Cargo.toml)
* [ripgrep `16.0.0` Release](https://github.com/BurntSushi/ripgrep/releases/tag/16.0.0)

---

## Cross-References

* [Tantivy Dossier](../tantivy/README.md)
* [Nushell Dossier](../nushell/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
