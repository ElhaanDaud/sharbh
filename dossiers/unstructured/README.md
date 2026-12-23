# Unstructured

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Unstructured-IO/unstructured](https://github.com/Unstructured-IO/unstructured) *(`www.unstructured.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`pyproject.toml`, `LICENSE.md`)
* **Language / Stack:** **Python** (`>=3.11,<3.15`) document ETL pipeline for LLMs (`pyproject.toml`, `unstructured/partition`, `unstructured/chunking`, `unstructured/cleaners`, `unstructured/embed`, `safe_http.py`, `uv.lock`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Unstructured** (`Unstructured-IO/unstructured`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Unstructured-IO/unstructured` | SPDX `Apache-2.0` | release `0.27.40` | stars `16,021` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python package CLI (`unstructured/cli.py`, `unstructured/__main__.py`, `unstructured/doctor.py`). |
| **TUI** | None | CLI output and logging (`unstructured/logger.py`); no full-screen TUI. |
| **Desktop GUI** | None | Headless Python library and Docker container. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Companion commercial enterprise Platform SaaS at `www.unstructured.io`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in SSRF and CA hardening:** Ships `unstructured/safe_http.py` and pins `certifi>=2026.10.19` in `pyproject.toml` specifically to remove `emSign ECC Root CA - G3` (`eMudhra` intermediate CA key compromise).
* **Telemetry and usage notices:** Includes `unstructured/telemetry.py` and `unstructured/_usage_notice.py` inside the core package tree.
* **Vulnerability scanning config:** Repository tracks `.grype.yaml`, `uv.lock`, `renovate.json5`, and `conftest.py`.
* **Rich ETL module split:** Organizes `unstructured/` into `chunking/`, `cleaners/`, `documents/`, `embed/`, `file_utils/`, `metrics/`, `models/`, `nlp/`, `partition/`, `patches/`, and `staging/`.

---

## Core Concepts and Technical Mechanisms

* **LLM document-to-structured-JSON ETL:** Partitions complex HTML, PDF, XML, email (`python-oxmsg`), and Office files into typed document elements (`unstructured/documents/`, `unstructured/partition/`).
* **HTML sanitization (`nh3` + `html5lib`):** Uses Rust-backed `nh3>=0.3.0` alongside `beautifulsoup4`, `html5lib`, and `lxml` (`pyproject.toml`) to clean untrusted HTML safely.
* **Fuzzy cleaning and chunking:** Bundles `unstructured/chunking`, `unstructured/cleaners`, `rapidfuzz>=3.14.3`, `langdetect`, and `spacy>=3.7.0`.
* **Heavy ML/scientific runtime deps:** Requires `numpy>=1.26.0`, `numba>=0.60.0`, `spacy`, `lxml`, and `python-magic` (libmagic system binding).
* **Cloud platform bridge:** Core depends on `unstructured-client>=0.25.*` linking open-source local partitioning toward the commercial Unstructured Platform.
* **Why Sharbh supersedes it:** Sharbh builds clean-room, pure-Rust document ingestion, chunking, and provenance tracking inside `srx-index` (`MIT`) with zero Python/`spacy`/`numba`/`libmagic` install overhead and zero telemetry.

```mermaid
flowchart LR
    Docs["Target Docs (HTML / PDF / XML / MD)"] --> Idx["srx-index Pure-Rust Pipeline (MIT)"]
    Idx --> Chunks["Typed Spans + Safe Sanitization"]
    Unstr["unstructured 0.27.40 (Python + spacy/numba)"] -.->|"Supersede (UX Reference Only)"| Idx
```

---

## Release Notes and Feature Evolution

* **`0.27.40` (`2026-12-20`, pushed `2026-12-23`, `16,021` stars, `Apache-2.0`):** Fixes HTML v2 ontology parser to skip HTML comments (`#4954`).
* **`0.27.39` (`2026-12-02`):** Prior maintenance release in the `0.27.x` line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`pyproject.toml`):** `name = "unstructured"`, `license = "Apache-2.0"`, `requires-python = ">=3.11,<3.15"`, dynamic version (`unstructured/__version__.py`).
* **Core dependencies:** `beautifulsoup4`, `certifi>=2026.10.19`, `charset-normalizer`, `emoji`, `filetype`, `html5lib`, `langdetect`, `lxml`, `nh3`, `numba`, `numpy`, `psutil`, `python-iso639`, `python-magic`, `python-oxmsg`, `rapidfuzz`, `regex`, `requests`, `spacy`, `tqdm`, `typing-extensions`, and `unstructured-client`.
* **Package modules (`unstructured/`):** `cli.py`, `doctor.py`, `safe_http.py`, `telemetry.py`, `_usage_notice.py`, `chunking/`, `cleaners/`, `documents/`, `embed/`, `file_utils/`, `metrics/`, `models/`, `nlp/`, `partition/`, `patches/`, and `staging/`.

---

## Developer Workflow Analysis

1. **Observe partitioning model:** Study element types, chunking strategies, and `safe_http.py` SSRF defenses as design references.
2. **Adopt CA-pin hygiene:** Track security-driven root CA updates (like removing compromised intermediate CAs) across `rustls` / `webpki-roots`.
3. **Build clean-room pure Rust:** Implement lightweight HTML/Markdown/PDF text extraction and chunking in `srx-index` with zero Python runtime.
4. **Emit zero telemetry:** Exclude `telemetry.py` and `_usage_notice.py` patterns from Sharbh core.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,021` stars on `Unstructured-IO/unstructured` (`Apache-2.0`), release `0.27.40`.
* **Extraction accuracy / speed:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **CA compromise hygiene:** `pyproject.toml` explicitly calls out `certifi>=2026.10.19` removing `emSign ECC Root CA - G3` due to an eMudhra intermediate CA key compromise.
* **Complex XML/HTML/C-lib surface:** Depending on `lxml`, `python-magic`, `html5lib`, and `python-oxmsg` expands parser CVE exposure across untrusted documents.
* **Telemetry and platform upsell:** Core includes `telemetry.py`, `_usage_notice.py`, and `unstructured-client` linking local jobs to commercial SaaS.
* **User pain points:** Heavy Python + `spacy` + `numba` + `libmagic` install size and slow cold starts; `27.x` churn on complex PDF/HTML layouts.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`16,021` stars), mature document element taxonomy (`partition`, `chunking`, `cleaners`), `nh3` sanitization, `safe_http.py`, and proactive `certifi` CA hygiene.
* **Weaknesses:** Heavy Python/`spacy`/`numba`/`libmagic` runtime; telemetry/usage-notice modules in core; commercial SaaS pull via `unstructured-client`.
* **Opportunities:** Gives Sharbh clear functional targets (element typing, chunking, comment stripping `#4954`) for fast, zero-Python `srx-index` ingestion.
* **Threats:** Competes with `docling` (`MIT`), `marker`, and native Rust parsers that run faster with tiny footprints.

---

## Competitive Positioning and TCO

| Dimension | Unstructured (`0.27.40`) | Sharbh `srx-index` (`MIT`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime footprint | Python `3.11`–`3.14` + `spacy` + `numba` + `libmagic` | Pure Rust (zero Python/C-lib stack) |
| Telemetry | `telemetry.py` + `_usage_notice.py` | Zero telemetry, offline-first |
| HTML safety | `nh3` (Rust) + `lxml` + `html5lib` | Pure-Rust safe parser + worktree caps |
| Enterprise upsell | `unstructured-client` SaaS bridge | Zero SaaS dependency |
| Verdict in Sharbh | **`Supersede`** | First-party pure-Rust ingestion |

* **Operational TCO:** Replacing Python/`spacy`/`numba`/`libmagic` ETL stacks with pure-Rust ingestion shrinks container sizes, speeds CI cold starts, and lowers CVE surface (`lxml`, `libmagic`).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **RAG engineer:** Wants clean document partitioning, comment stripping, and chunking into structured spans without writing fragile regex scrapers.
* **Security operator:** Wants SSRF-safe fetching (`safe_http.py`), Rust-backed HTML sanitization (`nh3`), and timely CA-bundle revocation updates.
* **Platform team:** Wants deterministic local document ingestion with zero `spacy`/`numba` installs or outbound telemetry.
* **Switching costs:** Low; outputs are standard structured JSON/Markdown chunks easily swapped to `srx-index`.

---

## STRIDE Threat Model

| Category | Risk in Unstructured (`0.27.40`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised intermediate CA (`eMudhra` class) | Track updated `webpki-roots` / `rustls` pins |
| **Tampering** | Crafted HTML comments confuse parsers (`#4954`) | Fuzz-test pure-Rust parsers and strip comments |
| **Repudiation** | Extracted chunk loses source byte/page offset | Preserve exact provenance spans in `srx-index` |
| **Information Disclosure** | `telemetry.py` or SSRF leaks internal docs | Zero telemetry; enforce `safe_http`-style blocks |
| **Denial of Service** | Pathological PDF/XML stalls `lxml`/`numba` | Run document parsing under strict timeout/RAM caps |
| **Elevation of Privilege** | Vulnerable C parser (`lxml` / `libmagic`) | Prefer pure-Rust memory-safe parsing |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Stale CA bundle trusts revoked root | MITM TLS exposure | Critical | `cargo audit` / pin check | Enforce current `webpki-roots >= 0.26.11` |
| `libmagic` missing on Windows/macOS | Runtime import failure | Medium | Install test | Avoid native C system libs in `srx-index` |
| HTML comment breaks ontology parse | Corrupted chunks (`#4954`) | Low | Golden parser tests | Strip HTML comments before extraction |
| `spacy`/`numba` cold start stalls agent | Poor latency | Medium | Latency budget | Use pure-Rust compiled tokenizer/chunker |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/RAG engineers, data teams, and enterprises converting messy PDFs, HTML, emails, and Office docs into clean LLM-ready JSON chunks. |
| **Positioning & Messaging** | Markets effortless open-source document ETL (`www.unstructured.io`, `0.27.40`) leading into an enterprise Platform for production partitioning, chunking, and embedding. |
| **Distribution & Acquisition Channels** | Distributed via `Unstructured-IO/unstructured` (`16,021` stars, `0.27.40`), PyPI, Docker images, and `unstructured-client` SDKs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` local Python library (`$0`) paired with commercial Unstructured Platform SaaS/enterprise plans. Pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Classic open-core PLG motion: engineers start with local `unstructured` partitioning and migrate high-volume production pipelines to the managed Platform. |
| **Ecosystem, Partnerships & Moats** | Broad file-type coverage (`python-oxmsg`, `lxml`, `spacy`), `.grype.yaml` hygiene, and `unstructured-client` bridge to enterprise workflows. |
| **Retention, Expansion & Risks** | Heavy Python/`spacy`/`numba`/`libmagic` installs, `telemetry.py`, and stronger lightweight competitors (`docling`, `marker`, Rust parsers) erode local adoption. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target engineering teams frustrated by massive Python/`spacy`/`numba`/`libmagic` dependencies and `telemetry.py` just to chunk repo docs.
* **Migration path to pure-Rust `MIT` Sharbh:** Deliver fast, zero-Python, zero-telemetry document partitioning and span-provenance chunking inside `srx-index` (`MIT`).
* **Auditability & governance counter-messaging:** Keep `webpki-roots` current, avoid C parser CVEs (`lxml`, `libmagic`), and ship zero SaaS upsell notices (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Unstructured Effective Today

* Offers a widely adopted `Apache-2.0` Python ETL library (`16,021` stars, `0.27.40`) with rich document partitioning, `nh3` sanitization, `safe_http.py` guards, and proactive `certifi` CA revocation tracking.

### How Sharbh Outperforms or Uses It

* **Zero-Python `srx-index`:** Builds fast, pure-Rust document ingestion, comment stripping, and chunking with exact span provenance and zero `spacy`/`numba`/`libmagic` installs.
* **Zero-telemetry offline default:** Removes `telemetry.py`, `_usage_notice.py`, and commercial SaaS client hooks.
* **Memory-safe parser posture:** Minimizes C parser exposure (`lxml`, `libmagic`) while matching Unstructured's `certifi`-style CA hygiene via `webpki-roots`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Python `3.11`–`3.14`, `spacy`, `numba`, and `libmagic` for local workspace document indexing.
* Embedding telemetry and commercial platform upsell clients inside core ingestion libraries.
* Trusting outdated CA bundles or unguarded HTTP fetchers during document preprocessing.

---

## Primary Sources

* [Unstructured-IO/unstructured Repository (Apache-2.0)](https://github.com/Unstructured-IO/unstructured)
* [Unstructured Official Website](https://www.unstructured.io/)
* [Unstructured `pyproject.toml`](https://github.com/Unstructured-IO/unstructured/blob/main/pyproject.toml)
* [Unstructured `0.27.40` Release](https://github.com/Unstructured-IO/unstructured/releases/tag/0.27.40)

---

## Cross-References

* [Docling Dossier](../docling/README.md)
* [Marker Dossier](../marker/README.md)
* [RAGFlow Dossier](../ragflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
