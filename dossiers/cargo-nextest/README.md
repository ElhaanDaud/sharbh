# cargo-nextest

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nextest-rs/nextest](https://github.com/nextest-rs/nextest)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (GitHub SPDX `Apache-2.0`)
* **Language / Stack:** Rust Cargo subcommand binary (`cargo-nextest`, `nextest.toml`, `nextest-filtering` DSL)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cargo-nextest`** (`nextest-rs/nextest`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nextest-rs/nextest` | SPDX `Apache-2.0` | release `cargo-nextest-0.9.154` | stars `3,472` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cargo nextest run`, `cargo nextest list`, `cargo nextest archive`, `cargo nextest show-config`. |
| **TUI** | Partial | Live ANSI progress bar and streaming test summary output; no full-screen interactive TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | Partial | Works indirectly through IDE test runners and CI JUnit XML viewers. |
| **Web** | None | Emits JUnit XML read by external CI dashboards. |
| **Mobile** | None | Runs on host/CI build machines targeting mobile cross-tests when set. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Profile selection:** `--profile ci` turns on retry, timeout, fail-fast, and JUnit XML settings inside `.config/nextest.toml`.
* **Archive replay flag:** `cargo nextest run --archive-file <path.tar.zst>` runs precompiled tests on sandboxed workers without `rustc`.
* **Include assets:** `archive.include` packs config fixtures or snapshots beside test binaries inside `.tar.zst` archives.
* **Doctest pairing command:** Pair `cargo nextest run --all-features` with `cargo test --doc --all-features` to close the doctest gap.

---

## Core Concepts and Technical Mechanisms

`cargo-nextest` (`cargo-nextest-0.9.154`, dual `MIT`/`Apache-2.0`, SPDX `Apache-2.0`) runs every Rust unit and integration test in its own OS process with concurrent scheduling, structured reporting, and archive reuse.

* **Process-per-test isolation:** Spawns one OS process per test to stop static-state leaks, contain crashes, and expose ordering bugs.
* **Filterset DSL (`-E`):** `nextest-filtering` supports boolean expressions like `package(my-crate) and not test(slow_)` instead of substring matches.
* **Retries and backoff:** Configures `retries = 2`, backoff delays, timeouts, and test-group caps inside `.config/nextest.toml`.
* **Flaky test tracking:** Emits `JUnit XML` with `<flakyFailure>`, `<flakyError>`, and `<rerunFailure>` tags plus exact durations.
* **Build-once archives:** `cargo nextest archive` packs compiled test binaries into `archive.tar.zst` for replay without recompiling.
* **Fixture packing (`archive.include`):** Bundles config files and snapshot fixtures straight into portable `.tar.zst` test archives.
* **Profile configs (`--profile ci`):** Separates interactive laptop runs from strict CI timeouts and fail-fast rules.
* **Mandatory doctest gap:** Does not execute `Rust` doctests (`///` examples); CI must also run `cargo test --doc`.
* **Native Rust binary:** Ships for macOS and Linux via `Cargo` with zero external runtimes.
* **Clean `Interop` boundary:** Runs out-of-process from `srx-verify` and `Refinery` to keep CLI crates outside `srxd`.

```mermaid
flowchart LR
  Worker["Tier 0 / Tier 1 / Refinery Lane (srx-verify)"] --> Run["cargo nextest run (Process-per-Test)"]
  Worker --> Doc["cargo test --doc (Mandatory Doctest Pairing)"]
  Run --> JUnit["JUnit XML (flakyFailure / rerunFailure)"]
  Run --> Arch["archive.tar.zst (Build-Once Replay)"]
  JUnit --> Env["VerificationEnvelope (Compact Failure Summary)"]
  Doc --> Env
```

---

## Release Notes and Feature Evolution

* **Archive and filterset maturation:** Added `archive.tar.zst` replay, `archive.include`, and rich boolean `nextest-filtering` `-E` expressions.
* **`cargo-nextest-0.9.154` (`3,471` stars, pushed `2026-12-20`):** Active `Apache-2.0` release with `JUnit XML` flaky tracking and `--profile ci`.
* **Sharbh intake status (verified `2026-12-20`):** Default external Rust test runner **`Interop`** paired with mandatory `cargo test --doc`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.config/nextest.toml` | Repo | Profiles, retries, timeouts, JUnit | Checked into workspace |
| `-E <filterset>` | CLI flag | Boolean package/test selector | Used by `srx-verify` lanes |
| `--archive-file .tar.zst` | CLI flag | Runs precompiled tests offline | Sandboxed replay lane |
| `[profile.default.junit]` | Config | Writes compact `junit.xml` | Parsed into `VerificationEnvelope` |
| `cargo test --doc` | Companion | Runs skipped `///` doctests | Mandatory pairing rule |

---

## Developer Workflow Analysis

1. **Compile once with `sccache`:** Build binaries or emit `archive.tar.zst` across parallel worktrees.
2. **Run isolated tests:** `srx-verify` invokes `cargo nextest run --profile ci` out-of-process.
3. **Run doctests too:** `srx-verify` executes `cargo test --doc` automatically in the same lane.
4. **Parse compact JUnit XML:** Extract failure records, durations, and `<flakyFailure>` counts instead of raw ANSI logs.
5. **Emit `VerificationEnvelope`:** Record both `nextest` and doctest verdicts for `Refinery` merge gates.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,471` GitHub stars, release `cargo-nextest-0.9.154`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`nextest-rs/nextest`).
* **Isolation trade-off:** Process-per-test stops cross-test leaks yet adds spawn cost on tens of thousands of tiny micro-tests.
* **Benchmark note:** Sharbh holds no measured wall-clock comparison between `cargo nextest run` and `cargo test` across the full workspace (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Skipped doctests:** Running `cargo nextest run` alone silently ignores broken `///` doc examples and doc compile errors.
* **Per-test spawn overhead:** Tiny unit tests pay OS process creation repeatedly versus in-process threads.
* **Exposed hidden coupling:** Suites assuming shared globals, fixed TCP ports, or shared temp paths fail under parallel processes.
* **Flaky retry masking:** High `retries` counts hide real race bugs unless `<flakyFailure>` counts surface in reports.
* **CLI embedding weight:** Running externally keeps test-runner crates outside `<50 MB` idle `srxd`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `cargo-nextest-0.9.154` as of `2026-12-20`; silently skipped doctests remain the primary verification hazard.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Native Rust dual `MIT`/`Apache-2.0` (`3,471` stars, `0.9.154`); process-per-test isolation; `-E` filtersets; `JUnit XML` flaky tags; `.tar.zst` archives. |
| **Weaknesses** | Skips `///` doctests completely; spawn cost on tiny micro-tests; retry flags can mask flakiness. |
| **Opportunities** | Feed token-lean `JUnit XML` into `VerificationEnvelope` and replay `.tar.zst` archives inside sandboxed CI workers (`FF-BLD-002`). |
| **Threats** | False-green Rust merges if agents skip `cargo test --doc` or ignore `<flakyFailure>` counts. |

### Strategic Takeaways

* **SO:** Run `cargo-nextest` externally from `srx-verify` and `Refinery` with `JUnit XML` ingestion (`FF-BLD-002`).
* **WO:** Pair every `cargo nextest run` automatically with `cargo test --doc` (`ADR-0001`, `ADR-0002`).
* **ST:** Replay `archive.tar.zst` inside sandboxed workers without exposing `rustc` write paths (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never link test-runner CLI crates into `srxd` or dump raw megabyte ANSI logs into LLM prompts (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `cargo-nextest` (`Apache-2.0` `Interop`) | Built-in `cargo test` | Full Remote CI Suite | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Dual `MIT`/`Apache-2.0` (`$0`) | Built-in Rust (`$0`) | Cloud runner minutes | Zero SaaS fee |
| **Idle Footprint** | On-demand CLI (zero daemon) | Zero daemon | External runner pool | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline + `.tar.zst` | Full offline | Network-dependent | Local-first |
| **Test Isolation** | Process-per-test | Shared binary threads | Containerized runner | Deterministic CI |
| **Sharbh Status** | Default external `Interop` | Doctest companion | Optional burst lane | Paired summary |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Engineer** | Run isolated tests with retries. | Global-state flakes waste time. | Zero; drop-in subcommand. | `nextest` + `doc` pair. |
| **Coding Agent** | Read crisp failure summaries. | Raw ANSI test logs blow context. | Zero; parse `junit.xml`. | Compact `VerificationEnvelope`. |
| **CI Platform Eng** | Replay tests without `rustc`. | Recompiling wastes runner time. | Low; emit `.tar.zst`. | Build-once archive handoff. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Stale archive substituted in CI. | Archive checksum / path check. | Hash `.tar.zst` in `VerificationEnvelope`. |
| **Tampering** | Test mutates shared global state. | Process-per-test isolation. | Isolate temp dirs and ports too. |
| **Repudiation** | Disputed green run skipped doctests. | Mandatory pairing policy. | Fail lane if doctest step missing. |
| **Information Disclosure** | Failure log echoes env secrets. | Host proxy secret isolation. | Redact JUnit output before prompt. |
| **Denial of Service** | Hung test stalls entire CI lane. | Per-test timeout in `nextest.toml`. | Enforce outer `srx-verify` timeout. |
| **Elevation of Privilege** | Test executes arbitrary host shell. | Runs inside `srx-sandbox`. | Replay archive inside locked worker. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Skipped `cargo test --doc` gap** | High | High | Broken doc examples ship | Lane policy assertion | Require both commands in `Refinery`. |
| **Flaky retries hide race bug** | High | Medium | Intermittent prod crash | `<flakyFailure>` report | Surface retry counts in envelope. |
| **Fixed-port collision in parallel** | Low | High | Spurious integration fail | Test failure diff | Bind port `0` or test-group cap. |
| **Unbounded ANSI log in prompt** | Low | High | Token budget waste | Context cap check | Ingest `junit.xml` summary only. |
| **Missing `archive.include` fixture** | Medium | Medium | Replay lane error | File-not-found fail | Declare fixtures in `nextest.toml`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust developers, monorepo maintainers, and CI platform engineers needing isolated test execution, `JUnit XML` flaky tracking, and build-once test archives. |
| **Positioning & Messaging** | `cargo-nextest` positions as a fast, process-per-test Cargo subcommand that isolates static state, filters tests with `-E` expressions, and replays `.tar.zst` archives. |
| **Distribution & Acquisition Channels** | Crates.io (`cargo install cargo-nextest`), GitHub releases (`nextest-rs/nextest`, `cargo-nextest-0.9.154`, `3,472` stars), `nexte.st` docs, and Rust CI templates. |
| **Pricing, Packaging & Monetization** | Open-source dual `MIT` / `Apache-2.0` (`$0` tool cost) supported by Nextest maintainers. Commercial pricing or paid tiers remain `Undisclosed` or absent. |
| **Sales Motion & Adoption Loop** | Teams swap `cargo test` for `cargo nextest run`, commit `.config/nextest.toml` (`--profile ci`, `retries`, `JUnit XML`), and pass `archive.tar.zst` between CI lanes. |
| **Ecosystem, Partnerships & Moats** | Standard `.config/nextest.toml` configs, `nextest-filtering` DSL, `JUnit XML` `<flakyFailure>` tags, and `archive.tar.zst` workflows create deep Rust ecosystem adoption. |
| **Retention, Expansion & Risks** | Silently skipping `///` doctests, OS process spawn overhead on tiny unit tests, and masking races behind high `retries` counts cause false-green verification gaps. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run user-installed `cargo-nextest` cleanly out-of-process from `srx-verify` and `Refinery` (`FF-BLD-002`, `ADR-0001`, `ADR-0006`) without linking test-runner CLI crates into `<50 MB` `srxd`.
* **Zero-lock-in land-and-expand path:** Pair every `cargo nextest run` with mandatory `cargo test --doc` and ingest compact `junit.xml` (with `<flakyFailure>` counts) into `VerificationEnvelope`. Replay `archive.tar.zst` inside `srx-sandbox` (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Boundary messaging:** Keep `cargo-nextest` as the external Rust test-execution engine rather than duplicating Cargo runner internals. Sharbh owns doctest enforcement, secret redaction, and `Refinery` merge gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Dual `MIT` / `Apache-2.0` native Rust test runner with zero external runtime needs on macOS and Linux.
* Process-per-test isolation, `-E` filtersets, structured `JUnit XML` flaky tracking, and `archive.tar.zst` build-once reuse.

### How Sharbh Outperforms or Uses It

* **Default out-of-process `Interop` runner:** `srx-verify` and `Refinery` run `cargo-nextest` externally with zero test-runner crates linked into `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-002`).
* **Mandatory doctest pairing:** Runs `cargo nextest run` beside `cargo test --doc` automatically and records both inside `VerificationEnvelope` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Token-lean JUnit XML and archives:** Parses `junit.xml` into compact failure summaries and passes `archive.tar.zst` across sandboxed lanes without recompiling (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No claiming green Rust verification from `cargo nextest run` without running `cargo test --doc`.
* No megabyte-scale raw ANSI test logs dumped straight into LLM prompts.
* No test-runner CLI internals linked into `<50 MB` idle `srxd`.

---

## Primary Sources

* [nextest-rs/nextest GitHub repository](https://github.com/nextest-rs/nextest)
* [cargo-nextest official documentation](https://nexte.st/)
* [cargo-nextest archive guide](https://nexte.st/docs/features/archiving/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
