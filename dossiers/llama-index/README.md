# LlamaIndex

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [run-llama/llama_index](https://github.com/run-llama/llama_index) *(transferred from `jerryjliu/llama_index`; `developers.llamaindex.ai`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** modular framework (`llama-index-core`, `llama-index-integrations`, `llama-index-instrumentation`, `llama-index-utils`, `llama-dev`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LlamaIndex** (`run-llama/llama_index`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `run-llama/llama_index` | SPDX `MIT` | release `v0.14.26` | stars `53,323` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Developer tooling in `llama-dev` and package runners; primary distribution is PyPI library (`llama-index`, `llama-index-core`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Editor-agnostic Python library. |
| **Web** | Partial | Commercial cloud platform (`LlamaParse` at `cloud.llamaindex.ai`) and documentation portal (`developers.llamaindex.ai`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Split package install paths:** Root README separates starter bundle `llama-index` from minimal `llama-index-core` plus opted-in `llama-index-integrations` plugins.
* **Strategic commercial pivot:** Root README states the maintainers now focus primarily on commercial **LlamaParse** (enterprise document OCR, parsing, and extraction), alongside OSS **LiteParse** (`run-llama/liteparse`), **ParseBench**, and **ExtractBench**.
* **Instrumentation layer:** Ships a dedicated `llama-index-instrumentation` package to emit events across retrieval and workflow steps.
* **Workflows and LlamaAgents:** Links to `LlamaAgents` docs for event-driven Python agent workflows separate from legacy RAG pipelines.

---

## Core Concepts and Technical Mechanisms

* **Modular core and plugin split:** `llama-index-core` defines retrieval abstractions while `llama-index-integrations` packages add LLM, embedding, loader, and vector-store adapters.
* **Global settings registry:** `Settings` replaces the legacy `ServiceContext` bundle to set default `Settings.llm` and `Settings.embed_model` instances across pipelines.
* **Document loads and ingestion:** `SimpleDirectoryReader` ingests local files, while `IngestionPipeline` chains text transforms and metadata extractors with an optional step cache.
* **Sentence-aware text splitters:** `SentenceSplitter` divides source documents into bounded nodes with configurable `chunk_size` and `chunk_overlap` limits.
* **Vector and graph indices:** `VectorStoreIndex` embeds nodes for semantic search, while `PropertyGraphIndex` extracts structured entities and relationships for graph retrieval.
* **Unified storage persistence:** `StorageContext` bundles `docstore`, `kvstore`, index store, and vector store backends to persist and reload indices.
* **Query and retriever interfaces:** Index objects expose `as_query_engine()` and `as_retriever()` methods to fetch ranked nodes and synthesize LLM answers.
* **Event-driven workflow runtime:** `Workflow` classes link `@step` coroutines through typed `Event` messages and share mutable state via `Context`.
* **Observability instrumentation:** `llama-index-instrumentation` emits structured span and event hooks across ingestion, retrieval, and `Workflow` execution steps.
* **Commercial cloud parse funnel:** OSS `llama_index` handles Python orchestration while maintainers steer complex PDF and table workloads toward hosted `LlamaParse` and `LiteParse`.
* **Sharbh pure-Rust replacement:** `srx-index`, `srx-memory`, and `srx-orch` replace Python RAG wrappers with local AST splits and deterministic context budgets.

```mermaid
flowchart LR
    Docs["Repository and Document Inputs"] --> Parse["LlamaParse Cloud or Local Loader"]
    Parse --> Core["llama-index-core (Python)"]
    Core --> Int["llama-index-integrations Plugins"]
    Int --> Vec["Vector Store and LLM API"]
    Vec --> Out["Retrieved Context and Answer"]
```

---

## Release Notes and Feature Evolution

* **`v0.14.26` (`2026-11-13`, pushed `2026-12-21`, `53,323` stars, `8,876` forks, `MIT`):** Mature OSS framework after its 2023 launch and subsequent pivot toward `LlamaParse`, `LiteParse`, `ParseBench`, and `ExtractBench`, maintained as a modular `uv.lock` monorepo with `llama-index-core` and plugin sub-packages.

---

## Application Settings, Keybindings, and Configuration Schema

* **Monorepo layout:** Houses `llama-index-core`, `llama-index-integrations`, `llama-index-instrumentation`, `llama-index-utils`, `llama-dev`, `docs`, and `scripts`.
* **Packaging configs:** Uses `pyproject.toml`, `uv.lock`, `Makefile`, `.pre-commit-config.yaml`, `CITATION.cff`, and `docs.config.mjs`.

---

## Developer Workflow Analysis

1. **Choose package path:** Engineer installs starter `llama-index` or minimal `llama-index-core` with selected `llama-index-integrations` packages.
2. **Ingest documents:** Developer loads local files or sends complex PDFs to hosted `LlamaParse` (`cloud.llamaindex.ai`).
3. **Construct index:** Pipeline splits text, generates embeddings via an integration plugin, and writes vectors to a store.
4. **Query or run agent:** Application retrieves ranked nodes and invokes an LLM workflow with `llama-index-instrumentation` hooks.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python framework; plugin import graphs vary widely per integration set).
* **GitHub traction:** `53,323` stars, `8,876` forks, and `1,841` open issues on `run-llama/llama_index` (`MIT`), release `v0.14.26`.

---

## Security Posture, CVEs, and User Pain Points

* **Plugin supply-chain sprawl:** Hundreds of separate `llama-index-integrations` packages enlarge the Python transitive dependency surface and risk version skew.
* **Cloud data egress:** Routing private documents through hosted `LlamaParse` sends sensitive source artifacts off the developer workstation.
* **CVEs and advisories:** Historical advisories across Python RAG loaders highlight deserialization and prompt-injection risks when ingesting untrusted documents; no fresh NVD audit claimed beyond `2026-12-21`.
* **User pain points:** `1,841` open issues; shifting product focus from OSS framework toward commercial `LlamaParse`; heavy abstraction layers and frequent breaking refactors across minor versions.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`53,323` stars), permissive `MIT` license, broad connector ecosystem, and honest README guidance about the `LlamaParse` pivot.
* **Weaknesses:** Python-only runtime, sprawling `llama-index-integrations` dependency graph, `1,841` open issues, and reduced core framework focus relative to commercial parsing.
* **Opportunities:** Shows strong demand for open parsing benchmarks (`ParseBench`, `ExtractBench`) and decoupled core-versus-integration boundaries.
* **Threats:** Hosted agent platforms and lightweight pure-Rust indexing engines (`srx-index`, `tree-sitter`, `tantivy`) reduce the need for heavyweight Python RAG glue.

