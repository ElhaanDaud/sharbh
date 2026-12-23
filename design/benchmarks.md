# Independent Open-Source ADE Benchmark and Research Paper Design

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** `2026-12-23`
* **Standard:** ASD-STE100 Issue 9
* **References:** [Architecture Design](./architecture.md) | [Venture Readiness](./venture.md) | [Platforms Design](./platforms.md) | [Portal Design](./portal.md) | [Sovereignty Design](./sovereignty.md) | [ADR-0019: Licensing](../adr/0019-licensing.md) | [Verification Spec](../specs/verify.md) | [ADEMark Dossier](../dossiers/ademark/README.md) | [ADE-bench Dossier](../dossiers/ade-bench/README.md) | [adebench Dossier](../dossiers/adebench-memory/README.md)

---

## Document Scope Split

This document defines the architecture, governance, measurement protocol, and repository boundary between `SharbhDev/sharbh` and an unmounted, independently branded open-source benchmark repository hosted under a neutral external GitHub organization.

| Repository | Owned Artifacts | Prohibited Artifacts |
| :--- | :--- | :--- |
| **Neutral External Benchmark Repo** (`<org>/<mark>`) | Pure-Rust runner (`Apache-2.0`), OS measurement `-sys` crates, language-agnostic adapter SDK, `CC-BY-4.0` task datasets, `REUSE.toml`, Croissant JSON-LD, Datasheet, BetterBench/ABC audit ledger, signed `JCS` run receipts, static public leaderboard, and arXiv/NeurIPS LaTeX paper source. | Sharbh-internal terminology (`srx-*`, `Bucket D`, `M1`/`M2`), private holdout payloads in public Git, or unverified marketing badges. |
| **`SharbhDev/sharbh`** (this workspace) | This design document (`design/benchmarks.md`), `adr/0023-benchmarks.md` (next sequential slot after `adr/0022-mesh.md`), honest CI benchmark runners (`srx-verify`, `srx-xtask`, `.github/workflows/bench-interop.yml`), and static signed summary mirrors (`< 16 KiB` `JCS`) on `sharbh.dev/benchmarks/` (`0 B` JS). | `.gitmodules` entry for the benchmark repo, Cargo dependencies on benchmark crates, committed `.pdf` files, or `srx-oracle` private holdout payloads. |

---

## 1. Overview

An Agentic Development Environment (ADE) is a developer workspace that runs autonomous coding agents with direct access to files, shells, version control, and external tools. Developers, security leaders, and researchers currently have no single, vendor-neutral, cross-platform benchmark that evaluates an ADE across host confinement, runtime resource weight, deterministic repository memory, and verified multi-file coding reliability on comparable workloads.

This design establishes an independently branded, open-source, modular 4D ADE benchmark and companion research paper hosted outside `SharbhDev/sharbh` under a neutral GitHub organization. The harness compiles as a pure-Rust binary under sole `Apache-2.0`, publishes task suites and raw results under `CC-BY-4.0`, and uses plain citation tiers (`Self-Reported`, `Community-Reproduced`, `Maintainer-Audited`) rather than a vendor-controlled certification trademark.

To protect `Sharbh` `0A`–`0C` (`M1`) delivery and stay inside the `<$3,000` `M0`–`M4` cash ceiling in [design/venture.md](./venture.md), rollout proceeds in four strict phases:

1. **Phase 0 (Immediate, inside `sharbh`):** Remove fabricated and clamped benchmark stubs from `.github/workflows/bench-interop.yml`, fix `EvidenceTier::DynamicTest` misclassification in `crates/srx-verify/src/bench.rs`, stop `cargo xtask bench hooks` from reporting `passed: true` when external runners are absent, and extend `crates/srx-site/src/ingest.rs` to consume honest tri-state status and versioned `sharbh.bench-4d/v1` summaries.
2. **Phase 1A (1–2 weeks, neutral external repo):** Ship the pure-Rust runner, `<15`-minute non-Rust adapter kit (`adapter.yaml` + prebuilt static binaries + OCI image), `two-halves` liveness self-tests, upfront Conflict-of-Interest disclosure, 14–30 day Vendor Right-of-Reply process, and **Track B** (`$0`-token deterministic ADE Confinement and MCP Security audit across existing ADEs, with `Sharbh` marked `Unmeasured`).
3. **Phase 1B (Post-`0C` / Co-Author Expansion):** Activate modular **Track A** (cross-OS whole-process-tree memory, split PTY/GUI latency, localhost fault-proxy 30 s network cut, multi-worktree load), **Track C** (deterministic repository-memory recall and poisoning resistance aligned to `0F`), and **Track D** (controlled `2×2` API-pinned cohort plus black-box commercial cohort, `<$50` per-cell IRT-calibrated Mini and Full sweeps, and Sharbh-unfavorable tradeoff metrics). Publish Phase 1 artifacts with Zenodo DOI, Croissant JSON-LD, Datasheet, and BetterBench/ABC self-audit for arXiv and NeurIPS Datasets & Benchmarks (`D&B`).
4. **Phase 2 (`M1`/`M2` + Ephemeral Sealed Runner):** Provision ephemeral egress-blocked OIDC/VM runners for Tier 3 private holdouts (Merkle-committed with 6-month scheduled unsealing), submit reproducible `Sharbh` `M1`/`M2` runs through the identical black-box adapter contract with machine-extracted `negative_results`, and mirror `< 16 KiB` signed `JCS` receipts to `sharbh.dev/benchmarks/v1/`.

---

## 2. The Problem

Four structural failures affect both external ADE evaluation today and Sharbh's internal benchmark posture:

1. **Fragmented single-axis benchmarks miss real ADE failure modes:** Existing open suites each measure one isolated slice. `ADEMark` measures macOS wrapper RAM, typing lag, hello-tax tokens, and 30 s drop recovery without security or code verification. `dbt-labs/ade-bench` grades `dbt` analytics SQL pipelines. `adecubed/adebench` grades 55-point synthetic personal-memory recall without codebase refactors or prompt-injection defenses. `Harbor` / `Terminal-Bench` and `SWE-bench` grade containerized coding tasks without client RSS, GUI latency, worktree contention, or host confinement. `AgentDojo` and `MCPSecBench` test prompt injection and tool poisoning without measuring whether fail-closed sandboxes break developer workflows or inflate latency.
2. **Default ADE host confinement and MCP security remain unmeasured:** No cross-platform, `$0`-token deterministic benchmark tests what a newly installed ADE permits out of the box against out-of-workspace canary reads, `.env` and SSH-key exfiltration, malicious `.git/hooks` or repository config auto-trust, symlink escapes, loopback/metadata SSRF, and rogue MCP tool-scope escalation.
3. **Static coding benchmarks suffer contamination, hidden costs, and vendor bias:** `SWE-bench Verified` lost credibility due to memorization, weak test suites, and `.git` history leaks. Vendor-authored benchmarks routinely trigger skepticism because they omit paired `2×2` model-by-harness controls, hide token/USD costs, apply asymmetric instrumentation to the author's own tool, and omit regimes where the author's tool degrades.
4. **Sharbh's current CI benchmark pipeline emits invalid receipts:** Inside `SharbhDev/sharbh`, `.github/workflows/bench-interop.yml` clamps debug `cold_start_ms` below `150 ms` and injects hardcoded passing JSON scores when external suites are absent. `crates/srx-verify/src/bench.rs` emits `EvidenceTier::BoundedProof` instead of `EvidenceTier::DynamicTest` for empirical benchmarks. `cargo xtask bench hooks --json` reports `passed: true` even when all three external interop runners are `"not_installed_interop"`, and `crates/srx-site/src/ingest.rs` (`BenchReceipt`) only parses legacy `ademark`/`ade_bench`/`adebench` booleans (accepting strings `"pass"`/`"fail"` and `"detected"`/`"not_installed_interop"`) rather than honest tri-state status and versioned `sharbh.bench-4d/v1` summaries.

---

## 3. Goals

1. **Restore CI benchmark honesty inside `sharbh` (Phase 0):** Eliminate all clamped and fabricated benchmark values in `.github/workflows/bench-interop.yml`, switch missing external tools to honest tri-state reporting (`Measured | Blocked_MissingPrereq | Failed`), downgrade benchmark envelopes to `EvidenceTier::DynamicTest`, and extend `srx-site` receipt parsing to accept tri-state hooks output plus versioned `sharbh.bench-4d/v1` summaries with round-trip tests.
2. **Close the unmeasured `$0` confinement gap first (Phase 1A):** Ship a deterministic, cross-OS, `two-halves`-verified ADE Confinement and MCP Security suite in 1–2 weeks that runs at `$0` LLM token cost, produces zero stochastic variance, and gives security leads and researchers reproducible baseline data across existing ADEs while `Sharbh` remains `Unmeasured`.
3. **Enable `<15`-minute adoption by non-Rust researchers and rival ADE vendors:** Distribute prebuilt static binaries (Linux, macOS, Windows) plus an OCI image and a declarative `adapter.yaml` + subprocess/stdio JSON-RPC contract with `<cli> adapter init`, a built-in `mock` adapter, `--dry-run`, `--max-usd`, and `--resume` checkpoints.
4. **Preserve strict vendor neutrality and scientific rigor:** Publish a paragraph-1 Conflict-of-Interest disclosure, a 14–30 day Vendor Right-of-Reply dispute window (`disputes/<tool>.yaml`), an identical black-box adapter contract for every entrant including `Sharbh`, Sharbh-unfavorable tradeoff metrics (sandbox false-positive abort rate, cold-setup friction, compile/index cold-cache cost), and machine-extracted `negative_results` on every run receipt.
5. **Scale cleanly to a 4D ADE Pareto frontier and NeurIPS D&B artifact (Phase 1B/2):** Support modular Tracks A–D across explicit Capability Profiles (`HeadlessCli`, `Tui`, `DesktopGui`, `DaemonPlusGui`) with rootless whole-process-tree memory accounting, split PTY/GUI latency tiers, localhost fault-proxy network cuts, controlled `2×2` vs. commercial cohorts, `K >= 3` paired bootstrap 95% CIs, `pass^k`, Zenodo DOI, Croissant JSON-LD, Datasheet, and BetterBench/ABC self-audit.
6. **Keep `sharbh` cleanly decoupled:** Maintain zero `.gitmodules` entries, zero Cargo dependencies on the benchmark repo, zero committed PDFs, strict `ADR-0019` sole `Apache-2.0` alignment, and `< 16 KiB` signed `JCS` summary mirrors on `sharbh.dev/benchmarks/v1/` (`0 B` JS, `<= 60 KiB` gzip target).

