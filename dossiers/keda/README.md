# KEDA

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kedacore/keda](https://github.com/kedacore/keda) *(`keda.sh`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) Kubernetes Event-Driven Autoscaling operator and metrics API server (`apis/`, `cmd/`, `config/`, `controllers/`, `pkg/`, `schema/`, `tests/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KEDA** (`kedacore/keda`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kedacore/keda` | SPDX `Apache-2.0` | release `v2.21.2` | stars `10,795` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Controlled via `kubectl`, Helm, and Kubernetes CRDs (`ScaledObject`, `ScaledJob`, `TriggerAuthentication`). |
| **TUI** | None | Standard CRD status inspection via `kubectl` or `k9s`. |
| **Desktop GUI** | None | Headless Kubernetes operator. |
| **IDE** | Partial | JSON Schema manifests under `schema/` assist YAML validation in editors. |
| **Web** | None | No built-in web UI in core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Restricted secret access flag (`v2.21.2`):** `KEDA_RESTRICT_SECRET_ACCESS=true` intends to block cross-namespace Secret reads, though `GHSA-cq2x-jhr2-mfr4` bypassed it for the KEDA namespace before `v2.21.2`.
* **Security release warning (`v2.21.2`):** Each of the three fixes in `v2.21.2` changes behavior for some existing configurations (MySQL `allowAllFiles=true`, restricted secret access, and internal gRPC CA trust).
* **Go dependency hygiene (`go.mod`):** Targets `go 1.27.5`, explicitly excludes unused `go-chi/chi/v5 v5.2.3` from scanner noise, and replaces `nexus-proto-annotations v0.1.0` for missing license metadata.
* **No embedded cluster runtime:** Sharbh keeps KEDA strictly external Kubernetes `Interop` and never embeds operator controllers.

---

## Core Concepts and Technical Mechanisms

* **Event-driven CRDs (`apis/`, `config/`):** Extends Kubernetes with `ScaledObject`, `ScaledJob`, `TriggerAuthentication`, `ClusterTriggerAuthentication`, and `CloudEventSource`.
* **Scale-to-zero controller (`controllers/`):** Activates and deactivates Deployments, StatefulSets, or custom scale targets based on external queue, stream, or metric triggers.
* **External Metrics API server (`cmd/`):** Serves HPA-compatible external metrics over an internal gRPC bridge connecting the operator and metrics server.
* **Event scalers (`pkg/`):** Ships dozens of integrations (including MySQL, Kafka, cloud queues, and HTTP/CloudEvents) behind a uniform scaler interface.
* **Admission webhooks:** Validates CRD fields and prevents unsafe resource collisions before etcd persistence.
* **MySQL scaler file-read fix (`v2.21.2`, `GHSA-g2j2-cwr8-7p65`):** Blocks `allowAllFiles=true` in MySQL `connectionString` values that let a rogue MySQL server read arbitrary operator files, including its ServiceAccount token.
* **Restricted secret access fix (`v2.21.2`, `GHSA-cq2x-jhr2-mfr4`):** Closes a bypass where, even with `KEDA_RESTRICT_SECRET_ACCESS=true`, a `TriggerAuthentication` in any namespace could read Secrets from the KEDA operator namespace.
* **Metrics Service gRPC mTLS fix (`v2.21.2`, `GHSA-3873-j865-m24m`):** Stops the internal gRPC channel between operator and metrics server from trusting certificates issued by any CA in the system certificate store.
* **Related CRD isolation advisories:** `GHSA-2888-9c3p-wjq9` (cross-namespace `CloudEventSource` receipt), `GHSA-gr7g-84gh-82fg` (paused `ScaledObject` deleting unrelated HPA via `horizontalPodAutoscalerConfig.name`), and `GHSA-637c-6jxx-4rwm` / `CVE-2026-77524` (critical namespace-admin to cluster-admin escalation via `TriggerAuthentication`).
* **Why Sharbh uses it as Interop:** Sharbh reviews and audits KEDA CRDs offline inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), requiring `v2.21.2+` and flagging dangerous scaler strings or cross-namespace bindings before `kubectl apply`.