---

## Competitive Positioning and TCO

| Dimension | LlamaIndex (`v0.14.26`) | Sharbh `srx-index` + `srx-memory` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python monorepo + plugin packages | Pure-Rust static binary (`srx`) |
| Primary focus | OSS RAG toolkit shifting to `LlamaParse` | Local-first code and document indexing |
| Dependency surface | Wide `llama-index-integrations` tree | Minimal audited Cargo allowlist |
| Secret custody | Ambient env vars for LLM and cloud keys | OS keyring + `ByoProxyInjected` |
| Data locality | Optional cloud OCR (`LlamaParse`) | Offline-first local workspace index |

* **Operational TCO:** Native Rust AST/text indexing removes Python virtualenv maintenance, plugin version conflicts, and recurring per-page cloud parsing fees for local codebases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AI application engineer:** Wants fast document ingestion and retrieval indices without wiring raw vector-store SDKs by hand.
* **Platform operator:** Wants predictable dependency upgrades and low memory footprint across retrieval workers.
* **Enterprise security team:** Wants private repository and document indexing that stays local without sending files to third-party OCR clouds.
* **Switching costs:** Medium; custom `llama-index-integrations` adapters require rewrite, while raw chunking specs and index schemas migrate cleanly to `srx-index`.

---

## STRIDE Threat Model

