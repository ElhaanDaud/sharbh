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