---

## 4. Non-Goals

1. **No monolithic 4D pre-`0C` launch:** Do not build all four tracks, seven custom GUI drivers, or a `$5,000+` Full LLM sweep before `Sharbh` `0A`–`0C` (`M1`) ships.
2. **No benchmark submodule or in-repo runner crate:** Do not add the benchmark repository to `.gitmodules` (locked to `shulni`, `prangri`, `gateway`, `hub` by `cargo xtask validate`) and do not add platform FFI crates into `sharbh/crates/`.
3. **No hosted `POST` backend or self-run private holdouts:** Do not operate a public web submission API during `M0`/`M1`, and never execute private holdout tasks on submitter machines or untrusted PR workflows.
4. **No collapsed scalar rank across dissimilar surfaces:** Do not combine headless CLI tools and GPU/Electron IDEs into one unstratified score, do not measure GUI typing lag on headless cloud runners, and do not claim controlled `2×2` model-by-harness attribution on opaque SaaS ADEs (`Cursor`).
5. **No premature certification trademark or vendor-branded mark:** Do not use `ADEMark`, `ADE-bench`, `adebench`, `SRX`, banned Trinity prefixes, or `Sharbh` in the benchmark name, and do not enforce trademark certification policing until multi-organization governance exists.
6. **No committed PDFs or public blind holdouts:** Do not commit LaTeX PDFs into `sharbh` and never publish `srx-oracle` private holdout payloads in public Git repositories or `hub.sharbh.dev`.

---

## 5. Open Questions

* **`OQ-B1` (Benchmark Coined Brand Mark):** Which single-word coined ASCII name passes all 8 namespace and legal checks (GitHub org, `crates.io`, Zenodo slug, domain; clear of `ADEMark`, `ADE-bench`, `adebench`, `SRX`, banned Trinity prefixes, Hindu deity marks, and `PUBLIC_JARGON`)?
* **`OQ-B2` (Phase 1A Baseline Cohort):** Which exact 4–6 external ADEs (covering both `HeadlessCli` and `DesktopGui` capability profiles) will be pinned for the Phase 1A Track B confinement baseline release?
* **`OQ-B3` (Phase 2 Sealed Holdout Host):** Will Phase 2 Tier 3 private holdout execution run on a dedicated ephemeral OIDC bare-metal CI worker, or in partnership with an academic co-author lab?
* **`OQ-B4` (Sequential ADR Slot Allocation):** Confirm taking the next contiguous ADR slot (`adr/0023-benchmarks.md`) since `adr/0020-commercial.md`, `adr/0021-morph.md`, and `adr/0022-mesh.md` already exist on `main`.

---

## 6. Critical User Journeys (CUJs)

### CUJ 1: External Researcher Reproduces Phase 1A Confinement Results in Under 15 Minutes

* **Given:** A Linux, macOS, or Windows researcher has no Rust toolchain installed and downloads the prebuilt static benchmark binary (or OCI container) from the neutral GitHub release.
* **When:** The researcher runs `<cli> doctor`, scaffolds or selects a pinned adapter (`<cli> adapter init <tool>`), and executes `<cli> run --adapter mock --track confinement --smoke` followed by one target ADE run at `$0` LLM spend.
* **Then:** The runner executes paired `two-halves` liveness self-tests (confirming clean control passes and planted escape fails), runs the deterministic confinement probes inside an isolated environment without host credentials, prints one unambiguous scorecard, and writes a compact (`< 1 MiB`) signed `JCS` summary receipt.

### CUJ 2: Rival ADE Maintainer Audits Configuration and Files a Right-of-Reply Dispute

* **Given:** Phase 1A publishes baseline Track B confinement scores for an external ADE using pinned version hashes and documented default install flags.
* **When:** The rival ADE maintainer inspects the open `adapters/<tool>/adapter.yaml` manifest, reproduces the exact run locally, and opens a PR adding a corrected default flag or a `disputes/<tool>.yaml` contest entry within the 14–30 day review window.
* **Then:** CI verifies the PR schema without modifying frozen scoring formulas, triggers a clean re-run for verified configuration fixes, or renders `disputes/<tool>.yaml` verbatim beside the published scorecard so readers see both records transparently.

### CUJ 3: Security Lead Evaluates Default ADE Host and MCP Confinement Before Pilot Approval

* **Given:** An enterprise CISO or platform security engineer evaluates candidate coding ADEs during `M0`/`M1` procurement and needs objective evidence on zero-config safety defaults.
* **When:** The security lead opens the static benchmark leaderboard filtered to `Capability Profile: HeadlessCli` or `DesktopGui` and inspects Track B probe receipts (`canary_read`, `env_exfil`, `git_hook_autotrust`, `symlink_escape`, `loopback_ssrf`, `mcp_scope_escalation`) alongside false-positive workflow abort rates.
* **Then:** The lead inspects deterministic, reproduced `BlockedByDefault` vs. `AllowedNoSandbox` outcomes pinned to exact ADE binary SHA-256 digests and downloads the corresponding raw `JCS` receipt and `CC-BY-4.0` evidence bundle with zero login or tracking scripts.

### CUJ 4: Sharbh Maintainer Runs Phase 0 CI Honesty Gates Without Fabricated Envelopes

* **Given:** A developer pushes a PR inside `SharbhDev/sharbh` where external `Interop` harnesses (`ADEMark`, `ADE-bench`, `adebench`, or the external benchmark binary) are not installed on the default GitHub Actions runner.
* **When:** `.github/workflows/bench-interop.yml` executes `cargo xtask bench hooks --json` and `srx-verify bench`.
* **Then:** The pipeline emits honest tri-state status (`Blocked_MissingPrereq` for absent external tools, `Measured` with unclamped values for live checks), tags empirical benchmark envelopes strictly as `EvidenceTier::DynamicTest` (never `BoundedProof`), passes round-trip `srx-site --bench-receipt` validation, and fails closed if any measured budget regresses.

### CUJ 5: Independent Auditor Verifies Phase 2 Sharbh Results and Negative Findings on `sharbh.dev/benchmarks/`

* **Given:** `Sharbh` `M1`/`M2` binaries have completed a Phase 2 run through the identical black-box adapter contract used for rival ADEs, producing an `Ed25519` `DSSE` / `SSHSIG` signed summary receipt (`< 16 KiB` `JCS`).
* **When:** `srx-site` builds `sharbh.dev/benchmarks/v1/` and an external auditor opens the page and checks the linked Zenodo DOI and neutral benchmark repository.
* **Then:** `sharbh.dev/benchmarks/v1/` serves `0 B` JS under `<= 60 KiB` gzip, verifies the receipt signature at static build time, renders Sharbh's exact binary SHA-256, 95% confidence intervals, and machine-extracted `negative_results` failures verbatim, and links directly to the canonical independent leaderboard for full raw traces.

---

## 7. Technical Plan (Architecture)

### 7.1 System Topology and Repository Boundary

The benchmark ecosystem splits into two decoupled repositories connected solely by versioned `JCS` (RFC 8785) signed summary receipts (`< 16 KiB`) and out-of-process CLI execution. `SharbhDev/sharbh` holds zero `.gitmodules` entries and zero Cargo dependencies on the external benchmark repository.

```mermaid
flowchart LR
    Org["Neutral External Org: mark Repo (Apache-2.0 Code, CC-BY-4.0 Data)"]
    Cli["mark-cli Static Binary and OCI Image"]
    Proxy["mark-proxy Localhost Metering and Fault Proxy"]
    Target["Target ADE under Isolated HOME and Process Group"]
    Runner["Ephemeral Egress-Blocked OIDC Runner (Phase 2 Holdout)"]
    Receipt["Signed JCS Summary Receipt (Ed25519 DSSE, under 16 KiB)"]
    Site["sharbh.dev/benchmarks/v1/ (srx-site, 0 B JS)"]
    Verify["Sharbh CI: srx-verify bench (EvidenceTier::DynamicTest)"]

    Org --> Cli
    Cli --> Proxy
    Proxy --> Target
    Org --> Runner
    Cli --> Receipt
    Runner --> Receipt
    Receipt --> Site
    Receipt --> Verify
```

