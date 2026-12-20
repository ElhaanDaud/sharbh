# Devin

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Devin (Cognition)](https://devin.ai)
* **Access & License:** **Proprietary** SaaS (Free, Pro $20/mo, Max $200/mo, Teams $80/mo base + per-seat, Enterprise ACU billing; integrates Windsurf acquisition as Devin Desktop); companion repo `CognitionAI/blockdiff` published **without an explicit license** (effectively all-rights-reserved)
* **Language / Stack:** Custom proprietary microVM hypervisor (`otterlink`) and `blockdiff` block-level disk snapshot diff engine *(agent runtime/model internals unverified)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Devin**

---

## Core Concepts & Technical Mechanisms

Devin executes autonomous software-engineering tasks inside dedicated cloud microVMs rather than local developer shells.

* **Dedicated MicroVM per Session:** Each session runs inside its own kernel, filesystem, and network boundary via Cognition's proprietary `otterlink` hypervisor.
* **`blockdiff` Snapshot Diffs & Pause/Resume:** Captures block-level disk and memory snapshot deltas for fast pause/resume and reproducible environment review.
* **Manager-Worker Multi-Agent Topology:** Coordinates parallel worker instances (SWE-2.1 / Devin Bots) executing concurrently across separate Git worktrees.

### Surfaces and Unofficial / Power-User Variations
* **Devin Desktop:** Combines the rebranded Windsurf editor with **Devin Local**, a Rust runtime on open ACP.
* **Devin CLI:** Provides `/plan`, `/model`, and `/handoff`. The `/handoff` command moves sessions in both directions between local machines and the cloud.
* **DeepWiki, Codemaps, and Cloud/Web:** DeepWiki builds an automated codebase wiki with ACU cost breakdowns. Codemaps show codebase structure. Devin Cloud/Web hosts remote microVM sessions.

---

## Architectural Trade-offs & Limitations

* **Closed cloud SaaS & ACU lock-in:** Execution, storage, and compute metering reside exclusively on Cognition servers under usage-based ACU/tier billing.
* **Zero local-first parity:** Developers cannot run `otterlink` or Devin's microVM orchestrator offline or inside local `Airgap-Local` repositories.
* **Unlicensed companion repo:** `CognitionAI/blockdiff` lacks a permissive OSI license, blocking code reuse inside an `MIT OR Apache-2.0` workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dedicated microVM per autonomous session eliminates cross-task filesystem contamination.
* Block-level snapshot diffing makes pause/resume and post-hoc review of disk mutations fast.
* Manager-worker delegation over parallel Git worktrees scales throughput beyond a single serial chat loop.

### How Sharbh Outperforms or Uses It
* **Clean-room local-first kernel & DAG:** Sharbh builds autonomous manager-worker delegation natively inside `srx-kernel` (Task DAG IR, `Supervised Wave` / `Dark Factory` autonomy tiers, 5 SQLite circuit breakers, single-lease claiming, `idempotency_key` fencing) coordinating parallel CoW Git worktrees (APFS `clonefile` / Linux `FICLONE`) inside `srx-vcs`.
* **Local Tier 1/2 sandboxes + snapshot review:** Pairs worktrees with `Firecracker` (Linux `/dev/kvm`), `apple/containerization` (macOS 26+ Apple Silicon), or `Landlock` + `seccompiler` (`srx-sandbox-sys`)—plus two-phase `HolisticCheckpoint` manifests and Refinery diff queues for human review without `blockdiff` licensing issues or cloud ACU fees.
* **Optional K8s burst only when needed:** Workloads exceeding laptop capacity can burst explicitly through lazy `srx-cluster` (`k3s`/`kind`/`Argo`/Kata) with `SPIFFE` mTLS SVIDs and cost/egress previews.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary cloud-only hypervisors (`otterlink`) and usage-metered ACU billing lock-in.
* Copying or depending on unlicensed (`all-rights-reserved`) companion code such as `CognitionAI/blockdiff`.
* Opaque autonomous loops lacking blind holdout isolation (`srx-oracle`) or `VerificationEnvelope` gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
