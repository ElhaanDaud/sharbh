# Visa VVAH

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [visa/visa-vulnerability-agentic-harness](https://github.com/visa/visa-vulnerability-agentic-harness)
* **Access & License:** Open-source, **Apache-2.0** (released by Visa building on learnings from Anthropic's Project Glasswing to cut Mean Time to Adapt)
* **Language / Stack:** Python `3.11+` CLI (`vvaharness`), 17+ language symbol extraction, deep taint detectors (Python, Java, C#, JS/TS), model-agnostic LLM endpoints (patch/validation tuned for Anthropic)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Visa VVAH** (`visa/visa-vulnerability-agentic-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `visa/visa-vulnerability-agentic-harness` | SPDX `NOASSERTION` | release `v1.7.0` | stars `3,311` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vvaharness` Python CLI supporting `--stop-after s9`, `--mode report-only`, and `SARIF` output. |
| **TUI** | None | Standard CLI progress logs and summary reports; no full-screen TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | None | Emits `SARIF 2.1.0` consumed externally by IDE diagnostic and PR review tools. |
| **Web** | None | No bundled web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Mandatory read-only flag:** `--stop-after s9` halts before automated patching (`S10`) and validation (`S11`), keeping scans detection-only.
* **Alternative read-only switch:** `--mode report-only` enforces non-mutating output generation inside CI security lanes.
* **Hash attestation check:** Sharbh records pre- and post-scan worktree hashes; any unexpected write flags `read_only_verified = false` and quarantines the run.
* **SPDX caveat:** GitHub API reports `NOASSERTION`, yet repository terms license VVAH under `Apache-2.0`.
* **Artifact directory layout:** Writes intermediate threat models, deduplicated findings, Markdown summaries, JSON outputs, and `SARIF 2.1.0` reports into a structured run directory per scan.
* **Auto-exclude filtering:** `S0` filters build outputs, lockfiles, vendored trees, and binary assets upfront to cut wasted LLM token spend on non-source files.

---

## Core Concepts and Technical Mechanisms

`Visa Vulnerability Agentic Harness` (`VVAH`, `v1.7.0`, `Apache-2.0`, `3,307` stars) organizes automated security auditing into a 12-stage, 4-phase pipeline (`S0–S11`) uniting code-graph construction, specialist skills, adversarial filtering, `SARIF 2.1.0` output, and patch validation.

* **Phase 1 (`S0–S3`, Prep & Threat Model):** Preprocesses files, applies auto-excludes, builds a pluggable code graph (17+ languages), generates STRIDE/OWASP threat models, and maps trust boundaries.
* **Phase 2 (`S4–S6`, Deep Dive & Verify):** Dispatches specialist subagents loaded with security skills (`IDOR`/`BOLA`, batch-ETL, OWASP Top 10, client-side), runs language detectors, and executes independent adversarial verification (with optional live HTTP exploit confirmation).
* **Phase 3 (`S7–S10`, Triage, Report & Patch):** Deduplicates findings, chains multi-step exploits, emits Markdown, JSON, and `SARIF 2.1.0` reports, and runs automated in-place source patching (`S10`).
* **Phase 4 (`S11`, Patch Validation):** Runs an independent adversarial validation panel checking generated patches for completeness and regressions.
* **Destructive default hazard:** Bare `vvaharness` runs through `S10`/`S11` and mutates target repo files in place; detection-only audits require `--stop-after s9` or `--mode report-only`.
* **Active network probing (`S6`):** Optional live HTTP exploit confirmation fires real attack payloads; keep it disabled outside strictly egress-isolated sandboxes.
* **Model-agnostic endpoints:** Routes analysis across configurable LLM providers (with patch/validation tuned primarily for Anthropic models).
* **Deterministic code-graph anchor:** Builds a single shared call/symbol graph across 17+ languages in Phase 1 before dispatching LLM reviewers.
* **Deduplicated exploit chains:** Merges overlapping alerts across detectors and chains multi-step paths inside `S7–S9` before emitting `SARIF 2.1.0`.
* **Independent patch panel:** Re-evaluates remediation patches separately inside `S11` to block incomplete or regressive automated fixes.

```mermaid
flowchart LR
  Repo["Target Worktree (Pre-Scan Hash)"] --> Gate["Cedar Gate (Block Live HTTP Probes by Default)"]
  Gate --> SB["Tier 1 / Tier 2 srx-sandbox + Host Egress Proxy"]
  SB --> CLI["vvaharness (--stop-after s9 / --mode report-only)"]
  CLI --> Hash["Post-Scan Hash Check (read_only_verified)"]
  Hash --> SARIF["SARIF 2.1.0 to srx-audit.db"]
```

---

## Release Notes and Feature Evolution

* **`v1.7.0` (`3,307` stars, pushed `2026-12-18`):** Active `Apache-2.0` release line (`NOASSERTION` on GitHub API) organizing scans into 12 stages (`S0–S11`) with `SARIF 2.1.0` reporting.
* **Project Glasswing inspiration:** Released by Visa to shorten Mean Time to Adapt across multi-language enterprise codebases.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** wrapper only; forced read-only via `--stop-after s9`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--stop-after s9` | CLI flag | Stops before `S10` source edits | Always injected by adapter |
| `--mode report-only` | CLI flag | Non-mutating CI scan mode | Required for audit lanes |
| `S6` live HTTP probe | Stage opt | Sends active exploit requests | Disabled by `Cedar` default |
| `SARIF 2.1.0` output | Report | Structured finding exchange | Imported to `srx-audit.db` |
| `read_only_verified` | Hash check | Pre/post worktree digest match | Quarantines unexpected writes |

---

## Developer Workflow Analysis

1. **Prep and hash:** Sharbh records the pre-scan worktree hash, confirms `Cedar` blocks live HTTP probes, and launches `vvaharness` inside Tier 1/2 `srx-sandbox`.
2. **Read-only staged audit:** `vvaharness` executes `S0–S9` (`--stop-after s9`), building the code graph, running skill subagents, and emitting `SARIF 2.1.0`.
3. **Post-scan ingest:** Sharbh verifies the post-scan hash (`read_only_verified = true`) and imports deduplicated findings into `srx-audit.db` for human triage.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,307` GitHub stars, release `v1.7.0`, pushed `2026-12-18`, SPDX `NOASSERTION` (`visa/visa-vulnerability-agentic-harness`, `Apache-2.0`).
* **Language breadth:** Symbol extraction spans 17+ languages; deep taint focus covers Python, Java, C#, and JS/TS.
* **Benchmark note:** Sharbh contains no measured false-positive or recall comparison between `vvaharness` and native `ast-grep-core` + `EGM` Goldfish security lenses on Rust crates (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Python `3.11+` runtime surface:** Adds external Python environments and supply-chain upkeep compared with pure-Rust binaries.
* **High token burn and cloud egress:** Full `S0–S11` passes transmit substantial source context to remote LLM APIs with run-to-run variance.
* **Uneven Rust analysis depth:** Deep taint detectors target Python/Java/C#/JS/TS—leaving complex Rust macros and `unsafe` blocks under-covered.
* **Mutating default execution:** Bare `vvaharness` violates read-only-first security scanning unless forced to `--stop-after s9`.
* **Active probe blast radius:** Optional `S6` live HTTP probes threaten unintended staging or production endpoints without egress locks.
* **CVE status:** `Undisclosed` in repo snapshot; monitor Python dependencies and enforce strict read-only mount guards.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` 12-stage architecture; deterministic Phase 1 code graph; independent adversarial verification (`S6`) and patch panel (`S11`); `SARIF 2.1.0` output.
* **Weaknesses:** Mutating default (`S10`/`S11`); optional live HTTP probes (`S6`); Python `3.11+` runtime; high token burn; thinner Rust `unsafe`/macro coverage.
* **Opportunities:** Reuse the staged graph + adversarial verifier design inside pure-Rust `srx-verify` with `ast-grep-core` and `srx-index`.
* **Threats:** Unconfined `vvaharness` edits primary worktrees or probes staging endpoints; SPDX `NOASSERTION` complicates automated license gates.

### Strategic Takeaways

* Never invoke `vvaharness` without `--stop-after s9`, pre/post worktree hashing, and egress-blocked live HTTP probes.
* Build daily security verification natively in pure-Rust `srx-verify` (`ast-grep-core`, `SCIP`/`LSP`, EGM Goldfish lenses, `srx-oracle`).

---

## Competitive Positioning and TCO

| Dimension | `Visa VVAH` (`Apache-2.0` Python) | Classic SAST (`SARIF` rules) | `srx-verify` (Pure Rust) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + API tokens) | Free OSS to `$100s/dev/mo` | `MIT` (`$0` local) | Core strictly `MIT` |
| **Runtime Deps** | Python `3.11+` + LLM APIs | Standalone scanner binary | Pure Rust (`0` Python) | Zero Python in `srxd` |
| **Mutating Default** | Yes (`S10` edits in place) | No (read-only) | No (strict read-only) | Read-only-first |
| **Rust `unsafe` Depth** | Limited vs Python/Java/C# | Rule-dependent | `ast-grep-core` + `Miri`/Kani | Deep Rust coverage |
| **Sharbh Status** | Sandboxed `Interop` (`--stop-after s9`) | Optional CI lane | Built-in Tier 0–2 gate | Verified hash guard |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise AppSec** | Audit polyglot `Java`/`C#`/`TS` repos. | Single-pass LLM scanners are noisy. | Low; emit standard `SARIF 2.1.0`. | Sandboxed `Interop` wrapper. |
| **Rust Platform Eng** | Catch `unsafe` and policy flaws. | Python taint tools miss Rust macros. | Zero; native `srx-verify`. | `ast-grep-core` + `Cedar`. |
| **SecOps Admin** | Prevent scanners from editing repos. | Bare `vvaharness` mutates in place. | Zero; adapter forces `--stop-after s9`. | Pre/post worktree hash gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Spoofed target endpoint during `S6` probe. | Disable `S6` by default. | Require explicit `Cedar` approval for `S6`. |
| **Tampering** | Bare `vvaharness` mutates repo at `S10`. | Adapter injects `--stop-after s9`. | Confirm `read_only_verified` hash match. |
| **Repudiation** | Unverified LLM exploit claim in report. | `SARIF 2.1.0` run outputs. | Tag findings with `EvidenceTier`. |
| **Information Disclosure** | Full repo source sent to remote LLM. | Provider config. | Route via host proxy; support local models. |
| **Denial of Service** | `S0–S11` loop burns token quota. | `S0` auto-exclude filtering. | Cap spend/tokens at host egress proxy. |
| **Elevation of Privilege** | Active `S6` probes hit prod APIs. | Egress-isolated sandbox. | Block non-loopback targets by default. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unintended `S10` source edit** | High | Medium | Dirty/broken worktree | Post-scan hash mismatch | Quarantine run; revert worktree. |
| **Live `S6` probe hits staging/prod** | Critical | Low | External outage / alert storm | Egress proxy block log | Hard-disable `S6` outside airgap lab. |
| **High token bill on monorepo** | Medium | High | Budget overrun | Proxy token meter | Enforce `S0` excludes + token cap. |
| **SPDX `NOASSERTION` audit halt** | Low | Medium | Compliance gate flag | License scanner | Record manual `Apache-2.0` override. |
| **False-positive chain noise** | Low | Medium | Triage fatigue | `EvidenceTier` filter | Require reproducer before escalation. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise AppSec teams and SecOps leads who audit polyglot Python, Java, C#, and JS/TS repositories. |
| **Positioning & Messaging** | Positions `vvaharness` (`v1.7.0`, `3,311` stars) as an `Apache-2.0` 12-stage scanner inspired by Project Glasswing to cut Mean Time to Adapt. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`visa/visa-vulnerability-agentic-harness`) as a Python `3.11+` CLI emitting Markdown, JSON, and `SARIF 2.1.0` reports. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` (GitHub API reports `NOASSERTION`), while users fund external LLM token spend (`Undisclosed` per-scan cost). |
| **Sales Motion & Adoption Loop** | Adopts bottom-up in CI pipelines via `--mode report-only` or `--stop-after s9`, then routes `SARIF 2.1.0` alerts into PR review gates. |
| **Ecosystem, Partnerships & Moats** | Builds on Visa enterprise AppSec credibility, 17+ language symbol extraction, and independent `S6`/`S11` adversarial verification stages. |
| **Retention, Expansion & Risks** | Retains users via `SARIF 2.1.0` workflows; risks include mutating `S10` defaults, active `S6` HTTP probes, high token burn, and thin Rust `unsafe` coverage. |

### Sharbh Counter-GTM Playbook

* Position Sharbh as a safe host for `vvaharness` via `srx doctor` discovery inside Tier 1/2 `srx-sandbox` (`FF-SEC-003`), keeping Python `3.11+` outside `MIT` release archives.
* Ingest `vvaharness` `SARIF 2.1.0` outputs into `srx-audit.db` while teams expand daily Rust and `Cedar` verification natively onto `srx-verify`, `srx-index`, and `srx-oracle` (`ADR-0002`, `ADR-0006`).
* Keep `vvaharness` strictly optional and read-only by forcing `--stop-after s9` and verifying `read_only_verified` hashes. Block `S6` live probes and isolate keys in the host egress proxy (`ADR-0004`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` staged architecture separating threat modeling, specialist skill scans, adversarial verification (`S6`), exploit chaining, `SARIF 2.1.0`, and patch validation (`S11`).
* Proves independent verifier passes sharply filter single-pass scanner noise.

### How Sharbh Outperforms or Uses It

* **Out-of-process `Interop` wrapper:** Discovered via `srx doctor` (never bundled in Sharbh's `MIT` archives) and executed inside Tier 1/2 `srx-sandbox` (`ADR-0001`, `ADR-0003`, `FF-SEC-003`).
* **Hard-enforced read-only mode:** Adapter always injects `--stop-after s9` / `--mode report-only`, disables live HTTP probes unless explicitly approved by `Cedar`, and verifies pre/post worktree hashes (`read_only_verified`) (`ADR-0004`, `ADR-0008`).
* **Clean-room pure-Rust pipeline (`srx-verify`):** Mirrors staged graph + adversarial review natively using `ast-grep-core` (Tier 0), `srx-index` `SCIP`/`LSP` graphs, fresh-context EGM Goldfish verifiers, and `srx-oracle` blind holdouts (`ADR-0002`, `ADR-0006`).
* **Proxy-only credentials:** Routes remote model calls strictly through Sharbh's host credential-injecting egress proxy—zero API keys in child env vars.

### Structural Weaknesses Sharbh Refuses to Inherit

* No security scanner permitted to mutate the user's primary worktree by default.
* No Python runtimes or active HTTP exploit probes embedded inside `srxd`.
* No unverified LLM exploit narratives reported as confirmed without sandboxed reproduction or `EvidenceTier` tags.

---

## Primary Sources

* [visa/visa-vulnerability-agentic-harness GitHub repository](https://github.com/visa/visa-vulnerability-agentic-harness)
* [VVAH pipeline stages documentation](https://github.com/visa/visa-vulnerability-agentic-harness#readme)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
