# Grafana

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [grafana/grafana](https://github.com/grafana/grafana) *(`grafana.com`)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** *(excluded from source, template, schema, and runtime linkage; `LICENSE`)*
* **Language / Stack:** **Go** (`go 1.27.5`) + **TypeScript/React** observability and dashboarding platform (`apps/`, plugins, alerting, Explore)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Grafana** (`grafana/grafana`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/grafana` | SPDX `AGPL-3.0` | release `v13.4.1` | stars `78,698` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `grafana` server and `grafana cli` plugin/admin utility. |
| **TUI** | None | Browser-first web UI only. |
| **Desktop GUI** | None | Self-hosted web server or Grafana Cloud. |
| **IDE** | Partial | Root repo ships `.claude`, `.vscode`, `.zed`, `AGENTS.md`, `CLAUDE.md`, and `AI_POLICY.md`. |
| **Web** | Full | Rich dashboard, alerting, Explore, and plugin console. |
| **Mobile** | Partial | Separate mobile companion apps for Grafana Cloud/on-call alerts. |
| **Tablet** | Partial | Responsive browser dashboards. |
| **TV** | Full | Widely used playlist/kiosk wallboard display mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `AGPL-3.0` exclusion:** Relicensed to `AGPL-3.0`; zero source, dashboard JSON templates, schemas, or plugin runtime may enter Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Major December `2026` security wave (`v13.4.1` / `v13.3.4`):** Both releases on `2026-12-22` simultaneously patched multiple CVEs (`CVE-2026-110329`, `CVE-2026-111006`, `CVE-2026-111023`, `CVE-2026-119063`, `CVE-2026-130388`, `CVE-2026-130389`, `CVE-2026-130404`).
* **Modular Go `apps/` layout (`go.mod`):** Splits `advisor`, `alerting/alertenrichment`, `alerting/alertrulequality`, `alerting/notifications`, `alerting/rules`, and `annotation` under `go 1.27.5`.
* **No vendor embedding:** Users running external Grafana independently can consume Sharbh's open OTLP/Prometheus feeds without Sharbh linking Grafana code.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Grafana:** Strong network copyleft **`AGPL-3.0`** forbids copying source, schemas, templates, or runtime linkage inside Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Unified multi-backend visualization:** Queries `Prometheus`, `ClickHouse`, `Loki`, `Tempo`, `SQL`, and dozens of data-source plugins through one browser dashboard canvas.
* **Alerting & annotation engine:** Evaluates alert rules across heterogeneous sources with notification routing and incident annotations.
* **Plugin ecosystem surface:** Dynamic backend/frontend plugins expand capabilities rapidly while introducing substantial supply-chain and CVE surface (such as `CVE-2026-110329`).
* **Heavy `Go` + `React` monorepo:** Combines `go 1.27.5` microservices/modules with a massive `TypeScript`/`Node` frontend, far beyond local ADE budgets.
* **Clean-room `MIT` alternative in Sharbh:** Build native pure-Rust observability panes inside `srx-ui`/`srx-tui` (`srx diag top`) driven by `srxd` over open `OTLP` and `Prometheus` wire standards — zero `AGPL-3.0` code.

```mermaid
flowchart LR
    Daemon["srxd Open OTLP / Metrics (MIT)"] --> Native["Clean-Room srx-ui / srx-tui Panes"]
    Daemon -.->|"Open Standard Wire Format Only"| Ext["External Monitoring Stack (User-Owned)"]
```

---

## Release Notes and Feature Evolution

* **`v13.4.1` (`2026-12-22`, pushed `2026-12-23`, `78,698` stars, `AGPL-3.0`):** Security patch release fixing `CVE-2026-110329`, `CVE-2026-111006`, `CVE-2026-119063`, `CVE-2026-130388`, `CVE-2026-130389`, and `CVE-2026-130404`.
* **`v13.3.4` (`2026-12-22`):** Synchronized security patch release fixing `CVE-2026-110329`, `CVE-2026-111023`, `CVE-2026-119063`, `CVE-2026-130388`, `CVE-2026-130389`, and `CVE-2026-130404`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/grafana/grafana`, `go 1.27.5`, `LICENSE` (`AGPL-3.0`).
* **Workspace packages:** `./apps/advisor`, `./apps/alerting/*`, `./apps/annotation` plus TypeScript frontend.
* **Governance docs:** `AGENTS.md`, `CLAUDE.md`, `AI_POLICY.md`, `.policy.yml`, `CHANGELOG.md`.

---

## Developer Workflow Analysis

1. **Enforce clean-room exclusion:** Block all `AGPL-3.0` Grafana source, templates, and schemas from entering Sharbh core repositories.
2. **Emit open standards only:** Export standard OTLP and Prometheus `/metrics` formats so operators keep full choice of external dashboards.
3. **Build native lightweight panes:** Surface agent RSS, VRAM, RPC, and trace views directly inside `srx-ui` and `srx-tui` (`<30 MB` TUI budget).
4. **Patch-floor awareness:** Note `v13.4.1+` / `v13.3.4+` if documenting external SRE integrations with user-owned Grafana instances.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `78,698` stars on `grafana/grafana` (`AGPL-3.0`), release `v13.4.1`.
* **Runtime footprint:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Heavy recurring CVE cadence (`v13.4.1` / `v13.3.4`):** Six+ simultaneous CVEs patched on `2026-12-22` highlight the broad attack surface of a large Go + React + plugin web server.
* **`AGPL-3.0` network copyleft:** Linking, bundling, or modifying Grafana source inside a permissive `MIT` SaaS/ADE triggers copyleft disclosure obligations.
* **Plugin supply-chain risk:** Unsigned or third-party data-source plugins execute code directly inside the server context with access to stored backend credentials.
* **User pain points:** Heavy operational footprint for solo developers; complex SSO/RBAC and plugin upgrades; license transition concerns (`Apache-2.0 -> AGPL-3.0`).

---

## SWOT Analysis

* **Strengths:** Dominant dashboard UX (`78,698` stars), universal data-source plugin ecosystem, playlist/kiosk wallboard mode, and huge community mindshare.
* **Weaknesses:** **`AGPL-3.0` copyleft** disqualifies code/template reuse in `MIT` core; frequent multi-CVE patch batches (`2026-12-22`); heavy Go + React server footprint.
* **Opportunities:** Sharbh emits open OTLP/Prometheus standards while delivering a fast, native `MIT` observability pane inside the ADE.
* **Threats:** Managed cloud dashboards and lightweight native ADE telemetry panes reduce self-hosted Grafana demand for developer workflows.

---

## Competitive Positioning and TCO

| Dimension | Grafana (`v13.4.1`) | Sharbh Observability (`srx-ui` / `srx-tui`) |
| --- | --- | --- |
| Primary license | **`AGPL-3.0` (Disqualified)** | Clean-room `MIT` core |
| Runtime | Go (`1.27.5`) + React + Node | Pure Rust (`Edition 2024`) |
| Code reuse in Sharbh | Zero (excluded) | First-party `MIT` code |
| Wire protocol | Consumes Prom/OTLP/SQL | Emits standard OTLP / `/metrics` |
| CVE surface | `6+` CVEs in `v13.4.1` | Minimal zero-plugin core |
| Workstation footprint | Server + browser | Embedded `<30 MB` TUI / GPU UI |

* **Operational TCO:** Avoids `AGPL-3.0` legal exposure, Node/Go server operations, and monthly multi-CVE web-server patching inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / observability operator:** Wants rich multi-source dashboards, alerting, and wallboard views across production clusters.
* **Legal / compliance team:** Wants strict zero-linkage exclusion of `AGPL-3.0` code, schemas, and dashboard JSON from Sharbh's `MIT` codebase.
* **Software engineer:** Wants instant local agent/RSS/VRAM observability inside the ADE without booting a web stack.
* **Switching costs:** High for large dashboard estates; zero for Sharbh core because Sharbh emits standard OTLP/Prometheus wire formats.

---

## STRIDE Threat Model

| Category | Risk in Grafana (`v13.4.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | SSO/auth bypass CVE class | Use native signed IPC in Sharbh |
| **Tampering** | `AGPL-3.0` code leaks into `MIT` repo | Enforce strict CI license exclusion |
| **Repudiation** | Dashboard/alert edits lack Git review | Keep Sharbh configs versioned in repo |
| **Information Disclosure** | Data-source creds exposed via plugin | Zero third-party server plugins in core |
| **Denial of Service** | Heavy web server & query fan-out | Lightweight pure-Rust local panes |
| **Elevation of Privilege** | Recurring multi-CVE web batches | Eliminate embedded Grafana server |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` asset copied into Sharbh | License breach | Critical | CI license scan | Hard-block Grafana source/templates |
| User runs unpatched `< v13.4.1` | 6+ known CVEs | Critical | Advisory note | Document `v13.4.1+` floor externally |
| Heavy Go+React stack added locally | High idle RSS | Medium | Budget check | Keep pure-Rust native ADE panes |
| Malicious plugin reads backend creds | Secret leak | Critical | Architecture ban | Zero embedded Grafana plugin runtime |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE teams, platform engineers, and enterprises visualizing metrics, logs, traces, and SLOs across multi-cloud stacks. |
| **Positioning & Messaging** | Markets the open and composable observability platform (`grafana.com`, `v13.4.1`) unifying dashboards, alerting, and LGTM stacks. |
| **Distribution & Acquisition Channels** | Distributed via `grafana/grafana` (`78,698` stars), Helm charts, Docker, OS packages, and Grafana Cloud SaaS. |
| **Pricing, Packaging & Monetization** | `AGPL-3.0` OSS server (`$0`) paired with commercial Grafana Cloud and Enterprise tiers. Exact ARR and enterprise pricing are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Massive open-core PLG funnel: teams deploy OSS Grafana over Prometheus and upgrade to Grafana Cloud for scale, SSO, and support. |
| **Ecosystem, Partnerships & Moats** | Unmatched dashboard/plugin ecosystem, LGTM suite (Loki/Tempo/Mimir), and dominant `78,698`-star brand equity. |
| **Retention, Expansion & Risks** | Huge dashboard stickiness; `AGPL-3.0` copyleft blocks permissive embedding and drives cloud-vendor friction. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship lightweight native pure-Rust `MIT` observability panes (`srx diag top`, `srx-ui`) with zero `AGPL-3.0` code, Node/Go server overhead, or plugin CVE sprawl.
* **Migration path to pure-Rust MIT Sharbh:** Emit open OTLP and Prometheus `/metrics` wire formats so teams keep full dashboard freedom without lock-in.
* **Auditability & governance counter-messaging:** Guarantee zero `AGPL-3.0` exposure inside `MIT` core and avoid recurring web-server CVE batches (`v13.4.1` patched `6+` CVEs in one day, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Grafana Effective Today

* Sets the industry benchmark for composable observability dashboards (`78,698` stars, `v13.4.1`), kiosk wallboards, alerting, and multi-backend plugins.

### How Sharbh Outperforms or Uses It

* **Zero `AGPL-3.0` linkage:** Keeps Sharbh's codebase 100% clean-room `MIT` while emitting open OTLP and Prometheus wire standards.
* **Native ADE telemetry:** Renders instant per-worker RSS, VRAM, and RPC diagnostics inside `srx-ui` and `<30 MB` `srx-tui`.
* **Minimal attack surface:** Avoids embedding a massive Go + React + plugin web server.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing inside a permissive `MIT` ADE core.
* Large recurring multi-CVE web-server security patch batches (`v13.4.1`).
* Requiring heavy external web stacks for local developer diagnostics.

---

## Primary Sources

* [grafana/grafana Repository (AGPL-3.0)](https://github.com/grafana/grafana)
* [Grafana Official Website](https://grafana.com)
* [Grafana `v13.4.1` Release Notes](https://github.com/grafana/grafana/releases/tag/v13.4.1)
* [Grafana `v13.3.4` Release Notes](https://github.com/grafana/grafana/releases/tag/v13.3.4)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Vector Dossier](../vector/README.md)
* [bottom Dossier](../bottom/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
