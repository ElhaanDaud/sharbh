# Typst

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [typst/typst](https://github.com/typst/typst) *(`typst.app`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.92`) markup-based typesetting compiler (`Cargo.toml`, `crates/typst-cli`, `crates/typst-pdf`, `crates/typst-html`, `crates/typst-ide`, `crates/typst-syntax`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Typst** (`typst/typst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `typst/typst` | SPDX `Apache-2.0` | release `v0.15.1` | stars `58,029` | pushed `2026-12-21` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `typst` compiler binary (`crates/typst-cli`, Dockerfile, incremental watch builds). |
| **TUI** | None | CLI diagnostics and timing output (`crates/typst-timing`); no full-screen TUI. |
| **Desktop GUI** | None | Compiler/CLI core; companion web editor lives at `typst.app`. |
| **IDE** | Partial | Ships `crates/typst-ide` powering completions, hover, and jump-to-source integrations. |
| **Web** | Full | Hosted collaborative editor at `typst.app` plus `crates/typst-html` and `crates/typst-svg` exports. |
| **Mobile** | None | No native mobile app in core repo. |
| **Tablet** | None | No native tablet app in core repo. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Modular 17-crate Rust compiler:** `crates/` splits `typst`, `typst-bundle`, `typst-cli`, `typst-eval`, `typst-html`, `typst-ide`, `typst-kit`, `typst-layout`, `typst-library`, `typst-macros`, `typst-pdf`, `typst-realize`, `typst-render`, `typst-svg`, `typst-syntax`, `typst-timing`, and `typst-utils`.
* **Variable fonts and HTML math (`v0.15.0`):** Adds native variable-font support and out-of-the-box HTML equation export via `crates/typst-html`.
* **Fuzz-tested compiler workspace:** `Cargo.toml` includes `tests/fuzz` and `tests/wrapper` members alongside `docs` and `crates/*`.
* **Modern Rust baseline:** Uses `edition = "2024"` and `rust-version = "1.92"`, matching Sharbh's rolling MSRV baseline (`1.92.0+`).

---

## Core Concepts and Technical Mechanisms

* **Incremental pure-Rust typesetting:** Compiles `.typ` markup directly to PDF (`typst-pdf`), PNG/raster (`typst-render`), SVG (`typst-svg`), and HTML (`typst-html`) without TeX Live gigabytes.
* **Explicit compilation pipeline:** Separates syntax (`typst-syntax`), evaluation (`typst-eval`), realization (`typst-realize`), layout (`typst-layout`), and backend emission (`typst-pdf`/`typst-svg`/`typst-html`).
* **First-class IDE crate (`typst-ide`):** Exposes reusable analysis APIs for diagnostics, completions, and source spans rather than duplicating parser logic per editor.
* **Built-in profiling (`typst-timing`):** Measures phase-by-phase compilation timings to diagnose slow templates or layouts.
* **Clean `Apache-2.0` licensing:** Root `LICENSE` and `Cargo.toml` declare `Apache-2.0` with zero GPL/LPPL copyleft terms (plus `NOTICE` attribution).
* **Why Sharbh uses it as Interop:** Sharbh keeps core docs in Markdown/ASD-STE100 and invokes `typst` optionally inside `srx-sandbox` when target repos generate PDF reports, technical specifications, or HTML/SVG artifacts.

```mermaid
flowchart LR
    Doc["Target .typ Source Repo"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Cli["typst v0.15.1 (Apache-2.0 Rust)"]
    Cli --> Pipe["syntax -> eval -> realize -> layout"]
    Pipe --> Out["PDF / SVG / HTML / PNG Artifacts"]
```

---

## Release Notes and Feature Evolution

* **`v0.15.1` (`2026-07-17`, pushed `2026-12-21`, `58,025` stars, `Apache-2.0`):** Updates New Computer Modern fonts to `8.1.1`, fixing regular-weight math calligraphic letterforms.
* **`v0.15.0` (`2026-06-15`):** Adds variable font support and out-of-the-box HTML equation export.
* **`v0.15.0-rc.1` (`2026-06-09`):** Release candidate stabilizing the `0.15` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `resolver = "2"`, `version = "0.15.1"`, `rust-version = "1.92"`, `edition = "2024"`, `license = "Apache-2.0"`, `default-members = ["crates/typst-cli"]`.
* **Core crates:** `typst-bundle`, `typst-cli`, `typst-eval`, `typst-html`, `typst-ide`, `typst-kit`, `typst-layout`, `typst-library`, `typst-macros`, `typst-pdf`, `typst-realize`, `typst-render`, `typst-svg`, `typst-syntax`, `typst-timing`, `typst-utils`.
* **Hygiene files:** Ships `NOTICE`, `CITATION.cff`, `CONTRIBUTING.md`, `clippy.toml`, `rustfmt.toml`, `Dockerfile`, and `tests/fuzz`.

---

## Developer Workflow Analysis

1. **Install `typst` CLI:** Operator installs the standalone `typst` binary (`Apache-2.0`) outside Sharbh core.
2. **Author markup:** Engineer writes `.typ` documentation or report templates using native syntax and variable fonts (`v0.15.0+`).
3. **Compile inside sandbox:** Sharbh agent builds PDF, SVG, or HTML outputs via `srx-sandbox` with network disabled for untrusted repos.
4. **Profile slow builds:** Maintainer inspects phase timings via `typst-timing` diagnostics when complex layouts slow CI.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `58,025` stars on `typst/typst` (`Apache-2.0`), release `v0.15.1`.
* **Compile benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted template package fetching:** Compiling `.typ` files that reference external packages can trigger network downloads unless run offline inside `srx-sandbox` with vendored caches.
* **Host font and file reads:** Typst reads workspace assets and system fonts (`typst-kit`), so untrusted repos must keep filesystem access scoped strictly to the CoW worktree.
* **Pre-`1.0` syntax evolution:** Minor versions (`0.14` -> `0.15`) continue evolving language, font, and HTML export APIs.
* **User pain points:** Pre-`1.0` breaking changes across major doc templates; HTML export still maturing compared to PDF output; large scientific ecosystems still hold legacy LaTeX templates.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`58,025` stars), clean `Apache-2.0` license, Rust `2024` Edition / MSRV `1.92`, modular 17-crate design, `tests/fuzz`, and multi-backend output (`PDF`/`SVG`/`HTML`/`PNG`).
* **Weaknesses:** Pre-`1.0` (`v0.15.1`) breaking changes between minors; package/font discovery needs offline pinning for reproducible CI.
* **Opportunities:** Fast, license-clean `Interop` PDF/report generator inside `srx-sandbox` replacing multi-gigabyte TeX Live containers.
* **Threats:** Legacy academic and enterprise pipelines remain deeply invested in LaTeX/Pandoc toolchains.

