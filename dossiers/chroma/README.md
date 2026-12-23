# Chroma

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [chroma-core/chroma](https://github.com/chroma-core/chroma) *(`trychroma.com`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** backend (`Cargo.toml`, `chroma run --path`) + Python (`chromadb`), JS/TS, and Go clients
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chroma** (`chroma-core/chroma`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `chroma-core/chroma` | SPDX `Apache-2.0` | release `1.5.9` | stars `29,927` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `chroma run --path /chroma_db_path` server launcher plus PyPI (`chromadb`) and npm (`chromadb`) packages. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | SDK-first embedding/search database. |
| **Web** | Partial | Hosted serverless **Chroma Cloud** (`trychroma.com`) and docs (`docs.trychroma.com`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimal 4-function core API:** Centers developer UX on `Client()`, `create_collection`, `add`, and `query` (plus `get_collection`, `get_or_create_collection`, `delete_collection`, and `.get` by ID).
* **Inline metadata and document filters:** Supports `where` metadata equality filters and `where_document` `$contains` substring predicates inside `query(...)`.
* **Rust rewrite + polyglot SDKs:** Root ships `Cargo.toml`, `Cargo.lock`, `.taplo.toml`, `chromadb/`, `clients/`, `go/`, `idl/`, `bandit.yaml`, `docker-bake.hcl`, and `docker-compose.test-auth.yml`.
* **Monday release train:** README notes tagged `pypi` and `npm` releases ship weekly on Mondays (plus hotfixes).

---

## Core Concepts and Technical Mechanisms

* **Four-Function Core API:** Centers developer workflows on `Client()`, `create_collection`, `add`, and `query` so prototypes persist directly via `chroma run --path`.
* **Collection Lifecycle Methods:** Exposes `get_collection`, `get_or_create_collection`, `delete_collection`, and `.get` by ID for explicit collection management.
* **Metadata and Document Filtering:** Evaluates inline `where` metadata equality predicates and `where_document` `$contains` substring filters during `query` execution.
* **Rust Backend Engine:** Rebuilds the server core in Rust (`Cargo.toml`, `Cargo.lock`, `.taplo.toml`) for lower latency and safer concurrency behind client SDKs.
* **IDL Interface Contracts:** Defines service and storage schemas under `idl/` so polyglot clients stay aligned with the Rust backend.
* **Polyglot Client SDKs:** Ships Python (`chromadb/`), JavaScript/TypeScript (`clients/`), and Go (`go/`) SDKs for the shared server API.
* **Hybrid and Full-Text Retrieval:** Pairs dense vector similarity search (`n_results`, `query_texts`) with full-text and hybrid search in `Chroma Cloud`.
* **Container and Local Dev Topologies:** Packages `Dockerfile`, `Dockerfile.windows`, `docker-bake.hcl`, `compose-env.linux`, `compose-env.windows`, and `Tiltfile` for reproducible environments.
* **Auth Test Harness:** Validates authenticated server deployments via `docker-compose.test-auth.yml` and static security checks via `bandit.yaml`.
* **Agent-Aware Repo Tooling:** Standardizes contributor automation and release gates with `AGENTS.md`, `CLAUDE.md`, `DEVELOP.md`, `RELEASE_PROCESS.md`, and `.pre-commit-config.yaml`.
* **Sharbh `srx-memory` Interop Boundary:** Keeps single-user workspace memory inside embedded `SQLite` `FTS5` + vectors, and isolates remote `Chroma` behind an authenticated trait.

```mermaid
flowchart LR
    Srx["Sharbh srx-memory (Pure Rust)"] --> Local["Default: Embedded SQLite FTS5 + Vectors"]
    Srx -.->|"Optional Interop (HTTP)"| Chr["Chroma 1.5.9 Server (Rust)"]
    Chr --> Api["Client / Collection / add / query"]
    Chr --> Cloud["Self-Hosted Path or Chroma Cloud"]
```

---

## Release Notes and Feature Evolution

* **`1.5.9` (`2026-05-05`, pushed `2026-12-18`, `29,927` stars, `2,683` forks, `Apache-2.0`):** Rust-core AI search infrastructure with ongoing active commits, weekly client release cadence, IDL contracts, Windows Docker support, and Chroma Cloud serverless hybrid search.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `chromadb/`, `clients/`, `deployments/`, `docs/`, `examples/`, `go/`, `idl/`, `bin/`, `Cargo.toml`, `Cargo.lock`, `docker-compose.yml`, `docker-compose.test-auth.yml`, `bandit.yaml`, and `.taplo.toml`.

---

## Developer Workflow Analysis

1. **Prototype or run server:** Developer runs `pip install chromadb` / `npm install chromadb` in memory or starts `chroma run --path /chroma_db_path`.
2. **Create collection:** App calls `create_collection(...)` or `get_or_create_collection(...)`.
3. **Insert documents:** Caller inserts raw text (default embedder) or custom embeddings plus `metadatas` and `ids`.
4. **Filter and query:** Client executes `query(query_texts=..., n_results=..., where=..., where_document=...)`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python/JS client or Rust server daemon).
* **GitHub traction:** `29,927` stars, `2,683` forks, and `1,059` open issues on `chroma-core/chroma` (`Apache-2.0`), release `1.5.9`.

---

## Security Posture, CVEs, and User Pain Points

* **Default open local server:** Running `chroma run --path` without explicit authentication (`docker-compose.test-auth.yml`) exposes collections to local/network callers if bound past localhost.
* **Cloud data egress:** Routing private repository text to **Chroma Cloud** sends source snippets off the developer workstation.
* **CVEs and advisories:** Track `chromadb` and Rust server crate advisories in NVD before exposing HTTP endpoints externally.
* **User pain points:** `1,059` open issues; separate server/client processes add friction for lightweight CLI IDE workflows; default embedding downloads require offline pinning in air-gapped environments.

---

## SWOT Analysis

* **Strengths:** Iconic simplicity (`29,927` stars, `Apache-2.0`, 4-function API), Rust backend rewrite, multi-language SDKs (Python, JS, Go), and clear Chroma Cloud serverless path.
* **Weaknesses:** `1,059` open issues, client-server overhead compared to embedded SQLite, and offline friction when relying on automatic embedding downloads.
* **Opportunities:** Clean optional `Interop` target behind `srx-memory`'s trait for teams sharing collections across Python/TS apps and Sharbh.
* **Threats:** Embedded pure-Rust and SQLite vector solutions (`sqlite-vec`, `LanceDB Embedded`) and enterprise Rust servers (`Qdrant`) squeeze Chroma from both ends.

---

## Competitive Positioning and TCO

| Dimension | Chroma (`1.5.9`) | Sharbh `srx-memory` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Rust server + Python/JS/Go clients | Pure-Rust embedded SQLite FTS5 + vectors |
| API simplicity | 4-function core API | First-party minimal Rust trait |
| Offline mode | Needs local path + pinned embedder | Zero-daemon offline workspace DB |
| Cloud option | Serverless **Chroma Cloud** | Optional TLS `Interop` target |
| Secret custody | Ambient API keys / env vars | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Defaulting to embedded SQLite inside `.srx/` eliminates separate server administration and cloud fees while keeping existing Chroma clusters pluggable.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AI app developer:** Wants minimal 4-function vector storage to prototype RAG quickly in Python or TypeScript.
* **Platform team:** Wants Sharbh agents to query shared collections already hosted in self-hosted Chroma or Chroma Cloud.
* **Offline engineer:** Wants instant local code/memory search without running `chroma run` or downloading default embedders.
* **Switching costs:** Low; Sharbh isolates vector stores behind a single Rust trait, and Chroma documents/embeddings export cleanly as plain records.

---

## STRIDE Threat Model

| Category | Risk in Chroma (`1.5.9`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `chroma run` accepts rogue writes | Require TLS + keyring token for remote `Interop` |
| **Tampering** | Poisoned document inside shared collection | Tag retrieved text as untrusted data spans |
| **Repudiation** | Missing link between retrieved ID and file SHA | Store collection ID and doc SHA in `srx-audit.db` |
| **Information Disclosure** | Private code uploaded to Chroma Cloud | Keep local SQLite default; explicit opt-in cloud |
| **Denial of Service** | Broad `$contains` or large `n_results` stalls server | Clamp query size and enforce timeouts |
| **Elevation of Privilege** | Admin token used for read-only agent lookup | Scope `Interop` credentials to read-only access |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Remote Chroma endpoint unreachable | Shared lookup fails | Low | Health timeout | Fall back cleanly to local `srx-memory` |
| Automatic embedder download fails offline | Startup error | Medium | Offline readiness check | Use local pinned embedder or FTS5 fallback |
| Unauthenticated server exposed on LAN | Data leak or tampering | High | Network/auth policy | Bind local-only; enforce auth for remote |
| Embedding dimension mismatch | Query error | Medium | Schema digest check | Track embedder ID in collection metadata |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI application developers and platform teams building Python, TypeScript, or Go RAG prototypes and shared semantic search collections. |
| **Positioning & Messaging** | `Chroma` positions around effortless four-function vector search (`Client`, `create_collection`, `add`, `query`) backed by a Rust server engine and serverless `Chroma Cloud`. |
| **Distribution & Acquisition Channels** | Weekly Monday PyPI and npm (`chromadb`) releases, `chroma-core/chroma` GitHub (`29,927` stars, `1.5.9`), Docker images, and `trychroma.com` docs. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` self-hosted database (`$0`). Hosted serverless **Chroma Cloud** hybrid and full-text search uses cloud pricing (exact tiers `Undisclosed` here). |
| **Sales Motion & Adoption Loop** | Developers prototype in-memory via `chromadb`, persist locally via `chroma run --path`, and graduate shared production workloads to **Chroma Cloud**. |
| **Ecosystem, Partnerships & Moats** | Iconic four-function developer ergonomics, polyglot Python/JS/Go SDKs, and wide RAG tutorial mindshare anchor its ecosystem moat. |
| **Retention, Expansion & Risks** | Embedded Rust and SQLite stores (`sqlite-vec`, `LanceDB`) squeeze local prototyping while `Qdrant` challenges large-scale serving. `1,059` open issues add friction. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect `srx-memory` over authenticated TLS to existing self-hosted `Chroma` servers or `Chroma Cloud` collections behind a minimal first-party Rust trait when teams share cross-language collections.
* **Zero-lock-in land-and-expand path:** Default single-developer workspaces to zero-daemon embedded `SQLite FTS5` + vectors inside `.srx/` so offline repos work with zero server setup, keeping `Chroma` records cleanly exportable.
* **Boundary messaging:** Keep `Chroma` strictly opt-in `Interop`—require TLS plus OS-keyring `ByoProxyInjected` read-only tokens, tag retrieved chunks as untrusted data spans (`ADR-0007`), and log collection IDs and SHAs in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes Chroma Effective Today

* Popularized effortless developer-first vector search (`29,927` stars, `Apache-2.0`, `1.5.9`) with a tiny 4-function API, metadata/`$contains` filtering, a Rust core rewrite, and broad Python/JS/Go SDKs.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` backend:** Connects `srx-memory` over authenticated TLS to existing self-hosted Chroma servers or Chroma Cloud collections via a first-party Rust trait.
* **Zero-server local default:** Avoids separate server daemons and Python/JS clients by storing workspace memory directly in embedded SQLite FTS5 + vectors.
* **Minimal API lesson:** Mirrors Chroma's clean 4-operation ergonomics inside `srx-memory`'s Rust trait contract.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a separate server daemon for single-developer local repos.
* Implicit cloud egress or unpinned default embedding downloads in offline workspaces.
* Unauthenticated quickstart binds exposed outside localhost.

---

## Primary Sources

* [chroma-core/chroma Repository (Apache-2.0)](https://github.com/chroma-core/chroma)
* [chroma-core/chroma Releases (`1.5.9`)](https://github.com/chroma-core/chroma/releases)
* [chroma-core/chroma README](https://github.com/chroma-core/chroma/blob/main/README.md)
* [Chroma Official Documentation](https://docs.trychroma.com/)

---

## Cross-References

* [Qdrant Dossier](../qdrant/README.md)
* [LanceDB Dossier](../lancedb/README.md)
* [LlamaIndex Dossier](../llama-index/README.md)
* [Drizzle Dossier](../drizzle/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