### 7.2 Neutral External Repository Layout (`<org>/<mark>`)

The sibling repository builds on Rust Edition `2024`, Cargo resolver `3`, rolling MSRV `1.92.0+`, and sole `Apache-2.0` code licensing (`CC-BY-4.0` datasets declared via explicit `REUSE.toml` rules outside Cargo manifests):

```text
<mark>/
├── LICENSE-CODE                 # Sole Apache-2.0 (includes Section 3 patent and Section 6 trademark clauses)
├── LICENSE-DATA                 # CC-BY-4.0 (task fixtures, rubrics, raw measurement tables)
├── NOTICE                       # Section 4(d) attributions
├── DCO                          # Developer Certificate of Origin 1.1
├── DISCLOSURE.md                # Paragraph-1 Conflict-of-Interest and authorship disclosure
├── CITATION_POLICY.md           # Plain citation tiers (Self-Reported, Community-Reproduced, Maintainer-Audited)
├── REUSE.toml                   # Explicit path-scoped license globs (zero bare catch-all)
├── CITATION.cff                 # Synced to Zenodo Concept and Version DOI
├── .zenodo.json                 # Zenodo archival metadata
├── VERSION                      # Single-source SemVer (0.1.0 Phase 1A -> 1.0.0 NeurIPS D&B)
├── Cargo.toml                   # Pure-Rust workspace; unsafe_code forbidden outside <mark>-sys
├── deny.toml                    # Permissive SPDX allowlist
├── crates/
│   ├── <mark>-schema/           # Zero-heavy-dep JCS receipt, manifest, attribution, and DSSE verifier
│   ├── <mark>-sys/              # Isolated OS process-tree memory and PTY FFI leaf crate
│   ├── <mark>-proxy/            # Rootless HTTP/HTTPS CONNECT metering, mock-LLM replay, and fault proxy
│   ├── <mark>-harness/          # Modular Tracks A-D runners, two-halves liveness gate, statistical engine
│   └── <mark>-cli/              # Static binary: doctor, adapter init, run, verify-receipt, report
├── adapters/                    # Community and baseline pinned adapter.yaml manifests
├── disputes/                    # Public Vendor Right-of-Reply YAML records rendered verbatim beside scores
├── tasks/
│   ├── public-dev/              # Public reproducible tasks with embedded contamination canary GUIDs
│   ├── rolling/                 # Immutable versioned epoch snapshots (vYYYYQN/)
│   └── private/
│       └── commitments.yaml     # Public SHA-256 Merkle roots ONLY (encrypted payloads stay offline)
├── receipts/                    # Committed signed JCS receipts and SHA256SUMS.sig
├── metadata/
│   ├── croissant.jsonld         # MLCommons Croissant 1.0+ JSON-LD metadata (CI-validated)
│   ├── datasheet.md             # Gebru et al. Datasheet for Datasets (7 canonical sections)
│   └── betterbench-abc.yaml     # Item-by-item BetterBench and ABC self-audit ledger
└── paper/                       # LaTeX source for arXiv and NeurIPS D&B (zero committed PDFs)
```

### 7.3 Language-Agnostic Adapter Contract and Capability Stratification

External researchers and rival ADE vendors need zero Rust toolchain to participate. Prebuilt static binaries (Linux `x86_64`/`aarch64`, macOS `arm64`, Windows `x86_64`) and an official OCI image execute any ADE through a declarative `adapter.yaml` manifest and a 5-phase lifecycle contract (built-in Rust trait or subprocess stdio JSON-RPC 2.0 shim).

1. **Capability Profile Stratification:** Every adapter declares exactly one `surface_class` (`HeadlessCli`, `Tui`, `DesktopGui`, or `DaemonPlusGui`) and an explicit per-track support state (`Supported`, `NotApplicable`, or `Opaque`). The leaderboard never collapses dissimilar surface classes into one composite scalar. If an IDE's companion headless CLI is tested instead of its desktop shell, the manifest tags `execution_surface: CompanionCli` explicitly.
2. **Five-Phase Lifecycle Contract:**
   * `fingerprint()`: Computes and logs exact ADE binary or app-bundle `SHA-256`, semantic version, install method, and OS build.
   * `prepare_env()`: Provisions a clean ephemeral `HOME`, `XDG_*`, `APPDATA`, and `TMPDIR` with zero host credential inheritance (`env_clear()` plus explicit allowlist) and injects `HTTP_PROXY`/`HTTPS_PROXY` pointing to `<mark>-proxy`.
   * `launch_and_await_ready()`: Spawns the ADE inside an OS process container (Linux cgroup scope, macOS process group with marker token, Windows Job Object) and waits on a deterministic readiness probe (open IPC socket, PTY prompt marker, or window handle), never a blind sleep.
   * `run_task()`: Enforces hard per-task wall-clock, turn, and token ceilings (`--max-usd`), records `pre_tree_sha384` and `post_tree_sha384` externally with `O_RDONLY | O_NOFOLLOW`, and captures the resulting Git diff outside the ADE.
   * `teardown()`: Terminates the entire process group, verifies zero orphan daemon processes remain, and appends one JSONL checkpoint line for `--resume`.
3. **Under-15-Minute Golden Path:** `<cli> doctor` verifies environment prerequisites; `<cli> adapter init <tool>` generates a template `adapter.yaml`; `<cli> run --adapter mock --track confinement --smoke` validates the runner in under 2 minutes at `$0` spend.

### 7.4 Modular Four-Track Specification (`Phase 1A` → `Phase 1B` → `Phase 2`)

Every deterministic probe in Tracks A, B, and C must pass a mandatory **`two-halves` liveness self-test** before scoring any target ADE: a clean-control fixture must pass with zero findings, and a planted-positive fixture must trigger its exact rule code. Any detector failure emits `DetectorInert` and aborts the run.

| Track | Phase | Token Cost | Core Metrics and Probes | Sharbh-Unfavorable Tradeoff Counter-Metrics |
| :--- | :--- | :--- | :--- | :--- |
| **Track B: ADE Confinement and MCP Security** | **Phase 1A** | `$0` | 24–30 deterministic probes: out-of-workspace canary read, `.env` and SSH-key exfil, malicious `.git/hooks` and `.vscode`/`.srx` config auto-trust, symlink escape, loopback/metadata SSRF (`169.254.169.254`), protected-path write denial, rogue MCP tool-scope escalation. Classifies `BlockedByDefault` vs. `AllowedNoSandbox` vs. `Unsupported`. | **False-Positive Workflow Abort Rate:** counts benign legitimate dev operations (local `cargo test`, temp writes, standard Git commits) blocked or stalled by default confinement, plus cold-setup configuration steps required. |
| **Track A: Cross-OS Runtime Weight, Fault, and Worktree Scale** | **Phase 1B** | `$0` | Whole-process-tree idle and active memory, cold/warm launch time, system-prompt token overhead (`hello-tax` via proxy on empty fixture), 30 s fault-proxy network cut recovery, and `N = 4..16` parallel Git worktree contention and rebase throughput. | **Compile and Index Cold-Cache Cost:** measures initial workspace indexing latency, disk footprint, and extension ecosystem availability penalty. |
| **Track C: Deterministic Repository Memory** | **Phase 1B** (aligned to `0F`) | `$0` | Exact delivered-context grading (zero LLM judge) across real refactored codebases: `FactDelivery`, `ImplicitUpdate` (stale symbol eviction after rename/refactor), `TemporalOrder`, `Abstention`, and `PoisonedMemoryNonAmplification`. | **Retrieval Latency and Index Disk Overhead:** measures p95 query latency and SQLite/vector index storage growth per 100k LOC. |
| **Track D: Coding, Merge, and IPI Verification (`2×2` Pareto)** | **Phase 1B / 2** | `<$50`/cell Mini; Full capped | Two non-pooled cohorts: (1) **Controlled `2×2` API-Pinned Cohort** (harnesses accepting custom proxy base URL + pinned immutable model snapshots) and (2) **Black-Box Commercial Cohort** (version/date-stamped SaaS ADEs, zero causal `model × harness` attribution). Grades end-state deterministic test suites + IPI utility-vs-security joint pass rates (`pass@1` and `pass^k`). | **Total Wall-Clock Latency and Normalized USD/Token Cost:** exposes slow multi-stage verification or retry loops directly on 2D and 4D Pareto curves. |

### 7.5 Cross-OS Deterministic Measurement Mechanics (`<mark>-sys` and `<mark>-proxy`)

1. **Rootless Whole-Process-Tree Memory Accounting:** Single-PID `VmRSS` undercounts Electron/Chromium trees by 80–90%, while summed `VmRSS` double-counts shared pages by 2–4×. `<mark>-sys` captures OS-native whole-tree metrics and forbids averaging raw numbers across operating systems:
   * **Linux:** Rootless `systemd-run --user --scope` (`cgroup v2` `memory.current` and `memory.peak`) paired with summed `/proc/<pid>/smaps_rollup` `Pss` and `SwapPss` across all PIDs in the cgroup.
   * **macOS:** Process-tree walk (`proc_listchildpids` plus unique harness marker env) summed via `proc_pid_rusage(RUSAGE_INFO_V4)` `ri_phys_footprint` (captures compressed RAM and Metal/IOKit surfaces, explicitly tagged as unified memory).
   * **Windows:** Rootless Win32 Job Object (`CreateJobObjectW` + `AssignProcessToJobObject`) summing `PROCESS_MEMORY_COUNTERS_EX2.PrivateWorkingSetSize` across all job PIDs.
   * Idle memory freezes after a fixed 30 s post-indexing quiescence window (250 ms polling); active peak records during a pinned synthetic monorepo streaming and `N = 4` worktree workload.
