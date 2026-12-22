# Strobe

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [anomalyco/strobe](https://github.com/anomalyco/strobe)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust CLI + `MCP` server measuring native binaries, web pages, Electron apps, and `Node.js`/`Bun` processes using `strobe.json` configuration
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strobe** (`anomalyco/strobe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/strobe` | SPDX `MIT` | release `v0.44.1` | stars `210` | pushed `2026-12-11` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary Rust `strobe` binary (`up`, `status`, benchmark/referee commands) driven by `strobe.json`. |
| **TUI** | None | Emits structured terminal verdicts and confidence intervals; no interactive multiplexer TUI. |
| **Desktop GUI** | None | No standalone desktop GUI. |
| **IDE** | Partial | Agents invoke Strobe tools over `MCP` inside `OpenCode`, `Claude Code`, and other `MCP` hosts. |
| **Web** | None | Profiles web apps as targets; no first-party hosted web dashboard. |
| **Mobile** | None | No mobile host runner. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config file (`strobe.json`):** Declares build/run commands for baseline and candidate versions, metric units (down to microseconds), and target process settings.
* **Unusual internal test discipline:** Upstream relies on live calibration and A/A consistency runs rather than traditional mocked unit tests to validate measurement accuracy.
* **Clean-room host caution:** Meaningful verdicts require quiet hardware; running concurrent builds or local LLM inference invalidates pairs and triggers defensible refusals.
* **Agent integration:** Designed around the `anomalyco` dual `CLI` + `MCP` pattern so pull-request loops receive machine-readable pass/fail/refuse JSON records.

---

## Core Concepts and Technical Mechanisms

`Strobe` (`v0.44.1`, `MIT`, `209` stars) is an agent-native, pure-Rust performance benchmarking referee from `anomalyco`. It stops coding agents from inventing speedup claims out of noisy single runs by enforcing alternating-pair execution, isolated CPU cores, and statistical confidence intervals.

* **Defensible statistical verdicts:** Compares baseline (`old`) and candidate (`new`) commands and outputs confidence-interval verdicts—refusing to endorse results when variance is too high or data is inconclusive.
* **Alternating-pair execution:** Interleaves old and new runs in alternating pairs rather than sequential blocks so thermal throttling and background drift affect both sides equally.
* **Isolated CPU core affinity:** Pins benchmarked processes to dedicated `CPU` cores to cut `OS` scheduler jitter and cache thrashing.
* **A/A calibration consistency:** Validates measurement noise floors with `A/A` runs comparing identical builds before trusting `A/B` deltas.
* **Product-agnostic core:** Keeps Strobe's internal `Rust` code free of hardcoded app names, paths, or env vars; project targets live externally inside `strobe.json`.
* **Universal target support:** Measures native binaries, terminal tools, web pages, `Electron` apps, and `Bun`/`Node.js` server processes down to microsecond precision.
* **CPU and memory profiling:** Tracks `CPU` time, memory footprint (`RSS`), and execution speed deltas across compared revisions.
* **`MCP` + `CLI` dual surface:** Exposes measurement runs, structured verdicts, variance stats, and refusal reasons over both CLI and `MCP` for direct agent consumption.
* **Safe lifecycle guardrails:** Manages helper state and cleanup through commands such as `strobe up` and `strobe status` without disrupting active user files.
* **Strict module separation:** Isolates trace processing engines from experimental record/timeline stores to preserve measurement integrity.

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

---

## Release Notes and Feature Evolution

* **`v0.44.1` (`209` stars, pushed `2026-12-11`):** Active `MIT` pure-Rust release with `strobe.json` target specs, A/A calibration, alternating pairs, and `MCP` verdicts.
* **Agent-native referee focus:** Built explicitly to block fabricated single-run speedup claims inside PR automation.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** verifier inside `srx-verify` and Refinery performance lanes.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `strobe.json` | Repo config | Baseline/candidate cmds & metric units | Read by `srx-verify` leaf |
| `strobe up` / `status` | CLI cmd | Starts helper state & health check | Managed per perf lane |
| `MCP` verdict JSON | Wire API | Pass / fail / refuse + CI stats | Stored in `VerificationEnvelope` |
| CPU core affinity | OS pinning | Pins pairs to isolated CPU cores | Coordinated with Lease Broker |
| A/A calibration | Pre-run | Establishes host noise floor | Required before trusting A/B |

---

## Developer Workflow Analysis

1. **Quiesce host:** Sharbh's Resource Lease Broker pauses competing compiles or local GPU inference before starting a benchmark run.
2. **Calibrate and measure:** External `strobe` executes A/A noise calibration followed by alternating baseline/candidate pairs pinned to isolated cores.
3. **Envelope verdict:** Structured pass, fail, or non-defensible refusal JSON enters `VerificationEnvelope` alongside correctness test results.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `209` GitHub stars, release `v0.44.1`, pushed `2026-12-11`, license `MIT`.
* **Precision claim:** Upstream reports microsecond-level metric tracking via `strobe.json`; exact noise floor depends on host OS scheduler, CPU topology, and competing background load.
* **Benchmark note:** Sharbh has not yet recorded a side-by-side `srx-verify` calibration comparing Strobe against `criterion` or `hyperfine` inside this workspace (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Hardware contention sensitivity:** Parallel agent builds (`cargo build`, `nextest`) or local GPU inference distort timing pairs and cause frequent refusals unless scheduled exclusively.
* **No correctness verification:** Confirms speed and memory deltas only; misses logic bugs, regressions, and security vulnerabilities.
* **Smaller community adoption:** At `209` stars (`v0.44.1`), third-party ecosystem guides and CI templates are smaller than mature tools like `hyperfine` or `criterion`.
* **Cross-OS core-pinning limits:** CPU affinity and isolation behavior differ sharply between Linux `cgroups`/`taskset` and macOS Apple Silicon P/E cores.
* **Out-of-process worker fit:** Browser, Electron, and server target harnesses belong inside ephemeral verifier workers rather than `srxd`.
* **CVE status:** `Undisclosed` in repo snapshot; isolate untrusted target commands executed via `strobe.json` inside sandboxes.

---

## SWOT Analysis

* **Strengths:** Pure-Rust `MIT` binary; blocks noisy cherry-picked benchmarks via A/A calibration and alternating pairs; dual `CLI` + `MCP` interface; multi-target support.
* **Weaknesses:** Sensitive to concurrent builds/GPU load; small community (`209` stars); macOS vs Linux pinning asymmetry; speed-only (no correctness proof).
* **Opportunities:** Pair with Sharbh's Resource Lease Broker to deliver quiet, auditable performance gates inside Refinery.
* **Threats:** Unsandboxed `strobe.json` commands run arbitrary code; frequent refusals on noisy shared laptops frustrate devs.

### Strategic Takeaways

* Schedule `Strobe` strictly as an exclusive out-of-process `Interop` lane coordinated by Sharbh's Resource Lease Broker.
* Never accept performance deltas without correctness gates (`cargo-nextest`, `cargo test --doc`, `Cedar`, static checks).

---

## Competitive Positioning and TCO

| Dimension | `Strobe` (`MIT` Rust `MCP`) | `criterion` / `hyperfine` | Ad-hoc single timing run | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT`/`Apache-2.0` (`$0`) | `$0` (noisy / misleading) | Core strictly `MIT` |
| **Runtime Footprint** | Lightweight Rust CLI | Lightweight Rust CLI | Minimal | `<50 MB` `srxd` idle |
| **Target Breadth** | Native, Web, Electron, `Node`/`Bun` | Rust micro / CLI cmds | Any | Multi-surface leaf |
| **Noise Refusal Gate** | Built-in A/A + CI refusal | Statistical stats (`criterion`) | None (false speedups) | Refuse inconclusive |
| **Sharbh Status** | Optional `srx-verify` `Interop` | Companion Rust bench | Prohibited in claims | Lease-quiesced |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Perf Engineer** | Block fake agent speedup claims. | Single-run timings cherry-pick wins. | Low; write `strobe.json`. | `VerificationEnvelope` gate. |
| **ADE Maintainer** | Track native & web latency deltas. | `criterion` focuses on Rust funcs. | Low; dual `CLI` + `MCP`. | Quiet host scheduling. |
| **CI Platform Lead** | Avoid noisy false-fail perf jobs. | Shared runners skew benchmarks. | Medium; pin quiet runners. | A/A refusal prevents noise. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Candidate command skips real work to cheat. | Combined with correctness tests. | Always pair with `srx-oracle` checks. |
| **Tampering** | Malicious `strobe.json` injects shell cmds. | Repo review / config check. | Execute targets inside `srx-sandbox`. |
| **Repudiation** | Agent fabricates speedup number in PR. | Structured JSON verdicts. | Hash verdict artifact into envelope. |
| **Information Disclosure** | Profiling trace logs leak workspace paths. | Local experiment store. | Redact sensitive env before upload. |
| **Denial of Service** | Alternating pairs monopolize CPU cores. | Lease Broker scheduling. | Set wall-clock cap on perf lane. |
| **Elevation of Privilege** | Core-pinning wrapper requires root perms. | Unprivileged `taskset` / OS APIs. | Reject elevated runner configs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Noisy host triggers constant refusal** | Low | High | Skipped perf verdict | Strobe refusal JSON | Quiesce builds via Lease Broker. |
| **Fast-but-broken PR cheats bench** | High | Medium | Regressed correctness on `main` | `cargo-nextest` / `srx-oracle` | Block merge unless tests pass too. |
| **macOS P/E core jitter skew** | Medium | High | Inconsistent Apple Silicon stats | A/A noise floor alert | Pin consistent QoS / quiet runner. |
| **Arbitrary cmd in `strobe.json`** | High | Low | Unsandboxed host exec | Config trust gate | Run bench inside Tier 1/2 sandbox. |
| **Small-repo bus-factor stall** | Low | Medium | Stale `MCP` adapters | Release watch | Keep `hyperfine`/`criterion` fallback. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Performance engineers, AI coding-agent maintainers, and CI platform leads who stop agents from reporting false single-run speedup claims. |
| **Positioning & Messaging** | Frames `Strobe` (`v0.44.1`) as a pure-Rust performance referee that enforces `A/A` noise calibration, alternating pairs, core pinning, and defensible confidence-interval refusals. |
| **Distribution & Acquisition Channels** | `anomalyco/strobe` GitHub repository (`210` stars, `MIT`), pure-Rust `strobe` CLI (`up`, `status`), `strobe.json` configs, and dual `MCP` server tools. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source CLI and `MCP` server with zero commercial SaaS, enterprise license, or paywall. |
| **Sales Motion & Adoption Loop** | Bottom-up `anomalyco` ecosystem adoption inside `OpenCode` and `Claude Code` loops via `strobe.json` target definitions and machine-readable pass/fail/refuse JSON verdicts. |
| **Ecosystem, Partnerships & Moats** | Dual `CLI` + `MCP` pattern from `anomalyco`, broad target reach (native, web, `Electron`, `Node.js`/`Bun`), and strict `A/A` calibration discipline. |
| **Retention, Expansion & Risks** | Small `210`-star community vs `hyperfine`/`criterion`, sensitivity to concurrent builds or GPU loads, macOS vs Linux pinning asymmetry, and lack of correctness checks limit standalone adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Schedule `strobe` as an optional out-of-process `Interop` performance referee inside `srx-verify` and Refinery pre-merge lanes (`FF-VER-004`, `ADR-0001`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Use Sharbh's Resource Lease Broker to pause competing builds or local GPU inference during `A/A` runs. Feed verdict JSON into `VerificationEnvelope` and gate merges with `cargo-nextest`, `srx-oracle`, and `Cedar` (`ADR-0002`, `ADR-0003`, `ADR-0004`, `ADR-0005`, `ADR-0008`).
* **Boundary messaging:** Keep browser and `Electron` benchmark harnesses out of `<50 MB` `srxd` while keeping `hyperfine` and `criterion` ready as pure-Rust fallbacks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pure-Rust, `MIT`-licensed benchmark referee covering native, web, Electron, and `Node.js`/`Bun` targets.
* Replaces cherry-picked single-run timings with A/A calibration, alternating pairs, and refusal on noisy data.
* Clean `CLI` + `MCP` interface fits automated PR verification loops directly.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` verifier:** Runs inside `srx-verify` (and optional Refinery pre-merge performance lanes), feeding structured confidence-interval verdicts straight into `VerificationEnvelope` (`ADR-0001`, `ADR-0006`, `FF-VER-004`).
* **Resource Lease Broker quiescing:** Pauses competing compilation or local GPU inference lanes while Strobe executes, producing cleaner, lower-variance alternating pairs than standalone runs (`ADR-0002`, `ADR-0005`).
* **Combined with correctness gates:** Pairs Strobe verdicts with `cargo-nextest`, `cargo test --doc`, `Cedar` checks, and static analyzers so fast-but-broken changes cannot merge (`ADR-0003`, `ADR-0004`, `ADR-0008`).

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
