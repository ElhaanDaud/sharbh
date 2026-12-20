# Semgrep CE / Pro

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [semgrep/semgrep](https://github.com/semgrep/semgrep)
* **Access & License:** **Split / Excluded Rules** — CE engine **`LGPL-2.1`**; Pro engine & Multimodal AI **Proprietary**; maintained rules **`Semgrep Rules License v1.0`** (blocks competing vendor packaging)
* **Language / Stack:** **OCaml** analysis engine + **Python** CLI wrapper + optional proprietary cloud (**`SARIF 2.1.0`** output)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Semgrep CE / Pro**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `semgrep/semgrep` | SPDX `LGPL-2.1` | release `v1.190.0` | stars `18,390` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Semgrep (`semgrep/semgrep`) pairs pattern-based multi-language AST/semantic static analysis with optional commercial interprocedural taint tracking (`Semgrep Pro`) and standardized **`SARIF 2.1.0`** reporting.

* **OCaml core + Python CLI:** Parses code via `tree-sitter`-backed frontends into generic ASTs inside an OCaml engine wrapped by a Python CLI.
* **Syntactic & semantic YAML rules:** Matches structural anti-patterns with metavariables, ellipses, and constant propagation across dozens of languages.
* **Taint & dataflow tracking:** Traces untrusted sources through sanitizers to dangerous sinks (full cross-file interprocedural mode gated behind proprietary `Semgrep Pro`).
* **Standard `SARIF 2.1.0` output:** Emits machine-readable findings via `--sarif` for CI pull-request annotations and IDE ingestion.
* **Late-2024 license split:** Kept CE engine under `LGPL-2.1` while moving maintained rules to **`Semgrep Rules License v1.0`**, forbidding competing security/devtool vendors from packaging them.
* **`Opengrep` community fork:** Triggered by the rule-license shift, a vendor consortium (Orca Security, Endor Labs, others) launched **`Opengrep`** (forked around `v1.100`) to preserve open rule/CLI governance.
* **Commercial-login SARIF/JSON gating:** Recent Semgrep releases gated select experimental flags, telemetry metadata, and enriched JSON/SARIF fields behind commercial logins.
* **OWASP Agentic / security packs:** Maintained registry covers major web, cloud, IaC, and agentic vulnerability classes for licensed users.
* **CI/CD diff-aware scanning (`semgrep ci`):** Runs fast baseline-diff scans inside PR pipelines when connected to Semgrep Cloud.
* **Out-of-process CLI boundary:** Runs cleanly as a user-installed external binary producing `SARIF` files consumed without linking OCaml libraries.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `semgrep scan`, `semgrep ci`, `--sarif`, `--config` (Python + OCaml). |
| TUI | Not shipped | Terminal text/table/SARIF outputs only. |
| Desktop GUI | Not shipped | No standalone desktop app. |
| IDE | Supported (ext) | Official VS Code, JetBrains, and Vim/Neovim LSP plugins. |
| Web | SaaS (`Semgrep Cloud`) | Proprietary dashboard for triage, Pro findings, and supply-chain alerts. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI flags:** `semgrep scan --config <path> --sarif --output <file>` (avoids commercial login flags); `SEMGREP_APP_TOKEN` enables cloud features.
* **Telemetry control:** `SEMGREP_SEND_METRICS=off` disables outbound usage telemetry during offline scans.
* **Open fork:** `Opengrep` preserves unrestricted CLI reporting flags and unencumbered open community rules following the `v1.100` split.

---

## Architecture

```mermaid
flowchart LR
    User["User-Installed semgrep Binary (LGPL-2.1)"] --> Gate["srx-sandbox Out-of-Process Execution"]
    Rules["User-Provided Rules (No Bundled v1.0 Pack)"] --> Gate
    Gate --> Engine["OCaml AST / Taint Engine (v1.190.0)"]
    Engine --> SARIF["SARIF 2.1.0 Output"]
    SARIF --> Verify["srx-verify Ingestion"]
    Native["Sharbh Built-in: MIT ast-grep-core"] --> Verify
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v1.190.0` carries `18,390` GitHub stars with active commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes internal rule-execution timings without Sharbh inner-loop comparisons against pure-Rust `ast-grep-core` (`unmeasured` exact Rust workspace scan p95).
* **License risk count:** `2` excluded license surfaces (`LGPL-2.1` engine + `Semgrep Rules License v1.0` rules) prohibit bundling inside Sharbh's `MIT` releases.

---

## Architectural Trade-offs, Security & User Pain Points

* **Dual license trap (`LGPL-2.1` + `Semgrep Rules License v1.0`):** Bundling either the OCaml engine or maintained rules violates Sharbh's `MIT` core and commercial allowlist (`AGENTS.md` Section 1).
* **Commercial-platform creep:** Gating cross-file taint, JSON/SARIF fields, and rule packs behind logins sparked the **`Opengrep`** fork.
* **Heavy OCaml + Python packaging:** Multi-runtime installation is brittle and slow relative to a single pure-Rust binary.
* **Telemetry default:** Must explicitly pass `SEMGREP_SEND_METRICS=off` for strict offline privacy.
* **Pro-only interprocedural accuracy:** CE stays intraprocedural, missing cross-file taint flows that commercial Semgrep Pro gates behind subscriptions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature multi-language rule ecosystem and industry-standard `SARIF 2.1.0` reporting across web, cloud, and IaC codebases.

### How Sharbh Outperforms or Uses It

* **Strict out-of-process `Interop` only:** `srx doctor` detects a user-installed `semgrep` binary; `srx-verify` runs it sandboxed with `SEMGREP_SEND_METRICS=off` and ingests `SARIF 2.1.0`. **Zero `LGPL-2.1` binaries and zero `Semgrep Rules License v1.0` packs are ever bundled.**
* **Native `MIT` Tier-0 scanner:** Ships first-party pure-Rust structural security rules powered by **`ast-grep-core` (`MIT`)** with zero OCaml/Python dependency.
* **Zero login gates:** All Sharbh local checks work offline forever with unencumbered JSON and `SARIF 2.1.0` output.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling `LGPL-2.1` engines or `Semgrep Rules License v1.0` packs inside `MIT` release archives.
* Gating full CLI/SARIF diagnostic fields behind commercial cloud logins.
* Requiring OCaml and Python toolchains for fast local AST pattern checks.

---

## Primary Sources

* [semgrep/semgrep GitHub repository](https://github.com/semgrep/semgrep)
* [Semgrep Rules License v1.0 announcement](https://semgrep.dev/blog/2024/12/semgrep-community-edition-updates/)
* [Opengrep fork announcement (InfoQ)](https://www.infoq.com/news/2025/01/opengrep-semgrep-fork/)
* [Semgrep CLI documentation](https://semgrep.dev/docs/cli-reference)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [CodeQL Dossier](../codeql/README.md)
* [SonarQube Dossier](../sonarqube/README.md)
* [Design Directory Index](../README.md)
