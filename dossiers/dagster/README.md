# Dagster

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dagster-io/dagster](https://github.com/dagster-io/dagster) *(`dagster.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Python** + **TypeScript/JS** asset-oriented data orchestration platform (`python_modules/dagster`, `dagster-graphql`, `dagster-webserver`, `dagster-pipes`, `js_modules/`, `helm/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dagster** (`dagster-io/dagster`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dagster-io/dagster` | SPDX `Apache-2.0` | release `1.13.35` | stars `16,580` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dagster` and `dg` CLIs (`dg list components`, `dagster-cloud-cli`, `dagster-dg-cli`). |
| **TUI** | None | CLI output and logs; no full-screen TUI. |
| **Desktop GUI** | None | Browser-based `dagster-webserver` (`dagit`, `js_modules/`). |
| **IDE** | Partial | Ships `.mcp.json`, `CLAUDE.md`, `.claude`, `.vscode`, and `ty/` configs for agent-assisted authoring. |
| **Web** | Full | Self-hosted `dagster-webserver` GraphQL UI plus commercial Dagster Cloud. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Browser dashboard only. |
| **TV** | Partial | Asset-health observability UI usable on wallboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in MCP config:** Root repo ships `.mcp.json` alongside `CLAUDE.md`, `.claude`, `justfile`, and `ty/` directory configs.
* **GraphQL DoS cap (`1.13.35`):** `AssetNode.latestMaterializationByPartition` rejects requests loading more than `10,000` partitions across all assets, requiring batched `partitions` queries.
* **Presigned S3 URL leak fix (`1.13.34`):** Fixes a security issue in `dagster-cloud`, `dagster-cloud-cli`, `dagster-dg-cli`, and `dagster-rest-resources` where short-lived presigned Amazon S3 URLs could appear in logs.
* **Cross-language pipes:** `python_modules/dagster-pipes` lets external Rust, Go, or shell jobs emit structured asset metadata and logs back to Dagster.

---

## Core Concepts and Technical Mechanisms

* **Software-defined data assets:** Models pipelines as versioned asset graphs (`dagster`) rather than opaque task-only scripts, tracking materializations and partitions explicitly.
* **Decoupled monorepo modules (`python_modules/`):** Separates `dagster`, `dagster-graphql`, `dagster-webserver`, `dagit`, `dagster-pipes`, `dagster-cloud`, `automation`, and `libraries`.
* **External execution via `dagster-pipes`:** Bridges non-Python compute processes (Rust, containers, Kubernetes) cleanly into Dagster asset lineage.
* **DB query optimization (`1.13.33`):** Reduces database queries per run during asset backfill ticks and stops reloading full run objects after most status transitions.
* **Helm and K8s readiness:** Ships first-party `helm/` charts, `azure-pipelines.yml`, `.buildkite`, and `integration_tests/`.
* **Why Sharbh uses it as Interop:** Sharbh orchestrates coding agents natively in pure Rust (`srxd`, `srx-xtask`) and invokes Dagster (`Apache-2.0`) strictly as optional `Interop` for repos that manage Python data-asset pipelines.

```mermaid
flowchart LR
    Assets["Target Repo (dagster / dg)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop (dagster-pipes)"| Dag["Dagster 1.13.35 (Apache-2.0)"]
    Dag --> Gql["dagster-graphql (10k Partition Cap)"]
    Gql --> UI["dagster-webserver / Backfills"]
```

---

## Release Notes and Feature Evolution

* **`1.13.35` (`2026-12-18`, pushed `2026-12-22`, `16,580` stars, `Apache-2.0`):** Enforces a `10,000`-partition limit on GraphQL `AssetNode.latestMaterializationByPartition` queries across assets.
* **`1.13.34` (`2026-12-15`):** Security fix preventing short-lived presigned S3 URLs from leaking into logs across `dagster-cloud`, `dagster-cloud-cli`, `dagster-dg-cli`, and `dagster-rest-resources`; adds token last-used timestamps in UI.
* **`1.13.33` (`2026-12-10`):** Reduces DB queries per run on asset backfill ticks, avoids redundant run reloads after status changes, and updates `dg list components`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Monorepo layout:** `python_modules/` (`automation`, `dagit`, `dagster-cloud`, `dagster-graphql`, `dagster-pipes`, `dagster-test`, `dagster-webserver`, `dagster`, `libraries`), `js_modules/`, `helm/`, `config/`, `justfile`, `.mcp.json`, and `pyproject.toml`.
* **Governance docs:** Ships `RUN_API_SPECIFICATION.md`, `RUN_API_IMPLEMENTATION_PLAN.md`, `CHANGES.md`, and `MIGRATION.md`.

---

## Developer Workflow Analysis

1. **Provision isolated venv:** Operator installs `dagster` and `dg` inside a repo-local Python environment outside Sharbh core.
2. **Inspect asset graph:** Engineer uses `dg list components` or `dagster-webserver` to validate assets and partitions locally.
3. **Test safely in sandbox:** Sharbh runs asset checks and dry-runs inside `srx-sandbox` without exposing cloud credentials or presigned URLs in logs.
4. **Integrate external Rust steps:** Optional `dagster-pipes` lets external Rust jobs report materialization metadata back into Dagster deployments.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,580` stars on `dagster-io/dagster` (`Apache-2.0`), release `1.13.35`.
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Presigned S3 URL log leak (`1.13.34`):** Recent fix across four Dagster packages demonstrates why structured secret/URL redaction matters in pipeline logs.
* **GraphQL amplification risk (`1.13.35`):** Unbounded `latestMaterializationByPartition` queries previously loaded excessive partition records before the `10,000`-partition cap landed.
* **Heavy multi-language monorepo:** Combines Python modules, `js_modules/`, `helm/`, and cloud clients, creating large install and CI footprints.
* **User pain points:** Complex upgrade path across `dagit` -> `dagster-webserver` / `dg`; steep asset/partition mental model for small scripts.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`16,580` stars), asset-centric lineage model, `dagster-pipes` cross-language bridge, fast security patching (`1.13.34`), GraphQL DoS cap (`1.13.35`), and `.mcp.json` agent readiness.
* **Weaknesses:** Heavy Python + JS + Helm footprint; complex mental model for simple task graphs; historical secret-URL logging exposure (`1.13.34`).
* **Opportunities:** Clean `Apache-2.0` `Interop` target where Sharbh's pure-Rust tasks can plug into existing Dagster asset graphs via `dagster-pipes`.
* **Threats:** Competes with `prefect` (`Apache-2.0`) and `temporal` (`MIT`) for orchestration mindshare.

---

## Competitive Positioning and TCO

| Dimension | Dagster (`1.13.35`) | Sharbh Orchestrator (`srxd` / `srx-xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Abstraction | Software-defined data assets | Multi-agent CoW worktree DAG |
| Runtime | Python + `js_modules` + Helm | Pure Rust (`Edition 2024`) |
| Secret log hygiene | Patched S3 URL leak (`1.13.34`) | Built-in secret scrubbing default |
| Query safety | `10,000`-partition GraphQL cap | Bounded local audit queries |
| Role in Sharbh | Optional data-asset `Interop` | First-party coding-agent engine |

* **Operational TCO:** Keeps Sharbh's core free of Python/JS/Helm orchestrators while supporting enterprise data teams through optional `Interop` and `dagster-pipes`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants asset-centric lineage, backfill efficiency (`1.13.33`), and local `dagster-webserver` inspection.
* **Security team:** Wants patched `1.13.34+` secret-URL redaction, token last-used visibility, and GraphQL partition caps (`1.13.35`).
* **Platform operator:** Wants `helm/` deployments and `dagster-pipes` for running non-Python jobs safely.
* **Switching costs:** Medium to high for large production asset graphs; zero for Sharbh core because Dagster stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Dagster (`1.13.35`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stale API token reused silently | Surface token last-used (`1.13.34+`) + pin scopes |
| **Tampering** | Malicious asset code runs during test | Isolate execution strictly inside `srx-sandbox` |
| **Repudiation** | Ad-hoc backfill lacks provenance | Record run ID + tag in `srx-audit.db` |
| **Information Disclosure** | Presigned S3 URL logged (`1.13.34` class) | Scrub URLs/tokens; require `1.13.34+` floor |
| **Denial of Service** | Unbounded GraphQL partition query | Keep `1.13.35+` `10,000`-partition cap active |
| **Elevation of Privilege** | Cloud CLI uses ambient host IAM creds | Deny ambient cloud creds in untrusted runs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Outdated CLI (< `1.13.34`) logs S3 URL | Temporary bucket leak | High | Version probe + log scan | Enforce `1.13.34+` floor and redact stdout |
| GraphQL query requests > `10,000` partitions | Request rejected (`1.13.35`) | Low | GraphQL error | Batch `partitions` queries per upstream note |
| Backfill DB contention slows runs | Stalled pipeline | Medium | Run latency metric | Upgrade to `1.13.33+` reduced-query path |
| Heavy Python+JS setup stalls laptop | Poor local DX | Low | Resource check | Keep Dagster optional outside Sharbh core |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data platform engineers, analytics engineering teams, and enterprises managing complex partitioned data assets and ML pipelines. |
| **Positioning & Messaging** | Markets asset-oriented data orchestration (`dagster.io`, `1.13.35`) emphasizing lineage, observability, and software-engineering rigor under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `dagster-io/dagster` (`16,580` stars, `1.13.35`), PyPI, `helm/`, Docker images, and Dagster Cloud SaaS. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` self-hosted orchestrator (`$0`) paired with commercial Dagster Cloud tiers. Pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led adoption via `dg` CLI and local asset UI, expanding into Kubernetes/Helm deployments and enterprise Dagster Cloud governance. |
| **Ecosystem, Partnerships & Moats** | Asset-graph abstraction, `dagster-pipes` polyglot integration, `.mcp.json` agent configs, and enterprise security polish (`1.13.34`–`1.13.35`). |
| **Retention, Expansion & Risks** | Complex monorepo/runtime footprint (`python_modules`, `js_modules`, `helm`) and competition from `prefect` and `temporal` shape adoption trade-offs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external Dagster repos optionally via `srx-sandbox` and `dagster-pipes` without pulling Python/JS/Helm orchestrators into Sharbh core.
* **Zero-lock-in land-and-expand path:** Let data teams keep existing Dagster assets while Sharbh orchestrates coding agents natively in pure-Rust `srxd` with `srx-audit.db` receipts.
* **Boundary messaging:** Require `1.13.34+` / `1.13.35+` patch floors for S3 URL redaction and GraphQL partition caps, and strip ambient cloud credentials (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Dagster Effective Today

* Combines `Apache-2.0` software-defined asset lineage (`16,580` stars, `1.13.35`), `dagster-pipes` cross-language execution, Helm deployments, `.mcp.json` agent readiness, and responsive security/DoS fixes (`1.13.34`–`1.13.35`).

### How Sharbh Outperforms or Uses It

* **Optional data-asset `Interop`:** Runs tests and dry-runs for external Dagster repos inside `srx-sandbox` and integrates cleanly with `dagster-pipes`.
* **Pure-Rust agent DAGs:** Keeps coding-agent orchestration lightweight inside `srxd`/`srx-xtask` with zero Python, JS, or Helm overhead.
* **Built-in secret scrubbing:** Redacts presigned URLs and tokens from stdout/logs unconditionally across every tool invocation.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing presigned cloud URLs to leak into CLI or server logs (`1.13.34` class).
* Shipping unbounded GraphQL queries lacking hard result caps (`1.13.35` fix).
* Requiring Python, Node.js, and Helm stacks for local developer-agent workflows.

---

## Primary Sources

* [dagster-io/dagster Repository (Apache-2.0)](https://github.com/dagster-io/dagster)
* [Dagster Official Website](https://dagster.io)
* [Dagster `1.13.35` Release Notes](https://github.com/dagster-io/dagster/releases/tag/1.13.35)
* [Dagster `1.13.34` Release Notes](https://github.com/dagster-io/dagster/releases/tag/1.13.34)

---

## Cross-References

* [Prefect Dossier](../prefect/README.md)
* [Temporal Dossier](../temporal/README.md)
* [just Dossier](../just/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
