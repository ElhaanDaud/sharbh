# Bernstein

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [sipyourdrink-ltd/bernstein](https://github.com/sipyourdrink-ltd/bernstein)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (`pipx` / `uv`) deterministic scheduler coordinating `40+` CLI agents with zero coordinator LLM tokens, `git worktree` isolation, `Janitor` verification gate, **HMAC-SHA256** audit log, and **Ed25519** JWS agent cards
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Bernstein** (`sipyourdrink-ltd/bernstein`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sipyourdrink-ltd/bernstein` | SPDX `Apache-2.0` | release `v4.1.2` | stars `1,224` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `bernstein init` and deterministic dispatcher coordinating `40+` external CLI coding agents. |
| **TUI** | None | No interactive terminal dashboard ships upstream. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No IDE extension ships upstream. |
| **Web** | None | No standalone web client ships upstream. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels (`pipx` / `uv`):** Installs via `pipx install bernstein` or `uv tool install bernstein`.
* **`HMAC-SHA256` chained audit log (`RFC 2104`):** Cryptographically chains every deterministic scheduling decision for tamper-evident compliance audits.
* **Signed agent cards (`Ed25519` / `EdDSA` detached JWS):** Authenticates worker capabilities and tracks per-artifact lineage.
* **Air-gapped profiles:** Supports offline enterprise deployment configurations alongside external CLI adapters.

---

## Core Concepts & Technical Mechanisms

Bernstein (`sipyourdrink-ltd/bernstein`, Sipyourdrink Ltd / Alex Chernysh) is an `Apache-2.0`, zero-token-coordinator Python orchestrator managing `40+` CLI coding agents with audit-grade governance.

* **Zero coordinator LLM tokens:** Removes LLMs completely from the scheduling loop so delegation, gating, retries, and replay cost zero tokens.
* **Deterministic plan replay:** Replaying the same plan yields the exact same task graph and execution sequence.
* **`40+` CLI agent adapters:** Coordinates `Claude Code`, `Codex CLI`, `Gemini CLI`, `Aider`, and dozens more as short-lived workers pulling from one backlog.
* **Atomically claimed backlog:** Prevents duplicate worker assignment across parallel agent crews.
* **Per-agent `git worktree` isolation:** Assigns each worker an isolated `git worktree` (or sandboxed dir for non-code artifacts) to stop file collisions.
* **`Janitor` verification gate:** Runs repository tests, linters, and typecheckers before merging or committing worker changes back.
* **Auto-commit pipeline:** Commits passing worker outputs automatically to advance multi-step backlogs.
* **`HMAC-SHA256` chained audit log (`RFC 2104`):** Records tamper-evident scheduling and verification history.
* **Signed agent cards (`Ed25519` / `EdDSA` detached JWS):** Binds worker identities and per-artifact lineage cryptographically.
* **Python & blind-oracle gap:** Runs Python wrappers without a `<50 MB` pure-Rust kernel, OS-isolated `srx-oracle` namespaces, or `Refinery` merge-queue gating against auto-commit risks.

```mermaid
flowchart LR
    Plan["Deterministic Plan (0 LLM Tokens)"] --> Sched["Python Scheduler + Atomic Backlog"]
    Sched --> W1["Worker 1..40+ CLI (git worktree)"]
    W1 --> Jan["Janitor Gate (Tests / Lint / Types)"]
    Jan --> Commit["Auto-Commit Pipeline"]
    Sched --> Audit["HMAC-SHA256 Audit Log + Ed25519 JWS Cards"]
```

---

## Release Notes and Feature Evolution

* **`v4.1.2` (verified `2026-12-20`, `1,224` stars):** Mature `Apache-2.0` Python orchestrator combining `40+` CLI adapters, `HMAC-SHA256` audit chains, `Ed25519` JWS agent cards, and air-gapped profiles.
* **Compliance hardening:** Expanded per-artifact lineage and signed worker identity primitives aimed at regulated enterprises.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `bernstein init` | CLI | Initializes backlog and deterministic plan | `srx init` + `srx-kernel.db` |
| `40+` CLI adapters | Worker config | Wraps external CLIs in short-lived jobs | `ByoExecutionTier` + `ACP` `Interop` |
| `git worktree` pool | Isolation | One worktree per parallel agent worker | Instant CoW worktrees (`srx-vcs`) |
| `Janitor` gate | Verification | Runs tests/linters/types before commit | `srx-verify` + blind `srx-oracle` |
| `HMAC-SHA256` log | Audit | `RFC 2104` chained decision ledger | Append-only hash-chained `srx-audit.db` |
| `Ed25519` JWS cards | Identity | Detached signatures for agent cards | `ApprovalReceipt` + `sigstore` / SSHSIG |

---

## Developer Workflow Analysis

1. **Plan init:** Operator runs `bernstein init` to configure an atomic backlog, air-gap profile, and CLI adapter roster (`40+` supported).
2. **Deterministic dispatch:** Zero-token Python scheduler assigns ready items atomically to short-lived CLI workers inside isolated `git worktree` dirs.
3. **`Janitor` verification:** Each finished worktree runs configured tests, linters, and typecheckers while logging `HMAC-SHA256` chained decisions and `Ed25519` JWS cards.
4. **Sharbh upgrade:** Pure-Rust `srx-kernel` keeps `0` coordinator tokens while adding `srx-sandbox`, blind `srx-oracle` namespaces, `Refinery` speculative merge queues (`never auto-push`), and 6-surface monitoring.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,224` GitHub stars on `sipyourdrink-ltd/bernstein`, release `v4.1.2`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Adapter breadth:** Coordinates `40+` terminal coding-agent CLIs with `0` LLM tokens spent inside scheduling/gating.
* **Wrapper latency & RSS:** Exact Python orchestrator RSS and worktree spawn timing versus Sharbh `<50 MB` `srxd` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong audit cryptography:** `HMAC-SHA256` (`RFC 2104`) chained audit logs and `Ed25519` detached JWS agent cards exceed typical agent wrappers.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `sipyourdrink-ltd/bernstein` `v4.1.2` as of `2026-12-20`; track Python/`pipx` deps and untrusted CLI adapter permissions.
* **Auto-commit safety risk (pain point):** Committing passing agent outputs automatically without `Refinery` merge queues, `AssertionBalanceGate`, or human `Non-Reversible` gates risks bad history.
* **Agent-visible `Janitor` tests (pain point):** Verification runs inside the agent-visible workspace rather than an OS-isolated blind `srx-oracle` namespace.
* **CLI-only supervision (pain point):** Lacks TUI, Desktop GUI, Web, Mobile, Tablet, and TV views.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Sharp zero-token deterministic scheduling thesis (`1,224` stars, `Apache-2.0`, `v4.1.2`); `40+` CLI adapters; `git worktree` isolation; `HMAC-SHA256` audit chain + `Ed25519` JWS agent cards; air-gapped profiles. |
| **Weaknesses** | Python wrapper runtime overhead; `Janitor` tests stay visible to agents (no blind `srx-oracle`); auto-commit lacks `Refinery` / `AssertionBalanceGate` safeguards; CLI-only surface. |
| **Opportunities** | Validating deterministic zero-token coordination with cryptographic audit chains directly strengthens Sharbh's `srx-kernel` + `srx-audit.db` story. |
| **Threats** | Auto-committing weakened tests eroding user trust; managing `40+` fast-changing external CLI flag surfaces creating high adapter churn. |

### Strategic Takeaways

* **SO:** Keep Sharbh coordination strictly `0` LLM tokens inside pure-Rust `srx-kernel` (`Run`, `Task`, `Dispatch`, leases, breakers) backed by hash-chained `srx-audit.db`.
* **WO:** Upgrade `Janitor` checks into blind `srx-oracle` mount namespaces + `AssertionBalanceGate` so agents cannot weaken tests to trigger auto-commits.
* **ST:** Confine every external CLI adapter under `srx-sandbox` + `ScopedReverseProxy` badged `ToolGate: OsSandboxOnly` (`ByoExecutionTier`).
* **WT:** Stage verified merges sequentially in `Refinery` (`never auto-push`) with 6-surface operator review.

---

## Competitive Positioning and TCO

| Dimension | `Bernstein` (`v4.1.2`) | `Archon` (`v0.20.2`) | `srx-kernel` + `Refinery` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) + API | `MIT` (`$0`) + API | `MIT` (`$0`) | `MIT` core, zero Python tax |
| **Coordinator Cost** | **`0` LLM tokens** (Python) | Hybrid YAML + AI | **`0` LLM tokens** (Rust) | Pure-Rust `<50 MB` `srxd` |
| **Offline / Air-Gap** | Air-gapped profiles | Local repo + CLI | Fully offline | `AirgapLocal` default |
| **Audit Crypto** | `HMAC-SHA256` + `Ed25519` JWS | Web checkpoint | Hash-chained `srx-audit.db` | Ed25519 `ApprovalReceipt` |
| **Verification Gate** | Worktree `Janitor` | Worktree bash nodes | Blind `srx-oracle` + `Refinery` | Never auto-push |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cost-Focused Fleet Lead** | Run parallel CLI crews with zero coordinator token burn. | LLM supervisors waste tokens and drift non-deterministically. | Low; deterministic DAG mental model. | `0`-token pure-Rust `srx-kernel` + persistent breakers. |
| **Compliance Architect** | Prove who scheduled what using cryptographic audit logs. | Most orchestrators log plain mutable JSON files. | Low; `HMAC`/`Ed25519` align with `srx-audit.db`. | Hash-chained `srx-audit.db` + signed `ApprovalReceipt`. |
| **Multi-CLI Operator** | Mix `Claude`, `Codex`, `Gemini`, `Aider` safely. | Unconfined external CLIs risk secret leaks and bad commits. | Low; wrap via `ACP` / `ByoExecutionTier`. | `srx-sandbox` + `ScopedReverseProxy` + `Refinery`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue worker spoofs completion card. | `Ed25519` / `EdDSA` detached JWS agent cards. | Bind receipts to exact `ChangeId` and test hash. |
| **Tampering** | Worker alters `Janitor` tests to force auto-commit. | Worktree isolation separates concurrent peers. | Needs blind `srx-oracle` mount namespace. |
| **Repudiation** | Operator or worker alters scheduling audit history. | `HMAC-SHA256` (`RFC 2104`) chained audit log. | Store HMAC key outside agent-readable files. |
| **Information Disclosure** | External CLI reads host API keys from `environ`. | Air-gapped deployment profiles. | Enforce `ScopedReverseProxy` secret injection. |
| **Denial of Service** | Stuck CLI worker stalls backlog lease forever. | Short-lived worker dispatch model. | Add lease expiry + persistent 5 breakers. |
| **Elevation of Privilege** | Auto-commit advances malicious edit without human gate. | `Janitor` test/lint/type checks. | Require `Refinery` + `Non-Reversible` human sign-off. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Auto-commit merges weakened test** | Critical | Medium | Broken tests / bad repo history | `AssertionBalanceGate` / `srx-oracle` | Block auto-commit behind `Refinery` queue. |
| **Broken adapter on `40+` CLI update** | Medium | High | Dispatched task fails on CLI flag | Adapter smoke test | Prefer `ACP` standard over brittle flag parsing. |
| **Leaked `HMAC` audit key inside workspace** | High | Low | Forged audit chain entries | Key-location audit | Keep audit keys outside `srx-sandbox` mounts. |
| **Parallel worktree disk bloat** | Low | High | SSD exhaustion | Worktree GC monitor | Auto-prune merged/expired CoW worktrees. |
| **Missing multi-surface failure visibility** | Low | High | Stalled runs noticed late | Operator alert gap | Push `OSC 7501` status across all 6 surfaces. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cost-conscious multi-agent fleet operators and regulated enterprise engineering leads coordinating `Claude Code`, `Codex CLI`, `Gemini CLI`, and `Aider` under strict audit rules. |
| **Positioning & Messaging** | Zero-LLM-token deterministic Python orchestrator delivering reproducible task replay, `HMAC-SHA256` (`RFC 2104`) audit chains, and `Ed25519` JWS agent cards across `40+` CLIs. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`sipyourdrink-ltd/bernstein`, `1,224` stars, `v4.1.2`), PyPI (`pipx` / `uv tool install`), `bernstein.run` documentation, and air-gapped enterprise guides. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` Python CLI package; users supply underlying CLI coding agent subscriptions or API keys (`Undisclosed` commercial enterprise support pricing). |
| **Sales Motion & Adoption Loop** | Engineers install via `uv` or `pipx`, initialize atomic backlogs with `bernstein init`, and adopt air-gapped profiles plus signed artifact lineage across compliance teams. |
| **Ecosystem, Partnerships & Moats** | Broad `40+` external CLI adapter matrix, zero-token scheduler economics, and built-in cryptographic audit logs (`HMAC-SHA256` and detached `Ed25519` JWS). |
| **Retention, Expansion & Risks** | Auto-commit pipelines risk merging weakened tests without blind `srx-oracle` isolation or `Refinery` gates, while `40+` CLI flags create high Python wrapper maintenance churn. |

### Sharbh Counter-GTM Playbook

* Displace Python wrapper overhead and unsafe auto-commit loops when teams scale parallel CLI crews or hit adapter breakage.
* Keep the `0` coordinator LLM token model inside `<50 MB` pure-Rust `srx-kernel`. Upgrade `Janitor` into blind `srx-oracle` namespaces, `AssertionBalanceGate`, `Refinery` merge queues, `srx-sandbox`, `ScopedReverseProxy`, and `srx-audit.db` (`ADR-0007`).
* Pitch zero-token deterministic Rust orchestration with `ApprovalReceipt` provenance and `6`-surface visibility (`CLI`, `TUI`, `Desktop`, `Web`, `Mobile`, `TV`). Never auto-push unreviewed agent commits.

---

## How Sharbh Surpasses or Uses This

### What Makes Bernstein Effective Today

* Proves deterministic scheduling costs zero coordinator LLM tokens (`1,224` stars, `Apache-2.0`, `v4.1.2`), backed by `40+` CLI adapters, `git worktree` isolation, `HMAC-SHA256` audit chains, and `Ed25519` JWS agent cards.

### How Sharbh Outperforms or Uses It

* **Zero-token pure-Rust kernel (`srx-kernel`):** Schedules `Run`, `Task`, `Dispatch`, leases, and 5 circuit breakers deterministically with `0` coordinator tokens inside `<50 MB` `srxd`.
* **Hardened `ByoExecutionTier`:** Confines external CLIs inside `srx-sandbox` with `ScopedReverseProxy` secret injection and `ToolGate: OsSandboxOnly` badges (`ADR-0007`).
* **Blind `srx-oracle` + `Refinery`:** Validates outputs outside agent visibility and stages speculative merges sequentially (`never auto-push`) across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spending LLM tokens on deterministic scheduling and retry bookkeeping.
* Auto-committing unreviewed agent edits without `Refinery` and `AssertionBalanceGate` checks.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Bernstein.

---

## Primary Sources

* [sipyourdrink-ltd/bernstein GitHub repository](https://github.com/sipyourdrink-ltd/bernstein)
* [Bernstein Official Site](https://bernstein.run/)
* [Bernstein Package on PyPI](https://pypi.org/project/bernstein/)
* [Bernstein Releases (`v4.1.2`)](https://github.com/sipyourdrink-ltd/bernstein/releases)

---

## Cross-References

* [Archon Dossier](../archon/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
