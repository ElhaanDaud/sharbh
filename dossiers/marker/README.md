# Marker

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [datalab-to/marker](https://github.com/datalab-to/marker) *(transferred from `VikParuchuri/marker`; `datalab.to`)*
* **Access & License:** Split: **Code `Apache-2.0`**; **Model weights modified AI Pubs `OpenRAIL-M`** (`MODEL_LICENSE`, `CLA.md`)
* **Language / Stack:** **Python** document-conversion suite (`convert.py`, `marker_app.py`, `marker_server.py`, ONNX `Indra` fast mode, GPU/CPU/MPS)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Marker** (`datalab-to/marker`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `datalab-to/marker` | SPDX `Apache-2.0` | release `v2.2.1` | stars `41,308` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `convert.py` and `convert_single.py` batch/single conversion scripts over `uv.lock` Python stack. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | Repo ships `.agents`, `.claude`, `AGENTS.md`, and `CLAUDE.md` only. |
| **Web** | Partial | Local web/API wrappers (`marker_app.py`, `marker_server.py`), playground (`datalab.to/playground`), and managed SaaS (`Chandra`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Code vs. weight license split:** GitHub SPDX shows `Apache-2.0` (matching root `LICENSE`), while root `MODEL_LICENSE` and README explicitly note model weights use a modified AI Pubs **`OpenRAIL-M`** license alongside a contributor `CLA.md`.
* **`Marker fast` ONNX CPU/MPS mode:** Runs ~29 MB `Indra` ONNX weights in-process on CPU/MPS; upstream claims score `78.6` at `23.6 pg/s` on `OmniParseBench` (`16,288` tests across `2,937` pages in `92` languages).
* **Optional LLM accuracy boost:** Allows supplying an external LLM and custom prompt to refine tables, equations, and complex layouts.
* **Managed SaaS upsell (`Chandra`):** Datalab promotes its hosted API (~5,000 free pages/month) powered by `Chandra` with opt-in zero data retention, SOC 2 Type 2, and custom BAAs, plus paid on-prem licensing.

---

## Core Concepts and Technical Mechanisms

* **Multi-format document ingestion:** Converts `PDF`, images, `PPTX`, `DOCX`, `XLSX`, `HTML`, and `EPUB` inputs into `Markdown`, `JSON`, chunks, and `HTML`.
* **Structural layout extraction:** Parses tables, forms, equations, inline math, links, references, and code blocks, and strips repeated headers and footers.
* **Page-and-coordinate provenance:** Emits page numbers and bounding-box coordinates inside `JSON` outputs so downstream agents cite verifiable source spans.
* **In-process ONNX fast tier:** Runs `Marker fast` with compact `Indra` `ONNX` weights (`~29 MB`) on `CPU` and Apple `MPS` without `GPU` hardware.
* **Batch and single CLI runners:** Provides `convert.py` and `convert_single.py` over the `Python` package inside `marker/` managed via `uv.lock` and `pyproject.toml`.
* **Local web and HTTP server wrappers:** Ships `marker_app.py` and `marker_server.py` to expose interactive previews and local API endpoints.
* **Optional LLM refinement pass:** Accepts an external `LLM` endpoint and custom prompt to refine complex tables, equations, and multi-column layouts.
* **Split code and weight licensing:** Pairs `Apache-2.0` code (`LICENSE`) and `CLA.md` with modified AI Pubs `OpenRAIL-M` weight terms (`MODEL_LICENSE`).
* **Public parser benchmarks:** Publishes reproducible evaluation suites under `benchmarks/` for `OmniParseBench` (`datalab-to/omni_parse_bench`) and `olmOCR-bench`.
* **Hosted Chandra SaaS bridge:** Connects local workflows to `datalab.to/playground` and the managed `Chandra` API for cloud document conversion.
* **Sharbh replacement boundary:** Superseded by pure-Rust `srx-index` (`MIT`) to eliminate `Python` runtimes, `OpenRAIL-M` weights, and unsandboxed binary parsers.

```mermaid
flowchart LR
    Docs["PDF / Office / Image / EPUB"] --> Fast["Marker v2.2.1 (convert.py / server)"]
    Fast --> Onnx["Indra ONNX (~29 MB) or GPU/MPS"]
    Fast -.->|"Optional Boost"| Llm["External LLM Prompt Refinement"]
    Onnx --> Out["Markdown / JSON / Chunks + Coordinates"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.1` (`2026-12-07`, pushed `2026-12-17`, `41,308` stars, `3,008` forks, `Apache-2.0` code / `OpenRAIL-M` weights):** Adds `Marker fast` (~29 MB ONNX CPU/MPS), `OmniParseBench` claims, `marker_app.py`/`marker_server.py`, `CLA.md`, and `MODEL_LICENSE` split transparency.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `marker/`, `convert.py`, `convert_single.py`, `marker_app.py`, `marker_server.py`, `benchmarks/`, `data/`, `examples/`, `signatures/`, `static/`, `tests/`, `MODEL_LICENSE`, `CLA.md`, `pyproject.toml`, `pytest.ini`, and `uv.lock`.

---

## Developer Workflow Analysis

1. **Install Python package:** Engineer installs `marker` via `uv` / `pip` and accepts `MODEL_LICENSE` weight terms for commercial use.
2. **Choose execution tier:** Operator runs `convert.py` / `convert_single.py` with CPU/MPS `Marker fast` ONNX or GPU backend.
3. **Optional LLM refinement:** User attaches an LLM prompt pass to boost tricky table/equation extraction.
4. **Consume provenance JSON:** Pipeline ingests Markdown, HTML, chunks, or coordinate-tagged JSON into RAG/agent indexes.

---

## Empirical Metrics and Benchmarks

* **Upstream claim (`OmniParseBench`):** `Marker fast` reports `78.6` at `23.6 pg/s` on CPU/MPS (~29 MB `Indra` ONNX weights); Sharbh has **not** independently reproduced this benchmark (`Unmeasured`).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python + ONNX/PyTorch stack).
* **GitHub traction:** `41,308` stars, `3,008` forks, and `108` open issues on `datalab-to/marker`, release `v2.2.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Hidden weight-license constraint:** Automated SPDX scanners see `Apache-2.0` on code and miss modified AI Pubs **`OpenRAIL-M`** restrictions inside `MODEL_LICENSE`.
* **Untrusted PDF/Office parser risk:** Parsing complex binary PDF, image, and Office formats in Python/C-extension stacks exposes decompression-bomb and memory-corruption risk classes.
* **CVEs and advisories:** Verify transitive PDF/image/ONNX library advisories in NVD before processing untrusted external uploads via `marker_server.py`.
* **User pain points:** `108` open issues (low backlog); dual code/weight licensing confusion; managed cloud (`Chandra`) accuracy gap versus OSS weights.

---

## SWOT Analysis

* **Strengths:** High throughput and accuracy (`41,308` stars, `v2.2.1`), `Apache-2.0` code, compact ~29 MB `Indra` ONNX CPU/MPS option, low issue count (`108`), and coordinate-level provenance tracing.
* **Weaknesses:** Modified AI Pubs `OpenRAIL-M` weight license (`MODEL_LICENSE`), `CLA.md`, Python runtime stack, and commercial cloud upsell (`Chandra`).
* **Opportunities:** Validates keeping a tiny (~29 MB class) optional local fast tier AND page/coordinate provenance hashes inside Sharbh's `srx-index`.
* **Threats:** Permissive `MIT`/`CC-BY-4.0` OCR models and pure-Rust PDF/document parsers eliminate `OpenRAIL-M` legal friction for commercial ADE distributions.

---

## Competitive Positioning and TCO

| Dimension | Marker (`v2.2.1`) | Sharbh `srx-index` Target |
| --- | --- | --- |
| Code license | `Apache-2.0` *(+ `CLA.md`)* | Clean-room `MIT` core |
| Weight license | Modified AI Pubs `OpenRAIL-M` (`MODEL_LICENSE`) | Strictly allowlisted `MIT`/`CC-BY-4.0` weights |
| Runtime stack | Python + ONNX (`Indra`) / GPU/MPS | Pure-Rust static binary (`srx`) |
| Provenance | Page + bounding-box coordinate JSON | File SHA + byte/span offsets in `srx-audit.db` |
| Cloud dependency | Optional Datalab `Chandra` SaaS | Offline-first local indexing |
| Parser safety | Python + native C extensions | Memory-safe Rust + `srx-sandbox` |

* **Operational TCO:** Avoiding `OpenRAIL-M` weight terms and Python/ML packaging removes legal clearance friction and lowers local install weight inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Document-AI engineer:** Wants fast PDF-to-Markdown/JSON extraction with equations, tables, and bounding-box citations on CPU, MPS, or GPU.
* **Legal / compliance reviewer:** Wants clear separation between `Apache-2.0` source code and modified `OpenRAIL-M` model weights (`MODEL_LICENSE`).
* **Sharbh architect:** Wants verifiable page/span provenance inside a pure-Rust, `MIT`-clean indexing engine.
* **Switching costs:** Low; Markdown, chunks, and coordinate JSON exports convert cleanly into `srx-index` records.

---

## STRIDE Threat Model

| Category | Risk in Marker (`v2.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Hidden white text in PDF spoofs instructions | Tag parsed spans as untrusted data |
| **Tampering** | Unpinned ONNX weight download swapped | Verify SHA-256 digests and license allowlist |
| **Repudiation** | Stripped headers hide source page provenance | Persist page/byte offsets and SHA in `srx-audit.db` |
| **Information Disclosure** | Sending private docs to `datalab.to` / LLM boost | Keep document ingestion offline-first locally |
| **Denial of Service** | Crafted PDF triggers CPU/RAM exhaustion | Cap page count, memory, and runtime in `srx-sandbox` |
| **Elevation of Privilege** | Unsafe binary parser flaw in `marker_server.py` | Run binary parsers inside low-priv `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Team bundles `OpenRAIL-M` weights as `Apache-2.0` | License policy violation | High | `MODEL_LICENSE` audit | Restrict weights to Cargo/asset allowlist |
| Crafted PDF exhausts memory | Worker OOM crash | High | Memory/page limit | Bound worker RAM inside `srx-sandbox` |
| LLM boost leaks confidential PDF text | External data exposure | High | Egress policy gate | Disable external LLM calls by default |
| Unverified ONNX model tampered | Integrity failure | Medium | SHA-256 check | Pin and hash-verify any optional local weight |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Document-AI engineers and RAG pipeline builders extracting structured Markdown, equations, tables, and bounding-box JSON from PDFs, images, `DOCX`, `PPTX`, `XLSX`, and `EPUB`. |
| **Positioning & Messaging** | Datalab (`datalab.to`) markets Marker (`v2.2.1`) for fast CPU/MPS conversion (`Marker fast` `~29 MB` `Indra` ONNX, claiming `78.6` at `23.6 pg/s` on `OmniParseBench`) plus coordinate provenance. |
| **Distribution & Acquisition Channels** | Captures top-of-funnel demand via `datalab-to/marker` (`41,308` stars, `3,008` forks, `108` open issues), `uv`/`pip` installs, `datalab.to/playground`, and open benchmarks against `Docling` and `MinerU`. |
| **Pricing, Packaging & Monetization** | Splits `Apache-2.0` Python code (`+ CLA.md`) from modified AI Pubs `OpenRAIL-M` weights (`MODEL_LICENSE`); hosted `Chandra` SaaS offers `~5,000` free pages/month (paid pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developer runs `convert.py` or `marker_server.py` locally, tries optional LLM accuracy boost for complex tables, and upgrades to `Chandra` SaaS for SOC 2 Type 2, zero data retention, or BAAs. |
| **Ecosystem, Partnerships & Moats** | Massive `41,308`-star mindshare, low open-issue count (`108`), `OmniParseBench`/`olmOCR-bench` visibility, and compact `~29 MB` CPU/MPS `Indra` weights create strong funnel velocity. |
| **Retention, Expansion & Risks** | Legal teams flag `OpenRAIL-M` `MODEL_LICENSE` terms hidden beneath `Apache-2.0` SPDX, Python/C PDF parsers expose memory risks, and `Chandra` gaps cause friction (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Trigger displacement when license compliance checks uncover modified AI Pubs `OpenRAIL-M` `MODEL_LICENSE` terms beneath `Apache-2.0` SPDX scans, or Python/`marker_server.py` workers fail sandbox and air-gap reviews.
* Migrate Markdown, chunk, and coordinate JSON pipelines into `MIT` pure-Rust `srx-index` (`ADR-0008`), storing SHA, page, and byte-span provenance in `srx-audit.db`. Confine binary parsers in `srx-sandbox`, and allow only `MIT`/`Apache-2.0`/`CC-BY-4.0` weights.
* Counter open-core upsells with zero `OpenRAIL-M` encumberment, zero `CLA.md`, offline-first local indexing inside a static Rust binary, and zero external `Chandra` SaaS leakage.

---

## How Sharbh Surpasses or Uses This

### What Makes Marker Effective Today

* Combines fast CPU/MPS conversion (`Marker fast`, ~29 MB `Indra` ONNX, `41,308` stars, `v2.2.1`) with rich table/equation extraction, public `OmniParseBench` evaluation, and coordinate-level page provenance.

### How Sharbh Outperforms or Uses It

* **Clean license boundary:** Refuses to bundle modified `OpenRAIL-M` weights inside Sharbh; allows only `MIT`/`Apache-2.0`/`CC-BY-4.0` attributed assets alongside pure-Rust `srx-index`.
* **Coordinate provenance lesson:** Preserves exact document SHA, page, and byte-span offsets on indexed chunks so agents ground every citation deterministically.
* **Sandboxed pure-Rust runtime:** Eliminates Python/`marker_server.py` overhead and isolates untrusted binary parsers inside `srx-sandbox`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Dual-license mismatch (`Apache-2.0` code vs. modified `OpenRAIL-M` `MODEL_LICENSE` weights).
* Python ML dependencies inside the core ADE installation.
* Sending private PDFs to external hosted APIs or LLM-boost prompts by default.

---

## Primary Sources

* [datalab-to/marker Repository (Apache-2.0 Code / OpenRAIL-M Weights)](https://github.com/datalab-to/marker)
* [Marker Releases (`v2.2.1`)](https://github.com/datalab-to/marker/releases)
* [Marker Issues Tracker](https://github.com/datalab-to/marker/issues)
* [Datalab Official Documentation](https://docs.datalab.to/)

---

## Cross-References

* [Docling Dossier](../docling/README.md)
* [RAGFlow Dossier](../ragflow/README.md)
* [LlamaIndex Dossier](../llama-index/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
