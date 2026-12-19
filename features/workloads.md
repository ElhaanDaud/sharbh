# Feature Spec: De-Facto ADE Host for Software Factories (`trinity`, `mycelium`, `yantra`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-daemon`, `ade-vcs`, `ade-sandbox`, `ade-oracle`, `ade-index-worker`, `ade-llm-worker`, `ade-cluster-bridge`
* **ADRs:** [ADR Index](../adr/README.md)
* **References:** [Feature Matrix](./matrix.md) | [Orchestration](./orchestration.md) | [Security](./security.md) | [Tokens](./tokens.md) | [Auth](./auth.md) | [Surfaces](./surfaces.md) | [Trinity](../design/trinity/README.md) | [Mycelium](../design/mycelium/README.md) | [Yantra](../design/yantra/README.md)

Sharbh serves as the de-facto ADE host for running complex, multi-agent software factories such as `trinity`, `mycelium`, and `yantra`.

> **Clean-Room Boundary:** Sharbh runs user-owned workspaces inside isolated sandboxes. Sharbh copies zero source code, prompts, templates, or schemas from unlicensed repositories into its `MIT` Rust core.

---

## 1. Factory Hosting Architecture

```mermaid
flowchart TD
    UI["All 5 Surfaces (CLI, GUI, Web, Mobile, Tablet)"] --> Kernel["ade-daemon (Task DAG, 5 Breakers, HolisticCheckpoint)"]
    Kernel --> Gate["AgentPolicyGate (Cedar + Z3 + Deny-Wins OPA)"]
    Gate --> Tri["trinity-class (1.17M LOC Python, 13 DBs, 10-14 h Runs)"]
    Gate --> Myc["mycelium-class (Security Pipelines, Evidence Custody)"]
    Gate --> Yan["yantra-class (11 Submodules, ERP Hot-Path Stack)"]
    Kernel --> Llm["ade-llm-worker (6-Stage Tokens + sticky-cache Auth)"]
    Kernel --> Idx["ade-index-worker (LRU LSPs + FTS5 + SCIP)"]
    Kernel --> Oracle["ade-oracle (Separate-NS Holdouts)"]
    Kernel --> Burst["Lazy ade-cluster-bridge (Optional K8s Burst)"]
```

---

## 2. Target Workload Requirements

| Workload Class | Observed Scale Challenge | Sharbh Native Host Capability |
| :--- | :--- | :--- |
| **`trinity`-class** | `1.17M LOC` Python `>=3.15`, 13 submodule DBs, 533-module cycles, `10–14 h` / `~$125` runs, 286 unverified scenarios. | Resumable `ade-pty-shim`, `HolisticCheckpoint`, 6-stage token compaction, `sticky-cache` auth rotation, `ade-oracle` barriers, 5 SQLite breakers, and optional `ade-cluster-bridge` burst. |
| **`mycelium`-class** | Security and evidence pipelines, `Bucket D` / `Bucket N`, `TrustRank × ActionRisk`, `O_NOFOLLOW` custody. | `Tier 1`/`Tier 2` Landlock, seccomp, Seatbelt, or microVM confinement, `Cedar` + Z3 checks, hash-chained `ade-audit.db`, and cold EGM review. |
| **`yantra`-class** | 11 submodules, Odoo/ERP hot-path isolation, single-lease claiming, multi-stage `PIPELINE_STAGE`. | CoW submodule worktrees (`clonefile`/`FICLONE`), LRU `LSP` eviction (`400 MB–2 GB` cap), supervised cgroup v2 / kqueue service trees, and single-active SQLite leases. |

---

## 3. Operational Guarantees

* **Zero orphan service trees:** Supervise Python, DB, ERP, and test subprocesses inside Linux cgroup v2 or macOS `kqueue` (and Windows job objects). Reap every child cleanly on cancel or crash.
* **Bounded daemon memory:** Keep `ade-daemon` under `50 MB` idle RSS while hosting million-line polyglot workspaces. Evict idle `LSP` servers automatically under pressure.
* **Cost and rate-limit resilience:** Pair Stage 1–6 token savings with `sticky-cache` multi-account rotation and 5 persistent SQLite breakers so `10–14 h` runs survive HTTP `429` storms without runaway bills.
* **Zero host secret exposure:** Run hosted factories through the local-CA credential-injecting proxy. Pass zero long-lived API keys into child environments.
* **Multi-surface supervision:** Watch long-running factory DAGs, inspect oracle verdicts, and approve `Cedar` `@advice("require_approval")` gates from CLI, GUI (macOS, Windows, Linux), Web, Mobile, or Tablet.

---

## 4. Verification Targets

* Cancel a simulated multi-DB factory tree and assert zero orphan child processes remain.
* Host a `1M+ LOC` synthetic workspace and confirm `ade-daemon` stays under `50 MB` idle RSS.
* Verify zero host bearer keys appear inside hosted workspace `/proc/<pid>/environ`, logs, or SQLite files.
* Restart `ade-daemon` mid-run and verify tripped SQLite breakers and `SessionManifest` PTY streams resume intact.
