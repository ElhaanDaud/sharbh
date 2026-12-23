# fd

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [sharkdp/fd](https://github.com/sharkdp/fd)
* **Access & License:** Open-source, **Dual `MIT OR Apache-2.0`** (`Cargo.toml`, `LICENSE-MIT`, `LICENSE-APACHE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.90.0`) parallel filesystem finder CLI (`fd-find` crate, `[[bin]] name = "fd"`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **fd** (`sharkdp/fd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sharkdp/fd` | SPDX `Apache-2.0` | release `v10.5.2` | stars `45,542` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fd` binary (`fd-find` `10.5.2`) targeting Linux, macOS, and Windows with parallel search and exec modes. |
| **TUI** | None | Streaming terminal output; frequently piped into `fzf` or editor pickers. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Called by editor extensions and terminal agents for file discovery pipelines. |
| **Web** | None | Local filesystem utility. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Exact and override flags (`v10.5.0`–`v10.5.1`):** Adds `--exact` for literal filename matching and `--ignore-parent` to override `--no-ignore-parent`; `--ignore` and `--no-hidden` after `-u` override only their own half.
* **Raw byte pipe preservation (`v10.5.2`):** Emits raw bytes rather than `U+FFFD` replacement when `--format` writes to a pipe, preserving non-UTF-8 paths.
* **Terminal escape sanitization (`v10.5.0`):** Sanitizes control and bidirectional override characters in filenames when printing to a TTY.
* **Parallel command execution:** Exposes `--exec` and `--exec-batch` backed by `argmax` (`0.4.0`) to respect OS argv limits.

---

## Core Concepts and Technical Mechanisms

* **Parallel `.gitignore`-aware walker:** Uses `ignore` (`0.4.28`), `globset` (`0.4.19`), and `crossbeam-channel` (`0.5.15`) to traverse directory trees concurrently while honoring `.gitignore`, `.ignore`, and `.fdignore`.
* **Dual literal and regex matching:** Combines `regex` (`1.12.2`), `regex-syntax` (`0.8`), `aho-corasick` (`1.1`), and `memchr` (`2.8.0`) for smart-case regex, `--glob`, and `--exact` path matching.
* **Cross-platform path normalization:** Uses `normpath` (`1.5.1`) and `etcetera` (`0.11`) for XDG paths; `v10.5.1` fixes Windows verbatim `\\?\UNC\server\share` and `\\?\Volume{...}` paths under `--absolute-path`.
* **Bounded batch execution:** Uses `argmax` (`0.4.0`) and `faccess` (`0.2.4`) to batch subprocess arguments for `--exec-batch` and inspect executable permissions without shell spawning.
* **Timestamp and color output:** Uses `jiff` (`1.0`) for date filtering and `nu-ansi-term` (`0.50`) for terminal highlighting; optional `clap_complete` (`4.6.5`) generates shell completions.
* **Why Sharbh supersedes the CLI:** Sharbh embeds `ignore` and `globset` (`Unlicense OR MIT` foundation crates from `ripgrep`) directly inside `srx-search` with worktree isolation, zero subprocess overhead, and structured match receipts rather than shelling out to `fd`.

```mermaid
flowchart LR
    Agent["Sharbh File Discovery"] --> Trait["srx-search Trait (MIT)"]
    Trait --> Ig["ignore + globset (In-Process)"]
    Ig --> Guard["Worktree Root + Symlink Guard"]
    Guard --> Stream["Bounded Path Stream + Bidi Safe"]
```

---

## Release Notes and Feature Evolution

* **`v10.5.2` (`2026-11-07`, pushed `2026-12-21`, `45,542` stars, `MIT OR Apache-2.0`):** Fixes invalid zsh completion syntax and writes raw non-UTF-8 bytes for piped `--format` output.
* **`v10.5.1` (`2026-11-04`):** Preserves Windows verbatim `\\?\` paths with `--absolute-path` and refines `--ignore`/`--no-hidden` precedence after `-u`.
* **`v10.5.0` (`2026-08-26`):** Adds `--ignore-parent` and `--exact`; sanitizes control and bidirectional override characters in filenames printed to terminals.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "fd-find"`, `version = "10.5.2"`, `license = "MIT OR Apache-2.0"`, `edition = "2024"`, `rust-version = "1.90.0"`, `[[bin]] name = "fd"`.
* **Ignore files:** Reads `.gitignore`, `.ignore`, `.fdignore`, and global ignore files located via `etcetera` (`0.11`).
* **Common flags:** `--hidden`, `--no-ignore`, `--glob`, `--exact`, `--extension`, `--full-path`, `--exclude`, `--list-details`, `--exec`, `--exec-batch`, `--format`.

---

## Developer Workflow Analysis

1. **In-process discovery:** Sharbh replaces subprocess calls to `fd` with direct `ignore`/`globset` library traversal behind `srx-search`.
2. **Default safety:** Keep symlink traversal, hidden files, and arbitrary `--exec` subprocess hooks gated behind explicit policy checks.
3. **Encoding hygiene:** Preserve raw `OsStr` paths for machine consumers while sanitizing control and bidi characters for UI display.
4. **Windows path parity:** Normalize verbatim `\\?\` paths consistently before matching glob rules or emitting tool citations.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `45,542` stars and `1,337` forks on `sharkdp/fd` (`MIT OR Apache-2.0`), release `v10.5.2`.
* **Traversal benchmarks:** Repo excludes `/benchmarks/*` from crate tarballs; `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Terminal injection class (`v10.5.0`):** Malicious filenames carrying ANSI escapes or bidirectional overrides could spoof terminal output before `v10.5.0` sanitization landed.
* **Arbitrary command execution (`--exec` / `--exec-batch`):** Passing untrusted filenames into `--exec` pipelines risks argument injection unless commands terminate options with `--`.
* **Symlink escape risk:** Enabling symlink traversal on untrusted repos exposes files outside the workspace root.
* **User pain points:** Separate binary install and flag drift versus POSIX `find`; piping filenames across shell boundaries introduces escaping and UTF-8 loss bugs.

---

## SWOT Analysis

* **Strengths:** Fast Rust CLI (`45,542` stars), dual `MIT OR Apache-2.0` license, Edition `2024`, strong defaults (`.gitignore`-aware, smart-case), and active security hardening (`v10.5.0` bidi fix).
* **Weaknesses:** Standalone CLI boundary requires subprocess spawning for agents; `--exec` expands attack surface; duplicates traversal logic already available in `ignore`/`globset`.
* **Opportunities:** Sharbh matches `fd`'s developer ergonomics inside `srx-search` while adding structured metadata, caching, and CoW worktree guards.
* **Threats:** Built-in file pickers inside modern ADEs and agents reduce the need for standalone `fd` installations.

---

## Competitive Positioning and TCO

| Dimension | fd (`v10.5.2`) | Sharbh `srx-search` (`MIT`) |
| --- | --- | --- |
| Primary license | `MIT OR Apache-2.0` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.90.0` | `2024` / `1.92.0+` |
| Invocation model | External CLI subprocess | In-process library trait |
| Non-UTF-8 handling | Raw bytes on pipe (`v10.5.2`) | Typed `PathBuf` / byte-safe spans |
| Bidi / escape safety | TTY-only sanitization (`v10.5.0`) | Sanitized across TUI, GUI, and Web |
| Arbitrary `--exec` | Built-in CLI feature | Policy-gated sandboxed tool |

* **Operational TCO:** Eliminates shipping, updating, and shell-quoting an extra file-finder binary across macOS, Linux, and Windows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants fast `.gitignore`-aware file lookup with smart-case, extension filters, and readable results.
* **Agent operator:** Wants deterministic file lists bounded by workspace root and result count without shell escaping failures.
* **Security team:** Wants bidi-safe filename rendering, no out-of-tree symlink traversal, and blocked unreviewed `--exec` calls.
* **Switching costs:** Low; `fd` is stateless, and Sharbh exposes equivalent filters natively inside `srx-search` and command palettes.

---

## STRIDE Threat Model

| Category | Risk in fd (`v10.5.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Bidi/control chars disguise filenames | Sanitize control and bidi chars on all surfaces |
| **Tampering** | Untrusted `fd` binary on `PATH` | Run `ignore`/`globset` in-process inside `srx` |
| **Repudiation** | Silent truncation or skipped ignored files | Report skipped counts in structured receipts |
| **Information Disclosure** | Symlink flag traverses outside repo | Hard-block symlinks exiting CoW worktree |
| **Denial of Service** | Unbounded traversal on giant monorepos | Enforce depth, count, and wall-clock caps |
| **Elevation of Privilege** | `--exec` filename injection | Disable ambient exec hooks; sandbox argv |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Pre-`v10.5.0` filename carries ANSI/bidi bytes | Terminal spoofing | High | Output sanitizer | Strip control/bidi bytes unconditionally |
| Windows `\\?\` path stripped | Broken absolute paths | Medium | Cross-OS unit test | Preserve verbatim prefixes cleanly |
| Non-UTF-8 path passed via pipe | Replaced with `U+FFFD` | Medium | Byte-path test | Carry raw OS byte paths internally |
| Agent invokes `--exec` with leading `-` | Argument injection | High | Policy gate | Reject `--exec` hooks; use sandboxed APIs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Software engineers, DevOps operators, and terminal power users seeking a faster, user-friendly replacement for POSIX `find`. |
| **Positioning & Messaging** | Markets a simple, fast, parallel, `.gitignore`-aware file finder (`fd-find`, `v10.5.2`) under dual `MIT OR Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `sharkdp/fd` (`45,542` stars), crates.io (`fd-find`), Homebrew, Linux distro packages, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free open-source dual `MIT OR Apache-2.0` CLI (`$0`); no commercial enterprise tier. Sponsor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption alongside `ripgrep`, `bat`, and `fzf` in dotfiles, shell configs, and Neovim/editor pickers. |
| **Ecosystem, Partnerships & Moats** | High brand trust, zero-config `.gitignore` defaults, cross-OS release binaries, and deep integration across developer tooling. |
| **Retention, Expansion & Risks** | Zero lock-in; risk of commoditization as ADEs and coding agents embed `ignore`/`globset` traversal directly. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Embed `ignore` and `globset` natively inside `srx-search` so users get `fd`-class speed with zero external binary install.
* **Migration path to pure-Rust MIT Sharbh:** Map familiar flags (`--hidden`, `--no-ignore`, `--glob`, `--extension`) into unified palette and CLI queries.
* **Auditability & governance counter-messaging:** Sanitize bidi/control bytes across every surface, block out-of-tree symlinks, and gate batch exec behind `srx-sandbox` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes fd Effective Today

* Combines dual `MIT OR Apache-2.0` licensing (`45,542` stars, `v10.5.2`), Rust Edition `2024`, `.gitignore`-aware parallel traversal, smart-case regex/exact modes, and responsive bidi/Windows fixes.

### How Sharbh Outperforms or Uses It

* **In-process native discovery:** Calls `ignore` and `globset` directly inside `srx-search` with zero subprocess spawning or shell quoting.
* **Cross-surface safety:** Applies bidi/control sanitization across TUI, GUI, and Web surfaces while preserving raw byte paths internally.
* **Structured agent limits:** Enforces CoW worktree root checks, result caps, and timeout budgets automatically.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spawning external `fd` binaries across shells for routine workspace discovery.
* Exposing raw `--exec` command hooks on untrusted repository filenames.
* Allowing TTY-only sanitization to miss GUI or Web rendering paths.

---

## Primary Sources

* [sharkdp/fd Repository (MIT OR Apache-2.0)](https://github.com/sharkdp/fd)
* [fd `Cargo.toml`](https://github.com/sharkdp/fd/blob/master/Cargo.toml)
* [fd `v10.5.2` Release Notes](https://github.com/sharkdp/fd/releases/tag/v10.5.2)
* [fd `v10.5.0` Release Notes](https://github.com/sharkdp/fd/releases/tag/v10.5.0)

---

## Cross-References

* [ripgrep Dossier](../ripgrep/README.md)
* [bat Dossier](../bat/README.md)
* [fzf Dossier](../fzf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