| Category | Risk in LlamaIndex (`v0.14.26`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Untrusted document embeds spoofed instructions | Isolate retrieved chunks as untrusted data spans |
| **Tampering** | Poisoned index loader mutates cached nodes | Hash-verify local index segments in `srx-index` |
| **Repudiation** | Plugin call omits exact retrieval provenance | Record document hashes and spans in `srx-audit.db` |
| **Information Disclosure** | Hosted `LlamaParse` receives sensitive files | Keep indexing offline by default inside `srx-sandbox` |
| **Denial of Service** | Unbounded chunking or retry loops stall worker | Enforce strict token and byte budgets in `srxd` |
| **Elevation of Privilege** | Deserializing untrusted pickle/cache executes code | Use typed zero-`pickle` Rust serialization (`serde`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Integration version skew breaks imports | Pipeline startup crash | Medium | Dependency lock audit | Ship single coherent Rust workspace binary |
| Indirect prompt injection inside ingested PDF | Tool misuse or data leak | High | Taint provenance tagging | Tag retrieved content untrusted before model call |
| Large repo exhausts Python RAM during chunking | OOM crash | Medium | RSS budget monitor | Stream files incrementally in Rust `srx-index` |
| Upstream focus shift slows OSS bug fixes | Stale framework defects | Low | Issue backlog tracking | Own core indexing directly in pure Rust |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python AI engineers who build document RAG pipelines and enterprise data teams who need complex PDF, table, and OCR extraction. |
| **Positioning & Messaging** | Combines modular `MIT` Python indexing abstractions (`llama-index-core` `v0.14.26`) with commercial `LlamaParse` cloud OCR plus open `LiteParse`, `ParseBench`, and `ExtractBench` benchmarks. |
| **Distribution & Acquisition Channels** | Built on `53,323` GitHub stars (`8,876` forks) at `run-llama/llama_index`, PyPI (`llama-index` / `llama-index-core`), `developers.llamaindex.ai` docs, and `cloud.llamaindex.ai` sign-ups. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` Python framework that acts as top-of-funnel distribution for commercial **LlamaParse** (`cloud.llamaindex.ai`), whose enterprise pricing is `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Developers prototype RAG via `llama-index` and `llama-index-integrations`, then route hard PDF and table extraction workloads to hosted `LlamaParse` when local loaders fall short. |
| **Ecosystem, Partnerships & Moats** | Massive PyPI connector ecosystem (`llama-index-integrations`), `llama-index-instrumentation` hooks, and `LlamaAgents` workflow docs. |
| **Retention, Expansion & Risks** | Maintainer pivot toward commercial `LlamaParse`, `1,841` open issues, Python plugin version skew, cloud document egress concerns, and loader deserialization risks push IDE teams toward local Rust engines. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target teams tired of `llama-index-integrations` dependency sprawl, `1,841` open issues, and minor-version refactors. Win security reviewers who block off-workstation file uploads to `LlamaParse` OCR clouds.
* **Migration and proof-of-value motion:** Migrate raw chunking specs and index schemas into native pure-Rust `srx-index`, `srx-memory`, and `srx-orch`. Build on `tree-sitter`, `tantivy`, zero-`pickle` `serde`, and taint-tagged spans logged in `srx-audit.db` (`ADR-0007`).
* **Counter-messaging:** Keep clean-room `MIT` local-first workspace indexing inside one static `srx` binary with `ByoProxyInjected` keyring auth and zero commercial cloud-OCR funnel.

---

## How Sharbh Surpasses or Uses This

### What Makes LlamaIndex Effective Today

* Built one of the largest open-source RAG ecosystems (`53,323` stars, `MIT`, `v0.14.26`) with modular `llama-index-core` abstractions, `llama-index-instrumentation`, and open parsing benchmarks (`ParseBench`, `ExtractBench`).

### How Sharbh Outperforms or Uses It

* **Pure-Rust local indexing:** Replaces Python RAG wrappers with `srx-index` and `srx-memory` built on static Rust crates with deterministic token budgeting and AST-aware chunking.
* **Zero cloud-OCR lock-in:** Keeps repository ingestion local-first and fail-closed rather than funneling private files into a hosted parsing cloud.
* **Coherent dependency boundary:** Avoids sprawling third-party integration trees by wrapping every `Foundation` crate behind first-party Sharbh traits.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python plugin-sprawl maintenance and version skew across hundreds of integration packages.
* Strategic drift away from core OSS runtime toward a commercial cloud parsing platform.
* Deserialization and ambient-key exposure risks inherent to dynamic Python loader plugins.

---

## Primary Sources

* [run-llama/llama_index Repository (MIT)](https://github.com/run-llama/llama_index)
* [run-llama/llama_index Releases (v0.14.26)](https://github.com/run-llama/llama_index/releases)
* [LlamaIndex Developer Documentation](https://developers.llamaindex.ai/)
* [LlamaCloud / LlamaParse Platform](https://cloud.llamaindex.ai/)

---

## Cross-References

* [Cross-Language Agent SDKs Cluster](../cross-lang-agent-sdks/README.md)
* [Ragas Dossier](../ragas/README.md)
* [DSPy Dossier](../dspy/README.md)
* [Instructor Dossier](../instructor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
