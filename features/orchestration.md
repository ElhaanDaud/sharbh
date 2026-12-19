# Feature Spec: Orchestration and Task DAG

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-daemon` (`ade-kernel`), `ade-agent-worker`, `ade-ui`
* **ADRs:** [ADR-0006](../design/adr/transport.md), [ADR-0007](../design/adr/sandbox.md)
* **References:** [Feature Matrix](./matrix.md) | [OmO](../design/omo/README.md) | [Orca](../design/orca/README.md) | [Yantra](../design/yantra/README.md) | [Trinity](../design/trinity/README.md) | [Mycelium](../design/mycelium/README.md)

`ade-kernel` turns single prompts and multi-agent plans into durable, lease-fenced Task DAGs inside SQLite WAL.

---

## 1. Execution Flow

```mermaid
flowchart TD
    Goal["User Prompt or Spec (Manual / Pair / Wave / Dark Factory)"] --> Plan["Task DAG IR in ade-kernel.db"]
    Plan --> Lease["Resource Lease Broker + Single-Active Lease Claim"]
    Lease --> Workers["Parallel Disposable Workers (CoW Worktrees)"]
    Workers --> Sidecar["Read-Only Advisory Sidecar (TrustRank Guard)"]
    Workers --> Egm["Cold-Context EGM Review (Fresh Reviewers)"]
    Workers --> Break["5 SQLite Circuit Breakers in ade-audit.db"]
    Sidecar --> Workers
    Egm --> Gate["ade-oracle Holdout Barrier + Refinery"]
    Break -->|"Tripped"| Halt["Fail-Closed Stop + User Alert"]
```

---

## 2. Core Mechanisms

* **Single-active-lease claiming:** Store leases inside `ade-kernel.db` with `UNIQUE WHERE released_at IS NULL` so two workers never execute one task concurrently.
* **Parallel fan-out (`ultrawork` / `mass ulw` equivalent):** Expand complex specs into dependency DAGs across isolated CoW worktrees with zero `SUL-1.0` code copied from `OmO`.
* **Live DAG view (`Herdr`-style):** Stream `OSC 7501` and `AdeSpanEvent` updates into both GPU and TUI DAG panes.
* **Cold-context EGM review:** Replace prompt-heavy `/hyperplan` personas with fresh-context Goldfish reviewers that receive zero builder conversation summary.
* **Read-only advisory sidecar:** Run a zero-write watcher inspired by `Kibitzer` that queries `ade-index-worker`, `ade-audit.db`, and `.ade/taste.md` under `TrustRank` non-amplification.
* **Host-wide Resource Lease Broker:** Track CPU RSS, GPU VRAM, codec slots, and priority (`Interactive > Foreground > Batch`). Age queued `Batch` requests to stop starvation and attach TTLs to parent-donated slots.
* **Five persistent SQLite circuit breakers:** Record spend, retry loops, clean-pass rates, wall time, and crash counts in append-only `ade-audit.db`. Quarantine any worker after 5 crashes in 60 s.

---

## 3. Trade-offs and Mitigations

* **Same-UID worker impersonation:** Split sockets into `client`, `worker`, and `admin`. Deliver capability tokens via inherited `socketpair` FDs only, never on disk.
* **Overnight token burn:** Enforce per-DAG spend caps in `ade-audit.db` before any new dispatch lease activates.
* **Sidecar privilege creep:** Deny all write and network capabilities to the advisory sidecar so recalled memories never escalate permissions.

---

## 4. Verification Targets

* Run `turmoil` fault-injection tests to confirm single-active-lease invariants under crashes and reconnect storms.
* Confirm tripped circuit breakers remain open across daemon restarts.