```mermaid
flowchart LR
    CRD["ScaledObject / TriggerAuthentication YAML"] --> Audit["Sharbh srx-verify + srx-policy (Offline Audit)"]
    Audit -.->|"Require v2.21.2+, Flag allowAllFiles"| KEDA["KEDA v2.21.2 Operator (Apache-2.0)"]
    KEDA --> HPA["Kubernetes HPA + Scale-to-Zero Targets"]
```

---

## Release Notes and Feature Evolution

* **`v2.21.2` (`2026-12-16`, pushed `2026-12-23`, `10,795` stars, `1,642` forks, `Apache-2.0`):** Security release patching MySQL scaler `allowAllFiles=true` arbitrary file read (`GHSA-g2j2-cwr8-7p65`), `KEDA_RESTRICT_SECRET_ACCESS=true` KEDA-namespace Secret read (`GHSA-cq2x-jhr2-mfr4`), and Metrics Service gRPC mTLS system CA pool pollution (`GHSA-3873-j865-m24m`).
* **`v2.21.1` (`2026-11-15`) and `v2.21.0` (`2026-09-23`):** Earlier `2.21.x` releases; note `v2.21` requires reviewing the official migration guide when upgrading from `2.20.x` or older.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/kedacore/keda/v2`, `go 1.27.5`, `exclude github.com/go-chi/chi/v5 v5.2.3`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.devcontainer/`, `apis/`, `cmd/`, `config/`, `controllers/`, `hack/`, `images/`, `pkg/`, `schema/`, `tests/`, `tools/`, `version/`.
* **Configuration surface:** Helm operator flags (`KEDA_RESTRICT_SECRET_ACCESS=true`, watch namespaces, admission webhooks), JSON schemas in `schema/`, and CRD specs.
* **Keybindings:** None (CRD/API-driven operator).

---

## Developer Workflow Analysis