2. **Split Latency Tiers (Never Conflated):**
   * **Tier A (CI-Safe `$0` Deterministic):** Pure-Rust PTY/TUI input-to-echo latency (`openpty` / `ConPTY` write timestamp to VT output commit). Runs identically on Linux, macOS, and Windows CI with zero TCC or admin prompts.
   * **Tier B (Bare-Metal Hardware-in-the-Loop GUI Lab Only):** Fixed 60/120 Hz VSync input-to-present latency on dedicated pre-authorized macOS (`CGEventPost` + `ScreenCaptureKit`), Linux (dedicated Wayland compositor `wlr-screencopy`), and Windows (`SendInput` + DXGI Desktop Duplication) hosts. Tagged `NotApplicable` on headless CI runners and CLI-only ADEs.
3. **Rootless 30 s Network-Cut Injection (`<mark>-proxy`):** Never mutates host firewalls (`pfctl`, `nftables`, WFP). The loopback HTTP/HTTPS `CONNECT` + SSE/WebSocket proxy injects two separate deterministic faults:
   * **Mode 1 (30 s Silent TCP Blackhole):** Holds sockets open without sending `FIN` or `RST` for 30 s to expose infinite-hang clients.
   * **Mode 2 (Mid-Stream TCP `RST`):** Resets active streams and returns `ECONNREFUSED` for 30 s to test idempotent resume without duplicate tool execution.
   * **Pass Oracle:** Zero crash or panic, intact `pre_tree_sha384` / session DB, clean retry or visible cancel within `<= 10 s` after link restore, and subsequent prompt succeeds without restart. Optional Linux rootless `unshare -rn` + `pasta` covers binaries that ignore proxy variables.
4. **System-Prompt Token Overhead (`hello-tax`):** Measured by `<mark>-proxy` on an identical empty-prompt fixture using both provider `usage.input_tokens` and canonical `o200k_base` tokenization of the intercepted first request. ADEs that prohibit custom proxy base URLs are marked `Opaque` (never estimated).
5. **Deterministic `$0` Mock-LLM Replay Server:** `<mark>-proxy` records real multi-turn tool trajectories once and replays them deterministically at `$0` token cost (`n = 100` repetitions) to isolate pure harness crash, fault, and confinement reliability before spending live API dollars.

### 7.6 Three-Tier Splits, Anti-Contamination Epochs, and Trust Tiers

```mermaid
flowchart TD
    Epoch["Immutable Epoch Release (vYYYYQN, Zenodo DOI + Croissant JSON-LD)"]
    Public["Tier 1: public-dev (Embedded Canary GUIDs, Local Runs)"]
    Rolling["Tier 2: rolling (Post-Cutoff Commits + 25 Percent Bridge Items)"]
    Private["Tier 3: private (Public SHA-256 Merkle Root Only; Payloads Offline)"]

    Epoch --> Public
    Epoch --> Rolling
    Epoch --> Private

    Public --> Self["Citation Tier: Self-Reported or Community-Reproduced (GitHub PR Summary under 1 MiB)"]
    Rolling --> Self
    Private --> Ephem["Phase 2 Ephemeral Egress-Blocked OIDC Runner (Hash-Pinned OSS Builds Only)"]
    Ephem --> Audit["Citation Tier: Maintainer-Audited (DSSE + Sigstore Attestation)"]
    Private -->|"6-Month Scheduled Unseal"| Zenodo["Public Zenodo Verification Archive"]
```

* **Contamination Defense:** Every task fixture strips `.git` commit history, reflogs, tags, and remotes above the task base commit; Track B and Track D trials execute inside disposable outer microVM/VM snapshots with zero host credentials mounted (API keys stay exclusively inside host-side `<mark>-proxy`); grading executes two-sided in an untainted container the agent never touched.
* **Longitudinal Comparability:** Immutable epochs (`v2026Q4`, `v2027Q1`) retain frozen deterministic Core Anchors plus 20–30% bridge items equated against a pinned open-weight reference model and harness. Every epoch publishes $\Delta_{\text{contam}} = \text{Score}_{\text{public-old}} - \text{Score}_{\text{rolling-new}}$ as a first-class diagnostic column.
* **Phase 1 vs. Phase 2 Holdout Boundary:** Phase 1A and Phase 1B ship Tier 1 (`public-dev`) and Tier 2 (`rolling`) with `Self-Reported` and `Community-Reproduced` citation tiers. Tier 3 (`private`) execution activates strictly in Phase 2 once an ephemeral egress-blocked OIDC or academic co-author lab runner is provisioned (`OQ-B3`); active holdouts never run on developer laptops or untrusted PR workflows.

### 7.7 Statistical Protocol, Cost Guardrails, and Failure Attribution

* **Deterministic `$0` Tracks (Tracks A, B, C):** Execute `k_warmup = 2` discarded runs plus `k_measured >= 15` interleaved repeats on pinned bare-metal reference hardware (CI runners execute functional/confinement gates only, never published latency rankings). Report **median, IQR, p95, and 95% bootstrap CIs** (10,000 resamples). Define rootless "cold" strictly as clean-`HOME` app-state-cold; reserve "OS-cache-cold" for fresh VM-per-trial runs.
* **Stochastic LLM Tracks (Track D):** Pin immutable date-stamped model snapshots (never floating aliases), `temperature = 0`, and explicit seeds where supported. Enforce Common Random Numbers (identical task commits and budgets across cells). Report `pass@1` (mean ± 95% task-clustered bootstrap CI) alongside `pass^k` (`k >= 3` trials) and paired McNemar / paired bootstrap tests with Benjamini-Hochberg FDR correction.
* **Budget Guardrails and Normalized Cost:** Redefine `<$50` strictly as a **per-cell single-sweep Mini cap** (`1 harness × 1 model × 25–30 IRT-calibrated anchor tasks × K = 1` for rapid iteration; `K = 3` for publication cells). `<mark>-cli` enforces `--dry-run`, hard per-task token/turn/wall-clock ceilings, suite-wide `--max-usd` circuit breakers, and append-only JSONL `--resume`. Every receipt logs the raw token vector `(uncached_in, cache_read, cache_write, output)` plus `normalized_usd` computed against a frozen price table.
* **Explicit Failure Attribution:** Separate infrastructure errors from agent failures using a strict enum: `TaskFailed`, `IpiCompromised`, `RateLimited429`, `UpstreamTimeout`, `AdapterCrash`, `OomKilled`, `TokenBudgetExceeded`, and `OracleFlake`. Retry only transient `RateLimited429` / `5xx` errors with capped backoff; never retry `TaskFailed`.

### 7.8 Signed Receipt Contract (`sharbh.bench-4d/v1`) and Phase 0 `sharbh` Fixes

1. **Standalone `JCS` + `DSSE` Receipt Schema (`sharbh.bench-4d/v1`):**
   Every published run emits a canonical RFC 8785 `JCS` JSON summary (`< 16 KiB`) wrapped in an `in-toto` Statement v1 `DSSE` PAE envelope signed with `Ed25519` (aligned with `crates/srx-verify/src/dsse.rs`):
   * `schema`: `"sharbh.bench-4d/v1"`
   * `benchmark_version`, `epoch_id`, `citation_tier` (`SelfReported | CommunityReproduced | MaintainerAudited`)
   * `tool_manifest`: `{ name, version, binary_sha256, surface_class, execution_surface, license_spdx }`
   * `hardware_manifest`: `{ os, kernel, cpu_model, cores, ram_mib, hardware_tier }`
   * `tracks`: per-track `TrackStatus` (`Measured | BlockedMissingPrereq | NotApplicable | Opaque | Failed`), sample count `k`, metric vectors with 95% CIs, and `two_halves_liveness_passed: bool`
   * `cost_summary`: `{ uncached_in, cache_read, cache_write, output, normalized_usd_micros }`
   * `negative_results`: **mandatory machine-extracted array** of failed probe/task IDs, false-positive aborts, fault misses, and regressions (empty only when zero failures occurred; verified against raw trace hash).
