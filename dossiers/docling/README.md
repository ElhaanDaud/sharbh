# Docling

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [docling-project/docling](https://github.com/docling-project/docling) *(transferred from `DS4SD/docling`; `docling-project.github.io/docling`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** document-parsing framework (`docling/`, `packages/`, `uv.lock`, `tach.toml`, Pydantic v2, LF AI & Data)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Docling** (`docling-project/docling`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `docling-project/docling` | SPDX `MIT` | release `v2.159.1` | stars `72,249` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `docling` CLI conversion workflows and Python package (`pip install docling` / `uv`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Library/CLI tool; repo ships `.agents`, `.claude`, `.codex`, `.opencode`, and `AGENTS.md`. |
| **Web** | Partial | Documentation site (`docling-project.github.io/docling`) and third-party Apify actor badge. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified `DoclingDocument` schema:** Normalizes disparate input formats into one structured representation before exporting to Markdown, HTML, WebVTT, or DocLang.
* **Broad format matrix:** Parses PDF, DOCX, PPTX, XLSX, HTML, EPUB, Apple Pages/Numbers/Keynote, audio (`WAV`, `MP3`), `WebVTT`, Box Notes, email (`EML`, `MSG`), iCalendar (`ICS`), images (`PNG`, `TIFF`, `JPEG`), LaTeX, DocLang, and plain text.
* **PDF layout intelligence:** Handles page layout, reading order, table structure, code blocks, formulas, and image classification; documented in [the Docling technical report](https://arxiv.org/abs/2408.09869).
* **Open-source governance:** LF AI & Data Foundation project (originated at IBM Research `DS4SD`) carrying an OpenSSF Best Practices badge and module-boundary checks via `tach.toml`.

---

## Core Concepts and Technical Mechanisms

* **Unified AST (`DoclingDocument`):** Normalizes heterogeneous inputs into one `DoclingDocument` schema before export to `Markdown`, `HTML`, `WebVTT`, or `DocLang`.
* **Office and archive formats:** Parses `DOCX`, `PPTX`, `XLSX`, `EPUB`, and Apple iWork suites (`Pages`, `Numbers`, `Keynote`) without ad-hoc scripts.
* **PDF layout pipeline:** Extracts page layout, reading order, tables, formulas, code blocks, and image classes as documented in [the technical report](https://arxiv.org/abs/2408.09869).
* **Media and web ingestion:** Converts `WAV` and `MP3` audio, `PNG`, `TIFF`, and `JPEG` images, `EML`/`MSG` email, `ICS` calendars, `Box Notes`, and `LaTeX`.
* **Modular package layout:** Organizes runtime code across `docling/` and `packages/`, with docs and verification suites under `docs/` and `tests/`.
* **Strict module boundaries:** Enforces architecture imports through `tach.toml` alongside Python package metadata in `pyproject.toml` and `uv.lock`.
* **Developer toolchain:** Standardizes local workflows around `uv`, `Ruff`, `Pydantic v2`, `prek`, `Makefile`, `mkdocs.yml`, and `Dockerfile`.
* **CLI and SDK surface:** Exposes the `docling` CLI command (`pip install docling`) and Python SDK for deterministic downstream RAG chunking.
* **Repository agent instructions:** Ships multi-agent repo guidance in `AGENTS.md`, `.agents`, `.claude`, `.codex`, `.opencode`, and `.plans`.
* **Open governance lineage:** Originated at IBM Research `DS4SD`, `docling-project/docling` ships `MIT` licensing, `CITATION.cff`, `MAINTAINERS.md`, and an OpenSSF Best Practices badge.
* **Sharbh replacement posture:** Replaces Python and ML runtime weight in `srx-index` with pure-Rust AST parsing and isolates binary decoders inside `srx-sandbox`.

```mermaid
flowchart LR
    Inputs["PDF / Office / HTML / Email / Audio"] --> Parse["Docling v2.159.1 (Python)"]
    Parse --> Layout["Layout, Tables, Formulas, Order"]
    Layout --> Ast["DoclingDocument Unified AST"]
    Ast --> Export["Markdown / HTML / WebVTT / DocLang"]
```

---

## Release Notes and Feature Evolution

* **`v2.159.1` (`2026-12-16`, pushed `2026-12-21`, `72,248` stars, `5,677` forks, `MIT`):** High-velocity LF AI & Data release train expanding format coverage across Apple iWork, audio, email, ICS, LaTeX, and DocLang with strict `tach.toml` architecture boundaries.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `docling/`, `packages/`, `docs/`, `tests/`, `scripts/`, `Dockerfile`, `Makefile`, `mkdocs.yml`, `pyproject.toml`, `uv.lock`, `tach.toml`, `CITATION.cff`, and `MAINTAINERS.md`.
* **Agent config:** Ships `.agents`, `.claude`, `.codex`, `.opencode`, `.plans`, and `AGENTS.md`.

---

## Developer Workflow Analysis

1. **Install CLI or SDK:** Engineer installs `docling` via `uv` / `pip` or runs the `Dockerfile` image.
2. **Convert source document:** Pipeline ingests PDFs, office documents, emails, or audio files.
3. **Normalize AST:** Parser builds a `DoclingDocument` preserving layout, tables, code blocks, and formulas.
4. **Export for RAG/agents:** Consumer exports structured Markdown, HTML, WebVTT, or DocLang into an indexing or agent workflow.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python parsing pipeline; footprint varies widely with optional ML layout/OCR models).
* **GitHub traction:** `72,248` stars, `5,677` forks, and `1,387` open issues on `docling-project/docling` (`MIT`), release `v2.159.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted document parser surface:** Parsing complex binary formats (PDF, DOCX, PPTX, XLSX, images, audio) in Python/C-extension stacks is a classic memory-safety and decompression-bomb risk class.
* **Model download trust:** ML-backed PDF layout/OCR stages download external weights unless pinned and offline-cached.
* **CVEs and advisories:** Always verify transitive PDF/image/XML parser library advisories in NVD before processing untrusted external uploads.
* **User pain points:** `1,387` open issues; heavy Python + ML dependency footprint for straightforward text/code indexing; frequent release churn (`v2.159.1`).

---

## SWOT Analysis

* **Strengths:** Massive adoption (`72,248` stars), clean `MIT` license, LF AI & Data governance, OpenSSF Best Practices badge, `tach.toml` modularity, and unmatched format breadth.
* **Weaknesses:** Python runtime and heavyweight ML layout dependencies, `1,387` open issues, and binary-parser attack surface when handling untrusted files.
* **Opportunities:** Validates adopting a clean unified document AST (similar to `DoclingDocument`) inside pure-Rust `srx-index` for deterministic chunking and Markdown export.
* **Threats:** Lightweight pure-Rust parsers and fast native PDF/text extractors reduce the need for Python ML pipelines on developer workstations.

---

## Competitive Positioning and TCO

| Dimension | Docling (`v2.159.1`) | Sharbh `srx-index` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + optional ML layout/OCR models | Pure-Rust static binary (`srx`) |
| Document model | `DoclingDocument` AST | Typed Rust AST + span hashes |
| Format breadth | PDF, Office, iWork, audio, email, LaTeX | Code, Markdown, text, specs, structured docs |
| Memory safety | Mixed Python + native C extensions | Memory-safe Rust + sandboxed workers |
| Offline startup | Heavy local weights for PDF layout | Instant zero-weight startup |

* **Operational TCO:** Keeping `srx-index` pure Rust avoids Python/ML wheel management and heavyweight disk caches for everyday repository work.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **RAG pipeline engineer:** Wants high-fidelity table, formula, and reading-order extraction from messy PDFs and office suites into clean Markdown.
* **Enterprise data team:** Wants an `MIT`-licensed LF AI & Data parser with OpenSSF hygiene for internal document pipelines.
* **ADE developer:** Wants fast, memory-safe document ingestion inside a pure-Rust local index without installing Python ML stacks.
* **Switching costs:** Low; Markdown and structured AST exports convert trivially into `srx-index` ingestion formats.

---

## STRIDE Threat Model

| Category | Risk in Docling (`v2.159.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Hidden white-text instructions embedded in PDF | Tag extracted content as untrusted data spans |
| **Tampering** | Malicious archive/XML entity expands during parse | Enforce size caps and zero-unsafe Rust parsers |
| **Repudiation** | Exported Markdown drops source page/byte offsets | Store document SHA and span offsets in `srx-audit.db` |
| **Information Disclosure** | External OCR/Apify plugins exfiltrate private docs | Keep document parsing offline-first by default |
| **Denial of Service** | Decompression bomb PDF/XLSX exhausts RAM | Cap decode memory, pages, and runtime in `srx-sandbox` |
| **Elevation of Privilege** | C-extension bug inside parser executes code | Isolate untrusted file parsers inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Crafted PDF triggers decompression bomb | OOM crash | High | Memory/page cap | Enforce bounded worker RAM inside `srx-sandbox` |
| Hidden PDF text injects prompt instructions | Unsafe tool call | High | Taint provenance tag | Frame parsed text untrusted before model prompt |
| ML layout model missing offline | Parse failure | Medium | Offline readiness probe | Default to deterministic lightweight text extraction |
| Rapid `v2.x` minor churn breaks callers | Pipeline breakage | Low | Version pin | Keep stable Rust AST trait inside `srx-index` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets Python RAG engineers, enterprise data teams, and document-AI pipelines that convert complex PDFs, Office suites, iWork files, emails, and audio into Markdown. |
| **Positioning & Messaging** | Positions Docling (`v2.159.1`) as an `MIT`-licensed LF AI & Data parser (`arXiv:2408.09869`) with OpenSSF Best Practices hygiene and a unified `DoclingDocument` AST. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`docling-project/docling`, `72,249` stars, `5,677` forks), PyPI (`pip install docling` / `uv`), Docker images, `docling-project.github.io/docling`, and Apify badges. |
| **Pricing, Packaging & Monetization** | Ships `MIT` OSS at `$0` (`Undisclosed` foundation sponsorship); ecosystem vendors monetize managed document-conversion APIs and hosted actors around it. |
| **Sales Motion & Adoption Loop** | Wins adoption through quick `uv` or `pip` installs, accurate PDF table and formula layout extraction, and clean exports to Markdown, HTML, `WebVTT`, and `DocLang`. |
| **Ecosystem, Partnerships & Moats** | Anchors credibility on IBM `DS4SD` research lineage, LF AI & Data governance, `tach.toml` module checks, and broad format parity across Pydantic v2 pipelines. |
| **Retention, Expansion & Risks** | Faces operational drag from `1,387` open issues, Python plus ML layout weight downloads, rapid `v2.x` churn, and C-extension parser risks on untrusted uploads. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target ADE and local-first teams slowed down by Python wheel conflicts, heavy ML weight downloads, and unsandboxed PDF/Office C-extension risk during repository ingestion.
* **Migration and proof-of-value motion:** Route code, Markdown, specs, and structured docs into pure-Rust `srx-index` with typed AST nodes and source-span hashes. Confine untrusted binary parsers inside `srx-sandbox` size and RAM limits (`ADR-0008`) logged in `srx-audit.db`.
* **Counter-messaging:** Keep `DoclingDocument`'s clean parser-exporter split and deliver zero-weight startup, memory-safe Rust parsing, and taint provenance tags against hidden prompt-injection text.

---

## How Sharbh Surpasses or Uses This

### What Makes Docling Effective Today

* Combines `MIT` licensing, LF AI & Data governance, and OpenSSF hygiene (`72,248` stars, `v2.159.1`) with broad multi-format parsing, the unified `DoclingDocument` AST, and research rigor documented in [the Docling technical report](https://arxiv.org/abs/2408.09869).

### How Sharbh Outperforms or Uses It

* **Memory-safe pure-Rust ingestion:** Implements deterministic code, spec, and document parsing directly in `srx-index` with zero Python or ML-wheel runtime overhead.
* **Unified AST lesson:** Mirrors Docling's separation of input parser from output exporter using typed Rust document AST nodes with verified source-span hashes.
* **Sandboxed untrusted parsing:** Isolates binary document parsers behind strict size, page, and OS-sandbox limits so malicious PDFs or archives cannot escape.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python and heavyweight ML weight dependencies inside the core ADE installation.
* Running complex binary-format C-extension parsers unsandboxed inside the host daemon.
* Rapid breaking dependency churn across dozens of optional format extras.

---

## Primary Sources

* [docling-project/docling Repository (MIT)](https://github.com/docling-project/docling)
* [Docling Official Documentation](https://docling-project.github.io/docling/)
* [Docling Technical Report](https://arxiv.org/abs/2408.09869)

---

## Cross-References

* [LlamaIndex Dossier](../llama-index/README.md)
* [RAGFlow Dossier](../ragflow/README.md)
* [Ragas Dossier](../ragas/README.md)
* [EvalPlus Dossier](../evalplus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
