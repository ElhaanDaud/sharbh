# Hyperfine

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [sharkdp/hyperfine](https://github.com/sharkdp/hyperfine)
* **Access & License:** Open-source, **Dual `MIT OR Apache-2.0`** (`Cargo.toml`, `LICENSE-MIT`, `LICENSE-APACHE`)
* **Language / Stack:** **Rust** (`edition = "2018"`, MSRV `1.97.0`) statistical command-line benchmarking CLI (`indicatif`, `uom`, `rust_decimal`, `serde_json`, `csv`, `shell-words`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Hyperfine** (`sharkdp/hyperfine`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sharkdp/hyperfine` | SPDX `Apache-2.0` | release `v2.0.0` | stars `29,542` | pushed `2026-11-01` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `hyperfine` single Rust binary across Linux, macOS, and Windows exporting JSON, Markdown, CSV, and AsciiDoc summaries. |
| **TUI** | None | Progress bars (`indicatif =0.17.4`) and summary tables only. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | None | Invoked from shells and CI performance checks. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Expanded hardware metrics (`v2.0.0`):** Displays wall-clock time and peak memory usage by default; new `--metrics` option collects instructions, CPU cycles, cache misses, and branch misses.
* **Explicit shell-mode guard (`v2.0.0`):** Requires explicit `-S` (shell syntax) or `-N` (direct execution) whenever commands contain unquoted standalone shell operators such as `&&` or `>`.
* **Lifecycle hook shell semantics (`v2.0.0`):** Always runs `--setup`, `--prepare`, `--conclude`, and `--cleanup` commands inside a shell with improved error reporting (`#990`).
* **Pinned ETA dependency:** Intentionally pins `indicatif = "=0.17.4"` citing upstream ETA regressions (`console-rs/indicatif#580`).

---

## Core Concepts and Technical Mechanisms

* **Statistical multi-run harness:** Performs warmup runs, outlier warnings, mean/stddev/median/min/max calculations (`rust_decimal 1.43`, `uom 0.36.0`), and relative speed comparisons.
* **Hardware counter integration (`v2.0.0`):** Extends beyond wall-clock timing to track peak RSS, CPU instructions, cycles, cache misses, and branch misses via `--metrics`.
* **Structured export formats:** Serializes reproducible reports via `serde_json` (`1.0`) and `csv` (`1.4`) plus Markdown comparison tables.
* **Explicit shell-operator safety (`v2.0.0`):** Rejects ambiguous unquoted operators until callers pick `-S` or `-N`, cutting accidental shell-parsing surprises.
* **Older crate edition & high MSRV:** `Cargo.toml` pairs `edition = "2018"` with `rust-version = "1.97.0"`, exceeding Sharbh's `1.92.0+` floor.
* **Why Sharbh supersedes `hyperfine`:** Sharbh writes all benchmark fixtures and timing/RSS runners in pure Rust inside `crates/srx-xtask` and `benches/` (`AGENTS.md` Section 1) with structured receipts, avoiding external CLI shells and `v2.0.0` MSRV drift.

```mermaid
flowchart LR
    Bench["Pure-Rust Fixture (benches/)"] --> Runner["srx-xtask Bench Runner (MIT)"]
    Runner --> Stats["Wall + Peak RSS + Variance"]
    Stats --> Out["Signed Receipt + Markdown / JSON"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.0` (`2026-10-07`, pushed `2026-11-01`, `29,541` stars, `MIT OR Apache-2.0`):** Adds `--metrics` (peak memory, instructions, CPU cycles, cache/branch misses), makes peak memory default alongside wall-clock time, requires `-S`/`-N` for unquoted shell operators, and runs lifecycle hooks in a shell.
* **`v2.0.0-alpha.2` (`2026-10-07`):** Introduces lifecycle-hook shell semantics (`#990`) and explicit shell-choice checks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "hyperfine"`, `version = "2.0.0"`, `license = "MIT OR Apache-2.0"`, `edition = "2018"`, `rust-version = "1.97.0"`.
* **Core dependencies:** `colored 3.1`, `indicatif =0.17.4`, `csv 1.4`, `serde_json 1.0`, `rust_decimal 1.43`, `rand 0.10`, `shell-words 1.1`, `uom 0.36.0`, `libc 0.2` (Unix), `windows-sys 0.61` (Windows).
* **No config file:** Driven solely through CLI flags (`--metrics`, `--setup`, `--prepare`, `--conclude`, `--cleanup`, `-S`, `-N`).

---

## Developer Workflow Analysis

1. **Pure-Rust benchmark automation:** Implement repeatable benchmark harnesses directly in `srx-xtask`/`benches/` without `.sh` wrappers or external `hyperfine` installs.
2. **Track RSS alongside latency:** Mirror `v2.0.0`'s smart default by recording both wall-clock timing and peak RSS on every Sharbh worker budget check.
3. **Avoid implicit shell exec:** Pass explicit argv arrays rather than interpolating benchmark commands through shell wrappers.
4. **Emit machine-readable receipts:** Export JSON/YAML benchmark artifacts with host CPU/OS metadata (`platform-info` style) for regression tracking.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `29,541` stars on `sharkdp/hyperfine` (`MIT OR Apache-2.0`), release `v2.0.0`.
* **Harness overhead:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Lifecycle hook shell execution (`v2.0.0`):** `--setup`, `--prepare`, `--conclude`, and `--cleanup` always execute through a shell; untrusted benchmark configs can execute arbitrary commands.
* **High MSRV (`1.97.0`):** Exceeds Sharbh's `1.92.0+` floor if installed from source via Cargo.
* **Hardware counter privileges:** Reading CPU cycles/cache misses on Linux requires permissive `perf_event_paranoid` settings or elevated capabilities.
* **User pain points:** `v1 -> v2` breaking changes around `-S`/`-N` shell operators; CLI-only boundary lacks integration with Sharbh's daemon telemetry and budget gates.

---

## SWOT Analysis

* **Strengths:** Gold-standard CLI benchmarker (`29,541` stars, `MIT OR Apache-2.0`), `v2.0.0` hardware `--metrics`, explicit `-S`/`-N` shell guards, and crisp Markdown/JSON exports.
* **Weaknesses:** Standalone CLI invoking shell hooks (`--setup`/`--prepare`); `1.97.0` MSRV; `edition = "2018"` codebase; disconnected from ADE budget gates.
* **Opportunities:** Sharbh adopts `v2.0.0`'s wall-clock + peak-RSS statistical model directly inside pure-Rust `srx-xtask` benchmarks.
* **Threats:** None direct; complements micro-bench libraries (`criterion`/`divan`) and first-party `srx-xtask` runners.

---

## Competitive Positioning and TCO

| Dimension | Hyperfine (`v2.0.0`) | Sharbh `srx-xtask` Bench (`MIT`) |
| --- | --- | --- |
| Primary license | `MIT OR Apache-2.0` | Clean-room `MIT` core |
| Rust edition / MSRV | `2018` / `1.97.0` | `2024` / `1.92.0+` |
| Metrics | Wall, peak RSS, CPU perf counters | Wall, RSS/PSS, VRAM, budget check |
| Shell hooks | Always-shell `--setup`/`--prepare` | Zero-shell typed Rust fixtures |
| Output | JSON, CSV, Markdown | Budgeted CI receipts + audit trail |
| External install | Separate CLI binary | Built into workspace `cargo xtask` |

* **Operational TCO:** Eliminates installing an external benchmark binary in CI and removes shell-quoting drift across macOS, Linux, and Windows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Performance engineer:** Wants reproducible wall-clock, peak-RSS, and variance comparisons across revisions without noisy outliers.
* **CI operator:** Wants zero-shell, cross-OS benchmark jobs integrated directly with budget gates inside `cargo xtask`.
* **Security team:** Wants zero unreviewed shell-hook execution inside repository benchmark scripts.
* **Switching costs:** Low; `hyperfine` stays useful ad hoc while CI benchmarks run natively inside `srx-xtask`.

---

## STRIDE Threat Model

| Category | Risk in Hyperfine (`v2.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Altered binary on `PATH` skews results | Build/run pure-Rust fixtures via Cargo |
| **Tampering** | Untrusted `--prepare` shell command | Require explicit repo trust + `srx-sandbox` |
| **Repudiation** | Ad-hoc terminal output lacks commit SHA | Bind receipts to commit SHA + host info |
| **Information Disclosure** | Benchmark command prints host secrets | Scrub env + run in minimal sandbox env |
| **Denial of Service** | Unbounded warmup/run loop stalls CI | Enforce wall-clock and iteration caps |
| **Elevation of Privilege** | Elevated `perf_event_paranoid` needed | Keep unprivileged wall/RSS defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `v2.0.0` MSRV `1.97.0` breaks build | CI failure | Low | Toolchain check | Use built-in `srx-xtask` (`1.92.0+`) |
| Untrusted `--prepare` hook runs shell | Arbitrary code run | High | Trust gate | Use pure-Rust zero-shell fixtures |
| Linux `perf_event_paranoid` blocks counters | Missing CPU metrics | Low | Capability probe | Fall back gracefully to wall + RSS |
| Background load skews timings | False regression | Medium | Variance check | Warn on high stddev + rerun outliers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Systems engineers, Rust developers, and CLI authors running statistical A/B command benchmarks locally and in CI. |
| **Positioning & Messaging** | Markets a statistical command-line benchmarking tool (`v2.0.0`) with wall-clock, peak RSS, and hardware metrics under `MIT OR Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `sharkdp/hyperfine` (`29,541` stars), crates.io, Homebrew, Linux distros, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free `MIT OR Apache-2.0` CLI (`$0`); no commercial enterprise tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption fueled by clean Markdown comparison tables widely pasted into GitHub PRs and READMEs. |
| **Ecosystem, Partnerships & Moats** | Part of the trusted `sharkdp` CLI suite (`fd`, `bat`, `hyperfine`), strong statistical UX, and `v2.0.0` `--metrics` lead. |
| **Retention, Expansion & Risks** | Zero lock-in; in-repo Rust benchmark harnesses (`criterion`, `divan`, `srx-xtask`) own automated regression gating. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Build reproducible wall-clock + peak-RSS benchmark gates directly inside pure-Rust `srx-xtask` and `benches/` with zero external CLI installs.
* **Migration path to pure-Rust MIT Sharbh:** Preserve Markdown/JSON summary clarity while tying every run automatically to commit SHAs and Sharbh worker RSS budgets.
* **Auditability & governance counter-messaging:** Eliminate always-shell `--setup`/`--prepare` hooks and keep unprivileged defaults without weakening host `perf_event_paranoid` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Hyperfine Effective Today

* Combines dual `MIT OR Apache-2.0` licensing (`29,541` stars, `v2.0.0`), clear statistical tables, peak-RSS defaults, hardware `--metrics`, and explicit `-S`/`-N` shell guards.

### How Sharbh Outperforms or Uses It

* **In-repo pure-Rust runner:** Runs deterministic benchmarks inside `srx-xtask`/`benches/` with zero external tool drift.
* **Budget-coupled receipts:** Tracks wall-clock, RSS/PSS, and VRAM against explicit Sharbh worker exit budgets.
* **Zero-shell safety:** Avoids shell-interpreted lifecycle hooks on untrusted codebases.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing shell-wrapped `--setup`/`--prepare` hooks for routine benchmarks.
* Requiring elevated host kernel counter permissions for basic CI runs.
* Decoupling benchmark output from commit SHAs and automated regression gates.

---

## Primary Sources

* [sharkdp/hyperfine Repository (MIT OR Apache-2.0)](https://github.com/sharkdp/hyperfine)
* [hyperfine `Cargo.toml`](https://github.com/sharkdp/hyperfine/blob/master/Cargo.toml)
* [hyperfine `v2.0.0` Release Notes](https://github.com/sharkdp/hyperfine/releases/tag/v2.0.0)

---

## Cross-References

* [fd Dossier](../fd/README.md)
* [bat Dossier](../bat/README.md)
* [just Dossier](../just/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
