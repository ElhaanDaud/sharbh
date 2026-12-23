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

* **Git-native Collaborative Objects (`COBs`):** `radicle-cob` encodes issues, patches, and reviews as signed `CRDT` operation DAGs inside Git references (`refs/cobs/*`).
* **Standalone pure-Rust library:** Upstream decouples the `radicle-cob` object engine from the `radicle-node` daemon under `MIT OR Apache-2.0`.
* **Cryptographic authorship (`did:key`):** Authors sign every `issue`, `patch`, and `review` operation with `Ed25519` keys rather than mutable forge usernames.
* **Signed repository identity (`RID`):** Peer seed nodes verify `RID` identity documents and quorum thresholds before they replicate repository objects.
* **Zero central SaaS host:** Nodes synchronize Git objects and `COBs` peer-to-peer across `seed.radicle.xyz` and local mirrors without a SaaS database.
* **Deterministic CRDT replay:** Nodes evaluate causal Git commit graphs deterministically to reconstruct current `issue` and `patch` state locally.
* **Hunk-anchored code review:** Review threads attach directly to exact Git commit and hunk revisions rather than ephemeral third-party web tables.
* **Offline-first local writes:** Developers and agents read, open, and comment on `COBs` offline and synchronize automatically when peers reconnect.
* **Ref proliferation guard (`reftable`):** High-volume `refs/cobs/*` namespaces stress `packed-refs`, so `Git 3.0` `reftable` and compaction caps keep lookups fast.
* **Sync resource bounds:** Operators enforce op-count and object-size caps on public `rad` and `radicle-httpd` sync batches to stop history-bloat DoS.
* **Unified `iroh` transport in Sharbh:** `srx-collab` and `srx-vcs` replace `radicle-node` with `iroh` (`v1.7.0` PQ QUIC) plus `MLS` and `Loro` (`ADR-0005`, `FF-040`).
* **Plan and proof integration:** Sharbh extends Git-backed review primitives to `features/plan.md`, `HashAnchoredAnnotation`, `Refinery`, and `srx-oracle` inside `srx-sandbox`.

```mermaid
flowchart LR
    Op["Signed Issue / Patch / Review Op (Ed25519)"] --> Dag["radicle-cob CRDT DAG"]
    Dag --> Refs["Git Object Store (refs/cobs/*)"]
    Refs --> Node["radicle-node / Sharbh srx-collab (iroh)"]
    Node --> View["Deterministic Replayed Issue / Review State"]
```

---

## Release Notes and Feature Evolution

* **Self-hosted `radicle-cob` (`MIT OR Apache-2.0`, verified `2026-12-20`):** Develops canonically on `seed.radicle.xyz`, decoupling Git-backed CRDT Collaborative Objects from `radicle-node`.
* **Cryptographic `did:key` authoring:** Signs every `issue`, `patch`, and `review` operation with Ed25519 keys instead of mutable forge usernames.
* **Offline-first Git storage (`refs/cobs/...`):** Embeds issue and review DAGs straight inside Git object databases to survive forge outages and account bans.
* **Gossip + `reftable` note:** Active large repos create many `refs/cobs/` refs, making `Git 3.0` `reftable` and compaction caps essential.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `refs/cobs/*` | Git store | Stores signed CRDT issue/patch/review DAGs | Paired with `Git 3.0` `reftable` & compaction |
| `did:key` (Ed25519) | Identity | Cryptographically signs every COB operation | Aligns with `Srx::Peer` signing identities |
| `RID` + quorum rules | Repo policy | Replicates signed repository identity docs | Bridged over `iroh` + `MLS` in `srx-collab` |
| Op-count / object-size caps | Sync guard | Prevents public history-bloat DoS | Mandatory limit on synced peer repos |
| `rad` CLI / `radicle-httpd` | External tool | Companion P2P node and web browser | Replaced by single `srx-relay`/`iroh` daemon |

---

## Developer Workflow Analysis

