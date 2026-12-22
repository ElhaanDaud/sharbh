# Replit Agent (`Agent 3` / Agent Habitat)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Replit Agent](https://replit.com/products/agent) | [Replit Agent 3 Blog](https://blog.replit.com)
* **Access & License:** **Proprietary** commercial cloud SaaS (managed cloud containers, database hosting, and usage-based billing)
* **Language / Stack:** Cloud container / microVM infrastructure ("Agent Habitat") with **Nix** (`replit.nix`) declarative environments; Replit Desktop adds local Microsoft Execution Containers (internal harness unverified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Replit Agent**
<!-- srx:research:start -->
* **Verified Snapshot:** source `replit.com/products/agent` (Agent 3, 200-min autonomy + holistic checkpoints) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Hosted browser/desktop/mobile agent studio rather than an offline local CLI. |
| **TUI** | None | No terminal UI ships. |
| **Desktop GUI** | Full | Replit Desktop wraps projects with sandboxed local Microsoft Execution Containers. |
| **IDE** | Full | Full browser-hosted code editor, console, live preview, DB browser, and deploy pipeline. |
| **Web** | Full | Primary Replit Agent 3 cloud experience with automated browser self-testing. |
| **Mobile** | Full | Native iOS and Android apps provide agent chat, multi-file tabs, and live artifact previews. |
| **Tablet** | Partial | Runs inside responsive mobile/web surfaces. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent 3 extended autonomy:** Advertises up to `200` minutes of continuous autonomous execution managing task lists, builds, and self-correction with minimal babysitting.
* **Built-in browser self-testing:** Automatically launches a headless browser, clicks UI elements, fills forms, tests APIs, and repairs visual or runtime defects inside the loop.
* **Holistic checkpoints:** Snapshots project files, installed packages, LLM conversation history, agent memory, and **dev database state** atomically while isolating production databases.
* **4-stage deployment pipeline:** Issues short-lived task-scoped tokens/proxies across provisioning, building, bundling, and promotion stages.

---

## Core Concepts and Technical Mechanisms

* **Synchronized state rollback:** Restores files, chat context, agent memory, and dev DB state together as one unit to eliminate split-brain debugging after failed agent turns.
* **Declarative Nix reproducibility (`replit.nix`):** Pins compilers, system libraries, and runtimes cleanly inside Agent Habitat containers.
* **Agent-and-workflow generation:** Spawns specialized sub-agents and natural-language automations wired to external tools (Slack, Stripe, Postgres) directly from prompts.
* **Isolated dev/prod DB split:** Blocks destructive schema experiments from corrupting live production databases.
* **Extended autonomy (`200` min):** Runs task lists, builds, and self-correction loops continuously for up to `200` minutes with minimal supervision.
* **Automated headless browser QA:** Clicks UI elements, fills forms, tests APIs, and fixes runtime or visual bugs directly inside the Agent 3 loop.
* **Atomic holistic checkpoints:** Snapshots project files, installed packages, LLM chat history, agent memory, and dev database state together as one rollback unit.
* **Four-stage scoped deployments:** Issues short-lived task-scoped tokens/proxies across provisioning, building, bundling, and promotion stages.
* **Hybrid desktop container option:** Wraps Replit Desktop projects inside local Microsoft Execution Containers alongside cloud Agent Habitat (`replit.nix`).
* **Multi-surface execution parity:** Synchronizes `Agent 3` chat, multi-file tabs, live previews, DB browser, and deploy status across `Web`, `Desktop`, `iOS`, and `Android`.
* **Two-phase rollback target (`HolisticCheckpoint`):** Sharbh models atomic snapshots via `{checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch_ref, phase}` (`Preparing | Committed | RollingBack | Degraded`).
* **Non-rewindable safety ledgers:** Keeps `srx-audit.db`, the `5` circuit-breaker counters, `srx-oracle` probe budgets, and `sigstore` attestations strictly append-only across workspace restores (`ADR-0004`, `ADR-0007`).
* **External database branching (`DbBranchProvider`):** Integrates `Dolt`/`DoltgreSQL`, `Neon`, and `Supabase` dev branches cleanly while guarding `prod` databases from destructive schema edits.
* **Side-effect warning boundary:** Flags non-reversible external calls (emails, `Stripe`, `git push`) explicitly before any checkpoint rollback executes inside `srx-kernel`.

```mermaid
flowchart LR
    Prompt["User Goal (Web / Desktop / Mobile)"] --> Agent["Replit Agent 3 (Up to 200-min Loop)"]
    Agent --> Hab["Agent Habitat (Nix replit.nix)"]
    Hab --> Test["Automated Browser Self-Test"]
    Test --> Agent
    Hab --> Ckpt["Holistic Checkpoint (Files + Chat + Dev DB)"]
    Ckpt -. "Isolated from Prod" .-> Prod["4-Stage Deploy (Scoped Tokens)"]
```

---

## Release Notes and Feature Evolution

* **Agent 3 extended autonomy:** Expanded continuous runs up to `200` minutes with built-in headless browser self-testing, holistic checkpoints (files, packages, chat, memory, and dev DB isolated from prod), and 4-stage scoped-token deployment.
* **Replit Desktop local containers:** Added local Microsoft Execution Containers alongside cloud Agent Habitat (`replit.nix`) workspaces.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Mechanism | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Environment pin** | `replit.nix` | Declarative Nix packages and system libraries | Typed `srx-sandbox` recipes |
| **Execution habitat** | Cloud Habitat vs. Desktop containers | Cloud microVM/container or local container | Tier 2 OS / Tier 1 microVM |
| **Holistic checkpoints** | Files + packages + chat + memory + dev DB | Isolated from production database | Two-phase `HolisticCheckpoint` WAL |
| **Deploy pipeline** | 4-stage token scopes | Provision, build, bundle, promote | Scoped `Cedar` deploy receipts |

---

## Developer Workflow Analysis

1. **Goal submission:** Developer describes an app or feature from web, desktop, or mobile and pins dependencies in `replit.nix`.
2. **Autonomous build and self-test:** Agent 3 edits code, launches a headless browser, clicks UI controls, tests APIs, and repairs failures in a loop up to `200` minutes.
3. **Atomic checkpointing:** Each milestone snapshots files, packages, conversation history, memory, and dev database state while keeping prod isolated.
4. **Scoped promotion:** Accepted builds move through a 4-stage deployment pipeline with short-lived task-scoped tokens.

---

## Empirical Metrics and Benchmarks

* **Max autonomous run length:** Official Agent 3 release notes report continuous autonomous runs up to **`200` minutes** (`Unmeasured` independently for success rate and token cost per run).
* **Self-test token cost:** Continuous visual browser testing multiplies token and compute consumption on long runs (`Undisclosed` average cost per app).
* **Offline capability:** Cloud mode requires continuous internet connectivity and Replit billing (`0%` offline parity on cloud habitat).

---

## Security Posture, CVEs, and User Pain Points

* **Naive rollback audit hazard:** Rolling back security logs, spend counters, or probe counts alongside workspace files erases forensic evidence and resets runaway circuit breakers unless append-only ledgers stay strictly separate.
* **Long-run spend blowouts:** `200`-minute autonomous loops burn usage-based credits rapidly without hard user-configured SQLite circuit breakers.
* **Proprietary cloud & DB lock-in:** Managed Agent Habitat containers, Nix overlays, and hosted Postgres lock teams into Replit's commercial platform.
* **Non-reversible side effects:** Rolling back a checkpoint cannot undo external emails, Stripe calls, or `git push` operations unless flagged explicitly before restore.

---

## Architectural Trade-offs and Limitations

* **Closed SaaS harness:** Cannot audit, fork, or self-host Replit Agent 3 inside `MIT` deployments.
* **Cloud compute dependency:** Even Replit Desktop ties orchestration and hosted DBs back to proprietary Replit services.
* **High latency for local systems repos:** Poor fit for offline Rust, C++, embedded, or native mobile compiler loops.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Atomic holistic checkpoints sync files, packages, chat, memory, and dev DB state (isolated from prod). | Closed proprietary SaaS platform blocks auditing, forks, and self-hosted `MIT` deployments. |
| Built-in headless browser self-testing closes visual/UI bug loops without manual copy-paste. | `200`-minute loops burn usage credits rapidly without hard user-configured circuit breakers. |
| Declarative `replit.nix` pins compilers, libraries, and runtimes cleanly inside Agent Habitat. | Managed containers, Nix overlays, and hosted Postgres create deep Replit commercial lock-in. |
| Spans Web, Desktop (Microsoft Execution Containers), and native iOS/Android mobile apps. | Poor fit for offline Rust, C++, embedded, or native mobile compiler loops (`0%` cloud offline). |

| Opportunities | Threats |
| :--- | :--- |
| Build two-phase `HolisticCheckpoint` WAL manifests in `srx-kernel` over SQLite + `DbBranchProvider`. | Naive rollback of audit logs, spend counters, or probe counts destroys forensic evidence. |
| Keep `srx-audit.db`, 5 circuit breakers, `srx-oracle` budgets, and `sigstore` strictly non-rewindable. | Rolling back workspace state cannot undo external emails, Stripe charges, or `git push`. |
| Replace hosted Agent Habitat with local `SandboxProvider`, egress proxies, and MCP/Playwright QA. | Continuous visual browser testing multiplies token/compute bills (`Undisclosed` avg cost). |
| Badge non-reversible external side effects explicitly before any user-triggered rollback runs. | Cloud outages halt hosted IDE, DB browser, and deployment pipelines completely. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt holistic state checkpoints and browser self-testing inside `MIT` `srx-kernel` + `DbBranchProvider` (`Dolt`, `Neon`, `Supabase`) + Playwright MCP.
* **WO (Weaknesses + Opportunities):** Eliminate SaaS lock-in and runaway `200`-min spend via local `SandboxProvider`, local `srx-llm`, and 5 hard SQLite circuit breakers.
* **ST (Strengths + Threats):** Never rewind append-only `srx-audit.db`, spend counters, probe budgets, or `sigstore` attestations — emit superseding tombstones instead.
* **WT (Weaknesses + Threats):** Badge non-reversible external side effects before restore and never couple checkpoints to proprietary hosted containers.

## Competitive Positioning and TCO

| Dimension | Replit Agent (`Agent 3`) | Direct Rivals (`devin` / `v0-bolt-lovable`) | Sharbh (`srx-kernel` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Proprietary cloud SaaS usage billing (`Undisclosed` avg cost/app). | `devin`: `$0`–`$200`/mo + ACU. `v0`/`lovable`: SaaS tiers. | `MIT` pure-Rust core; \$0 SaaS fee with local `srx-llm` or BYOK. |
| **Idle Footprint** | Cloud Agent Habitat (`replit.nix`); success rate `Unmeasured` in Sharbh. | Cloud-hosted container/microVM stacks. | `<50 MB` idle `srxd` + local CoW worktrees and Tier 2 sandboxes. |
| **Offline / Air-Gap** | `0%` offline parity on cloud Agent Habitat and hosted DBs. | Cloud-bound primary runtimes. | 100% air-gapped local editing, builds, checkpoints, and QA. |
| **Extensibility** | `replit.nix`, Slack/Stripe/Postgres automations, 4-stage deploy tokens. | `devin`: `ACP` + `DeepWiki`. | `DbBranchProvider`, `SandboxProvider`, `MCP`, `WASI 0.3`, `Cedar`. |
| **Governance / License** | Proprietary closed SaaS (`replit.com`). | Proprietary commercial platforms. | `MIT` core repo with zero vendor DB/container lock-in. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rapid App Prototyper** | Turn one prompt into a tested web app with dev DB rollback and simple deploys. | `200`-min loops burn unpredictable credits and lock apps into hosted Postgres. | Medium: `replit.nix` migrates, but hosted DBs and SaaS deploy glue lock in. | Local-first `HolisticCheckpoint` + `DbBranchProvider` + Playwright MCP. |
| **Full-Stack Systems Dev** | Iterate on Rust/C++/embedded repos with atomic file/chat/DB checkpoints. | Poor cloud latency and zero offline parity for heavy native compilers. | Low: local Git repos and open DB branches stay portable. | Native `<50 MB` `srxd` + instant CoW worktrees + `srx-oracle`. |
| **Security & Audit Lead** | Recover cleanly from bad agent runs without erasing audit logs or spend counters. | Naive rollback risks resetting forensic logs, safety counters, or probe limits. | Low: non-rewindable WAL rules apply cleanly to any repo. | Two-phase `HolisticCheckpoint` + immutable `srx-audit.db` tombstones. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Replit Agent | Current Mitigation (`Agent 3`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Over-scoped deploy token reused across unrelated build/promote stages. | 4-stage deployment issues short-lived task-scoped tokens. | Scoped `Cedar` deploy receipts pinned per lease and stage boundary. |
| **Tampering** | Failed rollback mixes old files with newer chat memory or live DB schema. | Atomic holistic checkpoints isolated from production DB. | Two-phase WAL (`Preparing | Committed | RollingBack | Degraded`) manifest. |
| **Repudiation** | Workspace rollback erases security logs, spend counters, or probe counts. | Closed platform internals (`Undisclosed` ledger separation). | Never rewind `srx-audit.db`, 5 breakers, `srx-oracle`, or `sigstore` logs. |
| **Information Disclosure** | Agent automation leaks secrets to external Slack/Stripe/Postgres hooks. | Short-lived proxies and isolated dev/prod DB split. | Host `ByoProxyInjected` egress redacts secrets; explicit `Cedar` grants. |
| **Denial of Service** | `200`-minute visual browser loop exhausts credits and container compute. | Cloud billing ceilings and managed container limits. | Five hard `srx-flow` circuit breakers halt time, retries, tokens, and spend. |
| **Elevation of Privilege** | Prompt-injected web page during browser self-test triggers prod/Stripe action. | Dev/prod DB split and scoped stage tokens. | Tag browser content `TrustRank::ToolOutput` and badge irreversible actions. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Rollback resets audit log or spend breaker** | Critical | Medium | Lost forensics and bypassed runaway-cost protection. | Ledger separation invariant check failure. | Keep `srx-audit.db` and breaker counters strictly append-only. |
| **Restore leaves external side effect live** | High | High | Duplicate emails, Stripe charges, or pushed Git commits. | Pre-restore side-effect badge listing external calls. | Warn explicitly before restore; require manual compensation steps. |
| **`200`-min loop burns massive usage bill** | High | High | Unplanned SaaS invoice spike on stuck UI bug. | Usage counter alert mid-run. | Enforce hard local dollar/retry circuit breakers in `srx-flow`. |
| **Cloud outage halts IDE and hosted DB** | Medium | Medium | Complete stall across dev, QA, and deploy pipelines. | Browser/API timeout error. | Run local `SandboxProvider`, SQLite/`Dolt`, and Playwright offline. |
| **Partial checkpoint corrupts workspace state** | High | Low | Split-brain mismatch between files and DB branch. | WAL `phase != Committed` recovery check on boot. | Roll forward/back cleanly via two-phase `HolisticCheckpoint` manifest. |
| **Browser self-test hits prompt injection** | High | Medium | Agent clicks unsafe link or alters test fixtures. | `TrustRank::ToolOutput` policy denial alert. | Confine browser QA to ephemeral sandboxed profile with zero prod creds. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rapid app prototypers, solo founders, and product teams who want prompt-to-deployed web apps without local toolchain setup or cloud DB ops. |
| **Positioning & Messaging** | Autonomous `Agent 3` studio that runs up to `200`-minute unattended builds, headless browser self-tests, holistic checkpoints, and 4-stage cloud deploys. |
| **Distribution & Acquisition Channels** | Browser IDE (`replit.com`), Replit Desktop (Microsoft Execution Containers), native iOS and Android apps, and viral live-preview app links. |
| **Pricing, Packaging & Monetization** | Proprietary cloud SaaS with usage-based compute, AI credit, and managed Postgres billing (`Undisclosed` average cost per completed app in dossier). |
| **Sales Motion & Adoption Loop** | Product-led self-serve sign-up converts prompt trials into repeat usage spend as `200`-minute loops and visual QA multiply credit burn. |
| **Ecosystem, Partnerships & Moats** | Tight vertical lock-in across `replit.nix` Agent Habitat containers, managed dev/prod Postgres, and built-in Stripe and Slack integrations. |
| **Retention, Expansion & Risks** | Zero offline cloud parity, unpredictable `200`-minute invoice spikes, non-reversible external calls on restore, and poor fit for local Rust/C++ systems repos. |

### Sharbh Counter-GTM Playbook

* **Local-first cost and lock-in wedge:** Target teams hit by `200`-minute SaaS credit burn, `0%` cloud offline parity, and proprietary Agent Habitat/Postgres lock-in.
* **Migration and PoV path:** Pair `srx-kernel` two-phase `HolisticCheckpoint` WAL manifests (`FF-VCS-002`) with portable `DbBranchProvider` (`Dolt`, `Neon`, `Supabase`), local `SandboxProvider`, and Playwright MCP self-tests. Keep `srx-audit.db` ledgers non-rewindable and enforce 5 SQLite circuit breakers (`ADR-0004`, `ADR-0007`).
* **Counter-messaging:** Own full-stack checkpoints, dev DB branches, and browser QA inside an auditable `MIT` `<50 MB` Rust core. Eliminate SaaS fees and display explicit side-effect restore warnings.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Synchronized snapshots across files, conversation history, memory, and dev databases eliminate split-brain debugging after failed agent edits.
* Built-in browser self-testing closes the UI bug-fix loop cleanly without manual copy-paste.

### How Sharbh Outperforms or Uses It

* **Two-phase `HolisticCheckpoint` WAL manifest (`srx-kernel`):** Binds `{checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch_ref, phase}` (`Preparing | Committed | RollingBack | Degraded`) over single-writer SQLite and optional `DbBranchProvider` (`Dolt`/`DoltgreSQL`, `Neon`, `Supabase`) (`ADR-0001`, `ADR-0003`, `FF-VCS-002`).
* **Non-rewindable append-only ledgers:** **Never** rewinds `srx-audit.db`, the 5 circuit-breaker counters, `srx-oracle` probe budgets, or `sigstore` attestations — emits superseding tombstones instead and badges non-reversible side effects before restore (`ADR-0004`, `ADR-0007`).
* **Local-first environment + browser testing:** Replaces hosted Agent Habitat containers with local `SandboxProvider` backends, host egress proxies, and MCP/Playwright self-tests offline (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never couple holistic checkpoints or dev DB branching to proprietary hosted SaaS containers.
* Never rewind audit logs, safety counters, or oracle probe budgets during workspace rollback.
* Never silently erase non-reversible external side effects without explicit pre-restore warnings.

---

## Primary Sources

* [Replit Agent Official Page](https://replit.com/products/agent)
* [Replit Blog: Agent 3 Announcement](https://blog.replit.com)
* [Replit Documentation](https://docs.replit.com)

---

## Cross-References

* [v0 / Bolt.new / Lovable Dossier](../v0-bolt-lovable/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
