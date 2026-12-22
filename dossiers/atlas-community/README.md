# Atlas Community

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ariga/atlas](https://github.com/ariga/atlas)
* **Access & License:** Source tree & Community Edition **Apache-2.0**; default prebuilt binaries (`atlasgo.sh`, Homebrew, `arigaio/atlas` Docker) **proprietary Ariga EULA / MSA** *(not BSL; open-core split)*
* **Language / Stack:** Go CLI (`ariga/atlas`) supporting declarative (`schema diff`, `schema apply`) and versioned (`migrate diff`, `migrate apply`) SQL migrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Atlas Community** (`ariga/atlas`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ariga/atlas` | SPDX `Apache-2.0` | release `v1.4.0` | stars `8,881` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `Go` `atlas` binary (`schema`, `migrate`, `login`, `version`). |
| **TUI** | None | Structured CLI diff/plan prompts; no full-screen TUI. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | Pro/Standard tiers ship IDE plugins; Community edits `HCL`/`SQL` files. |
| **Web** | Partial | `Atlas Cloud` Registry and docs portals sit inside commercial SaaS tiers. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Community build check:** Run `atlas version` to verify build flavor (`Apache-2.0` Community vs. proprietary `MSA`/EULA binary).
* **Dev database URL flag:** `--dev-url` takes ephemeral `SQLite`/`Docker` DSNs (e.g., `sqlite://file?mode=memory` or `docker://postgres/16/dev`).
* **Cloud auth trigger:** `atlas login` attaches Pro/Cloud rights, Registry pushes, and proprietary drivers.
* **SBOM audit trap:** Default `atlasgo.sh`, Homebrew, and `arigaio/atlas` Docker pulls fetch proprietary EULA binaries silently.

---

## Core Concepts and Technical Mechanisms

`Atlas` (`v1.4.0`, source `Apache-2.0`, default installers proprietary `MSA`/EULA) is a `Go` CLI for declarative schema-as-code (`HCL`/`SQL`) and versioned database migrations.

* **Open-core `MSA` split (not `BSL`):** Keeps `ariga/atlas` Community source under `Apache-2.0` while licensing Standard/Pro binaries under Ariga's `MSA`.
* **Installer packaging split:** `atlasgo.sh`, `Homebrew`, and `arigaio/atlas` Docker ship proprietary `MSA` binaries; only source/Community builds stay `Apache-2.0`.
* **Declarative `schema apply`:** Diffs desired `HCL`/`SQL` state against target DBs and emits minimal `DDL` plans automatically.
* **Versioned `migrate diff`/`apply`:** Generates timestamped migrations with checksum tracking for `Git` release pipelines.
* **Core open dialects:** Community Edition covers `PostgreSQL`, `MySQL`, `SQLite`, and `MariaDB`.
* **Pro-gated safety linting:** `migrate lint`, `schema test`, `migrate test`, and drift detection need proprietary Pro (`atlas login`).
* **Pro-gated migration ops:** `migrate down`, `migrate rebase`, checkpoints, and edit helpers sit behind paid `MSA` tiers.
* **Enterprise DB drivers:** `SQL Server`, `Oracle`, `Snowflake`, `ClickHouse`, `Redshift`, `Spanner`, `Databricks`, `CockroachDB`, and `YugabyteDB` sit outside Community.
* **Ecosystem extensions:** `Kubernetes` Operators, `Terraform` providers, and `migrate push` Registry target Pro/Cloud tiers.
* **Ephemeral `--dev-url` diffing:** Needs a local `SQLite` or `Docker` dev database to validate complex dialect `DDL`.

```mermaid
flowchart LR
  Spec["Desired Schema (HCL / SQL)"] --> CLI["Atlas Community CLI (Go, Apache-2.0 Source Build)"]
  DevDB["Ephemeral Dev DB (--dev-url)"] --> CLI
  LiveDB["Target DB (Postgres / MySQL / SQLite / MariaDB)"] --> CLI
  CLI --> Diff["Deterministic Schema Diff / Plan"]
  Diff --> Mig["Versioned SQL Migrations (migrate diff / apply)"]
```

---

## Release Notes and Feature Evolution

* **Open-core `MSA` installer split:** Separated `Apache-2.0` source builds from default `atlasgo.sh`/`Homebrew`/Docker `EULA` distributions.
* **`v1.4.0` (`8,879` stars, pushed `2026-12-10`):** Active `Apache-2.0` source release covering `PostgreSQL`, `MySQL`, `SQLite`, and `MariaDB`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** for verified Community builds only; native migrations use `sqlx`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `atlas version` | Audit cmd | Shows Community vs. Pro/EULA | Checked before execution |
| `--dev-url` | CLI flag | Ephemeral diff validation DB | Offline `SQLite` preferred |
| `atlas login` | Auth cmd | Enables Pro/Cloud entitlements | Disabled in `AirgapLocal` |
| `atlasgo.sh` / Homebrew | Installer | Ships proprietary `MSA` binary | Blocked by SBOM gate |
| `sqlx` migrations | Built-in | Plain versioned `SQL` files | Default Rust ADE path |

---

## Developer Workflow Analysis

1. **Verify Community binary:** Confirm `atlas version` proves `Apache-2.0` Community build, never a default `EULA` installer.
2. **Diff against ephemeral DB:** Pass `--dev-url` (`sqlite://file?mode=memory` or container) out-of-process from `srx-verify`.
3. **Gate `schema apply`:** Run behind `AgentPolicyGate` and `Cedar` policies before applying `DDL`.
4. **Reject Pro/EULA artifacts:** Non-Cargo SBOM gates block proprietary `arigaio/atlas` binaries from release packs.
5. **Default to `sqlx`:** Pure-Rust projects run plain versioned `SQL` migrations offline with zero `Go` or `Docker`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `8,879` GitHub stars, release `v1.4.0`, pushed `2026-12-10`, GitHub API SPDX `Apache-2.0`.
* **Runtime footprint:** External `Go` binary plus optional `Docker` dev-DB container during complex diffs.
* **Benchmark note:** Sharbh holds no measured migration-planning benchmark comparing `Atlas Community v1.4.0` against `sqlx` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Installer license footgun:** Standard `atlasgo.sh`, `Homebrew`, and Docker pulls deliver proprietary `MSA`/`EULA` binaries instead of `Apache-2.0`.
* **Reduced Community features:** `migrate lint`, migration tests, rollbacks, rebasing, and drift detection require Pro/Standard.
* **`Go` + dev-DB container weight:** Pulls `Go` and often `Docker` outside Sharbh's pure-Rust workspace.
* **Cloud login push:** Registry and Operator tooling steer teams toward `Atlas Cloud`.
* **OSS vs. Pro drift:** Mixing Community laptops with Pro CI runners risks divergent driver or lint behavior.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.4.0` as of `2026-12-20`; silent `EULA` installer drift is the primary hazard.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Reliable deterministic `SQL` diffing (`8,879` stars, `v1.4.0`); `Apache-2.0` Community source; checksum-tracked migrations. |
| **Weaknesses** | Default installers ship proprietary `MSA`/`EULA` binaries; linting/rollbacks gated behind Pro; `Go` + `Docker` weight. |
| **Opportunities** | Support checksum-verified Community builds out-of-process behind `Cedar` while keeping `sqlx` default (`FF-DB-003`). |
| **Threats** | Accidental `EULA` binary distribution in CI/SBOM and destructive `schema apply` runs on shared DBs. |

### Strategic Takeaways

* **SO:** Call strictly source-built or checksum-verified `Apache-2.0` Community binaries behind `AgentPolicyGate` and `Cedar` (`FF-DB-003`).
* **WO:** Use `sqlx` plain versioned `SQL` migrations offline by default with zero `Go` or `Docker` (`ADR-0001`, `ADR-0002`).
* **ST:** Reject proprietary `atlasgo.sh`/`Homebrew`/`arigaio/atlas` `EULA` binaries in non-Cargo SBOM gates (`ADR-0004`, `ADR-0006`).
* **WT:** Never rely on paid `Atlas Pro` linting for core `VerificationEnvelope` gates (`ADR-0005`, `ADR-0007`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Atlas Community` (`Apache-2.0` `Interop`) | `Atlas Pro` (`MSA` Paid) | `sqlx` (`MIT`/`Apache-2.0`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (source build only) | Proprietary `MSA` seat fees | Permissive OSS (`$0`) | Clean OSS only |
| **Idle Footprint** | External `Go` CLI + dev DB | Same + cloud agent | Zero daemon (built-in) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Works offline (`SQLite`/local) | `atlas login` cloud check | Full `AirgapLocal` | Local-first |
| **Lint & Rollback** | Limited (Pro-gated) | Full `lint`/`down`/`rebase` | Plain up/down `SQL` | Open verify gates |
| **Sharbh Status** | Verified-build `Interop` | Excluded from core | Default Rust path | SBOM-checked |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **DB Platform Eng** | Compute deterministic `SQL` diffs. | `Homebrew` pulls `EULA` binary. | Low; build Community source. | SBOM-verified `Interop`. |
| **Legal / Compliance** | Keep toolchains strictly OSS. | Hidden `MSA` installer trap. | Zero; reject `EULA` pulls. | Automated version check. |
| **Rust Developer** | Run migrations offline fast. | `Go` + `Docker` bloat. | Zero; built-in `sqlx`. | Zero-container default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | `EULA` binary poses as OSS build. | `atlas version` check. | Pin checksum of Community build. |
| **Tampering** | Destructive `schema apply` drops col. | Plan diff inspection. | Require `Cedar` approve on apply. |
| **Repudiation** | Disputed migration checksum. | Versioned migration table. | Log migration hash in envelope. |
| **Information Disclosure** | `--dev-url` or target DSN leaks. | Env isolation options. | Seal DSN in host egress proxy. |
| **Denial of Service** | Heavy diff stalls local `Docker` DB. | Prefer `SQLite` dev DB. | Enforce timeout on `atlas` exec. |
| **Elevation of Privilege** | `atlas login` pulls cloud creds. | Disabled in `AirgapLocal`. | Block `atlas login` in sandbox. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Proprietary `EULA` binary pulled** | Critical | High | License / SBOM breach | `atlas version` + SBOM | Replace with verified source build. |
| **Destructive `schema apply` run** | Critical | Medium | Dropped prod columns | `Cedar` apply gate | Restore from `DbBranchProvider`. |
| **Missing `migrate lint` in OSS** | Medium | High | Uncaught risky `DDL` | CI check | Add Rust `AST` + dry-run test. |
| **OSS vs. Pro CI behavior drift** | Medium | Medium | Surprising CI failure | Build flavor audit | Match Community across laptop/CI. |
| **`Docker` dev DB absent offline** | Low | Medium | Complex diff skipped | `srx doctor` probe | Use local `sqlx` SQL files. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DBAs, and backend teams who manage declarative `HCL`/`SQL` schemas and versioned migrations across `PostgreSQL`, `MySQL`, `SQLite`, and `MariaDB`. |
| **Positioning & Messaging** | Markets deterministic "schema-as-code" infrastructure automation (`schema diff`, `migrate apply`) that parallels Terraform workflows for relational databases. |
| **Distribution & Acquisition Channels** | Spreads via `ariga/atlas` (`8,881` stars, `v1.4.0`), `atlasgo.sh`, Homebrew, `arigaio/atlas` Docker images, Kubernetes Operators, and Terraform providers. |
| **Pricing, Packaging & Monetization** | Open-core `MSA` split: Community source is `Apache-2.0`; default installers ship proprietary `EULA` binaries and gate `lint`/`down`/`rebase` plus `Atlas Cloud` (`Undisclosed` seat fees). |
| **Sales Motion & Adoption Loop** | PLG-to-enterprise funnel: developers install via `Homebrew` or `atlasgo.sh`, hit Pro walls on `migrate lint` or enterprise drivers, and run `atlas login`. |
| **Ecosystem, Partnerships & Moats** | Broad dialect matrix (`Snowflake`, `Oracle`, `Spanner` in Pro), `Atlas Cloud` Registry, IDE plugins, and `CI` drift-detection integrations. |
| **Retention, Expansion & Risks** | Default installers silently pull `EULA` binaries despite `Apache-2.0` GitHub SPDX tags; offline air-gapped teams reject `atlas login` checks and `Go`/`Docker` weight. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat checksum-verified, source-built `Apache-2.0` `Atlas Community` (`atlas version` verified) strictly as out-of-process `Interop` behind `AgentPolicyGate` and `Cedar` (`FF-DB-003`, `ADR-0001`, `ADR-0004`).
* **Zero-lock-in land-and-expand path:** Default Rust workspaces to zero-`Go`, zero-`Docker` plain versioned `SQL` migrations via `sqlx` offline (`ADR-0002`, `ADR-0005`, `ADR-0008`), and reject `atlasgo.sh`/`Homebrew`/`EULA` binaries in SBOM gates (`ADR-0006`).
* **Boundary messaging:** Keep `Atlas` strictly optional and block `atlas login` in `AirgapLocal` mode so core `VerificationEnvelope` gates never depend on paid `Atlas Pro` linting.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Deterministic `SQL` diffing between declarative schemas and live `PostgreSQL`, `MySQL`, `SQLite`, or `MariaDB` databases.
* Permissive `Apache-2.0` core when strictly built from the open-source Community tree.
* Clean versioned migration checksum tracking for `Git`-based schema workflows.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` (Community build only):** Runs strictly a source-built or checksum-verified `Apache-2.0` Community binary behind CLI boundaries, `AgentPolicyGate`, and `Cedar`—never `atlasgo.sh`, `Homebrew`, or `arigaio/atlas` `EULA` installers (`ADR-0001`, `ADR-0004`, `FF-DB-003`).
* **SBOM license rejection:** Non-Cargo SBOM gates block proprietary `EULA` `Atlas` binaries from release archives and offline packs (`ADR-0006`, `ADR-0007`).
* **Native Rust migrations default:** Sharbh databases and Rust targets use plain versioned `SQL` migrations via `sqlx` offline with zero `Go` or `Docker` (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No bundled or auto-downloaded Ariga `EULA`/`MSA` installers or `atlas login` cloud hooks.
* No reliance on proprietary `Atlas Pro` linting rules for core `VerificationEnvelope` gates.
* Solo offline sessions run completely without `Go`, `Docker`, or `Atlas`.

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