1. **Audit CRDs offline first:** Validate `ScaledObject`, `ScaledJob`, and `TriggerAuthentication` manifests inside `srx-sandbox` against `schema/` before cluster deployment.
2. **Block dangerous scaler options:** Flag `allowAllFiles=true` in MySQL connection strings (`GHSA-g2j2-cwr8-7p65`) and unreviewed `ClusterTriggerAuthentication` references.
3. **Require `v2.21.2+`:** Reject older KEDA targets in production readiness checks where non-admins can create `ScaledObject` or `TriggerAuthentication` resources.
4. **Verify HPA ownership names:** Review `horizontalPodAutoscalerConfig.name` on paused `ScaledObject` manifests (`GHSA-gr7g-84gh-82fg`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,795` stars and `1,642` forks on `kedacore/keda` (`Apache-2.0`), release `v2.21.2`.
* **Scale-to-zero latency and operator RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-637c-6jxx-4rwm` / `CVE-2026-77524` (Critical, `2026-09-23`):** Privilege escalation from namespace admin to cluster admin via KEDA `TriggerAuthentication`.
* **`GHSA-g2j2-cwr8-7p65` (High, `2026-12-16`):** MySQL scaler `connectionString` with `allowAllFiles=true` lets a remote MySQL server read files from the KEDA operator, including its ServiceAccount token.
* **`GHSA-cq2x-jhr2-mfr4` (`v2.21.2` fix):** Even with `KEDA_RESTRICT_SECRET_ACCESS=true`, a `TriggerAuthentication` in any namespace could read Secrets from the KEDA namespace.
* **`GHSA-3873-j865-m24m` (Medium, `2026-12-11`):** Metrics Service gRPC mTLS client auth bypass via system CA pool pollution.
* **`GHSA-2888-9c3p-wjq9` (Medium, `2026-12-15`):** Namespaced `CloudEventSource` receives CloudEvents from other namespaces.
* **`GHSA-gr7g-84gh-82fg` (Medium, `2026-12-08`):** Paused `ScaledObject` can delete an unrelated `HorizontalPodAutoscaler` via `horizontalPodAutoscalerConfig.name`.
* **User pain points:** Frequent high-impact multi-tenant RBAC/Secret advisories inside a cluster-wide operator; breaking behavior shifts inside security patches; debugging external metric adapters.

---

## Architectural Trade-offs and Limitations

* **Centralized scaler operator vs. tenant blast radius:** Running dozens of database/queue client drivers inside one privileged operator concentrates attack surface (for example MySQL `allowAllFiles=true` reading the operator ServiceAccount token).
* **System CA trust pitfall:** Merging internal gRPC mTLS trust roots with the OS CA store breaks mutual TLS authentication invariants (`GHSA-3873-j865-m24m`).
* **External cluster scope:** Sharbh treats KEDA strictly as optional Kubernetes `Interop` and does not embed autoscaling operators inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated Kubernetes autoscaler (`10,795` stars, `1,642` forks, `Apache-2.0`) with broad event scalers and scale-to-zero. | High multi-tenant operator blast radius shown by `CVE-2026-77524` and three `v2.21.2` security fixes. |
| Fast security response (`v2.21.2`) and JSON schemas (`schema/`) for offline CRD validation. | Security fixes require migration reviews; central operator holds Secret and ServiceAccount privileges. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh offline CRD linting (`srx-verify`, `srx-policy`) catches unsafe scaler strings and `TriggerAuthentication` scopes early. | Serverless/Knative and cloud-managed autoscalers reduce self-managed operator maintenance. |
| Stricter workload-identity auth replaces cross-namespace Secret reads. | Multi-tenant platforms hesitate to grant cluster-wide CRD creation after repeated RBAC/Secret advisories. |

* **Strategic takeaway:** Keep KEDA strictly external `Apache-2.0` `Interop`, require `v2.21.2+`, and lint `ScaledObject`/`TriggerAuthentication` manifests before apply.

---

## Competitive Positioning and TCO

| Dimension | KEDA (`v2.21.2`) | Native Kubernetes HPA | Sharbh Policy Gate (`srx-policy`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.27.5`) operator + metrics server | Built into kube-controller-manager | Pure Rust (`Edition 2024`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pods) | Built into control plane | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted in cluster | Built into cluster | Fail-closed local-first default |
| Extensibility | External scalers + `CloudEventSource` | Custom Metrics API | `Cedar` manifest checks + `srx-verify` |

* **Operational TCO:** Delivers event-driven scale-to-zero savings for batch/queue workloads, provided platform teams patch promptly and restrict CRD creation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / SRE engineer:** Wants event-driven autoscaling and scale-to-zero across queues and jobs with safe tenant isolation.
* **Security engineer:** Wants proof that clusters run `v2.21.2+`, block `allowAllFiles=true`, pin internal mTLS CAs, and prevent cross-namespace Secret reads.
* **Application developer:** Wants validated `ScaledObject` YAML checked locally before opening a GitOps PR.
* **Switching costs:** Low when replacing simple CPU/memory HPAs; moderate for fleets relying on dozens of custom `ScaledJob` and `TriggerAuthentication` bindings.

---

## STRIDE Threat Model

| Category | Risk in KEDA (`v2.21.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Metrics gRPC mTLS accepts any system CA (`GHSA-3873-j865-m24m`) | Require `v2.21.2+` and pinned internal CA checks |
| **Tampering** | Paused `ScaledObject` deletes unrelated HPA (`GHSA-gr7g-84gh-82fg`) | Audit `horizontalPodAutoscalerConfig.name` before apply |
| **Repudiation** | Ad-hoc CRD apply bypasses GitOps review | Record manifest checks and approvals in `srxd` |
| **Information Disclosure** | MySQL `allowAllFiles=true` reads operator token (`GHSA-g2j2-cwr8-7p65`) | Block `allowAllFiles=true` via `srx-policy` / `srx-verify` |
| **Denial of Service** | Cross-namespace CloudEvent flood (`GHSA-2888-9c3p-wjq9`) | Validate namespace scoping on `CloudEventSource` |
| **Elevation of Privilege** | Namespace admin to cluster admin (`CVE-2026-77524`) + Secret bypass (`GHSA-cq2x-jhr2-mfr4`) | Flag `ClusterTriggerAuthentication` and cross-namespace refs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| MySQL `allowAllFiles=true` token exfil | Critical | Medium | KEDA operator SA token | Manifest lint (`srx-verify`) | Upgrade to `v2.21.2+`; rotate SA token |
| `TriggerAuthentication` cluster escalation (`CVE-2026-77524`) | Critical | Medium | Full cluster takeover | RBAC + CRD audit | Patch + restrict CRD creation |
| Cross-namespace Secret read (`GHSA-cq2x-jhr2-mfr4`) | High | Medium | KEDA-namespace Secrets | Version probe + lint | Upgrade to `v2.21.2+` |
| Paused `ScaledObject` deletes wrong HPA | Medium | Low | Unrelated workload outage | Pre-apply diff review | Fix HPA name + restrict pauses |
| Metrics gRPC trusts arbitrary system CA | Medium | Low | Internal spoofed metrics | TLS config check | Upgrade to `v2.21.2+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams, SREs, and FinOps-conscious Kubernetes operators running bursty queue, batch, and serverless workloads. |
| **Positioning & Messaging** | Markets Kubernetes Event-Driven Autoscaling (`keda.sh`, `v2.21.2`) with scale-to-zero support under CNCF Graduated `Apache-2.0` governance. |
| **Distribution & Acquisition Channels** | Distributed via `kedacore/keda` (`10,795` stars), Helm charts, OperatorHub, and managed cloud Kubernetes addons. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial autoscaling add-ons report `Undisclosed` revenue and ARR. |
| **Sales Motion & Adoption Loop** | Cost-and-latency-driven bottom-up pull: teams adopt KEDA when built-in CPU/memory HPAs cannot scale on queue depth or to zero. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated trust, `10,795`-star community, huge scaler catalog, and cloud-vendor integrations. |
| **Retention, Expansion & Risks** | Deep `ScaledObject`/`ScaledJob` GitOps embedding; repeated multi-tenant security advisories require strong admission guardrails. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat KEDA strictly as optional external `Apache-2.0` Kubernetes `Interop` with zero operator code bundled in Sharbh.
* **Zero-lock-in land-and-expand path:** Run offline JSON Schema and `srx-policy` (`Cedar`) checks on `ScaledObject` and `TriggerAuthentication` manifests inside `srx-sandbox`.
* **Boundary messaging:** Mandate `v2.21.2+` when checking clusters, block `allowAllFiles=true`, and human-gate `ClusterTriggerAuthentication` and cross-namespace bindings (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KEDA Effective Today

* Leads CNCF-graduated Kubernetes event-driven autoscaling (`10,795` stars, `Apache-2.0`, `v2.21.2`) with scale-to-zero controllers, dozens of scalers, and `schema/` validation manifests.

### 2. How Sharbh Outperforms or Uses It

* **Offline CRD security gate:** Checks `ScaledObject`, `ScaledJob`, and `TriggerAuthentication` YAML inside `srx-sandbox` (`srx-verify`, `srx-policy`) before cluster apply.
* **Version and flag enforcement:** Flags deployments older than `v2.21.2`, MySQL `allowAllFiles=true` strings, and cross-namespace Secret or HPA collision risks.
* **Pure-Rust local boundary:** Leaves the Go operator and metrics API server outside Sharbh's `srxd` runtime (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing external database/queue drivers and ServiceAccount tokens inside one multi-tenant operator trust domain.
* Merging internal mTLS verification roots with broad OS system CA stores (`GHSA-3873-j865-m24m`).
* Allowing unreviewed cross-namespace `TriggerAuthentication` or `CloudEventSource` bindings.

---

## Primary Sources

* [kedacore/keda Repository (Apache-2.0)](https://github.com/kedacore/keda)
* [KEDA Official Website](https://keda.sh)
* [KEDA `v2.21.2` Release Notes](https://github.com/kedacore/keda/releases/tag/v2.21.2)
* [GHSA-g2j2-cwr8-7p65 (MySQL `allowAllFiles` File Read)](https://github.com/kedacore/keda/security/advisories/GHSA-g2j2-cwr8-7p65)
* [GHSA-3873-j865-m24m (Metrics Service mTLS Bypass)](https://github.com/kedacore/keda/security/advisories/GHSA-3873-j865-m24m)
* [GHSA-2888-9c3p-wjq9 (`CloudEventSource` Isolation)](https://github.com/kedacore/keda/security/advisories/GHSA-2888-9c3p-wjq9)
* [GHSA-gr7g-84gh-82fg (Paused `ScaledObject` HPA Delete)](https://github.com/kedacore/keda/security/advisories/GHSA-gr7g-84gh-82fg)
* [GHSA-637c-6jxx-4rwm / CVE-2026-77524 (`TriggerAuthentication` Escalation)](https://github.com/kedacore/keda/security/advisories/GHSA-637c-6jxx-4rwm)

---

## Cross-References

* [K3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
