# Atlas Community

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ariga/atlas](https://github.com/ariga/atlas)
* **Access & License:** Source tree & Community Edition **Apache-2.0**; default prebuilt binaries (`atlasgo.sh`, Homebrew, `arigaio/atlas` Docker) **proprietary Ariga EULA / MSA** *(not BSL; open-core split)*
* **Language / Stack:** Go CLI (`ariga/atlas`) supporting declarative (`schema diff`, `schema apply`) and versioned (`migrate diff`, `migrate apply`) SQL migrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Atlas Community** (`ariga/atlas`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ariga/atlas` | SPDX `Apache-2.0` | release `v1.4.0` | stars `8,879` | pushed `2026-12-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Atlas (`v1.4.0`) is an open-core Go CLI for declarative schema-as-code and versioned database migrations. It computes deterministic SQL diffs between desired schemas (HCL/SQL) and live or ephemeral dev databases, while separating its `Apache-2.0` Community core from proprietary Standard/Pro distributions.

* **Open-core MSA split (not BSL):** Unlike BSL-licensed infrastructure tools, Ariga licenses `ariga/atlas` Community source under `Apache-2.0` while shipping Standard/Pro binaries under a proprietary Master Subscription Agreement (`MSA`).
* **Installer packaging split:** Default `atlasgo.sh`, Homebrew formulas, and `arigaio/atlas` Docker images ship the proprietary MSA binary—only explicit source builds or Community targets remain `Apache-2.0`.
* **Declarative workflows (`schema apply`):** Diffs desired schema state directly against a target database and emits minimal migration DDL automatically.
* **Versioned workflows (`migrate diff` / `apply` / `status`):** Generates timestamped migration files with checksum integrity checks for Git-tracked release pipelines.
* **Core open-source dialects:** Community Edition covers standard RDBMS targets including `PostgreSQL`, `MySQL`, `SQLite`, and `MariaDB`.
* **Proprietary linting and safety gates:** `migrate lint`, `schema test`, `migrate test`, and drift detection require the Pro/Standard distribution (`atlas login`).
* **Proprietary advanced migration commands:** Rollbacks (`migrate down`), `migrate rebase`, checkpoints, and edit/remove helpers sit behind paid/MSA tiers.
* **Enterprise database drivers:** Drivers for `SQL Server`, `Oracle`, `Snowflake`, `ClickHouse`, `Redshift`, `Spanner`, `Databricks`, `CockroachDB`, and `YugabyteDB` ship outside Community `Apache-2.0`.
* **Ecosystem integrations:** Official Kubernetes Operators, Terraform providers, Atlas Registry (`migrate push`), and IDE plugins pair with Pro/Cloud tiers.
* **Dev-DB diffing requirement:** Complex dialect checks execute against an ephemeral local or container dev database to validate generated DDL accurately.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary Go `atlas` binary (`schema`, `migrate`, `login`, `version`). |
| TUI | None | Structured CLI diff/plan prompts; no full-screen TUI. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | Pro/Standard tiers ship editor/IDE plugins; Community uses HCL/SQL text files. |
| Web | Partial | Atlas Cloud Registry and schema docs portals sit inside commercial SaaS tiers. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Community build verification:** Always run `atlas version` to verify build flavor (Community `Apache-2.0` vs proprietary Standard/EULA binary) before invoking inside permissive toolchains.
* **Dev database URL flag:** `--dev-url` accepts ephemeral SQLite/Docker database DSNs (for example `docker://postgres/16/dev` or `sqlite://file?mode=memory`).
* **Cloud auth trigger:** `atlas login` attaches Atlas Pro/Cloud entitlements, Registry pushes, and proprietary drivers.
* **SBOM audit trap:** Standard install scripts silently fetch EULA binaries instead of `Apache-2.0` Community builds, creating compliance surprises in CI.

---

## Architecture

```mermaid
flowchart LR
  Spec["Desired Schema (HCL / SQL)"] --> CLI["Atlas Community CLI (Go, Apache-2.0 Source Build)"]
  DevDB["Ephemeral Dev DB (--dev-url)"] --> CLI
  LiveDB["Target DB (Postgres / MySQL / SQLite / MariaDB)"] --> CLI
  CLI --> Diff["Deterministic Schema Diff / Plan"]
  Diff --> Mig["Versioned SQL Migrations (migrate diff / apply)"]
```

* Separating Community `Apache-2.0` source builds from proprietary MSA installers keeps Sharbh compliant when teams opt into Atlas SQL diffing.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `8,879` GitHub stars, release `v1.4.0`, pushed `2026-12-10`, GitHub API SPDX `Apache-2.0`.
* **Runtime footprint:** External Go binary plus optional Docker dev-DB container during complex dialect diffs.
* **Benchmark note:** Sharbh contains no measured migration-planning benchmark comparing Atlas Community `v1.4.0` against `sqlx`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Installer license footgun:** Following standard install instructions (`atlasgo.sh`, Homebrew, `arigaio/atlas` Docker) pulls a proprietary EULA/MSA binary rather than `Apache-2.0` Community Edition.
* **Reduced Community feature set:** Safety linting (`migrate lint`), migration tests, rollbacks, rebasing, and drift detection are gated behind proprietary Pro/Standard tiers.
* **Go + dev-DB container weight:** Requires an external Go binary and often Docker/ephemeral dev databases outside Sharbh's pure-Rust workspace.
* **Cloud login push:** Ecosystem conveniences (`migrate push`, Registry, Operators) steer teams toward hosted Atlas Cloud accounts.
* **Dialect drift between OSS and Pro:** Teams mixing Community local builds with Pro CI runners risk unexpected behavior differences across drivers or rules.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reliable deterministic SQL diffing between declarative schemas and live `PostgreSQL`, `MySQL`, `SQLite`, or `MariaDB` databases.
* Permissive `Apache-2.0` core when strictly built from the open-source Community tree.
* Clean versioned migration checksum tracking for Git-based schema workflows.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` (Community build only):** Invokes strictly a source-built or checksum-verified `Apache-2.0` Community Edition binary behind CLI boundaries, `AgentPolicyGate`, and `Cedar` policies—never `atlasgo.sh`, Homebrew, or `arigaio/atlas` EULA installers.
* **SBOM license rejection:** Non-Cargo SBOM gates reject proprietary EULA Atlas binaries from release archives or recommended offline packs.
* **Native Rust migrations default:** Sharbh's own databases and Rust targets use plain versioned SQL migrations managed via `sqlx` (`MIT OR Apache-2.0`) offline with zero Go or Docker dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* No bundled or auto-downloaded Ariga EULA/MSA CLI installers or `atlas login` cloud hooks.
* No reliance on proprietary Atlas Pro linting rules for core `VerificationEnvelope` gates.
* Solo offline sessions run completely without Go, Docker, or Atlas installed.

---

## Primary Sources

* [ariga/atlas GitHub repository](https://github.com/ariga/atlas)
* [Atlas license and distribution comparison](https://atlasgo.io/licenses)
* [ariga/atlas releases (v1.4.0)](https://github.com/ariga/atlas/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
