# Qdrant

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [qdrant/qdrant](https://github.com/qdrant/qdrant) *(`qdrant.tech`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** vector database and similarity search engine (`Cargo.toml`, `lib/`, `src/`, `openapi/`, OpenAPI 3.0 + gRPC, Docker)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Qdrant** (`qdrant/qdrant`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `qdrant/qdrant` | SPDX `Apache-2.0` | release `v1.21.0` | stars `36,128` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Server binary and Docker launcher; primary interaction via OpenAPI 3.0 HTTP, gRPC, and client SDKs. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Publishes official agent skills (`qdrant/skills`) for AI coding assistants. |
| **Web** | Full | Built-in dashboard (when running server) and managed **Qdrant Cloud** (`cloud.qdrant.io`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Pure-Rust Cargo architecture:** Root workspace ships `Cargo.toml`, `Cargo.lock`, `lib/`, `src/`, `build.rs`, `config/`, `openapi/`, `pkg/`, `shell.nix`, `.rusty-hook.toml`, and `clippy.toml`.
* **Official agent skills (`qdrant/skills`):** README promotes ready-to-use coding-agent skills covering quantization, sharding, tenant isolation, hybrid search, and model migration.
* **OpenAPI 3.0 specification:** Exposes structured `openapi/` specs alongside gRPC endpoints for deterministic client generation across languages.
* **Managed cloud option:** Pairs `Apache-2.0` self-hosted server deployments with `cloud.qdrant.io` (including a free tier).

---

## Core Concepts and Technical Mechanisms

* **Payload-filtered `HNSW` search:** Stores dense vectors alongside structured `JSON` payloads and `HNSW` indexes for filtered similarity queries and faceted lookups.
* **Dense and sparse hybrid search:** Combines semantic vector scoring with sparse retrieval inside a memory-safe `Rust` engine.
* **Vector quantization and sharding:** Compresses stored embeddings via `quantization` and partitions large collections with horizontal `sharding` across cluster nodes.
* **Multi-tenant collection isolation:** Enforces server-side `tenant isolation` payload filters so shared collections prevent cross-tenant data reads.
* **Client-server network architecture:** Runs as a dedicated `Docker` or cluster daemon rather than an embedded in-process library.
* **Dual `OpenAPI 3.0` and `gRPC` contracts:** Publishes `openapi/` specifications alongside `gRPC` service definitions for deterministic multi-language client generation.
* **Cargo workspace layout:** Separates core storage crates in `lib/`, server entrypoints in `src/`, build scripts in `build.rs`, and packages in `pkg/`.
* **Runtime and developer configuration:** Centralizes server tuning inside `config/`, container builds in `Dockerfile`, and Nix toolchains in `shell.nix`.
* **Repository quality and test tooling:** Maintains workspace hygiene through `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `clippy.toml`, `.rusty-hook.toml`, `tests/`, `tools/`, and `docs/`.
* **Official `qdrant/skills` guides:** Distributes coding-agent skill recipes for `quantization`, `sharding`, `hybrid search`, and embedding model migration.
* **Optional `Interop` memory backend:** Connects `srx-memory` over `TLS` and `OpenAPI 3.0`/`gRPC` to `cloud.qdrant.io` or local `Docker` while defaulting to embedded `SQLite` `FTS5` under `ADR-0007`.

```mermaid
flowchart LR
    Srx["Sharbh srx-memory (Pure Rust)"] --> Local["Default: Embedded SQLite FTS5 + Vectors"]
    Srx -.->|"Optional Interop (HTTP / gRPC)"| Qd["Qdrant v1.21.0 Server (Rust)"]
    Qd --> Hnsw["HNSW + Payload Filtering + Quantization"]
    Qd --> Cloud["Self-Hosted Docker / Qdrant Cloud"]
```

---

## Release Notes and Feature Evolution

* **`v1.21.0` (`2026-12-21`, pushed `2026-12-21`, `36,127` stars, `2,941` forks, `Apache-2.0`):** Active pure-Rust vector database release train supporting OpenAPI 3.0, gRPC, HNSW quantization, sharding, hybrid search, tenant isolation, and companion `qdrant/skills`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `src/`, `lib/`, `config/`, `openapi/`, `pkg/`, `docs/`, `tests/`, `tools/`, `Dockerfile`, `build.rs`, `Cargo.toml`, `rustfmt.toml`, `clippy.toml`, `shell.nix`, and `CLAUDE.md`.
* **Runtime interfaces:** Serves OpenAPI 3.0 REST and gRPC APIs from Docker or native Rust server builds.

---

## Developer Workflow Analysis

1. **Start server:** Operator launches Qdrant via Docker container or provisions a cluster on `cloud.qdrant.io`.
2. **Design collection:** Engineer defines vector dimensions, distance metric, quantization, sharding, and payload indexes (optionally guided by `qdrant/skills`).
3. **Upsert and filter:** Application writes embeddings plus metadata payloads via HTTP/gRPC SDKs.
4. **Query hybrid results:** Search executes filtered nearest-neighbor or hybrid queries with tenant scoping.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (dedicated server daemon; upstream publishes external benchmarks at `qdrant.tech/benchmarks/`).
* **GitHub traction:** `36,127` stars, `2,941` forks, and `958` open issues on `qdrant/qdrant` (`Apache-2.0`), release `v1.21.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Unauthenticated local server default:** Self-hosted Docker quickstarts often bind without API keys unless operators explicitly configure auth keys and TLS before network exposure.
* **Multi-tenant filter discipline:** Shared collections require strict server-side payload tenant filtering (`tenant isolation`) to avoid cross-tenant data leakage.
* **CVEs and advisories:** Always verify patch level against NVD advisories and enforce API-key/TLS authentication on network-accessible Qdrant nodes.
* **User pain points:** `958` open issues; running a separate vector database server is overkill for single-developer local workspaces; operational work of re-indexing across embedding model migrations.

---

## SWOT Analysis

* **Strengths:** Leading pure-Rust vector database (`36,127` stars, `Apache-2.0`, `v1.21.0`), strong OpenAPI 3.0/gRPC design, HNSW payload filtering, quantization, and official `qdrant/skills`.
* **Weaknesses:** Server-daemon deployment overhead for small local workspaces, `958` open issues, and operational cost of embedding-model migrations.
* **Opportunities:** Clean optional `Interop` target for teams storing millions of shared repository/doc vectors in Qdrant Cloud or self-hosted clusters.
* **Threats:** Embedded zero-server vector engines (`sqlite-vec`, LanceDB Embedded, built-in Postgres `pgvector`) satisfy local-first and modest-scale workloads without another service to operate.

---

## Competitive Positioning and TCO

| Dimension | Qdrant (`v1.21.0`) | Sharbh `srx-memory` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Rust server daemon (HTTP/gRPC) | Pure-Rust embedded SQLite FTS5 + vectors |
| Deployment | Docker / K8s / `cloud.qdrant.io` | Zero-daemon local workspace file |
| Scale sweet spot | Massive multi-tenant clusters | Individual and team local repos |
| API contract | OpenAPI 3.0 + gRPC | First-party Rust trait + optional Qdrant `Interop` |
| Auth default | Operator-configured API key + TLS | Local OS file perms + keyring proxy |

* **Operational TCO:** Defaulting to embedded SQLite in `srx-memory` eliminates permanent server RAM and cloud fees for local developers, while Qdrant `Interop` serves massive enterprise indices cleanly.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Search infrastructure engineer:** Wants high-throughput, payload-filtered hybrid vector search with quantization and sharding written in Rust.
* **Enterprise platform team:** Wants Sharbh agents to query an already provisioned Qdrant cluster for shared organizational memory.
* **Solo developer:** Wants zero-config offline code/memory retrieval inside a single repo without starting Docker.
* **Switching costs:** Low; Sharbh abstracts retrieval behind a first-party Rust trait in `srx-memory`, and raw embeddings/payloads export via open OpenAPI/JSON formats.

---

## STRIDE Threat Model

| Category | Risk in Qdrant (`v1.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated remote endpoint accepts fake vectors | Require TLS + keyring API key for `Interop` |
| **Tampering** | Poisoned external payload injects prompt text | Tag retrieved payloads as untrusted data spans |
| **Repudiation** | Missing link between retrieved vector and source file | Record collection ID, version, and hash in `srx-audit.db` |
| **Information Disclosure** | Missing tenant filter leaks cross-team vectors | Enforce workspace-scoped filters and local default |
| **Denial of Service** | Expensive unfiltered scan stalls shared cluster | Cap query `top_k`, timeout, and payload size |
| **Elevation of Privilege** | Read-only agent uses admin collection key | Scope `Interop` credentials to read-only keys |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Remote Qdrant cluster unavailable | Shared memory lookup fails | Low | Health/timeout probe | Fall back cleanly to local embedded `srx-memory` |
| Embedding model version mismatch | Degraded retrieval relevance | Medium | Model digest check | Store embedding model ID inside collection metadata |
| Unauthenticated Docker port exposed | Unauthorized vector read/write | High | TLS/auth config check | Keep default local-only; enforce key on remote |
| Overbroad `top_k` blows context budget | High LLM token spend | Medium | Token budget guard | Clamp returned chunks in `srx-memory` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Search infrastructure engineers and enterprise AI platform teams that run multi-tenant, payload-filtered hybrid vector retrieval at cluster scale. |
| **Positioning & Messaging** | Memory-safe pure-Rust `Apache-2.0` vector database (`v1.21.0`) with HNSW quantization, horizontal sharding, OpenAPI 3.0 + gRPC contracts, and official `qdrant/skills`. |
| **Distribution & Acquisition Channels** | `qdrant/qdrant` GitHub traction (`36,128` stars, `2,941` forks), Docker Hub containers, `qdrant.tech/benchmarks/`, and self-serve `cloud.qdrant.io`. |
| **Pricing, Packaging & Monetization** | Open-core SaaS: `$0` `Apache-2.0` self-hosted Docker/K8s engine pairs with managed **Qdrant Cloud** (`cloud.qdrant.io`) free tier and paid clusters (`Undisclosed` rates in repo). |
| **Sales Motion & Adoption Loop** | Developers spin up Docker or `cloud.qdrant.io` free clusters via OpenAPI SDKs and `qdrant/skills`; multi-tenant sharding and ops load convert teams to paid Cloud tiers. |
| **Ecosystem, Partnerships & Moats** | Rust performance credibility, rich JSON payload filtering, and `qdrant/skills` coding-agent guides build strong platform stickiness. |
| **Retention, Expansion & Risks** | Embedded zero-server rivals (`sqlite-vec`, LanceDB Embedded, `pgvector`) displace dedicated servers for local workspaces, while unauthenticated Docker quickstarts create exposure. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Connect `srx-memory` to existing self-hosted or Qdrant Cloud clusters over TLS + OpenAPI 3.0/gRPC using scoped read-only OS-keyring credentials (`ADR-0007`).
* **Zero-lock-in path:** Default solo and repo-local memory to zero-daemon embedded SQLite FTS5 + vectors inside `.srx/` while hiding all backends behind one first-party Rust trait.
* **Boundary messaging:** Keep vector server ops optional rather than mandatory so local developers pay zero Docker RAM or cloud fees while enterprises reuse existing Qdrant indices.

---

## How Sharbh Surpasses or Uses This

### What Makes Qdrant Effective Today

* Sets the benchmark for `Apache-2.0` pure-Rust vector search (`36,127` stars, `v1.21.0`) with OpenAPI 3.0/gRPC APIs, payload-filtered HNSW, quantization, sharding, hybrid search, and official `qdrant/skills`.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` vector backend:** Connects `srx-memory` over TLS + OpenAPI/gRPC to existing enterprise Qdrant clusters using scoped read-only credentials from the OS keyring.
* **Zero-server local default:** Avoids requiring every developer to run a Qdrant container by defaulting to embedded SQLite FTS5 + local vector search inside `.srx/`.
* **Trait-bounded isolation:** Keeps all vector backends behind one first-party Sharbh trait so embedding upgrades and storage migrations stay painless.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory separate database daemon for single-developer local workspaces.
* Unauthenticated quickstart defaults when exposed beyond localhost.
* Embedding-model drift without digest tracking inside stored metadata.

---

## Primary Sources

* [qdrant/qdrant Repository (Apache-2.0)](https://github.com/qdrant/qdrant)
* [qdrant/qdrant Releases (v1.21.0)](https://github.com/qdrant/qdrant/releases)
* [Qdrant Official Documentation](https://qdrant.tech/documentation/)
* [Qdrant Benchmarks](https://qdrant.tech/benchmarks/)

---

## Cross-References

* [RAGFlow Dossier](../ragflow/README.md)
* [LlamaIndex Dossier](../llama-index/README.md)
* [Drizzle Dossier](../drizzle/README.md)
* [Vanna Dossier](../vanna/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
