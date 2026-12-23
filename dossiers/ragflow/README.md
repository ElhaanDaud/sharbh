# RAGFlow

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [infiniflow/ragflow](https://github.com/infiniflow/ragflow) *(`ragflow.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** primary repo language (`v1.1.0`; `cmd/`, `desktop/`, `docker/`, `Dockerfile_tei`, `build_ee.sh`, hosted `cloud.ragflow.io`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **RAGFlow** (`infiniflow/ragflow`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `infiniflow/ragflow` | SPDX `Apache-2.0` | release `v1.1.0` | stars `95,764` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Server binaries (`cmd/`), `build.sh`, and Docker Compose launchers (`docker/`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Partial | Contains a `desktop/` client directory alongside web-first deployment. |
| **IDE** | None | No native IDE plugin. |
| **Web** | Full | Web console (`web/`) and hosted cloud (`cloud.ragflow.io`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Evolution to "agent-native database":** GitHub description and topics position `v1.1.0` beyond simple RAG as context infrastructure (`agent-harness`, `agent-native-database`, `context-engine`, `knowledge-compilation`, `retrieval-harness`).
* **Enterprise build script:** Root contains both `build.sh` and `build_ee.sh`, indicating an open-core enterprise build path alongside the `Apache-2.0` repository.
* **Heavy container stack:** Ships `Dockerfile`, `Dockerfile_base`, `Dockerfile_ci`, and `Dockerfile_tei` (text-embeddings-inference), distributed via Docker Hub (`infiniflow/ragflow`).
* **Security & agent repo files:** Includes `.trivyignore`, `.rooignore`, `.agents/`, and `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **Agent-native context database:** Combines document extraction, `knowledge-compilation`, and `retrieval-harness` endpoints under one `context-engine` architecture (`v1.1.0`).
* **Go server core:** Implements primary backend orchestration and server binaries under `cmd/` and `bin/` with configuration stored in `conf/`.
* **Multi-container Docker stack:** Deploys runtime layers across `Dockerfile`, `Dockerfile_base`, `Dockerfile_ci`, and Compose files in `docker/`.
* **Dedicated embedding inference:** Separates vector generation into `Dockerfile_tei` for text-embeddings-inference workers or external endpoints.
* **Chunked knowledge pipeline:** Parses PDF and wiki corpora into indexed document chunks with citation spans and hybrid search metadata.
* **Web and desktop clients:** Serves the browser console from `web/` alongside a local client directory under `desktop/`.
* **Open-core build split:** Pairs community `build.sh` (`Apache-2.0`) with enterprise builds in `build_ee.sh` and hosted `cloud.ragflow.io`.
* **Container CVE ledger:** Records suppressed container scanner findings in `.trivyignore` alongside CI automation under `.github/`.
* **Agent repository hygiene:** Includes `.agents/`, `AGENTS.md`, `.rooignore`, `deps/`, `docs/`, and `example/` across the repository root.
* **Workstation resource overhead:** Requires multiple containers and `infiniflow/ragflow` images on local developer machines for full `agent-harness` operation.
* **Sharbh supersession target:** Embeds local hybrid search via pure-Rust `srx-index` and `srx-memory` (`SQLite FTS5`, `sqlite-vec`, AST/`Git` diffs, `srx-policy`, `srx-audit.db`, `cargo deny`, `ADR-0007`).

```mermaid
flowchart LR
    Docs["Enterprise Docs and Repos"] --> Ingest["RAGFlow v1.1.0 (Go + Docker)"]
    Ingest --> Tei["Embedding Inference (Dockerfile_tei)"]
    Ingest --> Db["Agent-Native Context Store"]
    Db --> Web["web / desktop / cloud.ragflow.io"]
    Db --> Agent["Agentic Retrieval Harness"]
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2026-12-07`, pushed `2026-12-21`, `95,764` stars, `11,664` forks, `Apache-2.0`):** Major `1.x` milestone repositioning RAGFlow as an agent-native context database and retrieval harness with Go as the primary codebase language and a `desktop/` directory.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `cmd/`, `conf/`, `deps/`, `desktop/`, `docker/`, `docs/`, `example/`, `bin/`, `build.sh`, `build_ee.sh`, `Dockerfile_base`, `Dockerfile_ci`, and `Dockerfile_tei`.
* **Container hygiene:** Tracks ignored vulnerabilities in `.trivyignore` alongside CI checks in `.github/`.

---

## Developer Workflow Analysis

1. **Deploy stack:** Operator pulls Docker images (`infiniflow/ragflow`) or builds from `docker/` and `conf/`.
2. **Attach embedding service:** Deployment wires `Dockerfile_tei` or external embedding/LLM endpoints.
3. **Compile knowledge base:** Team uploads documents for chunking, indexing, and knowledge compilation.
4. **Query via harness:** Agents call RAGFlow's retrieval API or browse citations in the web UI.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (multi-container Docker stack with Go server and embedding workers).
* **GitHub traction:** `95,764` stars, `11,664` forks, and `1,235` open issues on `infiniflow/ragflow` (`Apache-2.0`), release `v1.1.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Container dependency sprawl:** Multi-image Docker stacks (`Dockerfile_base`, `Dockerfile_tei`, Go/web layers) expand CVE patch burden, reflected in root `.trivyignore`.
* **Open-core boundary:** Presence of `build_ee.sh` warrants checking feature availability between community `Apache-2.0` builds and enterprise cloud offerings (`cloud.ragflow.io`).
* **CVEs and advisories:** Always scan deployed container images and restrict network exposure for self-hosted RAG servers holding private corporate documents.
* **User pain points:** `1,235` open issues; high RAM/disk overhead of Dockerized RAG stacks for individual developer workstations; multi-language build scripts (`build.sh`, `build_ee.sh`).

---

## SWOT Analysis

* **Strengths:** Huge adoption (`95,764` stars, `11,664` forks), permissive `Apache-2.0` license, `v1.1.0` architectural push toward Go and agent-native context compilation, and Docker Hub reach.
* **Weaknesses:** Heavy multi-container deployment footprint, `1,235` open issues, `.trivyignore` vulnerability surface, and open-core `build_ee.sh` enterprise split.
* **Opportunities:** Validates framing workspace memory and retrieval as a first-class context engine (`srx-index` + `srx-memory`) rather than an afterthought plugin.
* **Threats:** Embedded zero-server engines (SQLite FTS5, `sqlite-vec`, LanceDB Embedded, pure-Rust `srx-index`) outperform Dockerized RAG servers for local-first ADE workloads.

---

## Competitive Positioning and TCO

| Dimension | RAGFlow (`v1.1.0`) | Sharbh `srx-index` + `srx-memory` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` *(plus `build_ee.sh`)* | Uniform clean-room `MIT` core |
| Runtime stack | Go + Docker + `Dockerfile_tei` + web | Pure-Rust embedded binary (`srx`) |
| Deployment | Multi-container server / `cloud.ragflow.io` | Zero-Docker local-first embedded index |
| Retrieval scope | Enterprise documents + knowledge base | Code ASTs, git history, docs, and memory |
| Supply chain | Multiple base images + `.trivyignore` | Audited Cargo allowlist (`cargo deny`) |
| Offline UX | Heavy local container requirement | Instant offline startup |

* **Operational TCO:** Embedded pure-Rust indexing eliminates Docker image maintenance, dedicated server RAM, and cloud hosting fees for developer workspaces.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise knowledge architect:** Wants deep document ingestion, hybrid search, and citation grounding across large internal PDF and wiki corpora.
* **Platform operator:** Wants a self-hostable `Apache-2.0` context backend without relying exclusively on SaaS vector clouds.
* **Local ADE developer:** Wants instant hybrid code and doc retrieval without running a multi-container Docker RAG stack on a laptop.
* **Switching costs:** Medium; exported document chunks and metadata migrate cleanly into `srx-index` / `srx-memory` local tables or `Qdrant` `Interop`.

---

## STRIDE Threat Model

| Category | Risk in RAGFlow (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Poisoned document injects forged authority claims | Tag retrieved chunks as untrusted data spans |
| **Tampering** | Stale container image or `.trivyignore` gap | Keep zero-Docker audited Rust binary |
| **Repudiation** | Missing hash link between source file and answer | Store file SHA and span offsets in `srx-audit.db` |
| **Information Disclosure** | Multi-tenant index leaks restricted docs | Enforce workspace-scoped local DB permissions |
| **Denial of Service** | Heavy ingestion jobs saturate CPU/RAM/disk | Bound indexer concurrency and memory inside `srxd` |
| **Elevation of Privilege** | Unsafe document parser exploits container layer | Parse untrusted files in sandboxed low-priv workers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Docker stack OOMs developer machine | Unusable local ADE | High | RSS budget check | Embed lightweight SQLite/Rust index locally |
| Container CVE bypasses `.trivyignore` review | Server compromise | High | Automated SCA scan | Minimize external image surface; pure Rust |
| Open-core feature gated behind `build_ee.sh` | Unexpected upgrade cost | Medium | License/feature audit | Keep all core indexing features under `MIT` |
| Indirect prompt injection inside PDF | Unsafe agent action | High | Taint provenance tag | Gate side effects with `Cedar` `srx-policy` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise knowledge architects and AI platform operators who deploy self-hosted or cloud context engines across large internal PDF and wiki corpora. |
| **Positioning & Messaging** | Agent-native context database and retrieval harness (`v1.1.0`, `Apache-2.0`) uniting deep document parsing, knowledge compilation, `Dockerfile_tei` embeddings, and Go servers. |
| **Distribution & Acquisition Channels** | Massive GitHub discovery (`95,764` stars, `11,664` forks on `infiniflow/ragflow`), Docker Hub (`infiniflow/ragflow`), `ragflow.io/docs`, and `cloud.ragflow.io`. |
| **Pricing, Packaging & Monetization** | Open-core model: `Apache-2.0` community Docker stack (`build.sh`, `$0`) pairs with enterprise packaging (`build_ee.sh`) and hosted `cloud.ragflow.io` (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Self-hosted Docker Compose quickstarts win departmental pilots fast; enterprise security, embedding ops, and managed scaling steer buyers toward `build_ee.sh` and Cloud. |
| **Ecosystem, Partnerships & Moats** | Huge `95,764`-star community funnel, Go `v1.1.0` core rewrite, web/desktop UIs, and `.agents/` integration create strong enterprise RAG mindshare. |
| **Retention, Expansion & Risks** | Multi-container RAM/disk bloat on developer laptops, `.trivyignore` container CVE maintenance, `1,235` open issues, and `build_ee.sh` gating drive local teams to embedded engines. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target workstation and IDE teams exhausted by multi-container Docker + `Dockerfile_tei` OOMs, container CVE sprawl, or enterprise features locked behind `build_ee.sh`.
* **Migration & proof-of-value:** Migrate chunked corpora into embedded pure-Rust `srx-index` and `srx-memory` (SQLite FTS5, vectors, AST/`Git` diffs, or optional `Qdrant` `Interop`) without containers (`ADR-0007`).
* **Counter-messaging:** Ship instant offline startup, audited `cargo deny` binaries, and AST-grounded retrieval under uniform `MIT` licensing with zero enterprise-edition split.

---

## How Sharbh Surpasses or Uses This

### What Makes RAGFlow Effective Today

* Evolved into a leading `Apache-2.0` agent-native context database (`95,764` stars, `v1.1.0`) combining deep document parsing, knowledge compilation, retrieval harnesses, and Go server engineering.

### How Sharbh Outperforms or Uses It

* **Zero-Docker embedded context engine:** Applies RAGFlow's context-infrastructure insight directly inside pure-Rust `srx-index` and `srx-memory`, starting instantly offline with no container stack (`ADR-0007`).
* **No enterprise-edition split:** Ships every core indexing and retrieval capability under uniform `MIT` licensing with no `build_ee.sh` fork.
* **AST-native code grounding:** Understands symbols, call graphs, and Git diffs natively alongside prose documents.

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-container Docker and `Dockerfile_tei` memory overhead on local workstations.
* Container vulnerability sprawl tracked via `.trivyignore`.
* Open-core separation between community `Apache-2.0` builds and enterprise packaging.

---

## Primary Sources

* [infiniflow/ragflow Repository (Apache-2.0)](https://github.com/infiniflow/ragflow)
* [infiniflow/ragflow Releases (`v1.1.0`)](https://github.com/infiniflow/ragflow/releases)
* [RAGFlow Official Documentation](https://ragflow.io/docs/dev/)

---

## Cross-References

* [LlamaIndex Dossier](../llama-index/README.md)
* [Ragas Dossier](../ragas/README.md)
* [EvalPlus Dossier](../evalplus/README.md)
* [Dify Dossier](../dify/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