1. **Offline-first issue & review:** Developers and agents read, create, and comment on issues and patches completely offline inside Git objects.
2. **Signed hunk-anchored review:** Comments bind cryptographically to exact Git commit/hunk revisions and Ed25519 author keys.
3. **P2P sync without SaaS:** On reconnect, peers exchange signed COB DAGs over `iroh` (`v1.7.0` PQ QUIC) + `MLS` with zero central forge account.
4. **Ref compaction hygiene:** `Git 3.0` `reftable` and shallow compaction caps keep `refs/cobs/` fast on large active repos.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT OR Apache-2.0` pure-Rust `radicle-cob`; Git-native durable issues/patches/reviews; Ed25519 `did:key` signatures; offline-first P2P resilience; zero SaaS lock-in. |
| **Weaknesses** | Heavy `refs/cobs/` proliferation on naive `packed-refs`; lacks CI/CD or `Refinery` merge queues; separate `radicle-node` daemon overlaps `iroh`; higher onboarding friction than GitHub. |
| **Opportunities** | Extends Git-native signed CRDT patterns directly to Sharbh's plans (`features/plan.md`), `HashAnchoredAnnotation` reviews, and `srx-oracle` receipts (`ADR-0005`, `FF-040`). |
| **Threats** | History-bloat DoS on public synced repos; hook/CI execution risks from untrusted peers; user fatigue operating two P2P daemons. |

### Strategic Takeaways

* **SO:** Reuse `radicle-cob` semantics alongside `Loro` CRDTs and `Git 3.0` `reftable` inside `srx-vcs` / `srx-collab` (`ADR-0005`, `FF-040`).
* **WO:** Run replication solely over `iroh` (`v1.7.0` PQ QUIC) + `MLS` instead of spawning a second `radicle-node` daemon.
* **ST:** Cap op counts and object sizes during peer sync and never execute fetched hooks/CI outside `srx-sandbox`.
* **WT:** Add `Refinery` queues and blind `srx-oracle` receipts on top of Git-native reviews for complete agent control-plane parity.

---

## Competitive Positioning and TCO

| Dimension | `radicle-cob` (`MIT OR Apache-2.0`) | Alternatives (GitHub Issues/PRs, `git-bug`, `Loro`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS; self-hosted P2P | Forge SaaS locks history behind accounts | Zero SaaS fee; Git-durable |
| **Idle Footprint** | Standalone crate (`0 MB` extra daemon in Sharbh) | `radicle-node` adds second daemon | Single `srx-relay`/`iroh` path |
| **Offline / Air-Gap** | `100%` offline Git objects | SaaS forges fail offline | `AirgapLocal` + P2P sync |
| **Extensibility** | Signed `issue`/`patch`/`review` DAGs | `Loro` general CRDTs | `radicle-cob` + `Loro` + `plan.md` |
| **Governance / License** | `MIT OR Apache-2.0` (`radicle.xyz`) | Proprietary forge databases | `MIT` core + `reftable` caps |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Resilience-Focused Team** | Keep issues and reviews inside Git | Forge outages/bans wipe PR history | Low; stored in `refs/cobs/*` | Survives forge migration cleanly |
| **Cryptographic Auditor** | Prove who authored every review comment | Mutable forge usernames lack signatures | Low; Ed25519 `did:key` native | Signed `HashAnchoredAnnotation` |
| **Solo Offline Developer** | Triage plans and comments without internet | Cloud PR web apps fail offline | Zero; local Git + `iroh` sync | Git-native `plan.md` + `Refinery` |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Impersonated author posts fake review op | Ed25519 `did:key` verification on every op | Compromised device signing key |
| **Tampering** | Altered comment or hunk anchor in transit | Signed causal CRDT DAG inside Git | Equivocation by compromised peer |
| **Repudiation** | Author denies signing review approval | Immutable signed COB commit history | Lost key rotation provenance |
| **Information Disclosure** | Private COB synced to public seed node | `MLS` encryption + `iroh` allowlists | Public seed opt-in mistake |
| **Denial of Service** | Ref/history bloat floods `refs/cobs/` | Op-count/size caps + `Git 3.0` `reftable` | Slow initial clone on huge repo |
| **Elevation of Privilege** | Untrusted peer repo ships hostile CI hook | Never auto-exec hooks outside `srx-sandbox` | User approves unsafe hook |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`refs/cobs/` slows `packed-refs`** | Medium | High | Git CLI latency | Ref-count threshold alert | Migrate repo to `Git 3.0` `reftable` |
| **History-bloat DoS from public peer** | High | Low | Local disk / replay time | Op-count and byte caps | Reject oversized sync batch |
| **Second P2P daemon wastes RAM** | Medium | Medium | Background resource cost | Architecture boundary | Use `iroh` only (no `radicle-node`) |
| **Untrusted fetched hook executes** | Critical | Low | Host user account | Pre-trust gate + `srx-sandbox` | Block exec until signed trust grant |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Sovereignty-minded open-source maintainers, cryptographic auditors, and offline-first teams that reject centralized SaaS code forges. |
| **Positioning & Messaging** | Sovereign, local-first P2P Git collaboration (`radicle.xyz`) where `radicle-cob` stores Ed25519 `did:key`-signed issues, patches, and reviews inside `refs/cobs/*`. |
| **Distribution & Acquisition Channels** | Self-hosted `seed.radicle.xyz` P2P network, `crates.io` (`radicle-cob`), `rad` CLI, `radicle-httpd` web viewer, and community desktop clients. |
| **Pricing, Packaging & Monetization** | `$0` `MIT OR Apache-2.0` open-source Rust stack and P2P seed infrastructure; commercial monetization or paid seed hosting remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Teams adopt `rad` or `radicle-cob` to survive forge outages and account bans; `RID` quorum replication pulls contributors onto peer seed nodes. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust `radicle-cob` decoupling, cryptographic `did:key` authorship, and zero central SaaS host create durable protocol credibility. |
| **Retention, Expansion & Risks** | P2P seed setup friction, `refs/cobs/` bloat on `packed-refs`, missing CI/CD or merge queues, and a separate `radicle-node` daemon limit mainstream adoption. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Adopt `radicle-cob` as an audited `Foundation` pattern and crate candidate under `MIT OR Apache-2.0` inside `srx-vcs` and `srx-collab` (`ADR-0005`, `FF-040`).
* **Fork/fallback hedge:** Enforce op-count and object-size caps with `Git 3.0` `reftable` compaction, and transport signed CRDTs solely over `iroh` (`v1.7.0` PQ QUIC) + `MLS` instead of `radicle-node`.
* **Boundary messaging:** Wrap `radicle-cob` semantics alongside `Loro` CRDTs for Git-native `plan.md`, `HashAnchoredAnnotation` reviews, and `Refinery` queues without running two P2P daemons or forking early.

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