---

## Competitive Positioning and TCO

| Dimension | Typst (`v0.15.1`) | Sharbh Docs Engine (`srx-docgen`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Rust baseline | `Edition 2024`, MSRV `1.92` | `Edition 2024`, MSRV `1.92.0+` |
| Input format | `.typ` markup + scripts | Markdown (`ASD-STE100 Issue 9`) |
| Output backends | PDF, SVG, HTML, PNG | Synced Markdown + static site |
| Footprint | Single Rust CLI binary | Zero external crates in `srx-docgen` |
| Role in Sharbh | Optional `Interop` PDF/HTML compiler | First-party doc sync and lint |

* **Operational TCO:** Avoids bundling heavy typesetting/font crates into Sharbh's core while offering teams a tiny, fast `Apache-2.0` alternative to TeX Live containers in CI.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Documentation engineer:** Wants fast, incremental PDF/SVG/HTML report builds without installing gigabytes of LaTeX packages.
* **CI operator:** Wants one reproducible Rust binary (`Apache-2.0`) compiling release artifacts and whitepapers offline.
* **Publishing team:** Wants variable fonts and native HTML math output (`v0.15.0+`) from a single source file.
* **Switching costs:** Low for greenfield specs; moderate when migrating complex legacy LaTeX macro libraries.

---

## STRIDE Threat Model

| Category | Risk in Typst (`v0.15.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unverified remote Typst package imported | Pin package cache hashes; disable net in sandbox |
| **Tampering** | Path traversal reads sibling repo files | Scope `typst` root strictly to CoW worktree |
| **Repudiation** | Compiled PDF omits source revision hash | Record CLI version + input hash in `srx-audit.db` |
| **Information Disclosure** | Host fonts/env leaked into PDF metadata | Scrub env and pass explicit font paths |
| **Denial of Service** | Recursive `.typ` script exhausts memory/CPU | Enforce timeout/memory caps inside `srx-sandbox` |
| **Elevation of Privilege** | Unpinned binary on `PATH` | Resolve verified tool path outside untrusted repo |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Template fetches uncached package offline | CI build fails | Medium | Network/cache error | Vendor packages inside repo/cache |
| Font mismatch across OS runners | Layout drift in PDF | Low | Visual diff check | Pin font files (`New Computer Modern 8.1.1`) |
| Pre-`1.0` minor change breaks template | Compile error | Low | Version pin | Pin `typst` `v0.15.1` per repo |
| Pathological recursion stalls compile | CI timeout | Low | Sandbox timer | Abort cleanly and surface `typst-timing` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Technical writers, researchers, and engineering teams replacing heavy LaTeX/TeX Live pipelines with fast incremental PDF, SVG, and HTML typesetting. |
| **Positioning & Messaging** | Markets a modern, learnable markup compiler written in Rust (`typst.app`, `v0.15.1`, `Edition 2024`) supporting variable fonts and HTML equations under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `typst/typst` (`58,025` stars, `v0.15.1`), standalone CLI binaries, Dockerfile, `crates/typst-ide`, and hosted `typst.app` web editor. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source compiler and CLI (`$0`) paired with hosted `typst.app` collaboration plans. Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Strong bottom-up PLG adoption fueled by `typst.app` browser editing, rapid local incremental compilation, and drop-in CI report generation. |
| **Ecosystem, Partnerships & Moats** | Clean 17-crate Rust architecture (`typst-ide`, `typst-pdf`, `typst-html`), `tests/fuzz` quality, and growing `.typ` package/template adoption. |
| **Retention, Expansion & Risks** | Pre-`1.0` (`v0.15.1`) syntax evolution, offline package-cache friction, and entrenched legacy LaTeX templates require version pinning in CI. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke an operator's pinned `typst` binary optionally inside `srx-sandbox` when target repos compile `.typ` reports to PDF, SVG, or HTML.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's native docs in zero-crate Markdown/ASD-STE100 (`srx-docgen`) while logging compiled `.typ` artifact hashes inside `srx-audit.db`.
* **Boundary messaging:** Disable network package fetches during untrusted `.typ` compilation and keep the 17 typesetting crates outside Sharbh's core binary (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Typst Effective Today

* Replaces brittle, gigabyte-scale LaTeX installs with a clean `Apache-2.0`, Rust `2024` Edition compiler (`58,025` stars, `v0.15.1`, MSRV `1.92`) producing PDF, SVG, PNG, and HTML outputs with variable fonts and `typst-ide` tooling.

### How Sharbh Outperforms or Uses It

* **Optional document `Interop`:** Calls `typst` inside `srx-sandbox` when target repos need compiled PDF, SVG, or HTML publications.
* **Zero-dependency doc core:** Keeps Sharbh's own `srx-docgen` purely zero-crate Markdown sync aligned to ASD-STE100 Issue 9.
* **Offline reproducibility:** Disables network package fetches during untrusted `.typ` compilation.

### Structural Weaknesses Sharbh Refuses to Inherit

* Pulling 17 typesetting crates and font assets into Sharbh's minimal core binary.
* Allowing untrusted `.typ` scripts to fetch remote packages or read outside the workspace root.
* Breaking internal repo docs on pre-`1.0` markup syntax churn.

---

## Primary Sources

* [typst/typst Repository (Apache-2.0)](https://github.com/typst/typst)
* [Typst Official Website](https://typst.app)
* [Typst `v0.15.1` Release Notes](https://github.com/typst/typst/releases/tag/v0.15.1)
* [Typst `Cargo.toml`](https://github.com/typst/typst/blob/main/Cargo.toml)

---

## Cross-References

* [just Dossier](../just/README.md)
* [uv Dossier](../uv/README.md)
* [Docling Dossier](../docling/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
