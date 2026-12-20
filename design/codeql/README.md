# CodeQL

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [github/codeql](https://github.com/github/codeql)
* **Access & License:** **Split / Proprietary Trap** — query libraries (`github/codeql`, incl. `codeql/rust-queries`) **MIT**; **CLI & analysis engine (`github/codeql-cli-binaries`) Proprietary** (`GitHub CodeQL Terms and Conditions`, non-OSI)
* **Language / Stack:** Closed proprietary engine + declarative QL query language (Rust support: public preview Jul 1, 2025 in CLI `2.22.1`; GA Oct 14, 2025 in CLI `2.23.3`) on macOS and Linux
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CodeQL** (`github/codeql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/codeql` | SPDX `MIT` | release `v1.27.0` | stars `10,538` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

GitHub CodeQL performs database-backed interprocedural semantic, taint, and dataflow analysis over extracted AST/IR databases across multiple languages—including GA Rust support since October 2025 (`CLI 2.23.3`). Security rules are written in declarative QL queries and distributed under **MIT**, while database extraction and query execution run inside a closed, proprietary CLI binary.

---

## Architectural Trade-offs & Limitations

* **Proprietary CLI/engine restrictions:** Under the `GitHub CodeQL Terms and Conditions`, free use covers academic research, testing OSI queries, and analysis of public OSI-licensed open-source repositories. Analyzing **private, closed-source, or commercial local codebases** (or third-party commercial CI) requires a paid **GitHub Advanced Security / commercial license**. Exact verbatim clause text governing offline local scans of non-GitHub-hosted OSI repos was not fetched verbatim and requires legal review if ever considered.
* **Non-redistributable closed binary:** Cannot be bundled, modified, audited, or shipped inside an open-source `MIT` local-first ADE.
* **Heavy extraction & evaluation latency:** Building full relational AST/IR databases and evaluating interprocedural QL queries consumes substantial disk, RAM, and wall-clock time on large workspaces—unsuitable for tight inner-loop agent self-correction.
* **Licensing & supply-chain posture:** Disqualified due to proprietary engine terms restricting local private-repo scanning.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* High-signal interprocedural taint and dataflow query libraries (`MIT`) covering vulnerability classes across major languages, including Rust since late 2025.
* Relational AST/IR database model makes complex multi-function security rules concise to author.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default local scanning workflows because the proprietary CLI/engine blocks unrestricted offline scans of private repositories.
* **Open local-first static analysis:** Sharbh builds fast local inner-loop structural checks on permissive foundations (`SCIP`, `Tree-sitter`, `ast-grep-core`, `clippy`/`rustc` JSON diagnostics, `Miri`, `Z3`) and outputs findings in open **`SARIF`** format with zero commercial license gates.
* **Optional GitHub CI sync only:** Teams already paying for GitHub Advanced Security receive CodeQL findings via Sharbh's GitHub PR/check-run `Interop` sync rather than running closed binaries locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a closed, non-redistributable analysis binary that restricts offline scans of a developer's own private repositories.
* Mistaking MIT-licensed query packs (`github/codeql`) for a permissively licensed analysis engine (`codeql-cli-binaries`).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