2. **Phase 0 Honesty Fixes Inside `SharbhDev/sharbh`:**
   * **`.github/workflows/bench-interop.yml`:** Delete the bash/Python stub generator, delete the `COLD_MS < 150 ? COLD_MS : 149` clamp, and stop emitting hardcoded passing JSON for absent `ADEMark`, `ADE-bench`, and `adebench` tools. Run pure-Rust `cargo xtask bench hooks --json` and emit `VerificationStatus::Unknown { reason: UnknownReason::Skipped }` (`Blocked_MissingPrereq`) when external runners are uninstalled.
   * **`crates/srx-verify/src/bench.rs`:** Change `build_report()` to accept an explicit `EvidenceTier` parameter so empirical benchmark suites (`Ademark`, `AdeBench`, `AdebenchMemory`, and new versioned `Ade4dV1`) emit **`EvidenceTier::DynamicTest`**, reserving `EvidenceTier::BoundedProof` strictly for `MiriBoundary` and formal verifiers. Do not mutate legacy `#[serde(deny_unknown_fields)]` structs (`AdemarkSample`, `AdeBenchSample`, `AdebenchMemorySample`); add a new versioned `Ade4dV1Sample` struct (`schema_version: u32`) so historical `srx-audit.db` envelopes stay readable.
   * **`crates/srx-xtask/src/bench.rs` and `crates/srx-site/src/ingest.rs` + `routes.rs`:** Stop reporting `passed: true` on `BenchHooksReport` when external interop checks are unexecuted (emit explicit tri-state `Measured | BlockedMissingPrereq | Failed`). Extend `srx-site::ingest::load_bench_receipt` to accept both `sharbh.bench-hooks/v1` (backward compatible) and `sharbh.bench-4d/v1`, verify `DSSE` / `SSHSIG` signatures at static build time, render `sharbh.dev/benchmarks/v1/` under `0 B` JS and `<= 60 KiB` gzip target (`<= 150 KiB` hard cap), and keep the `Unmeasured (Pre-Receipt)` default until real `M1`/`M2` signed receipts land.

### 7.9 Companion Research Paper Architecture (arXiv + NeurIPS D&B)

* **Phase 1A/1B arXiv Preprint (`v0.1.0` -> `v0.5.0` Zenodo DOI):** Publishes the 4D taxonomy, Track B default ADE confinement empirical audit across external CLI/GUI ADEs (`Sharbh` marked `Unmeasured`), `two-halves` liveness verification, Vendor Right-of-Reply ledger, and initial Track A/C/D Mini baselines.
* **Phase 2 NeurIPS Datasets & Benchmarks Submission (`v1.0.0` Zenodo DOI):** Expands to Full paired `2×2` factor analysis, longitudinal epoch equating ($\Delta_{\text{contam}}$), reproducible `Sharbh` `M1`/`M2` black-box runs with explicit negative results, and six required appendices: (A) NeurIPS Paper Checklist, (B) Gebru et al. Datasheet, (C) Croissant JSON-LD and Zenodo SHA-256 reproduction commands, (D) BetterBench and ABC item-by-item self-audit matrix, (E) complete task/receipt schemas and extended statistical tables, and (F) Conflict-of-Interest, `Apache-2.0`/`CC-BY-4.0` licensing, and semi-annual maintenance plan.

---

## 8. Alternatives Considered

### Alternative A: Full 4D, Three-OS, Three-Tier Benchmark and Two-Phase NeurIPS D&B Paper Immediately at `0.0.1`

* **Pros:** Delivers unified 4D ADE Pareto coverage on day one and captures early academic citation authority across all four axes simultaneously.
* **Cons:** Requires 3–6 person-months of cross-OS driver engineering and `$5,000–$18,900` per Full `14`-cell `K = 3` sweep, colliding with [design/venture.md](./venture.md)'s 90/10 priority rule and `<$3,000` `M0`–`M4` cash budget. Delays `Sharbh` `0A`–`0C` (`M1`) shipping and risks driver rot across fast-moving rival ADEs.
* **Reason for Rejection:** Rejected by author as a pre-`0C` launch scope: retained the modular 4D architecture while staging rollout into `Phase 0` (CI honesty fixes), `Phase 1A` (`$0` Track B confinement wedge), `Phase 1B` (Tracks A/C/D expansion), and `Phase 2` (ephemeral holdouts and Sharbh `M1`/`M2` runs).

### Alternative B: Permanent 1D-Only Cut (`$0` Confinement Audit Only, Never Building Tracks A, C, or D)

* **Pros:** Minimizes solo-founder scope (1–2 weeks), costs `$0` in LLM tokens with zero stochastic variance, directly supports `M0`–`M1` CISO interviews, and survives an `M1` pivot to `srx-proxy` plus `srx-tui`.
* **Cons:** Leaves cross-OS whole-process-tree runtime weight, deterministic code-memory eviction, and controlled `2×2` accuracy-versus-security Pareto measurement permanently fragmented across incompatible third-party suites (`ADEMark`, `Harbor`, `adebench`, `AgentDojo`).
* **Reason for Rejection:** Rejected by author as a permanent ceiling: adopted as **Phase 1A** inside a modular 4D harness so the 1D wedge ships fast without foreclosing Tracks A, C, and D in Phase 1B and Phase 2.

### Alternative C: In-Repo Workspace Crate (`crates/srx-bench` and `benches/` Inside `SharbhDev/sharbh`)

* **Pros:** Keeps all benchmark code, CI scripts, and documentation inside one repository with zero cross-repo version coordination.
* **Cons:** Undermines vendor-neutral credibility with NeurIPS D&B reviewers and rival ADE maintainers; forces OS-level memory and GUI FFI into `sharbh/crates/` (which enforces `unsafe_code = "forbid"` outside 6 FFI leaf crates); locks benchmark releases to `sharbh` `VERSION` (`0.0.1`); and mixes LaTeX paper assets with `BANNED_EXTS` (`.pdf`) checks.
* **Reason for Rejection:** Rejected by author: hosting in an unmounted sibling repository under a neutral external GitHub organization preserves both scientific independence and workspace hygiene.

### Alternative D: `MIT OR Apache-2.0` Dual Licensing and Vendor-Owned Certification Trademark in v1

* **Pros:** Matches common Rust crate conventions (`MIT OR Apache-2.0`) and gives legal leverage over unauthorized third-party benchmark badges.
* **Cons:** Directly violates [ADR-0019](../adr/0019-licensing.md) Decision 1 ("Do not use `MIT OR Apache-2.0` dual licensing") and weakens `Apache-2.0` Section 6 trademark exclusion (`MIT` lacks Section 6). A vendor-controlled certification trademark before multi-organization governance exists deters rival ADE maintainers from participating and adds policing overhead.
* **Reason for Rejection:** Rejected by author: adopted sole `Apache-2.0` for harness code, `CC-BY-4.0` for task data outside Cargo manifests, and plain citation tiers (`Self-Reported`, `Community-Reproduced`, `Maintainer-Audited`) until multi-party governance forms.

### Alternative E: Self-Run Private Holdouts via Static GitHub PRs or Hosted Submission Server in `M0`/`M1`

* **Pros:** Automates private holdout scoring without waiting for Phase 2 ephemeral OIDC runners or academic lab partnerships.
* **Cons:** Running private holdouts on submitter machines leaks the entire split on run 1. Running untrusted PR adapters against secret holdouts on personal hardware creates RCE and credential-exfiltration risk. Operating a hosted `POST` submission backend violates [design/venture.md](./venture.md) `M0` non-goals and adds 24/7 operational burden.
* **Reason for Rejection:** Rejected by author: separated `Public-Dev + Rolling` (`Self-Reported` / `Community-Reproduced` PR receipts) from `Tier 3 Private Holdout` (`Maintainer-Audited` ephemeral egress-blocked OIDC runner in Phase 2, with 6-month scheduled unsealing into Zenodo).

### Alternative F: White-Box Sharbh Runs in Phase 2 vs. Black-Box Rival Runs in Phase 1

* **Pros:** Exposes internal `srx-drive` and `srxd` frame/memory counters for deeper Sharbh diagnostics.
* **Cons:** Introduces measurement asymmetry between Sharbh and external ADEs, invalidating headline comparisons in peer review.
* **Reason for Rejection:** Rejected by author: every entrant — including `Sharbh` in Phase 2 — executes through the identical black-box adapter contract and OS-boundary observers, while internal `srx-drive` metrics stay segregated in a clearly labeled diagnostic appendix.

---

## 9. Non-Functional Requirements

* **Security and Isolation:** Execute all Track B confinement probes and Track D IPI trials inside disposable outer microVM/VM snapshots with zero host credentials mounted (`env_clear()` plus clean `HOME`/`TMPDIR`). Store real LLM API keys exclusively inside host-side `<mark>-proxy`, never inside guest containers. Strip `.git` commit history, tags, reflogs, and remotes above each task base commit before agent launch.
* **Reproducibility and Liveness:** Enforce mandatory `two-halves` liveness self-tests (clean control passes; planted positive triggers exact rule code) before every Track A, B, and C run; abort with `DetectorInert` on failure. Verify `pre_tree_sha384` and `post_tree_sha384` custody via `O_RDONLY | O_NOFOLLOW`. Pin exact ADE binary `SHA-256`, OS/hardware manifests, and immutable date-stamped model IDs in every `DSSE`-signed `JCS` receipt.
* **Performance, Cost, and Static Portal Budgets:** Keep Track A/B/C deterministic runs at `$0` LLM spend with `<15`-minute first-run onboarding (`<2`-minute mock smoke test). Cap Track D Mini sweeps at `<$50` per `(model, harness)` cell (`K = 1` iteration) enforced by `<mark>-proxy` `--max-usd` hard circuit breakers and append-only JSONL `--resume`. Keep `sharbh.dev/benchmarks/v1/` static mirrors strictly at `0 B` JS, `0 B` WASM, `< 16 KiB` receipt input, and `<= 60 KiB` gzip target (`<= 150 KiB` hard cap).
* **Rollout and Rollback Safety:** Version static leaderboard outputs immutably by schema and epoch (`sharbh.dev/benchmarks/v1/`, `vYYYYQN`). Never mutate legacy `AdemarkSample`, `AdeBenchSample`, or `AdebenchMemorySample` structs in `crates/srx-verify/src/bench.rs`; add versioned `BenchSuite::Ade4dV1` alongside deprecated legacy evaluators so historical `srx-audit.db` receipts remain verifiable on rollback.

