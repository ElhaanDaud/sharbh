# NanoClaw (`nanocoai/nanoclaw`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [nanocoai/nanoclaw](https://github.com/nanocoai/nanoclaw) *(renamed from `qwibitai/nanoclaw`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js (~3k LOC host process), Docker container-per-agent runtime (running Bun/Node agent SDK inside), SQLite mailbox files (`inbound.db`, `outbound.db`, `journal_mode=DELETE`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **NanoClaw** (`qwibitai/nanoclaw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nanocoai/nanoclaw` | SPDX `MIT` | release `v2026.11.0` | stars `31,322` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Dual-File SQLite Mailbox IPC (`inbound.db` / `outbound.db`)
* Replaces complex IPC sockets, named pipes, or stdin streams with two mounted SQLite files per active agent session, enforcing a strict single-writer-per-file invariant:
  * **`inbound.db` (Host writes, container reads read-only):** Delivers incoming messages (`messages_in`), scheduled triggers, and routing tables (`destinations`, `session_routing`, `delivered`).
  * **`outbound.db` (Container writes, host reads read-only):** Emits agent replies (`messages_out`), `processing_ack` markers, and status updates.
* Unifies chat inputs, webhooks, cron schedules, and agent-to-agent messages under one compact message schema (~3k LOC total), avoiding corruption of host queues even if a container crashes.

### Cross-Mount Coherency Choice (`journal_mode=DELETE`)
* Explicitly disables SQLite WAL mode on bind-mounted container databases because `-shm` shared-memory files do not synchronize reliably across Docker VirtioFS / host-container mount boundaries. Uses `journal_mode=DELETE` instead for consistency.

### Container-Per-Agent Credential Airlock
* Keeps external messaging platform adapters (Slack, Discord, Telegram, WhatsApp) and API credentials exclusively on the host process; containerized agent runners have no direct access to external chat APIs.

---

## Architectural Trade-offs & Limitations

* **Per-session Docker overhead & polling latency:** Booting a Docker container per session adds startup latency and host RAM footprint; polling `inbound.db`/`outbound.db` in `journal_mode=DELETE` sacrifices WAL concurrency and low-latency push wakeups.
* **Proliferating database files:** Maintaining two SQLite files per session fragments durability, backup, audit logging, and transactional rollback across N session directories.
* **Node.js/TypeScript runtime & coarse mount isolation:** Requires Node.js on the host and Docker daemon availability (which struggles with native macOS build toolchains such as Xcode/Metal); lacks `Cedar` capability policies or blind holdout verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small, auditable (~3k LOC) MIT-licensed architecture enforcing a clean trust airlock between host messaging/credentials and isolated agent containers.
* Single-writer-per-queue discipline guarantees a misbehaving worker cannot corrupt host scheduling state.

### How Sharbh Outperforms or Uses It
* **Consolidated `EventBus` inside `srx-kernel.db` (WAL):** Replaces pairs of `DELETE`-mode SQLite files per container with one single-writer SQLite WAL table inside `srx-kernel.db` supporting push wakeups over authenticated Unix-socket RPC (`client`/`worker`/`admin` sockets with `SO_PEERCRED`/`LOCAL_PEERCRED` + capability tokens), transactional `idempotency_key` + `request_sha256` deduplication, and `UNIQUE WHERE released_at IS NULL` single-lease claiming.
* **Native Rust isolation replacing mandatory Docker:** Preserves NanoClaw's credential airlock using `srx-sandbox` Tier 2 OS confinement (`Landlock` + `seccompiler` on Linux; best-effort Seatbelt on macOS) and optional Tier 1 microVMs (`Firecracker` / `apple/containerization`), keeping all bearer credentials inside the host egress proxy rather than child environments.
* **Zero polling tax and cohesive audit trail:** Records immutable security/event entries in a separate append-only `srx-audit.db` unaffected by `HolisticCheckpoint` rollbacks, keeping idle `srxd` RSS under `<50 MB` with zero Docker daemon requirement for local coding.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory Docker daemon requirement and Node.js host dependency for local agent turns.
* Polling `journal_mode=DELETE` SQLite mailboxes duplicated as `2×N` files across session directories.
* Absence of fine-grained `Cedar` capability policies, `TrustRank × ActionRisk` memory non-amplification, or Task DAG IR scheduling.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
