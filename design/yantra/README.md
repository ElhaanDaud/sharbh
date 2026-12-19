# Yantra (`EtharaLabs/yantra`)

* **Category:** Track 2 — Multi-Agent Orchestrators & Worktree Control Planes (reference enterprise workforce/ERP specification mined for concurrency, leasing, and pipeline patterns)
* **Source Repository:** Local checkout `/Users/sarvex/Knowledge/sharbh/yantra/` (`EtharaLabs/yantra.git`, commit `391fb30`; docs/submodules reference `EtharaOrion/yantra*`)
* **Access & License:** **No root `LICENSE` file exists — all rights reserved.** Commit `afd780e` deleted the prior MIT `LICENSE` and commit `ad043a6` appended `Copyright (c) 2026 Green Rider Technology LLP (Ethara AI). All rights reserved.` to `README.md:189` (stale MIT links remain). Target ERP dependencies include LGPL-3 Odoo 19 CE and mixed LGPL-3/AGPL-3 OCA addons. **Legal boundary for Sharbh: clean-room architectural pattern inspiration only — zero verbatim code, prose, diagram, or schema copying.**
* **Language / Stack:** Specification-only Open Knowledge Format (OKF v0.2) hub repo with **zero implementation code** and 11 uninitialized submodules (`app`, `deployment`, 9 `services/*`). Target stack in docs: Odoo 19 CE, OCA 19.0, 12 `ethara_*` Python addons, Flutter, PostgreSQL 17 (Crunchy PGO), Redis, NATS JetStream, Debezium CDC, Keycloak, Kubernetes/Helm/CNCF.
* **Sharbh Verdict:** **Supersede** (clean-room concurrency, leasing, idempotency, and pipeline patterns implemented natively in pure Rust; zero code/prose/schema copying due to deleted `LICENSE` / all-rights-reserved status)

---

## Core Concepts & Technical Mechanisms

### Hot-Path Isolation & Bounded-Context Services
* `ARCHITECTURE.md` and `DESIGN.md` separate high-contention worker traffic (~200K online workers) from the heavy system of record (Odoo 19 CE for ~20K onsite staff): workers route through `gateway -> domain services -> async event bus -> ERP`, avoiding ORM row-lock storms and `share=False` portal assignment constraints.
* Nine bounded-context services each own an isolated PostgreSQL DB (`svc_<name>_app` DML-only, `svc_<name>_migrate` DDL-only, `svc_<name>_ro` read-only) linked via logical `*_ref` IDs rather than cross-DB foreign keys (`DATAMODEL.md`).
* Six NATS JetStream CloudEvents topics (`worker.lifecycle`, `work.units`, `quality.verdicts`, `payments`, `hr.sync`, `tracking`); the ERP emits events via `base_automation` + `queue_job` webhooks to an outbox bridge instead of embedding broker clients.

### Concurrency, Idempotency & Exactly-Once Consumption (`DATAMODEL.md`)
* **Single-active-lease claiming (`market_db`):** Combines `SELECT ... FOR UPDATE SKIP LOCKED` with a database-enforced partial unique index (`CREATE UNIQUE INDEX uq_claim_active ON claim(unit_id) WHERE released_at IS NULL;`), `claim_ttl`, and `UNIQUE (idempotency_key)`.
* **Idempotency-key + payload-hash contract (`gateway_db`):** Pairs key lookup with `request_sha256`: same key + same hash replays the stored response; same key + different hash returns HTTP `422`.
* **Exactly-once cross-service consumption (`quality_db` -> `payout_db`):** Outbox `published_at` marker provides at-least-once emission; downstream `completion_event.id` reuses upstream `verdict.id` as its PK, turning replays into PK-collision no-ops.
* **Append-only ledgers:** `unit_event`, `trust_score`, `dispute_event`, `integrity_check`, `delivery_receipt`, and `activity_sample` revoke `UPDATE` and `DELETE` from app roles; corrections append compensating rows.
* **Schema conventions:** UUIDv7 primary keys, `timestamptz`, `text` + named `CHECK` constraints instead of native DB enums, `version int` optimistic locking, `archived_at` soft delete, `ON DELETE RESTRICT` intra-store FKs, and monthly range partitions with explicit retention tiers.

