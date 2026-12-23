# Vespa

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [vespa-engine/vespa](https://github.com/vespa-engine/vespa) *(`vespa.ai`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Java** + C++ distributed AI search, tensor, and vector serving platform (`LICENSE`, `com/yahoo/vespa/parent`, Vespa CLI)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Vespa** (`vespa-engine/vespa`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vespa-engine/vespa` | SPDX `Apache-2.0` | release `v8.804.15` | stars `7,224` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Official Vespa CLI shipped in every `v8.x` release (`vespa.ai`) for local, remote, and cloud clusters. |
| **TUI** | None | Headless cluster daemon and CLI; no full-screen TUI. |
| **Desktop GUI** | None | Distributed server platform; no native desktop GUI. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Production HTTP web service APIs and companion cloud console. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Production API caveat:** Every `v8.804.15` / `v8.797.12` / `v8.796.11` CLI release note explicitly warns operators: `"Prefer web service API's to this in production."`
* **Daily/weekly `v8.x` release train:** Ships frequent `v8.796.11` (`2026-11-30`), `v8.797.12` (`2026-12-03`), and `v8.804.15` (`2026-12-09`) releases via Buildkite CI and Maven Central (`com/yahoo/vespa/parent`).
* **Unified tensor and search engine:** Performs vector search, structured queries, text ranking, and ML model inference at serving time in one distributed system.
* **Pure `Apache-2.0` license:** README states all repository content is licensed under `Apache-2.0`, avoiding the `BSL-1.1` / proprietary `wl/` splits seen in competing search engines.

---

## Core Concepts and Technical Mechanisms

* **Application topology file:** The `services.xml` manifest defines stateless `container` clusters, stateful `content` clusters, and `redundancy` factors.
* **Typed schema definitions:** Files under `schemas/` with the `.sd` suffix declare `document` fields, `index` modes, `attribute` memory columns, and `summary` outputs.
* **Query-time tensor inference:** Vespa evaluates multi-dimensional `tensor` fields, vector distances, and ML ranking models together inside query execution.
* **YQL query language:** Clients send declarative `YQL` expressions that combine keyword predicates, structured filters, and `nearestNeighbor` vector search.
* **REST Document API:** Stateless `container` nodes serve CRUD writes and updates over the HTTP `/document/v1/` endpoint.
* **Unified RAG pipeline:** One distributed `Vespa` engine runs retrieval, multi-phase ranking, and tensor inference without separate reranker stores.
* **Operator CLI utility:** The `vespa` CLI manages local, remote, and cloud deployments while upstream notes recommend HTTP APIs in production.
* **Pure Apache-2.0 source:** The root `LICENSE` applies `Apache-2.0` across all Java and C++ code, unlike split-license peers `meilisearch` and `weaviate`.
* **Maven and Buildkite pipeline:** Continuous builds track `com/yahoo/vespa/parent` on Maven Central and `vespaai/vespa-engine-vespa` CI pipelines.
* **Frequent v8 release train:** Releases such as `v8.796.11`, `v8.797.12`, and `v8.804.15` ship updated CLI binaries and cluster packages.
* **Production TLS boundary:** Remote integrations query `vespa.ai` web service endpoints over `TLS` instead of calling the dev CLI.
* **Sharbh Interop boundary:** Sharbh keeps local agent memory in pure-Rust `srx-memory` and connects optionally to `Vespa` over `srx-policy` with receipts in `srx-audit.db`.

```mermaid
flowchart LR
    Agent["Sharbh Agent (srx-memory)"] --> Sbx["srx-policy / TLS Gate"]
    Sbx -.->|"Optional Interop (HTTP API)"| Vespa["Vespa v8.804.15 (Apache-2.0)"]
    Vespa --> Rank["Vector + Tensor + Text Ranking"]
    Rank --> Hits["Ranked Context + Inference Results"]
```

---

## Release Notes and Feature Evolution

* **`v8.804.15` (`2026-12-09`, pushed `2026-12-22`, `7,224` stars, `756` forks, `Apache-2.0`):** Ships updated Vespa CLI for local, remote, and cloud instances while advising web service APIs for production traffic.
* **`v8.797.12` (`2026-12-03`):** Prior `v8.x` weekly release artifact.
* **`v8.796.11` (`2026-11-30`):** Prior `v8.x` release artifact.

---

## Application Settings, Keybindings, and Configuration Schema

* **Distribution channels:** GitHub Releases (Vespa CLI), Maven Central (`com/yahoo/vespa/parent`), and full-source `Apache-2.0` cluster builds.
* **Operational split:** Local/dev control via Vespa CLI; production ingestion and querying via HTTP web service APIs (`vespa.ai` docs).
* **License:** Uniform `Apache-2.0` across the entire repository (`LICENSE`).

---

## Developer Workflow Analysis

1. **Provision cluster externally:** Platform team deploys Vespa locally, on cloud nodes, or via managed Vespa services outside Sharbh.
2. **Define ranking and tensors:** Search engineer configures schemas combining text, vector, and tensor ranking models.
3. **Query via web APIs:** Sharbh connects over TLS HTTP endpoints (`Interop`) rather than wrapping the dev CLI in production paths.
4. **Keep local core lean:** Routine single-developer workspaces use embedded Sharbh memory with zero JVM/C++ cluster overhead.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,224` stars, `756` forks, and `293` open issues on `vespa-engine/vespa` (`Apache-2.0`), release `v8.804.15`.
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Heavy JVM + C++ cluster footprint:** Running full Vespa locally demands substantially more RAM, disk, and operational setup than embedded Rust indexes.
* **CLI vs production boundary:** Release notes warn against relying on the CLI for production request paths; misusing it adds fragility and latency.
* **External data egress:** Querying remote Vespa clusters sends repository text or embeddings over the network unless restricted to approved endpoints.
* **User pain points:** `293` open issues; steep schema and cluster configuration learning curve; Java/C++ build complexity for self-builders.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license with zero enterprise feature walls, combined vector/tensor/text/ML inference at serving time, and high-velocity `v8.x` releases (`v8.804.15`).
* **Weaknesses:** Heavy JVM/C++ cluster requirements; steep ops learning curve; smaller GitHub star count (`7,224`) than newer vector-only startups.
* **Opportunities:** Clean `Apache-2.0` enterprise `Interop` target for organizations already serving billion-scale RAG or tensor ranking on Vespa.
* **Threats:** Simpler single-binary vector stores (`qdrant`, `lancedb`) win smaller teams that do not need distributed tensor serving.

---

## Competitive Positioning and TCO

| Dimension | Vespa (`v8.804.15`) | Sharbh Local Memory (`srx-memory`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` (100% open) | Clean-room `MIT` core |
| Runtime stack | Java + C++ distributed cluster | Embedded pure Rust |
| Serving features | Vectors + tensors + text + inference | Local code/symbol/doc retrieval |
| Release cadence | Multi-times-weekly `v8.x` | Controlled SemVer (`VERSION`) |
| Local dev footprint | High (cluster containers/JVM) | Low (zero daemon overhead) |
| Role in Sharbh | Optional remote `Interop` | Primary workspace memory |

* **Operational TCO:** Keeps Sharbh free of JVM/cluster ops for solo developers while letting enterprise teams reuse existing `Apache-2.0` Vespa clusters safely.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Search engineer:** Wants serving-time tensor inference combined with keyword and vector ranking in one `Apache-2.0` platform.
* **Platform operator:** Wants full source transparency without `BSL-1.1` or license-key gates across cluster operations.
* **Enterprise team:** Wants TLS web-service `Interop` from Sharbh agents to existing production Vespa clusters.
* **Switching costs:** High for custom ranking/tensor schemas; zero for Sharbh core because Vespa stays an optional external target.

---

## STRIDE Threat Model

| Category | Risk in Vespa (`v8.804.15`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated remote Vespa endpoint | Require TLS + mTLS/token pinning on `Interop` |
| **Tampering** | Untrusted CLI/schema pushed to prod | Reserve CLI for dev; gate schema deploys |
| **Repudiation** | Remote RAG query hides retrieval provenance | Log query digest + cluster tag in `srx-audit.db` |
| **Information Disclosure** | Private source sent to remote search cluster | Require explicit endpoint allowlist approval |
| **Denial of Service** | Heavy tensor queries saturate cluster nodes | Apply client timeouts and rate limits |
| **Elevation of Privilege** | Vulnerable JVM/C++ dep in local container | Run Vespa strictly out-of-process |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Production agent shells out to Vespa CLI | Poor reliability/latency | Medium | Config check | Prefer HTTP web service APIs per upstream note |
| Remote cluster unreachable offline | RAG query fails | Low | HTTP timeout | Fall back cleanly to local `srx-memory` |
| Unbounded tenant index growth | Disk/RAM exhaustion | Medium | Cluster metrics | Enforce quota limits outside Sharbh |
| Heavy local JVM deploy stalls laptop | Poor DX | Low | Resource monitor | Default to embedded Rust memory locally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise search architects and ML platform teams running large-scale vector, tensor, structured, and serving-time ML inference workloads. |
| **Positioning & Messaging** | Markets unified AI search and tensor inference at any scale (`vespa.ai`, `v8.804.15`) with 100% open-source `Apache-2.0` self-hosting and zero proprietary walls. |
| **Distribution & Acquisition Channels** | Distributed via `vespa-engine/vespa` (`7,224` stars, `756` forks, `v8.804.15`), GitHub CLI releases, Maven Central (`com/yahoo/vespa/parent`), and Vespa Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` full-source platform (`$0`) paired with managed Vespa Cloud services. Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Technical evaluation via local Vespa CLI and `vespa.ai` docs progressing to enterprise production clusters and managed hosting via HTTP web service APIs. |
| **Ecosystem, Partnerships & Moats** | Deep schema/ranking customization, Buildkite-backed multi-times-weekly `v8.x` releases, and rare 100% `Apache-2.0` parity relative to split-license competitors. |
| **Retention, Expansion & Risks** | Heavy Java/C++ cluster footprint, steep schema learning curve, and `293` open issues deter solo developers who prefer zero-daemon embedded stores. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect to existing enterprise Vespa clusters over TLS HTTP web service APIs (`Interop`) rather than wrapping the dev CLI in production paths.
* **Zero-lock-in land-and-expand path:** Deliver zero-cluster embedded pure-Rust `srx-memory` locally for everyday coding while recording remote Vespa retrieval digests in `srx-audit.db`.
* **Boundary messaging:** Keep JVM and C++ cluster runtimes outside Sharbh's minimal core binary, requiring explicit endpoint allowlists before sending repository context externally (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Vespa Effective Today

* Delivers a 100% `Apache-2.0` distributed platform (`7,224` stars, `v8.804.15`) unifying vector search, tensor evaluation, text ranking, and serving-time ML inference with zero proprietary feature gates.

### How Sharbh Outperforms or Uses It

* **Enterprise RAG `Interop`:** Connects to existing Vespa clusters over TLS HTTP APIs when teams need massive multi-modal or tensor-ranked retrieval.
* **Zero-cluster local default:** Ships lightweight pure-Rust `srx-memory` locally with no JVM or C++ cluster footprint.
* **Provenance logging:** Records remote endpoint IDs and retrieval digests inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring JVM/C++ distributed clusters for single-developer IDE memory.
* Wrapping a dev CLI in production query paths instead of structured HTTP APIs.
* Shipping opaque remote retrieval without local audit receipts.

---

## Primary Sources

* [vespa-engine/vespa Repository (Apache-2.0)](https://github.com/vespa-engine/vespa)
* [Vespa Official Website](https://vespa.ai)
* [Vespa `v8.804.15` Release](https://github.com/vespa-engine/vespa/releases/tag/v8.804.15)
* [Vespa Root `LICENSE`](https://github.com/vespa-engine/vespa/blob/main/LICENSE)

---

## Cross-References

* [Qdrant Dossier](../qdrant/README.md)
* [Milvus Dossier](../milvus/README.md)
* [Weaviate Dossier](../weaviate/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