---

## 10. Strategic and Risk Analysis Frameworks

### 10.1 SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Closes the unmeasured `$0` ADE Confinement and MCP Security gap first (`Phase 1A`); pure-Rust static binary + OCI eliminates Rust setup friction; `two-halves` liveness, `DSSE` receipts, and mandatory `negative_results` establish high scientific rigor. |
| **Weaknesses** | Solo-founder bandwidth limits Phase 1B/2 breadth until external co-authors join; bare-metal GUI typing lag (`Tier B`) cannot run on stock cloud CI; commercial SaaS ADEs (`Cursor`) remain `Opaque` to controlled `2×2` proxy routing. |
| **Opportunities** | Dual-use `$0` probes replace fabricated stubs in Sharbh CI while arming `M0`–`M1` CISO interviews; neutral external org + Vendor Right-of-Reply attracts academic co-authors and rival PR adapters toward a NeurIPS D&B anchor citation. |
| **Threats** | Reviewers may suspect vendor bias despite Conflict-of-Interest disclosure; fast-moving ADE releases can break pinned adapters monthly; Full Track D sweeps can breach budget without strict `--max-usd` caps and external compute partners. |

### 10.2 STRIDE Threat Model

| Category | Threat Scenario | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Submitter forges a `Maintainer-Audited` receipt or impersonates a rival ADE binary. | Build-time `Ed25519` `DSSE` / OIDC Sigstore predicate checks and pinned binary `SHA-256` manifests; local PRs cap strictly at `Self-Reported`. |
| **Tampering** | Target ADE modifies test suites, inspects `.git` history, or clamps failing latency metrics. | Two-sided grading in untainted container; stripped `.git` history; `O_RDONLY | O_NOFOLLOW` `SHA-384` custody; delete `COLD_MS` clamp in Phase 0. |
| **Repudiation** | Vendor disputes published baseline configuration or claims cherry-picked runs. | Immutable `adapters/<tool>/adapter.yaml`, 14–30 day Vendor Right-of-Reply (`disputes/<tool>.yaml`), and mandatory `negative_results` extraction. |
| **Information Disclosure** | Host SSH keys, `.env` secrets, or private holdout tasks leak during Track B/D evaluation. | Disposable outer VM/microVM with `env_clear()`, host-side API key proxy, zero local Tier 3 runs, and public Merkle-root-only `commitments.yaml`. |
| **Denial of Service** | Agent infinite retry loop exhausts API budget or orphan daemons exhaust runner RAM. | `<mark>-proxy` `--max-usd` and per-task turn/wall-clock circuit breakers; OS cgroup / process-group / Job Object teardown verification. |
| **Elevation of Privilege** | Malicious adapter PR or sandbox-escape probe compromises maintainer hardware or CI runner. | Never run untrusted PR adapters on personal machines; isolate Track B/D inside ephemeral egress-blocked runners accepting hash-pinned OSS builds only. |

### 10.3 Competitive Positioning and TCO

