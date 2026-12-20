# Radicle and Collaborative Objects (`radicle-cob`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [radicle.xyz](https://radicle.xyz) | [radicle-cob on crates.io](https://crates.io/crates/radicle-cob)
* **Access & License:** Open-source, **MIT OR Apache-2.0**
* **Language / Stack:** Pure **Rust** (`radicle-cob` CRDT Collaborative Objects stored inside Git object databases, Ed25519 DIDs, gossip replication)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `radicle-cob (crates.io / radicle.xyz)` | SPDX `MIT OR Apache-2.0` | host `self-hosted Git P2P` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rad` CLI manages P2P node identity, seeding, issues, patches, and code reviews over Git. |
| **TUI** | Partial | Interactive terminal inspection for patches and COBs. |
| **Desktop GUI** | Companion | Community/official desktop clients wrap local `radicle-node` daemons. |
| **IDE** | Companion | Works with standard local Git repos; extensions surface Radicle issues/patches. |
| **Web** | Companion | `radicle-httpd` + web UI browse public/seeded P2P repositories read-only. |
| **Mobile** | None | No first-party native mobile app. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Canonical repo hosting:** Upstream development self-hosts primarily on Radicle's own P2P forge (`seed.radicle.xyz`) rather than GitHub — explaining why GitHub API refresh skipped it.
* **Standalone crate (`radicle-cob`):** Decouples the Git-backed CRDT object engine cleanly from the rest of the `radicle-node` networking daemon.
* **Cryptographic identities (`did:key`):** Signs every COB operation (`issue`, `patch`, `review`) with author Ed25519 keys instead of mutable forge usernames.

---

## Core Concepts and Technical Mechanisms

* **Git-native Collaborative Objects (`COBs`):** Encodes issues, patches, discussions, and review threads as DAGs of cryptographically signed CRDT operations stored directly inside Git object references (`refs/cobs/...`) — surviving forge outages and account bans.
* **Zero central SaaS host:** Replicates repositories and COB history peer-to-peer across seed nodes using signed repository identity documents (`RIDs`) and quorum thresholds.
* **Deterministic CRDT replay:** Evaluates causal operation graphs deterministically from Git commits to reconstruct current issue/patch state without a central SQL server.
* **Fork-and-patch code review:** Stores review comments anchored directly to Git commit/hunk revisions rather than ephemeral third-party PR databases.
* **Offline-first writes:** Developers and agents read, open, comment, and review issues completely offline, syncing automatically once peers reconnect.

```mermaid
flowchart LR
    Op["Signed Issue / Patch / Review Op (Ed25519)"] --> Dag["radicle-cob CRDT DAG"]
    Dag --> Refs["Git Object Store (refs/cobs/*)"]
    Refs --> Node["radicle-node / Sharbh srx-collab (iroh)"]
    Node --> View["Deterministic Replayed Issue / Review State"]
```

---

## Empirical Metrics and Benchmarks

* **Runtime footprint:** Lightweight pure-Rust library and node daemon; exact COB replay latency on repositories with `10,000+` issues/reviews remains `Unmeasured` inside Sharbh's benchmark suite.
* **Zero GitHub star metric:** Self-hosted canonically on `radicle.xyz` rather than GitHub.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure local cryptographic DAG storage verifying Ed25519 signatures on every ingested COB op. *Caveat:* Never auto-execute CI scripts or hooks fetched from untrusted seeded peers without `srx-sandbox`.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `radicle-cob` as of `2026-12-20`. Enforce op-count and object-size caps when syncing public repositories to block history-bloat DoS.
* **Git ref proliferation (pain point):** Large active repos accumulate many `refs/cobs/` references, stressing naive Git `packed-refs` setups (`Git 3.0` `reftable` alleviates this).
* **Self-hosted onboarding friction (pain point):** Developers accustomed to GitHub Actions, PR bots, and web discovery face higher setup friction with P2P seed nodes.
* **No agent control plane (pain point):** Focuses on human code collaboration rather than worktree DAG execution, `Cedar` policy gating, or blind `srx-oracle` proofs.

---

## Architectural Trade-offs and Limitations

* **Not a GitHub Actions replacement:** Lacks built-in distributed CI/CD runners or `Refinery` merge queues.
* **Ref/object bloat on large repos:** Unbounded COB histories require compaction/shallow-snapshot rules and `reftable` storage.
* **Separate network stack:** `radicle-node` uses its own P2P gossip/seed layer rather than Sharbh's `iroh` (`v1.7.0` PQ QUIC) + `MLS` stack.

---

## How Sharbh Surpasses or Uses This

### What Makes Radicle (`radicle-cob`) Effective Today

* Proves Git-backed signed CRDT Collaborative Objects (`COBs`) keep issues, patches, and reviews durable, offline-first, and free of SaaS lock-in under permissive `MIT OR Apache-2.0`.
* Anchors every comment and review to cryptographic Ed25519 keys instead of forge usernames.

### How Sharbh Outperforms or Uses It

* **`Foundation` design pattern / crate candidate (`srx-vcs` + `srx-collab`):** Studies or wraps `radicle-cob` semantics alongside `Loro` CRDTs and `Git 3.0` `reftable` inside `srx-collab` (`ADR-0005`, `FF-040`) — using `iroh` (`v1.7.0` PQ QUIC) + `MLS` instead of running a separate `radicle-node` daemon.
* **Adds Git-native plan management + `Refinery`:** Extends Git-backed collaboration directly to Sharbh's Markdown + Mermaid plans (`features/plan.md`), `HashAnchoredAnnotation` reviews, and blind `srx-oracle` receipts. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Running a second overlapping P2P daemon (`radicle-node`) alongside `srx-relay`/`iroh`.
* Unbounded `refs/cobs/` proliferation without `reftable` or compaction caps.
* Mandatory forge SaaS accounts for code-review comments and planning state.

---

## Primary Sources

* [Radicle Official Site](https://radicle.xyz)
* [radicle-cob Crate Docs](https://docs.rs/radicle-cob)
* [Radicle Documentation](https://radicle.xyz/guides)
* [Radicle Protocol Overview](https://radicle.xyz)

---

## Cross-References

* [Loro / Automerge / Yrs Dossier](../loro-automerge-yrs/README.md)
* [Iroh Dossier](../iroh/README.md)
* [Git 3.0 Dossier](../git-3-0/README.md)
* [Git Bug Dossier](../git-bug/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
