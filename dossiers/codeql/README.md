# CodeQL

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [github/codeql](https://github.com/github/codeql)
* **Access & License:** **Split / Proprietary Trap** — query libraries (`github/codeql`, including `codeql/rust-queries`) are **MIT**; CLI binaries and analysis engine (`github/codeql-cli-binaries`) are **Proprietary** (`GitHub CodeQL Terms and Conditions`, non-OSI)
* **Language / Stack:** Closed proprietary relational engine + declarative QL query language (Rust GA in CLI `2.23.3`, Oct 2025) on macOS, Linux, and Windows
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CodeQL** (`github/codeql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/codeql` | SPDX `MIT` | release `v1.27.0` | stars `10,538` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

GitHub CodeQL models source code as relational AST/IR databases and executes declarative QL queries to uncover interprocedural taint paths, dataflow bugs, and OWASP Top 10 vulnerabilities.

* **Relational code databases:** Extracts language AST, CFG, and type hierarchies into an immutable on-disk database directory before evaluation.
* **Declarative QL query language:** Expresses recursive interprocedural reachability, taint tracking, and sink/source checks as Datalog-style predicates.
* **Rust GA support:** Moved from public preview (`CLI 2.22.1`, July 2025) to General Availability (`CLI 2.23.3`, October 2025) with `import rust`.
* **Rust analysis libraries:** Provides `codeql.rust.dataflow` and `codeql.rust.elements` modules covering core memory and OWASP Top 10 vulnerability patterns.
* **Database creation pipeline:** Executes `codeql database create <db> --language=<lang> --source-root=<path>` with optional `--db-cluster` for polyglot repos.
* **SARIF-native reporting:** Emits structured findings via `codeql database analyze --format=sarif-latest --output=<file>` for CI and IDE ingestion.
* **Split repository model:** Hosts open `MIT` QL libraries in `github/codeql` separately from closed prebuilt binaries in `github/codeql-cli-binaries`.
* **Resource-governed evaluator:** Tunes memory and thread budgets during Datalog evaluation using dedicated runtime environment flags.
* **GitHub Advanced Security integration:** Connects natively to GitHub Actions code scanning, pull-request annotations, and autofix workflows.
* **Custom QL pack ecosystem:** Packages reusable query suites and model extensions via `qlpack.yml` for enterprise security teams.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (proprietary) | Closed `codeql` binary distributed via `github/codeql-cli-binaries`. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No standalone desktop app. |
| IDE | Supported (VS Code) | Official CodeQL VS Code extension for authoring QL queries and browsing results. |
| Web | Supported (GitHub) | GitHub Actions / Advanced Security code-scanning alerts in pull requests. |
| Mobile | Not shipped | No mobile authoring app. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment variables:** `CODEQL_DIST` (distribution root override), `CODEQL_RAM` (max evaluator memory in MB), `CODEQL_THREADS` (worker threads), `CODEQL_VERBOSE`, and extractor logs such as `CODEQL_EXTRACTOR_CPP_OPTION_LOG_VERBOSITY`.
* **Database flags:** `--db-cluster` (multi-language extraction), `--overwrite`, and `--format=sarif-latest` drive CI automation scripts.
* **Community wrappers:** Third-party CI actions and VS Code packs wrap `codeql-cli-binaries`, though licensing forbids unauthorized automated CI on private repos.

---

## Architecture

```mermaid
flowchart LR
    Repo["Source Repository"] --> Extract["Proprietary CodeQL Extractor"]
    Extract --> DB["Relational AST/IR Database"]
    Packs["MIT QL Query Packs (github/codeql)"] --> Eval["Closed QL Evaluator (CODEQL_RAM / THREADS)"]
    DB --> Eval
    Eval --> SARIF["SARIF Findings Output"]
    SARIF --> GHAS["GitHub Actions / VS Code Extension"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** GitHub publishes no standardized inner-loop latency or RSS benchmark comparing local CodeQL scans against `ast-grep` or `clippy` (`unmeasured` ADE inner-loop medians).
* **Repository baseline:** `v1.27.0` query packs hold `10,538` GitHub stars with active commits pushed `2026-12-18`.
* **Timeline milestone:** Rust support reached GA in `CLI 2.23.3` (October 2025), roughly 3 months after July 2025 preview (`CLI 2.22.1`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Commercial Terms restrict local private scans:** `GitHub CodeQL Terms and Conditions` permit free use on OSI-licensed open-source repos and academic research, not automated CI/CD or private commercial repositories without a paid license.
* **Non-redistributable closed binary:** Prevents auditing, modifying, or bundling the analysis engine inside an open `MIT` local-first ADE.
* **License-label confusion:** `github/codeql` reports `SPDX MIT`, leading teams to overlook that `codeql-cli-binaries` is governed by proprietary non-OSI terms.
* **Heavy extraction and RAM cost:** Full database builds and recursive taint evaluation demand high disk space, memory, and wall-clock time unsuitable for fast edit-loop checks.
* **CI vendor lock-in:** Deepest automated workflows tie directly to GitHub Actions and GitHub Advanced Security billing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* High-signal `MIT` interprocedural taint and dataflow query libraries covering major languages including Rust.
* Clean relational database model and native `SARIF` output format.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes CodeQL binaries from its `MIT` workspace, installers, and default local scanning pipeline because proprietary engine terms block free private-repo analysis.
* **Open local-first analysis:** Inner-loop checks run on permissive pure-Rust foundations (`SCIP`, `tree-sitter`, `ast-grep-core`, `rustc`/`clippy` JSON, `Miri`, and `Z3`) emitting open `SARIF` with zero commercial gates.
* **Optional GitHub PR sync:** Teams already licensed for GitHub Advanced Security ingest external CodeQL alerts via Sharbh's PR check-run `Interop` rather than running closed binaries locally.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling a proprietary, non-redistributable engine that restricts offline scanning of private codebases.
* Confusing open-source query libraries (`MIT`) with the license of the required execution binary.
* Blocking fast local agent repair loops behind multi-minute relational database extraction.

---

## Primary Sources

* [github/codeql GitHub repository](https://github.com/github/codeql)
* [github/codeql-cli-binaries Terms and releases](https://github.com/github/codeql-cli-binaries)
* [GitHub CodeQL documentation](https://codeql.github.com/docs/)
* [GitHub changelog: CodeQL Rust GA announcement](https://github.blog/changelog/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [SonarQube Dossier](../sonarqube/README.md)
* [Design Directory Index](../README.md)