### Canonical Completion, Multi-Stage Pipelines & Eval Firewall
* **Canonical completion signal (`DESIGN.md` §3.1, §5.3):** Only `quality_db.verdict` with `outcome = 'accepted'` and `is_canonical_completion = true` triggers earnings, billing, and trust updates — not claiming or submission.
* **Configurable multi-stage verification (`quality_db`):** `PIPELINE` -> ordered `PIPELINE_STAGE` (`kind`: `auto_check | llm_judge | peer_review | consensus | audit`, `quorum`, `acceptance_threshold`, `params jsonb`).
* **Evaluation firewall:** Hidden gold items (`work_unit.is_eval_seed`) keep expected hashes solely inside `quality_db.eval_seed_result`, invisible to workers.
* **Explicit dispute/appeals model:** `dispute` and append-only `dispute_event` tables capture appeals over rejected verdicts or holds.
* **OKF v0.2 documentation hygiene:** YAML frontmatter (`type`, `title`, `description`, `tags`, `status`, `generated`, `sources`), canonical `Evidence status` separating verified facts from unmeasured hypotheses, and explicit `Open Decisions` tables (`README.md`, `ROADMAP.md`).

### Infrastructure Lessons (`INFRASTRUCTURE.md`)
* **pgBouncer + `LISTEN/NOTIFY` trap:** Transaction pooling silently breaks raw `LISTEN/NOTIFY`; resolve via polling/cron jobrunners (`queue_job_cron_jobrunner`) or direct connections.
* **Four-role ERP split & health probe split:** Separates stateless liveness (`/web/health`) from DB-checked readiness (`/web/health?db_server_status=1`).
* **Licensing exit:** Documents Crunchy PGO image restrictions and Percona Operator migration path.

---

## Architectural Trade-offs & Limitations

1. **Zero code, zero benchmarks:** Every pod count, latency SLO, and failover number (`<30 s`) is an untested hypothesis. All 11 submodules are uninitialized empty directories; service implementation languages are unspecified.
2. **Removed root license & copyleft exposure:** Deleting `LICENSE` (`afd780e`) leaves the hub repo `All rights reserved.` while stale MIT claims persist in docs. Extending AGPL-3 OCA addons propagates network copyleft.
3. **Internal spec gaps:** `gateway_db.idempotency_record` documents Redis-first `SETNX` with async Postgres fallback, leaving a crash window between accepting a mutation and persisting the durable key. `quality_db.verdict.published_at` appears in prose but not yet in the Mermaid schema block. Remote org (`EtharaLabs`) mismatches docs (`EtharaOrion`).
4. **Heavy ERP/microservice footprint:** Odoo 19 CE (no zero-downtime `odoo -u` migrations, fragile Debezium CDC slots), 8+ PostgreSQL DBs, Keycloak, Redis, NATS, Flutter, and a full CNCF stack represent domain-specific enterprise complexity unsuitable for a local-first ADE.
5. **11-submodule governance drift:** Splitting specs across 11 repositories already produced uninitialized pointers, org-name drift, and placeholder `CODEOWNERS`.

---

## How Sharbh Surpasses or Uses This

### What Makes Yantra Effective Today
* Well-structured enterprise data-model specification demonstrating hot-path isolation from slow system-of-record ORMs, `idempotency_key` + `request_sha256` deduplication, `UNIQUE WHERE released_at IS NULL` single-active-lease claiming, canonical completion separated from submission, append-only event/dispute ledgers, configurable multi-stage verification pipelines (`PIPELINE_STAGE`), and OKF `Evidence status` hygiene.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Working, benchmarked single-host Rust engine first:** Unlike Yantra (zero code, zero benchmarks, 11 uninitialized submodules), Sharbh builds cohesive Cargo workspace crates over local SQLite WAL with transactional `idempotency_key` + `request_sha256` persisted atomically in the *same* DB transaction — closing Yantra's async-Redis crash window.
* **Single-writer SQLite + optional CNCF burst instead of 9 microservices + Odoo ERP:** Achieves single-lease claiming, append-only `ade-audit.db` ledgers, consumer UUID deduplication, and multi-stage verification pipelines (`auto_check -> llm_judge -> peer_review -> consensus -> audit`) inside `<50 MB` idle `ade-daemon`, bursting to `Argo Workflows`/`NATS` only when needed.
* **Permissive `MIT OR Apache-2.0` licensing:** Eliminates Yantra's deleted `LICENSE` ambiguity and AGPL-3 OCA addon propagation.

### Structural Weaknesses Sharbh Refuses to Inherit
* Deleted root `LICENSE` with `All rights reserved.` notice and stale MIT links.
* Zero implementation code and unmeasured capacity formulas.
* Odoo 19 CE / Python / Flutter / 9-microservice sprawl with no zero-downtime `odoo -u` migrations.
* Async-only idempotency durability, pooled `LISTEN/NOTIFY` assumptions, and 11-submodule governance drift.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
