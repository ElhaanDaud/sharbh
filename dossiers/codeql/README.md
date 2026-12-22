# CodeQL

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [github/codeql](https://github.com/github/codeql)
* **Access & License:** **Split / Proprietary Trap** — query libraries (`github/codeql`, including `codeql/rust-queries`) are **MIT**; CLI binaries and analysis engine (`github/codeql-cli-binaries`) are **Proprietary** (`GitHub CodeQL Terms and Conditions`, non-OSI)
* **Language / Stack:** Closed proprietary relational engine + declarative QL query language (Rust GA in CLI `2.23.3`, Oct 2025) on macOS, Linux, and Windows
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CodeQL** (`github/codeql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/codeql` | SPDX `MIT` | release `v1.27.0` | stars `10,542` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Closed `codeql` binary distributed via `github/codeql-cli-binaries`. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | Official CodeQL VS Code extension for authoring QL queries and browsing results. |
| **Web** | Partial | GitHub Actions / Advanced Security code-scanning alerts in pull requests. |
| **Mobile** | None | No mobile authoring app. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Environment variables:** `CODEQL_DIST` (distribution root override), `CODEQL_RAM` (max evaluator memory in MB), `CODEQL_THREADS` (worker threads), `CODEQL_VERBOSE`, and extractor logs such as `CODEQL_EXTRACTOR_CPP_OPTION_LOG_VERBOSITY`.
* **Database flags:** `--db-cluster` (multi-language extraction), `--overwrite`, and `--format=sarif-latest` drive CI automation scripts.
* **Community wrappers:** Third-party CI actions and VS Code packs wrap `codeql-cli-binaries`, though licensing forbids unauthorized automated CI on private repos.

---

## Core Concepts & Technical Mechanisms

GitHub CodeQL models source code as relational AST/IR databases and executes declarative `QL` queries to uncover interprocedural taint paths, dataflow bugs, and `OWASP Top 10` vulnerabilities.

* **Relational code databases:** Extracts language `AST`, `CFG`, and type hierarchies into an immutable on-disk database directory before evaluation.
* **Declarative `QL` query language:** Expresses recursive interprocedural reachability, taint tracking, and sink/source checks as `Datalog`-style predicates.
* **Rust `GA` support:** Moved from public preview (`CLI 2.22.1`, July 2025) to General Availability (`CLI 2.23.3`, October 2025) with `import rust`.
* **Rust analysis libraries:** Provides `codeql.rust.dataflow` and `codeql.rust.elements` modules covering core memory and `OWASP Top 10` vulnerability patterns.
* **Database creation pipeline:** Executes `codeql database create <db> --language=<lang> --source-root=<path>` with optional `--db-cluster` for polyglot repos.
* **`SARIF`-native reporting:** Emits structured findings via `codeql database analyze --format=sarif-latest --output=<file>` for `CI` and `IDE` ingestion.
* **Split repository model:** Hosts open `MIT` `QL` libraries in `github/codeql` separately from closed prebuilt binaries in `github/codeql-cli-binaries`.
* **Resource-governed evaluator:** Tunes memory and thread budgets during `Datalog` evaluation using `CODEQL_RAM` and `CODEQL_THREADS`.
* **GitHub Advanced Security integration:** Connects natively to `GitHub Actions` code scanning, pull-request annotations, and autofix workflows.
* **Custom `QL` pack ecosystem:** Packages reusable query suites and model extensions via `qlpack.yml` for enterprise security teams.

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

## Release Notes and Feature Evolution

* **Rust preview (`CLI 2.22.1`, July 2025) -> `GA` (`CLI 2.23.3`, October 2025):** Added `import rust`, `codeql.rust.dataflow`, and `codeql.rust.elements` modules for interprocedural Rust analysis.
* **`v1.27.0` (pushed `2026-12-18`, `10,538` stars):** Active query-pack release in `github/codeql` (`MIT`), separate from closed `github/codeql-cli-binaries`.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` for local bundling because proprietary CLI terms forbid free automated CI on private repos.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env Var | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `CODEQL_DIST` | Env var | Distribution root override | Zero closed binary bundle |
| `CODEQL_RAM` / `CODEQL_THREADS` | Evaluator | Memory (MB) and worker thread caps | Bounded `srx-verify` workers |
| `--db-cluster` / `--overwrite` | CLI flag | Polyglot DB extraction controls | Fast `SCIP` + `tree-sitter` index |
| `--format=sarif-latest` | Output | Standard `SARIF` findings export | Native open `SARIF` in `srx-verify` |
| `qlpack.yml` | Packs | Reusable `QL` query suite manifest | `ast-grep-core` + `Cedar` rules |

---

## Developer Workflow Analysis

1. **Extract DB:** CI or developer runs `codeql database create` (with `--db-cluster` for polyglot repos) using closed `codeql-cli-binaries`.
2. **Run QL suites:** Evaluator executes `MIT` `QL` packs (`qlpack.yml`) constrained by `CODEQL_RAM` and `CODEQL_THREADS`.
3. **Review SARIF:** Results export via `--format=sarif-latest` into `GitHub Actions` code scanning or VS Code extension panels.
4. **Sharbh approach:** Runs open permissive pure-Rust checks (`SCIP`, `tree-sitter`, `ast-grep-core`, `rustc`/`clippy` JSON, `Miri`, `Z3`) emitting `SARIF` locally with zero commercial gates, while ingesting external GHAS alerts via PR check-run `Interop`.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** GitHub publishes no standardized inner-loop latency or RSS benchmark comparing local CodeQL scans against `ast-grep` or `clippy` (`Unmeasured` ADE inner-loop medians).
* **Repository baseline:** `v1.27.0` query packs hold `10,538` GitHub stars with active commits pushed `2026-12-18`.
* **Timeline milestone:** Rust support reached GA in `CLI 2.23.3` (October 2025), roughly 3 months after July 2025 preview (`CLI 2.22.1`).

---

## Security Posture, CVEs, and User Pain Points

* **Commercial Terms restrict local private scans (pain point):** `GitHub CodeQL Terms and Conditions` permit free use on OSI-licensed open-source repos and academic research, not automated CI/CD or private commercial repositories without a paid license.
* **Non-redistributable closed binary:** Prevents auditing, modifying, or bundling the analysis engine inside an open `MIT` local-first ADE.
* **License-label confusion (pain point):** `github/codeql` reports `SPDX MIT`, leading teams to overlook that `codeql-cli-binaries` is governed by proprietary non-OSI terms.
* **Heavy extraction and RAM cost:** Full database builds and recursive taint evaluation demand high disk space, memory, and wall-clock time unsuitable for fast edit-loop checks.
* **CI vendor lock-in:** Deepest automated workflows tie directly to `GitHub Actions` and GitHub Advanced Security billing.
* **CVEs and advisories:** Closed binary engine limits external vulnerability inspection (`Undisclosed` internal advisory history).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | High-signal `MIT` interprocedural taint/dataflow query libraries (`10,538` stars, `v1.27.0`); Rust `GA` (`CLI 2.23.3`); native `SARIF` output. |
| **Weaknesses** | Closed proprietary `codeql-cli-binaries` terms block free private-repo CI; misleading `MIT` label on query repo; slow multi-minute DB builds; GHAS lock-in. |
| **Opportunities** | Delivering open `SARIF` local analysis via `SCIP`, `tree-sitter`, `ast-grep-core`, `clippy`, `Miri`, and `Z3` with zero commercial gates. |
| **Threats** | Accidental Terms violation if developers run `codeql-cli-binaries` on private commercial repos without paid GHAS licenses. |

### Strategic Takeaways

* **SO:** Run fast inner-loop checks locally with `SCIP`, `tree-sitter`, `ast-grep-core`, `clippy`, `Miri`, and `Z3` emitting open `SARIF` (`FF-VRF-001`).
* **WO:** Ingest external GHAS CodeQL findings strictly via optional PR check-run `Interop` rather than running closed binaries locally.
* **ST:** Exclude `github/codeql-cli-binaries` strictly from Sharbh's workspace, installers, and defaults (`ADR-0001`, `ADR-0006`).
* **WT:** Never confuse an `MIT` query-pack repo with the proprietary license of its required execution engine.

---

## Competitive Positioning and TCO

| Dimension | `CodeQL` (Closed CLI) | `ast-grep` / `clippy` | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` packs + **Proprietary** CLI | Permissive OSS (`$0`) | `MIT` core (`$0`) | Zero commercial gate |
| **Idle Footprint** | Multi-GB DB + high `CODEQL_RAM` | Fast native binary | `<200 ms` Lane 0 check | Low RSS |
| **Offline / Air-Gap** | Blocked for free private CI | Fully offline local | Full `AirgapLocal` default | Private-repo free |
| **Output Format** | `SARIF` (`--format=sarif-latest`) | JSON / `SARIF` | Native open `SARIF` | Standard `SARIF` |
| **Sharbh Status** | **Disqualified** | `Foundation` / local | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Private-Repo Security Eng** | Run taint/security checks in CI. | Free CLI terms ban private CI. | High on GHAS contracts. | Permissive local `srx-verify` + `SARIF`. |
| **Compliance Lead** | Prevent proprietary binary traps. | `SPDX MIT` hides closed CLI terms. | Zero; excluded from installers. | Pure-`MIT` open analysis stack. |
| **Everyday Agent Dev** | Validate edits in sub-second loops. | DB extraction stalls iteration. | Zero; Lane 0 default. | `<200 ms` `ast-grep-core` + `clippy`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `SARIF` report hides real defect. | Trusted CI runner. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Tampering** | Altered `qlpack.yml` suppresses critical rule. | Repo PR review. | Locked rule digests + blind `srx-oracle`. |
| **Repudiation** | Disputed private-repo Terms compliance. | Explicit `Disqualified` record. | Automated license gate in `srx` CI. |
| **Information Disclosure** | Source/DB uploaded to cloud code scan. | Local CLI option (licensed). | Full `AirgapLocal` local analysis. |
| **Denial of Service** | Unbounded `Datalog` query exhausts RAM. | `CODEQL_RAM` / `CODEQL_THREADS`. | Hard Broker CPU/RAM/timeout caps. |
| **Elevation of Privilege** | Extractor runs hostile repo build script. | Standard CI container. | Mandatory `srx-sandbox` isolation. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Proprietary Terms breach on private repo** | Critical | Medium | Legal/billing exposure | License audit | Block closed CLI; use open `srx-verify`. |
| **Evaluator OOM on recursive taint query** | High | Medium | Failed CI security gate | `CODEQL_RAM` kill | Bounded `srx-verify` worker memory. |
| **Slow DB extraction stalls agent loop** | Medium | High | Multi-minute edit wait | Latency monitor | Incremental `tree-sitter` + `clippy`. |
| **License confusion (`MIT` vs closed bin)** | High | High | Unexpected compliance risk | Docs/SBOM audit | Track both repos explicitly in dossier. |
| **GHAS lock-in breaks non-GitHub forges** | Medium | Medium | Lost PR annotations | Forge switch | Forge-neutral open `SARIF` output. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec engineers, enterprise security leads, and GitHub Advanced Security (`GHAS`) buyers running interprocedural `SARIF` scans in CI. |
| **Positioning & Messaging** | Markets declarative `QL` relational taint analysis and Rust GA support (`CLI 2.23.3`) as authoritative security scanning inside `GitHub Actions`. |
| **Distribution & Acquisition Channels** | Distributes `MIT` query packs via `github/codeql` (`v1.27.0`, `10,542` stars), VS Code extension, and `GitHub Actions` code-scanning workflows. |
| **Pricing, Packaging & Monetization** | Splits open `MIT` queries from proprietary `codeql-cli-binaries`: free for OSI open-source and academic research, paid `GHAS` license for private CI (`Undisclosed` exact tier rates). |
| **Sales Motion & Adoption Loop** | Open-source and IDE freemium funnel converts private-repo teams into enterprise `GHAS` seat contracts once automated CI/CD licensing applies. |
| **Ecosystem, Partnerships & Moats** | Anchors deep moats inside `GitHub` pull-request autofix alerts, `qlpack.yml` suites, and `CodeQL` query-authoring lock-in. |
| **Retention, Expansion & Risks** | Expands across polyglot repos via `--db-cluster`, yet faces compliance pushback over split `MIT`/proprietary licensing and heavy DB extraction times. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Lead with eliminating the `github/codeql-cli-binaries` proprietary Terms trap so private commercial repos run automated local and CI scans with zero `GHAS` seat fees.
* **Migration to `MIT` Sharbh crates:** Route fast inner-loop checks through permissive `srx-verify` (`FF-VRF-001`, `SCIP`, `tree-sitter`, `ast-grep-core`, `clippy`, `Miri`, `Z3`) emitting standard `SARIF` (`ADR-0001`–`ADR-0008`), while ingesting legacy `GHAS` alerts via PR `Interop`.
* **Auditability & governance messaging:** Never risk non-OSI engine Terms on private code when `MIT` pure-Rust `srx-verify` audits every rule locally offline and seals findings in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* High-signal `MIT` interprocedural taint and dataflow query libraries covering major languages including Rust.
* Clean relational database model and native `SARIF` output format.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes CodeQL binaries from its `MIT` workspace, installers, and default local scanning pipeline because proprietary engine terms block free private-repo analysis (`ADR-0001`, `ADR-0006`).
* **Open local-first analysis:** Inner-loop checks run on permissive pure-Rust foundations (`SCIP`, `tree-sitter`, `ast-grep-core`, `rustc`/`clippy` JSON, `Miri`, and `Z3`) emitting open `SARIF` with zero commercial gates (`ADR-0002`, `ADR-0004`, `FF-VRF-001`).
* **Optional GitHub PR sync:** Teams already licensed for GitHub Advanced Security ingest external CodeQL alerts via Sharbh's PR check-run `Interop` rather than running closed binaries locally (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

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

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [SonarQube Dossier](../sonarqube/README.md)
* [Design Directory Index](../README.md)
