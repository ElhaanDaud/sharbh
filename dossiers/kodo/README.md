# Kodo (`ikamensh/kodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ikamensh/kodo](https://github.com/ikamensh/kodo)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** CLI orchestrator wrapping external coding-agent CLIs (`Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, `Kimi`, `Kiro`) with Git worktree isolation
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kodo** (`ikamensh/kodo`) *(distinct from `OpenKodo/openkodo` desktop IDE and proprietary `.NET` `Kodo IDE`)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikamensh/kodo` | SPDX `MIT` | release `0.5.1` | stars `140` | pushed `2026-09-26` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python CLI (`kodo`) supporting `goal`, `improve`, and `test` workflows. |
| **TUI** | None | Streaming terminal logs only; no full-screen interactive TUI dashboard ships. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | Partial | Invokes `Cursor` CLI externally; no first-party editor extension ships. |
| **Web** | None | No hosted web dashboard ships. |
| **Mobile** | None | No iOS or Android client ships. |
| **Tablet** | None | No tablet interface ships. |
| **TV** | None | No TV interface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Subcommands & modes:** `kodo test` runs verification suites; `goal` and `improve` drive `Architect`/`Worker`/`Tester` stages over Git worktrees.
* **Backend credentials:** Inherits API keys and logins from installed external CLIs (`claude`, `codex`, `gemini`, `cursor`, `kimi`, `kiro`).
* **Name disambiguation:** Unrelated to `OpenKodo/openkodo` desktop IDE or commercial `.NET` `Kodo IDE`.

---

## Core Concepts & Technical Mechanisms

Kodo is an `MIT`-licensed Python CLI orchestrator built to turn unattended overnight windows into staged, multi-agent engineering cycles across isolated `Git` worktrees.

* **Overnight staged orchestration:** Splits multi-hour goals into bounded sequential and parallel stages to limit context decay.
* **Three operating modes:** Ships `Goal`, `Improve`, and `Test` pipelines covering survey, planning, edits, and verification.
* **Role separation (`Architect` / `Worker` / `Tester`):** Assigns planning and diff rejection to `Architect`, edits to `Workers`, and checks to `Tester`.
* **`Architect` diff rejection:** Surveys the repo first and rejects worker diffs with leaks, missing cleanup, or unmet specs.
* **`Tester` simulation role (`kodo test`):** Runs automated test suites and user-simulation flows to catch functional regressions.
* **Multi-CLI backend routing:** Shells out to `Claude Code`, `Cursor`, `OpenAI Codex`, `Gemini CLI`, `Kimi`, and `Kiro`.
* **`Git` worktree isolation:** Runs parallel workers in separate `worktrees` on dedicated branches sharing one `.git` store.
* **Resumable cycle logs:** Persists stage state and execution logs on disk for resuming interrupted multi-hour runs.
* **Lower-cost director pattern:** Pairs a lighter orchestrator loop with specialized worker `CLI` calls per bounded stage.
* **Away-time review output:** Summarizes completed stages and rejected attempts for human inspection after overnight runs.

```mermaid
flowchart LR
    Goal["User Goal (Overnight Window)"] --> Dir["Kodo Python Orchestrator (0.5.1)"]
    Dir --> Arch["Architect Role (Survey & Diff Audit)"]
    Dir --> WT["Git Worktree Isolation"]
    WT --> Workers["External CLIs (Claude / Codex / Gemini / Cursor)"]
    Workers --> Test["Tester Role (kodo test)"]
    Test --> Arch
    Arch --> Logs["Resumable Stage Logs"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Staged `Architect`/`Worker`/`Tester` model** | Built overnight multi-stage orchestration across `6` external coding CLIs. | Validated role separation and worktree isolation under `MIT`. |
| **`0.5.1` (pushed `2026-09-26`)** | Current verified release at `140` GitHub stars (`ikamensh/kodo`). | Active concept reference, still bound to Python CLI stdout scraping. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Command | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `kodo goal` / `improve` / `test` | CLI modes | Triggers staged overnight implementation, refactor, or simulation runs. |
| External CLI logins | Host env | Reuses credentials from `claude`, `codex`, `gemini`, `cursor`, `kimi`, `kiro`. |
| Stage logs on disk | Workspace | Persists resumable cycle state between interrupted runs. |
| **Full config schema** | CLI | Complete YAML/JSON task config fields remain `Undisclosed` in this snapshot. |

---

## Developer Workflow Analysis

1. **Select pipeline mode:** Operator launches `kodo` in `Goal`, `Improve`, or `Test` mode for an overnight window.
2. **Survey with `Architect`:** Director inspects repo structure and defines bounded worktree stages.
3. **Execute `Workers`:** Python spawns external coding CLIs inside dedicated Git worktrees.
4. **Verify via `Tester`:** `kodo test` runs automated suites and user-simulation checks on candidate diffs.
5. **Audit summary logs:** Human reviews completed stages and rejected diffs on return.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** Release `0.5.1` holds `140` GitHub stars with last push `2026-09-26` (`MIT`).
* **Supported CLI count:** Coordinates `6` external agent CLIs (`Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, `Kimi`, `Kiro`).
* **Spend ceiling & merge conflict rate:** Token spend caps, parallel-merge conflict rate, and wall-clock benchmarks remain `Unmeasured`.
* **Idle RSS:** Python orchestrator plus 6 external CLI child footprints remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Python + CLI-wrapper fragility:** Scraping stdout, flags, and exit codes across `6` external CLIs breaks on minor upstream updates.
* **No blind holdout separation:** `Architect`, `Worker`, and `Tester` share host visibility unless containerized externally.
* **No transactional crash recovery:** Lacks WAL lease claiming, `idempotency_key` deduplication, or verify-before-merge queues.
* **Unbounded API spend risk:** Overnight retry loops can burn budgets without persistent hard circuit breakers.
* **No unified sandbox or egress gate:** Delegates safety to external CLIs' own prompts without `Cedar` or OS confinement.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Clean `Architect`/`Worker`/`Tester` separation; isolated Git worktrees; resumable overnight stage logs; `MIT` license. |
| **Weaknesses** | Fragile Python stdout scraping over 6 CLIs; shared-filesystem test visibility; no WAL leases, circuit breakers, or `Cedar` sandboxes. |
| **Opportunities** | Staged overnight autonomy with independent critique and blind verification meets strong demand from solo builders and teams. |
| **Threats** | Native pure-Rust Task DAG engines (`srx-kernel` + `srx-oracle` + `Refinery`) eliminate brittle CLI scraping and enforce hard spend breakers. |

### Strategic Takeaways

* Map `Architect`/`Worker`/`Tester` cleanly onto `srx-verify`, `srx-agent`, and blind-isolated `srx-oracle` inside `srx-kernel`.
* Use standardized `ACP` bridges for optional BYO CLIs instead of scraping unstable stdout streams.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **`kodo` (`0.5.1`)** | `MIT` Python CLI wrapper | Python + 6 external CLIs (`Unmeasured` RSS); offline only via local CLIs | Zero license fee; high overnight API-overrun risk |
| **`OpenKodo` (`openkodo`)** | Separate desktop IDE | Distinct project; see `openkodo` dossier | Name confusion only |
| **Sharbh (`srx-kernel` + `srx-oracle`)** | Pure-Rust **`MIT`** DAG engine | `<50 MB` `srxd` + CoW worktrees; full `Airgap-Local` | Zero license cost; 5 persistent spend circuit breakers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo builder** | Turn overnight hours into verified, reviewable diffs safely. | Low switching cost: migrate staged goals to `srx-kernel` Task DAG IR. |
| **Staff engineer** | Keep workers from reading or weakening acceptance tests. | Strong incentive to adopt blind-isolated `srx-oracle` namespaces. |
| **Platform ops lead** | Avoid runaway overnight API bills across multi-CLI retries. | High churn off unguarded Python loops toward `srx-llm` SQLite circuit breakers. |

---

## STRIDE Threat Model

| Threat | Mechanism in Kodo | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | External CLI logins sit ambiently on host without scoped tokens. | Isolate credentials inside `srx-sandbox` host egress proxy. |
| **Tampering** | Workers share filesystem with tests and can alter assertions. | Isolate `srx-oracle` inside separate mount/process namespaces. |
| **Repudiation** | Plain disk logs lack signed `ChangeId` and `VerificationEnvelope` records. | Commit stage receipts inside `srx-kernel.db` + `srx-audit.db`. |
| **Information Disclosure** | External CLIs transmit repo slices across 6 vendor endpoints. | Enforce `Airgap-Local` default and redacted egress proxies. |
| **Denial of Service** | Unbounded overnight retries drain API credits and disk worktrees. | Enforce 5 persistent SQLite spend/doom-loop circuit breakers. |
| **Elevation of Privilege** | Inherited CLI permissions run unsandboxed shell commands. | Confine every worker inside `Cedar` + `Landlock`/`seccomp`/Seatbelt. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Overnight retry loop drains API budget** | High | High | Circuit breaker | Apply 5 persistent SQLite spend breakers in `srx-kernel`. |
| **External CLI stdout format breaks parser** | Medium | High | Parse failure | Replace stdout scraping with native `srx-agent` / `ACP v2`. |
| **Worker edits tests to pass `kodo test`** | High | Medium | Holdout mismatch | Isolate blind holdouts inside `srx-oracle` namespaces. |
| **Crash leaves duplicate worktree leases** | Medium | Medium | Lease table check | Enforce `UNIQUE WHERE released_at IS NULL` in `srx-kernel.db`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo builders and staff engineers who want unattended overnight coding runs across multiple installed agent CLIs and Git worktrees. |
| **Positioning & Messaging** | Positions Kodo (`ikamensh/kodo`) as an `MIT` Python orchestrator that turns overnight windows into staged `Architect`, `Worker`, and `Tester` cycles. |
| **Distribution & Acquisition Channels** | Niche GitHub distribution (`ikamensh/kodo`, `140` stars, release `0.5.1`) and developer write-ups on multi-CLI Git worktree automation. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source Python CLI (`kodo`); users pay underlying API or CLI subscription fees directly, with commercial tiers `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve CLI adoption: install Python package, reuse existing `claude`, `codex`, `gemini`, `cursor`, `kimi`, or `kiro` logins, and run `kodo goal`. |
| **Ecosystem, Partnerships & Moats** | Piggybacks on `6` external agent CLIs inside separate Git worktrees with resumable stage logs on disk and `kodo test` simulation checks. |
| **Retention, Expansion & Risks** | Fragile stdout parsing breaks when upstream CLIs update, shared filesystems let workers alter tests, and missing spend breakers risk runaway overnight API bills. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and target trigger:** Win engineers burned by broken CLI stdout scrapers, worker-tampered tests, or unbudgeted overnight API bills across unguarded Python loops.
* **Migration and proof-of-value motion:** Compile staged goals into `srx-kernel` (`srx-kernel.db`, `idempotency_key`, `UNIQUE WHERE released_at IS NULL`, `FF-AGT-003`, `5` spend breakers, `ADR-0001`, `ADR-0002`). Add blind `srx-oracle` checks (`ADR-0004`, `ADR-0007`), `srx-vcs` CoW worktrees, and `Refinery` (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).
* **Counter-messaging:** Replace brittle Python stdout scraping and shared-host test runs with pure-Rust `MIT` Task DAG orchestration, `ACP v2` bridges, and blind holdout verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Shows clean separation between building (`Worker`), structural critique (`Architect`), and behavioral verification (`Tester`) on isolated Git worktrees.
* Keeps overnight context windows bounded by staging work into resumable cycles.

### How Sharbh Outperforms or Uses It

* **Native staged DAG engine (`srx-kernel`):** Compiles overnight goals into Sharbh's `MIT` SQLite **Task DAG IR** (`srx-kernel.db`) with `idempotency_key` + `request_sha256` deduplication, `UNIQUE WHERE released_at IS NULL` single-lease claiming, and 5 persistent circuit breakers (`ADR-0001`, `ADR-0002`, `FF-AGT-003`).
* **Cryptographically separated verifiers:** Maps `Architect` review to cold-context `srx-verify` (`ast-grep-core`, `Z3`, EGM checks) and `Tester` checks to **`srx-oracle`** emitting only `VerificationEnvelope` summaries (`ADR-0004`, `ADR-0007`).
* **CoW worktrees & `Refinery` queue:** Provisions stages using APFS `clonefile` / Linux `FICLONE` worktrees in `srx-vcs` and lands passing branches sequentially through **Refinery** (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never run Python control planes scraping unstable stdout formats from external vendor CLIs.
* Never share filesystems between coding agents and blind acceptance tests.
* Never allow unattended overnight loops without hard spend/doom-loop circuit breakers or `HolisticCheckpoint` rollback.

---

## Primary Sources

* [ikamensh/kodo GitHub repository](https://github.com/ikamensh/kodo)
* [BrightCoding overview of Kodo multi-agent orchestrator](https://brightcoding.dev)
* [Git worktree documentation](https://git-scm.com/docs/git-worktree)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