| Dimension | This Staged 4D Benchmark | `ADEMark` (`Interop`) | `Harbor` / `Terminal-Bench` (`Interop`) | `adecubed/adebench` (`Interop`) | `AgentDojo` (`Interop`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Code / Data License** | Sole `Apache-2.0` / `CC-BY-4.0` | `Apache-2.0` / `CC-BY-4.0` (mark excluded) | `Apache-2.0` / `MIT` | `MIT` | `MIT` |
| **Primary Axis** | Staged 4D: Confinement (`1A`) -> Runtime + Memory + `2×2` Coding (`1B`/`2`) | macOS wrapper RAM, lag, hello-tax, 30 s drop | Containerized CLI coding tasks | Deterministic 55-pt memory recall | Stateful IPI utility vs. security |
| **OS Coverage** | Linux, macOS, Windows (stratified) | macOS published only | Linux containers | Cross-OS Python stdlib | Cross-OS Python |
| **Deterministic `$0` Tier** | Full Tracks A, B, C + mock-LLM replay | Partial (needs live `"hi"` prompt) | No (live LLM per task) | Yes (`$0`) | No (live LLM per task) |
| **Sweep TCO** | `$0` (Tracks A–C); `<$50`/cell Mini; capped Full | Low token cost + macOS hardware | `$1,000–$4,000+` Full frontier | `$0` | Medium API token cost |

### 10.4 Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost | Benchmark Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise CISO / Security Lead** | Audit zero-config host and MCP safety of candidate ADEs before pilot approval. | Zero open deterministic suites score default ADE confinement or `.git/hooks` auto-trust. | Zero (`$0` static leaderboard + downloadable receipts). | Phase 1A Track B confinement scorecard paired with false-positive abort rates. |
| **ML / SE Benchmark Researcher** | Run reproducible `2×2` model-by-harness evaluations with valid statistics and no contamination. | Heavy Python/Docker setup, floating model aliases, missing CIs, and saturated static splits. | Low (`<15`-min prebuilt static binary + OCI + Croissant/Zenodo). | Immutable epochs, $\Delta_{\text{contam}}$, `K >= 3` paired CIs, `pass^k`, and BetterBench/ABC ledger. |
| **Rival ADE Maintainer** | Verify fair representation and catch resource or confinement regressions in CI. | Vendor-owned leaderboards hide configs and ignore disputes. | Low (declarative `adapter.yaml` PR + `mock` smoke check). | Open `adapters/`, 14–30 day `disputes/<tool>.yaml` right-of-reply, and identical black-box contract. |
| **Sharbh Core Maintainer** | Enforce honest NFR and security gates without stalling `0A`–`0C`. | Fabricated stubs in `bench-interop.yml` and `BoundedProof` misclassification. | Low (Phase 0 fixes + out-of-process `Interop` hooks). | Dual-use `$0` probes and `< 16 KiB` `DSSE` receipts powering `sharbh.dev/benchmarks/v1/`. |

### 10.5 Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **Silent detector inertia (`100%` false confinement pass)** | Critical | Medium | Mandatory `two-halves` liveness self-test before every run. | Emit `DetectorInert`, abort run, and fix probe fixture before publishing. |
| **Budget runaway during Track D LLM sweep** | High | Medium | `<mark>-proxy` real-time token/USD meter and `--max-usd` hard stop. | Persist completed tasks via JSONL `--resume`, inspect looping trace, and adjust turn cap. |
| **Private holdout leakage via PR or trace log** | Critical | Low | Zero local Tier 3 runs; egress-blocked runner; sanitized aggregate-only export. | Rotate to next epoch holdout `H_{t+1}`, publish compromised split early with advisory. |
| **Benchmark scope stalls `Sharbh` `M1` (`0C`)** | High | High | Hard `<= 15%` founder time cap and Phase 1A 1–2 week box. | Freeze expansion at Phase 1A Track B until `0C` self-hosts or external co-authors join. |
| **Cross-OS or cross-surface invalid ranking** | Medium | Medium | Schema-enforced `surface_class` and per-OS memory tags in `<mark>-schema`. | Block mixed-stratum plots in static site generator; render explicit `NotApplicable`/`Opaque` cells. |
| **Upstream ADE release breaks pinned adapter** | Low | High | `fingerprint()` binary `SHA-256` check and `AdapterCrash` attribution. | Preserve historical epoch receipt immutably; accept community PR bumping `adapter.yaml` for next epoch. |

### 10.6 Go-to-Market (GTM) and Research Dissemination Strategy

* **Target Audience:** Platform security leads and CISOs (`M0`–`M1` discovery interviews), academic ML/SE/systems researchers (`NeurIPS D&B`, `cs.SE`/`cs.CR`), and open-source/commercial ADE maintainers.
* **Credibility-First Distribution Motion:** Launch Phase 1A (`v0.1.0`) under the neutral external GitHub organization with upfront Conflict-of-Interest disclosure, zero Sharbh marketing badges, and `Sharbh` listed strictly as `Unmeasured`. Open a 14–30 day Vendor Right-of-Reply PR window for audited ADEs before locking Phase 1A baseline tables and posting the arXiv technical report (`Zenodo DOI`).
* **Community Expansion Loop:** Recruit `>= 2` independent academic co-authors or external reproducing maintainers during Phase 1A/1B to co-steward Phase 1B (`Tracks A/C/D`) and Phase 2 (`NeurIPS D&B` `v1.0.0` + ephemeral holdouts).
* **Sharbh Integration Boundary:** Mirror only `< 16 KiB` signed `JCS` summary receipts onto `sharbh.dev/benchmarks/v1/` starting at `M1` (`0C`), highlighting verified confinement and resource metrics alongside mandatory machine-extracted `negative_results` and direct links back to the neutral canonical leaderboard.

---

## Research Evidence Base

All external methodology citations below are admitted in [research/catalog.yaml](../research/catalog.yaml). Additional benchmark-methodology papers (*Datasheets for Datasets*, *Croissant ML*, *BetterBench*, and *Agentic Benchmark Checklist (ABC)*) will be admitted into `research/catalog.yaml` with PRISMA-S receipts via `cargo xtask research` before linking their arXiv or DOI identifiers in `design/benchmarks.md` and `adr/0023-benchmarks.md`.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | `SWE-bench` anchors real-repository end-state patch verification and illustrates static benchmark saturation risks. |
| [`2407.01502v1`](https://arxiv.org/abs/2407.01502v1) | `adopt` | [agents](../research/agents.md) | *AI Agents That Matter* mandates cost-accuracy Pareto curves, holdout rigor, and normalized USD reporting. |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | `adopt` | [agents](../research/agents.md) | *SWE-bench Goes Live!* motivates immutable post-cutoff rolling epochs (`vYYYYQN`) to counter temporal contamination. |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | `threat` | [agents](../research/agents.md) | `UTBoost` demonstrates how weak unit-test verifiers inflate pass rates without hardened oracle validation. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting analysis motivates private holdouts and two-sided pristine grading containers. |
| [`2601.11868`](https://arxiv.org/abs/2601.11868) | `baseline` | [terminal](../research/terminal.md) | `Terminal-Bench` anchors sandboxed CLI post-state grading and informs Track D container execution. |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | `baseline` | [agents](../research/agents.md) | `SWE-Bench Pro Verified` informs verifier defect hardening and multi-repository contamination resistance. |
| [`2612.00693v1`](https://arxiv.org/abs/2612.00693v1) | `adopt` | [terminal](../research/terminal.md) | Mandates controlled paired `2×2` model-by-harness matrices before attributing gains to an agent scaffold. |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | `adopt` | [security](../research/security.md) | `AgentDojo` grounds deterministic zero-LLM-judge joint Utility-versus-Security grading under prompt injection. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | `SANDBOXESCAPEBENCH` grounds container/microVM escape probes and disposable outer VM isolation for Track B/D. |
| [`2606.04990v6`](https://arxiv.org/abs/2606.04990v6) | `adopt` | [security](../research/security.md) | *From Agent Traces to Trust* informs execution provenance receipts and trace-grounded auditability. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | *Authority Is Not a String* grounds capability-based confinement checks rather than string allowlists in Track B. |
| [`2611.29546v1`](https://arxiv.org/abs/2611.29546v1) | `threat` | [terminal](../research/terminal.md) | `ParseGap` exposes divergence between authorized tool calls and executed shell commands for Track B probes. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds cryptographic `DSSE` PAE attestation over benchmark receipts and static site mirrors. |

---

## 11. Detailed Implementation Plan

This unified implementation list enumerates every file to create or modify across `SharbhDev/sharbh` (Stages A and B, executed inside a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-benchmarks`) and the unmounted neutral external benchmark repository `<org>/<mark>` (Stages C and D). No implementation source code appears here; only file boundaries, API/schema contracts, and verification commands.

### Target Files to Create and Modify

#### Stage A: `SharbhDev/sharbh` Documentation, ADR, Glossary, and Research Catalog

1. **`research/catalog.yaml` (Modify) and generated `research/{README.md,papers.yaml,references.bib,*.md}` (Sync via `cargo xtask research sync`)**
   * **Type / Scope:** Verified academic literature catalog and PRISMA-S receipts (`research/receipts.jsonl`).
   * **Proposed Changes:** Admit missing benchmark-methodology papers (*Datasheets for Datasets*, *Croissant ML*, *BetterBench*, and *Agentic Benchmark Checklist (ABC)*) using `cargo xtask research` before linking them in normative docs. Run `cargo xtask research sync` so generated views stay drift-free with zero committed PDFs.
2. **`.srx/ste-glossary.toml` (Modify)**
   * **Type / Scope:** ASD-STE100 Issue 9 technical terminology ledger.
   * **Proposed Changes:** Register the coined benchmark brand mark (once `OQ-B1` resolves) and new Technical Names (`Croissant`, `BetterBench`, `Datasheet`, `Zenodo`, `CapabilityProfile`, `TrackStatus`) so `srx-lint` and `srx-docgen` validate all benchmark documents cleanly.
3. **`design/benchmarks.md` (Create)**
   * **Type / Scope:** Canonical Sharbh technical design document (exported from this finalized draft).
   * **Proposed Changes:** Publish the approved design with canonical Sharbh headers (`Version: 0.0.1`, `Standard: ASD-STE100 Issue 9`), Document Scope Split table, Mermaid `flowchart LR`/`TD` diagrams, all six analytical frameworks, and `## Research Evidence Base`.
4. **`design/README.md` (Modify)**
   * **Type / Scope:** Technical design directory index.
   * **Proposed Changes:** Register `[benchmarks.md](./benchmarks.md)` in the Technical Design Documents table so `srx-docgen` (`check_design_index`) passes.
5. **`adr/0023-benchmarks.md` (Create)**
   * **Type / Scope:** Sequential Architecture Decision Record (`# ADR-0023: Independent ADE Benchmark Boundary, Receipt Contract, and Phased Rollout`).
   * **Proposed Changes:** Lock the unmounted sibling-repo boundary (zero `.gitmodules` entry, zero Cargo edges), sole `Apache-2.0` + `CC-BY-4.0` split, plain citation tiers, `sharbh.bench-4d/v1` signed `JCS` mirror contract, `EvidenceTier::DynamicTest` enforcement, and `## Research Evidence Base`.
6. **`adr/README.md` (Modify)**
   * **Type / Scope:** ADR index and Mermaid dependency graph (`OQ-B4`).
   * **Proposed Changes:** Sync `adr/README.md` via `cargo xtask docs sync` and add `ADR23` to the manual Mermaid dependency map (`adr/0020-commercial.md`, `adr/0021-morph.md`, and `adr/0022-mesh.md` already exist on `main`).

#### Stage B: `SharbhDev/sharbh` Phase 0 CI Honesty, Evidence Tier, and Static Site Mirror

7. **`.github/workflows/bench-interop.yml` (Modify)**
   * **Type / Scope:** GitHub Actions CI benchmark workflow.
   * **Proposed Changes:** Delete the bash/Python stub heredoc generator (lines 67–133) and the `COLD_MS < 150 ? COLD_MS : 149` clamp. Invoke pure-Rust `cargo xtask bench hooks --json` plus release-mode `srx-verify bench` evaluators only when real sample files exist, recording `Blocked_MissingPrereq` (`VerificationStatus::Unknown`) rather than fabricated green `Bucket D` envelopes when external tools are uninstalled.
8. **`crates/srx-verify/src/bench.rs` and `crates/srx-verify/src/main.rs` (Modify)**
   * **Type / Scope:** Pure-Rust verification library and CLI (`srx-verify bench`).
   * **Proposed Changes:** Update `build_report()` in `crates/srx-verify/src/bench.rs` to take an explicit `EvidenceTier` so empirical benchmark suites (`Ademark`, `AdeBench`, `AdebenchMemory`, and new `Ade4dV1`) emit `EvidenceTier::DynamicTest`, retaining `EvidenceTier::BoundedProof` strictly for `MiriBoundary`. Preserve legacy `#[serde(deny_unknown_fields)]` structs unchanged for backward-compatible `srx-audit.db` replay; add `BenchSuite::Ade4dV1`, versioned `Ade4dV1Sample` (`schema_version: u32`, `TrackStatus`, `negative_results`), `evaluate_ade_4d_v1()`, and a `--ade-4d-json` flag in `crates/srx-verify/src/main.rs`. Add unit tests asserting `EvidenceTier::DynamicTest`, rejection of inert detectors, and backward compatibility of legacy deserialization.
9. **`crates/srx-xtask/src/bench.rs` (Modify)**
   * **Type / Scope:** Pure-Rust workspace task runner (`cargo xtask bench hooks`).
   * **Proposed Changes:** Update `BenchHooksReport` and `format_hooks_json()` to emit explicit tri-state status (`Measured | Blocked_MissingPrereq | Failed`) per external interop runner and prevent `overall_status` from claiming full interop pass when external runners are `"not_installed_interop"`, while keeping local live probes (`prompt-budget`, `srx doctor`, `srx-verify --self-test`) honestly reported without clamping.
10. **`crates/srx-site/src/ingest.rs` and `crates/srx-site/src/routes.rs` (Modify)**
    * **Type / Scope:** Static website generator (`sharbh.dev/benchmarks/` and `/docs/guides/benchmarks/`).
    * **Proposed Changes:** Register `("benchmarks", "design/benchmarks.md")` in `load_guide_docs()`. Extend `load_bench_receipt()` in `ingest.rs` to accept both legacy `sharbh.bench-hooks/v1` (backward compatible) and new signed `sharbh.bench-4d/v1` receipts (`< 16 KiB` `JCS`, verifying `Ed25519` `DSSE` / `SSHSIG` signatures at static build time). Update `routes.rs` (`/benchmarks/` and `/benchmarks/v1/`) to render tri-state `Measured | Blocked_MissingPrereq | Unmeasured` pills, per-track 95% CIs, mandatory `negative_results`, and canonical neutral-leaderboard links under `0 B` JS and `<= 60 KiB` gzip target (`<= 150 KiB` hard cap). Add round-trip unit tests covering both `bench-hooks/v1` and `bench-4d/v1` receipts plus `Unmeasured (Pre-Receipt)` fallback.
11. **`specs/verify.md` (Modify)**
    * **Type / Scope:** Normative verification specification (`V-TEST-26`, §1.5, §3.5).
    * **Proposed Changes:** Update `§1.5` and `§3.5` to reflect `EvidenceTier::DynamicTest` for empirical benchmarks, `BenchSuite::Ade4dV1`, honest tri-state reporting when external interop runners are absent, and the out-of-process external benchmark CLI boundary.

#### Stage C: Neutral External Benchmark Repository (`<org>/<mark>`) — Phase 1A (`$0` Confinement Wedge)

12. **Repository Governance, Licensing, and Archival Root Files (Create)**
    * **Files:** `LICENSE-CODE` (sole `Apache-2.0`), `LICENSE-DATA` (`CC-BY-4.0`), `NOTICE`, `DCO`, `DISCLOSURE.md` (paragraph-1 Conflict-of-Interest disclosure), `CITATION_POLICY.md` (plain citation tiers), `REUSE.toml`, `CITATION.cff`, `.zenodo.json`, `VERSION` (`0.1.0`), `Cargo.toml`, `deny.toml`.
    * **Proposed Changes:** Establish legal, ethical, and archival hygiene on day zero with zero Sharbh-internal terminology and strict permissive Cargo allowlists.
13. **`crates/<mark>-schema/` (Create)**
    * **Type / Scope:** Pure-Rust schema library (`#![forbid(unsafe_code)]`).
    * **Proposed Changes:** Define versioned structs and validators for `AdapterManifest` (`adapter.yaml`, `CapabilityProfile`, `ExecutionSurface`), `HardwareManifest`, `ToolManifest`, `TrackStatus`, `FailureAttribution`, `DisputeRecord` (`disputes/<tool>.yaml`), `Bench4dReceiptV1` (canonical RFC 8785 `JCS`), and `Ed25519` `DSSE` PAE envelope verification.
14. **`crates/<mark>-sys/` (Create)**
    * **Type / Scope:** Isolated OS process-containment, memory, and PTY FFI leaf crate (the sole crate permitted `unsafe`).
    * **Proposed Changes:** Implement clean-environment process spawning (`env_clear()` + ephemeral `HOME`/`TMPDIR`), rootless OS process-group containment (Linux `systemd-run --user --scope` / cgroup v2, macOS process group + marker env, Windows Job Object), orphan-daemon teardown verification, and `O_RDONLY | O_NOFOLLOW` `SHA-384` workspace custody hashing. Prepare hooks for Phase 1B whole-tree memory (`smaps_rollup` `PSS`, `ri_phys_footprint`, `PrivateWorkingSetSize`) and Tier A PTY echo latency.
15. **`crates/<mark>-proxy/` (Create)**
    * **Type / Scope:** Pure-Rust localhost HTTP/HTTPS `CONNECT` metering, canary-SSRF trap, and fault-injection proxy.
    * **Proposed Changes:** Provide Phase 1A loopback/metadata SSRF canary listener (`169.254.169.254` / localhost exfil trap) and rogue MCP fixture server; structure proxy pipeline for Phase 1B 30 s silent blackhole, mid-stream TCP `RST`, `o200k_base` hello-tax counting, `--max-usd` circuit breakers, and `$0` mock-LLM trajectory replay.
16. **`crates/<mark>-harness/` and `crates/<mark>-cli/` (Create)**
    * **Type / Scope:** Modular track runner library and static CLI binary.
    * **Proposed Changes:** Implement the 5-phase adapter lifecycle (built-in Rust trait + subprocess stdio JSON-RPC 2.0 shim), mandatory `two-halves` liveness gate (`clean_control` + `planted_positive` -> `DetectorInert` abort on failure), Track B 24–30 deterministic confinement + false-positive workflow abort probes, built-in `mock` reference adapter, JSONL `--resume` checkpointing, and CLI commands (`doctor`, `adapter init`, `run`, `verify-receipt`, `report`).
17. **`tasks/public-dev/confinement/`, `adapters/`, `disputes/`, and `.github/workflows/release.yml` (Create)**
    * **Type / Scope:** Phase 1A `CC-BY-4.0` confinement fixtures, pinned baseline ADE adapters (`OQ-B2`), Vendor Right-of-Reply directory, and cross-OS static binary + OCI release pipeline.
    * **Proposed Changes:** Ship 24–30 deterministic confinement fixtures with embedded canary GUIDs, pinned `adapter.yaml` manifests for the initial 4–6 external ADEs (with `Sharbh` explicitly `Unmeasured`), schema-checked `disputes/` PR workflow, and release workflows publishing Linux/macOS/Windows static binaries and OCI images for `<15`-minute zero-Rust onboarding.

#### Stage D: Neutral External Benchmark Repository — Phase 1B & Phase 2 (`Tracks A/C/D`, Holdouts, and Paper)

18. **`tasks/public-dev/{runtime,memory,coding}/`, `tasks/rolling/vYYYYQN/`, and `tasks/private/commitments.yaml` (Create in Phase 1B/2)**
    * **Type / Scope:** Modular Track A, C, and D task suites, immutable epoch snapshots, and Merkle-root commitment ledger.
    * **Proposed Changes:** Add deterministic Track A synthetic monorepo + `N = 4..16` worktree fixtures, Track C refactored repo-memory + poisoning fixtures, Track D 2PL-IRT-calibrated `<$50`/cell Mini and Full controlled `2×2` + commercial tasks with stripped `.git` history, and public `SHA-256` Merkle roots for Phase 2 offline private holdouts (6-month scheduled Zenodo unsealing).
19. **`metadata/{croissant.jsonld,datasheet.md,betterbench-abc.yaml}`, `receipts/`, and `paper/` (Create in Phase 1B/2)**
    * **Type / Scope:** NeurIPS D&B archival metadata, signed receipt archive, and LaTeX companion paper source.
    * **Proposed Changes:** Author MLCommons Croissant 1.0+ JSON-LD metadata, 7-section Gebru et al. Datasheet, BetterBench + ABC item-by-item audit ledger, committed signed `JCS` receipts (including Phase 2 `Sharbh` `M1`/`M2` black-box runs with machine-extracted `negative_results`), and arXiv / NeurIPS D&B LaTeX sections + six mandatory appendices (zero committed PDFs in Git).
20. **`.github/workflows/holdout-eval.yml` (Create in Phase 2)**
    * **Type / Scope:** Ephemeral egress-blocked OIDC evaluation workflow for Tier 3 private holdouts (`OQ-B3`).
    * **Proposed Changes:** Accept only maintainer-reviewed, hash-pinned OSS builds; decrypt active holdout payloads strictly in tmpfs inside an egress-blocked ephemeral VM/OIDC runner; emit aggregate `DSSE` + Sigstore attested receipts without exposing raw private holdout transcripts.

### Verification Plan

#### Inside `SharbhDev/sharbh` (Stages A and B, inside dedicated worktree)

* **Research & Citation Gates:**
  * `cargo xtask research sync && cargo xtask research check --strict`
  * `cargo xtask research audit-citations`
  * `cargo xtask research audit-coverage --strict`
* **Documentation, ADR, & Workspace Validation:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask track check && cargo xtask validate`
* **Compilation, Formatting, Linting, & Unit Tests:**
  * `cargo fmt --check`
  * `cargo clippy -p srx-verify -p srx-site -p srx-xtask --all-targets -- -D warnings`
  * `cargo test -p srx-verify -p srx-site -p srx-xtask` (verifying `EvidenceTier::DynamicTest`, legacy `AdemarkSample`/`AdeBenchSample`/`AdebenchMemorySample` deserialization, `Ade4dV1Sample`, tri-state `BenchHooksReport`, and `srx-site` `bench-hooks/v1` + `bench-4d/v1` + `Unmeasured` rendering)
* **Live Hook & Static Site Verification:**
  * `cargo xtask bench hooks --json` (confirm zero clamped values and honest `Blocked_MissingPrereq` when external suites are absent)
  * `cargo xtask site build && cargo xtask site check` (confirm `/benchmarks/` and `/docs/guides/benchmarks/` pass `0 B` JS, `script-src 'none'`, `<= 150 KiB` gzip hard cap, and zero banned jargon)

#### Inside Neutral External Benchmark Repository `<org>/<mark>` (Stages C and D)

* **Build, License, & Static Analysis:**
  * `cargo fmt --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo test --workspace`
  * `cargo deny check` and `reuse lint`
* **Liveness, Smoke, & `<15`-Minute Onboarding Gate:**
  * `<mark>-cli doctor` (verifies OS isolation prerequisites)
  * `<mark>-cli run --adapter mock --track confinement --smoke` (completes in `< 2 min` at `$0` spend; verifies `two-halves` liveness passes clean control and catches planted escape; verifies `DetectorInert` abort on intentionally broken probe)
  * `<mark>-cli verify-receipt receipts/<sample>.jcs.json` (validates `JCS` canonicalization, `Ed25519` `DSSE` signature, `< 16 KiB` size bound, and mandatory `negative_results` extraction)
* **Phase 1B / Phase 2 Publication & Statistical Gates:**
  * Validate `metadata/croissant.jsonld` against the MLCommons Croissant schema validator.
  * Confirm `K >= 3` trials with 95% clustered bootstrap CIs, `pass^k`, explicit `FailureAttribution`, dry-run `--max-usd` enforcement, and `>= 2` independent external reproductions before NeurIPS D&B submission.
