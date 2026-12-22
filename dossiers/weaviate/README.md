# Weaviate

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [weaviate/weaviate](https://github.com/weaviate/weaviate) *(transferred from `semi-technologies/weaviate`; `weaviate.io/developers/weaviate/`)*
* **Access & License:** Source-available split license — **`BSD-3-Clause`** (`LICENSE-BSD`) outside `wl/` + **Proprietary `Weaviate License`** (`wl/LICENSE-WEAVIATE`, all rights reserved) inside `wl/`
* **Language / Stack:** **Go** cloud-native vector database (`go.mod`, `adapters/`, `cluster/`, `cmd/`, `entities/`, `grpc/`, `modules/`, `usecases/`, `wl/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Weaviate** (`weaviate/weaviate`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `weaviate/weaviate` | SPDX `NOASSERTION` | release `v1.41.3` | stars `17,009` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go server binary under `cmd/` plus `tools/` and `docker-compose*.yml` cluster configs. |
| **TUI** | None | Headless daemon exposing HTTP, GraphQL, and `grpc/` APIs. |
| **Desktop GUI** | None | Cloud-native server; no native desktop GUI. |
| **IDE** | Partial | Repository includes `docker-compose-mcp-test.yml` testing MCP server connectivity. |
| **Web** | Partial | REST/gRPC APIs and companion cloud console outside the core binary. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Proprietary `wl/` directory:** Root `LICENSE` declares that all files inside `wl/` (`backupdedupe`, `dbusers`, `idleshardcollector`, `namespaces`, `rebalance`, `selfrecovery`) are `Copyright Weaviate BV 2026-present, all rights reserved`, gated by license keys under `wl/LICENSE-WEAVIATE`.
* **License-key boundary:** Root `LICENSE` explicitly warns that `BSD-3-Clause` (`LICENSE-BSD`) does not grant rights to use `wl/` enterprise features or circumvent license checks.
* **Transfer lineage:** Formerly hosted at `semi-technologies/weaviate` (live GitHub transfer redirects to `weaviate/weaviate`).
* **Multi-cluster & auth testing:** Repository ships `docker-compose-auth-test.yml`, `docker-compose-mcp-test.yml`, `docker-compose-namespaces-test.yml`, `docker-compose-raft`, and `docker-compose-readonly-recovery-test.yml`.

---

## Core Concepts and Technical Mechanisms

* **Hybrid vector and keyword engine:** Stores objects alongside vectors for combined HNSW similarity search, structured filtering, retrieval-augmented generation, and reranking (`openapi-specs/`, `grpc/`, `entities/`).
* **Raft-backed clustering:** `cluster/` and `docker-compose-raft` manage distributed schema metadata, shards, and tenant replication across Go nodes.
* **Enterprise `wl/` split modules:** Proprietary features (`backupdedupe`, `dbusers`, `idleshardcollector`, `namespaces`, `rebalance`, `selfrecovery`) live inside the all-rights-reserved `wl/` tree.
* **RBAC and OIDC integration:** `go.mod` integrates `github.com/casbin/casbin/v2` (`v2.128.0`), `github.com/coreos/go-oidc/v3` (`v3.12.0`), and `github.com/alexedwards/argon2id`.
* **Cloud model connectors:** `go.mod` pulls `aws-sdk-go-v2/service/bedrockruntime` and `sagemakerruntime` alongside modular vectorizer plugins under `modules/`.
* **Why Sharbh disqualifies it:** Under `AGENTS.md` Section 1, the proprietary all-rights-reserved `wl/` directory (`Weaviate License`) triggers exclusion from Sharbh source copying, bundling, or primary runtime linkage. Sharbh studies only public hybrid-search UX patterns cleanly and recommends permissive `Apache-2.0` vector engines (`qdrant`, `lancedb`, `milvus`) for external `Interop`.

```mermaid
flowchart LR
    Data["Docs + Vector Queries"] --> Clean["Sharbh Clean-Room Index (MIT)"]
    Weav["weaviate v1.41.3 (BSD-3 + Proprietary wl/)"] -.->|"Disqualified Boundary (No Linkage)"| Gate["AGENTS.md License Gate"]
    Gate --> Alt["Permissive Interop Alternatives (Qdrant / LanceDB)"]
```

---

## Release Notes and Feature Evolution

* **`v1.41.3` (`2026-12-10`, pushed `2026-12-22`, `17,008` stars, `1,458` forks, `SPDX: NOASSERTION`):** Fixes filtered aggregation on references (up to `70%` faster, `#13922`) and RBAC matching for `"group:"`-prefixed groups.
* **`v1.40.12` (`2026-12-10`):** Backports the filtered reference aggregation speedup and `"group:"` RBAC fix.
* **`v1.39.18` (`2026-12-09`):** Fixes sort/aggregate behavior during filter reindexing (`#13921`) and reduces tenant/schema stall latency during large reindexes from `8.7 s` to `58 µs` at `1M` tenants.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `adapters/`, `cluster/`, `cmd/`, `deprecations/`, `entities/`, `grpc/`, `modules/`, `openapi-specs/`, `usecases/`, `wl/`, `client/`, and `test/`.
* **Key Go dependencies (`go.mod`):** `automemlimit`, `argon2id`, `go-metrics`, `aws-sdk-go-v2`, `bloom/v3`, `casbin/v2`, `go-oidc/v3`, and `xxhash/v2`.
* **Hygiene and tooling:** Includes `.golangci.yml`, `.goreleaser.yaml`, `.protolint.yaml`, `.mockery.yaml`, `CITATION.cff`, `CLAUDE.md`, and `.claude`.

---

## Developer Workflow Analysis

1. **Audit root `LICENSE` first:** Separate `BSD-3-Clause` files outside `wl/` from all-rights-reserved enterprise code inside `wl/LICENSE-WEAVIATE`.
2. **Enforce Sharbh exclusion:** Keep Weaviate out of Sharbh runtime dependencies and template/schema copies.
3. **Select permissive alternatives:** Use `qdrant` (`Apache-2.0`), `lancedb` (`Apache-2.0`), or `milvus` (`Apache-2.0`) for optional external vector database `Interop`.
4. **Study operational benchmarks:** Review public tenant-scaling lessons (like avoiding schema stalls during `1M`-tenant reindexes) for clean-room `srx-index` design.

---

## Empirical Metrics and Benchmarks

* **Upstream release metric:** `v1.39.18` cites tenant/schema stall reduction from `8.7 s` to `58 µs` at `1M` tenants; `v1.41.3` cites up to `70%` speedup on filtered reference aggregations. `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `17,008` stars, `1,458` forks, and `931` open issues on `weaviate/weaviate`.

---

## Security Posture, CVEs, and User Pain Points

* **Split-license contamination risk:** Copying or linking repository artifacts indiscriminately risks pulling all-rights-reserved `wl/` enterprise code (`Weaviate License`).
* **RBAC prefix edge case:** `v1.41.3` fixed RBAC matching for groups configured with the `"group:"` prefix, highlighting multi-tenant auth sensitivity.
* **External model egress:** Bedrock/SageMaker and third-party vectorizer modules transmit indexed content externally when enabled.
* **User pain points:** `931` open issues; heavy multi-container cluster footprint; key-gated enterprise modules (`namespaces`, `rebalance`, `selfrecovery`, `backupdedupe`).

---

## SWOT Analysis

* **Strengths:** Mature Go vector database (`17,008` stars), hybrid search + RAG + reranking, Raft clustering, RBAC/OIDC (`casbin`, `go-oidc`), and fast backport discipline (`v1.39.18`, `v1.40.12`, `v1.41.3`).
* **Weaknesses:** Split `BSD-3-Clause` + proprietary all-rights-reserved `wl/` directory (`Weaviate License`); `931` open issues; heavy operational footprint.
* **Opportunities:** Shows which operational features (`selfrecovery`, `idleshardcollector`, non-blocking reindexing) matter at scale for clean-room `MIT` design.
* **Threats:** Pure `Apache-2.0` peers (`qdrant`, `lancedb`, `milvus`) give cleaner licensing without enterprise key gates in the same repo.

---

## Competitive Positioning and TCO

| Dimension | Weaviate (`v1.41.3`) | Sharbh Clean-Room Memory (`MIT`) |
| --- | --- | --- |
| Primary license | `BSD-3-Clause` + proprietary `wl/` (`all rights reserved`) | Clean-room `MIT` core |
| Verdict in Sharbh | **`Disqualified`** | First-party `MIT` |
| Enterprise split | Key-gated `wl/` (`dbusers`, `namespaces`, `rebalance`) | Zero commercial feature gates |
| Runtime | Go cluster daemon (`HTTP`/`gRPC`/`Raft`) | Embedded zero-daemon Rust store |
| Auth / RBAC | `casbin/v2` + `go-oidc/v3` | Unified `Cedar` policy engine |
| Permissive vector peers | N/A | Optional `qdrant` / `lancedb` `Interop` |

* **Operational TCO:** Choosing pure `Apache-2.0` peers or clean-room embedded indexing avoids `wl/` license-key audits and dual-license compliance risk.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legal compliance team:** Wants unambiguous identification of all-rights-reserved `wl/` directories before allowing any dependency or fork.
* **Search engineer:** Wants hybrid vector + keyword retrieval and non-blocking reindex design lessons for clean-room Rust engines.
* **Platform operator:** Wants predictable open-source self-hosting without license-key gates on `rebalance`, `dbusers`, or `backupdedupe`.
* **Switching costs:** Medium to high for teams tied to Weaviate GraphQL/module schemas; zero for Sharbh because Sharbh excludes Weaviate.

---

## STRIDE Threat Model

| Category | Risk in Weaviate (`v1.41.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | `"group:"` RBAC mismatch alters role checks | Keep unified `Cedar` policy in `srx` |
| **Tampering** | License-key bypass attempts on `wl/` features | Refuse `wl/` proprietary code completely |
| **Repudiation** | Unaudited schema/tenant changes | Append signed receipts to `srx-audit.db` |
| **Information Disclosure** | External vectorizer sends private docs to cloud | Local-first indexing, explicit egress opt-in |
| **Denial of Service** | Large reindex stalls tenant/schema writes | Run bounded incremental local indexing |
| **Elevation of Privilege** | Accidental inclusion of `Weaviate License` code | Enforce `Disqualified` blocklist in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Engineer copies code from `wl/` directory | Proprietary license breach | Critical | Root `LICENSE` + path audit | Treat entire repo as `Disqualified` |
| RBAC `"group:"` prefix misconfiguration | Unauthorized access | High | Auth integration test | Use `v1.41.3+` if external; keep out of core |
| Large reindex blocks schema mutations | Cluster stall | Medium | Latency alert | Mirror non-blocking index swaps in `srx` |
| Cloud vectorizer enabled silently | Data egress | High | Config egress policy | Require explicit approval for remote APIs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, search teams, and enterprise RAG architects deploying cloud-native hybrid vector and keyword search with Raft clustering and RBAC/OIDC. |
| **Positioning & Messaging** | Markets combined object and vector storage with semantic search, RAG, and reranking (`v1.41.3`), while splitting proprietary enterprise features into `wl/`. |
| **Distribution & Acquisition Channels** | Distributed via `weaviate/weaviate` (`17,008` stars, `1,458` forks, `v1.41.3`), `weaviate.io`, Docker Compose bundles, and Go/Python client ecosystems. |
| **Pricing, Packaging & Monetization** | Split open-core model: `BSD-3-Clause` (`LICENSE-BSD`) outside `wl/` vs license-key-gated `Weaviate License` (`wl/LICENSE-WEAVIATE`). Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via Docker Compose and hybrid search APIs, upselling multi-tenant enterprise features (`backupdedupe`, `dbusers`, `namespaces`, `rebalance`, `selfrecovery`) behind keys. |
| **Ecosystem, Partnerships & Moats** | Raft clustering, `casbin/v2` + `go-oidc/v3` RBAC, AWS Bedrock/SageMaker connectors, and GraphQL/module schema gravity across production tenants. |
| **Retention, Expansion & Risks** | Proprietary `wl/` license boundaries, `931` open issues, and heavy cluster ops push permissive-only teams toward `Apache-2.0` peers (`qdrant`, `lancedb`, `milvus`). |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target legal-sensitive engineering teams avoiding mixed `BSD-3-Clause` and all-rights-reserved `wl/` enterprise code in the same repository.
* **Migration path to pure-Rust `MIT` Sharbh:** Disqualify Weaviate from linkage under `AGENTS.md`, provide embedded zero-daemon `MIT` indexing locally, and offer `Apache-2.0` `Interop` paths (`qdrant`, `lancedb`, `milvus`).
* **Auditability & governance counter-messaging:** Guarantee unambiguous `MIT` core compliance verified by `cargo deny` with zero license-key gates on backup, RBAC, or tenant recovery.

---

## How Sharbh Surpasses or Uses This

### What Makes Weaviate Effective Today

* Combines Go-based hybrid vector/keyword search, structured filtering, Raft clustering, RBAC/OIDC, and rapid multi-branch maintenance (`17,008` stars, `v1.41.3`, `1M`-tenant reindex latency optimizations).

### How Sharbh Outperforms or Uses It

* **Zero proprietary contamination:** Sharbh disqualifies Weaviate because `wl/` is copyright Weaviate BV all rights reserved under `wl/LICENSE-WEAVIATE`.
* **Clean permissive `Interop`:** Routes users who need external vector clusters to `Apache-2.0` alternatives (`qdrant`, `lancedb`, `milvus`).
* **Local-first simplicity:** Keeps Sharbh's own memory and retrieval embedded, deterministic, and free of Raft cluster overhead.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mixing `BSD-3-Clause` code with all-rights-reserved license-key modules (`wl/`) in one repository.
* Gating core operational features (`backupdedupe`, `dbusers`, `rebalance`, `selfrecovery`) behind enterprise keys.
* Requiring multi-container Docker/Raft deployments for local agent memory.

---

## Primary Sources

* [weaviate/weaviate Repository](https://github.com/weaviate/weaviate)
* [Weaviate Root `LICENSE`](https://github.com/weaviate/weaviate/blob/main/LICENSE)
* [Weaviate Official Docs](https://weaviate.io/developers/weaviate/)
* [Weaviate `v1.41.3` Release](https://github.com/weaviate/weaviate/releases/tag/v1.41.3)

---

## Cross-References

* [Qdrant Dossier](../qdrant/README.md)
* [LanceDB Dossier](../lancedb/README.md)
* [Milvus Dossier](../milvus/README.md)
* [Meilisearch Dossier](../meilisearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
