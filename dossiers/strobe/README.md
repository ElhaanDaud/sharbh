# Strobe

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/strobe](https://github.com/anomalyco/strobe)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust CLI + `MCP` server measuring native binaries, web pages, Electron apps, and `Node.js`/`Bun` processes using `strobe.json` configuration
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strobe** (`anomalyco/strobe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/strobe` | SPDX `MIT` | release `v0.44.1` | stars `209` | pushed `2026-12-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Strobe (`v0.44.1`) is an agent-native, pure-Rust performance benchmarking referee from `anomalyco`. It stops coding agents from inventing speedup claims out of noisy single runs by enforcing alternating-pair execution, isolated CPU cores, and statistical confidence intervals.

* **Defensible statistical verdicts:** Compares baseline ("old") and candidate ("new") commands and outputs confidence-interval verdicts—explicitly refusing to endorse results when variance is too high or data is inconclusive.
* **Alternating-pair execution:** Interleaves old and new runs in alternating pairs rather than sequential blocks so thermal throttling and background drift affect both sides equally.
* **Isolated CPU core affinity:** Pins benchmarked processes to dedicated CPU cores to cut OS scheduler jitter and cache thrashing.
* **A/A calibration consistency:** Validates measurement noise floors with A/A runs comparing identical builds before trusting A/B deltas.
* **Product-agnostic core:** Keeps Strobe's internal Rust code free of hardcoded app names, paths, or env vars; project targets live externally inside `strobe.json`.
* **Universal target support:** Measures native binaries, terminal tools, web pages, Electron apps, and `Bun`/`Node.js` server processes down to microsecond precision.
* **CPU and memory profiling:** Tracks CPU time, memory footprint, and execution speed deltas across compared revisions.
* **`MCP` + `CLI` dual surface:** Exposes measurement runs, structured verdicts, variance stats, and refusal reasons over both CLI and `MCP` for direct agent consumption.
* **Safe lifecycle guardrails:** Manages helper state and cleanup through commands such as `strobe up` and `strobe status` without disrupting active user files.
* **Strict module separation:** Isolates trace processing engines from experimental record/timeline stores to preserve measurement integrity.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary Rust `strobe` binary (`up`, `status`, benchmark/referee commands) driven by `strobe.json`. |
| TUI | None | Emits structured terminal verdicts and confidence intervals; no interactive multiplexer TUI. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Agents invoke Strobe tools over `MCP` inside `OpenCode`, `Claude Code`, and other `MCP` hosts. |
| Web | None | Profiles web apps as targets; no first-party hosted web dashboard. |
| Mobile | None | No mobile host runner. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config file (`strobe.json`):** Declares build/run commands for baseline and candidate versions, metric units (down to microseconds), and target process settings.
* **Unusual internal test discipline:** Upstream relies on live calibration and A/A consistency runs rather than traditional mocked unit tests to validate measurement accuracy.
* **Clean-room host caution:** Meaningful verdicts require quiet hardware; running concurrent builds or local LLM inference invalidates pairs and triggers defensible refusals.
* **Agent integration:** Designed around the `anomalyco` dual `CLI` + `MCP` pattern so pull-request loops receive machine-readable pass/fail/refuse JSON records.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent / srx-verify"] --> MCP["Strobe CLI / MCP Server (Rust)"]
  Cfg["strobe.json Target Config"] --> MCP
  MCP --> Cal["A/A Noise Calibration + Core Pinning"]
  Cal --> Pairs["Alternating Baseline vs Candidate Pairs"]
  Pairs --> Store["Experiment Record & Timeline Store"]
  Store --> Verdict["CI Verdict or Non-Defensible Refusal"]
  Verdict --> Env["VerificationEnvelope"]
```

* Alternating pairs, core pinning, and explicit refusal states turn noisy agent microbenchmarks into auditable verification artifacts.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `209` GitHub stars, release `v0.44.1`, pushed `2026-12-11`, license `MIT`.
* **Precision claim:** Upstream reports microsecond-level metric tracking via `strobe.json`; exact noise floor depends on host OS scheduler, CPU topology, and competing background load.
* **Benchmark note:** Sharbh has not yet recorded a side-by-side `srx-verify` calibration comparing Strobe against `criterion` or `hyperfine` inside this workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **Hardware contention sensitivity:** Parallel agent builds (`cargo build`, `nextest`) or local GPU inference distort timing pairs and cause frequent refusals unless scheduled exclusively.
* **No correctness verification:** Confirms speed and memory deltas only; cannot catch logic bugs, regressions, or security vulnerabilities.
* **Smaller community adoption:** At `209` stars (`v0.44.1`), third-party ecosystem guides and CI templates are smaller than mature tools like `hyperfine` or `criterion`.
* **Cross-OS core-pinning limits:** CPU affinity and isolation behavior differ sharply between Linux cgroups/taskset and macOS Apple Silicon P/E cores.
* **Out-of-process worker fit:** Browser, Electron, and server target harnesses belong inside ephemeral verifier workers rather than `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, `MIT`-licensed benchmark referee covering native, web, Electron, and `Node.js`/`Bun` targets.
* Replaces cherry-picked single-run timings with A/A calibration, alternating pairs, and refusal on noisy data.
* Clean `CLI` + `MCP` interface fits automated PR verification loops directly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` verifier:** Runs inside `srx-verify` (and optional Refinery pre-merge performance lanes), feeding structured confidence-interval verdicts straight into `VerificationEnvelope`.
* **Resource Lease Broker quiescing:** Pauses competing compilation or local GPU inference lanes while Strobe executes, producing cleaner, lower-variance alternating pairs than standalone runs.
* **Combined with correctness gates:** Pairs Strobe verdicts with `cargo-nextest`, `cargo test --doc`, `Cedar` checks, and static analyzers so fast-but-broken changes cannot merge.

### Structural Weaknesses Sharbh Refuses to Inherit
* No acceptance of single-run timing claims lacking confidence intervals or variance checks.
* No unscheduled concurrent builds invalidating benchmark runs.
* No multi-target browser/Electron profiling harnesses linked into `<50 MB` idle `srxd`.

---

## Primary Sources

* [anomalyco/strobe GitHub repository](https://github.com/anomalyco/strobe)
* [anomalyco/strobe releases (v0.44.1)](https://github.com/anomalyco/strobe/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
