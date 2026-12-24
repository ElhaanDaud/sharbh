# Strimzi

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [strimzi/strimzi-kafka-operator](https://github.com/strimzi/strimzi-kafka-operator) *(`strimzi.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Java** Kubernetes operator for Apache Kafka `4.4.0` (`api/`, `certificate-issuer/`, `cluster-operator/`, `crd-generator/`, `helm-charts/`, `install/`, `kafka-agent/`, `topic-operator/`, `user-operator/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strimzi** (`strimzi/strimzi-kafka-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `strimzi/strimzi-kafka-operator` | SPDX `Apache-2.0` | release `1.4.0` | stars `6,016` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Driven via `kubectl`, Helm charts (`helm-charts/`), and CRD manifests (`install/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes operator suite. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in admin web UI; pairs with external monitoring dashboards. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Kafka `4.4.0` baseline (`1.4.0`):** Targets Apache Kafka `4.4.0` with dedicated `kafka-agent/` and operator modules.
* **Delegation token restriction (`1.4.0`):** Forbids `delegation.token.` configuration options on Kafka resources.
* **Separate Bridge advisories:** Companion HTTP Bridge ships separate security advisories (`GHSA-g27x-chq5-27gf`, `GHSA-p9pv-x3wv-xj3r`).
* **Operator split:** Runs `cluster-operator/`, `topic-operator/`, `user-operator/`, and `certificate-issuer/` independently.

---

## Core Concepts and Technical Mechanisms

* **Cluster operator (`cluster-operator/`):** Manages Apache Kafka `4.4.0` brokers, KRaft controllers, Kafka Connect, and MirrorMaker via CRDs.
* **Topic and user operators (`topic-operator/`, `user-operator/`):** Reconciles `KafkaTopic` and `KafkaUser` ACL/SCRAM/mTLS secrets declaratively.
* **Built-in PKI management (`certificate-issuer/`):** Issues internal cluster and client certificates for encrypted Kafka listener traffic.
* **Typed CRD APIs (`api/`, `crd-generator/`):** Generates Kubernetes schemas cleanly for GitOps review and policy checks.
* **`delegation.token.` ban (`1.4.0`):** Blocks unsafe `delegation.token.` broker config options to narrow authentication abuse paths.
* **Cross-namespace Connect REST fix (`GHSA-97gx-2h3j-xxp4`):** Medium-severity advisory fixed in `1.4.0` blocking unintended cross-namespace REST API access.
* **Credential leak fix (`GHSA-mh47-7843-39r6`):** Medium-severity advisory fixed in `1.4.0` preventing `HashLoginServiceApiCredentials` leaks.
* **`entityOperator` High advisory (`GHSA-mw9r-p8xp-wx96` / `CVE-2026-55225`):** High-severity `2026` flaw affecting `entityOperator` configuration boundaries.
* **Topic Operator and mTLS CA advisories:** Also tracks `GHSA-r427-j2h7-wv3m` (`CVE-2026-55226`, Medium) on Topic Operator Secrets and `GHSA-2qwx-rq6j-8r6j` (`CVE-2026-27134`, High) on custom CA chain mTLS.
* **Why Sharbh uses it as Interop:** Sharbh checks Strimzi CRDs read-only inside `srx-verify` and `srx-policy` (`srxd`, `ADR-0008`), keeping Java Kafka operators outside the pure-Rust ADE.

```mermaid
flowchart LR
    CRD["Kafka / KafkaTopic / KafkaUser CRDs"] --> Str["Strimzi 1.4.0 Operators (Apache-2.0)"]
    Str --> K["Apache Kafka 4.4.0 Cluster"]
    CRD --> Srx["Sharbh srx-verify Policy and CRD Gate"]
```

---

## Release Notes and Feature Evolution

* **`1.4.0` (`2026-12-14`, `6,016` stars, `1,595` forks, `Apache-2.0`):** Targets Apache Kafka `4.4.0`, forbids `delegation.token.` options, patches `GHSA-97gx-2h3j-xxp4` and `GHSA-mh47-7843-39r6`, and updates HTTP Bridge security (`GHSA-g27x-chq5-27gf`, `GHSA-p9pv-x3wv-xj3r`).
* **Operator maturity:** Modular Java operator suite spanning cluster, topic, user, and certificate reconciliation.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `api/`, `certificate-issuer/`, `cluster-operator/`, `crd-generator/`, `helm-charts/`, `install/`, `kafka-agent/`, `topic-operator/`, `user-operator/`.
* **License:** `Apache-2.0` (`LICENSE`).
* **Configuration surface:** Kubernetes CRDs (`Kafka`, `KafkaNodePool`, `KafkaConnect`, `KafkaTopic`, `KafkaUser`) and Helm operator values.
* **Keybindings:** None (CRD and GitOps workflow).

---

## Developer Workflow Analysis

1. **Pin `1.4.0+` operators:** Close `GHSA-97gx-2h3j-xxp4`, `GHSA-mh47-7843-39r6`, and HTTP Bridge advisories.
2. **Validate `Kafka` CRDs locally:** Run `srx-verify` policy checks to reject `delegation.token.` options and overly broad RBAC (`ADR-0008`).
3. **Audit custom CA chains for mTLS:** Verify trust bundles against `CVE-2026-27134` before production listener cutovers.
4. **Restrict Topic Operator Secrets:** Scope namespace permissions tightly (`CVE-2026-55226`) and review `entityOperator` configs (`CVE-2026-55225`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,016` stars and `1,595` forks on `strimzi/strimzi-kafka-operator` (`Apache-2.0`), release `1.4.0`.
* **Broker throughput and operator heap RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-mw9r-p8xp-wx96` / `CVE-2026-55225` (High, `2026`):** Security flaw affecting `entityOperator` configuration boundaries.
* **`GHSA-2qwx-rq6j-8r6j` / `CVE-2026-27134` (High, `2026`):** Custom CA chain mTLS validation advisory.
* **`GHSA-97gx-2h3j-xxp4` (Medium, patched in `1.4.0`):** Cross-namespace Kafka Connect REST API access.
* **`GHSA-mh47-7843-39r6` (Medium, patched in `1.4.0`):** `HashLoginServiceApiCredentials` disclosure.
* **`GHSA-r427-j2h7-wv3m` / `CVE-2026-55226` (Medium, `2026`):** Topic Operator Secret handling exposure.
* **HTTP Bridge advisories (`1.4.0`):** Patches `GHSA-g27x-chq5-27gf` and `GHSA-p9pv-x3wv-xj3r`.
* **User pain points:** Heavy JVM memory budgets across brokers and operators, complex CRD upgrades across Kafka majors, and frequent RBAC/mTLS tuning.

---

## Architectural Trade-offs and Limitations

* **Full Apache Kafka on Kubernetes vs. JVM complexity:** Strimzi automates mature Kafka `4.4.0` operations cleanly, yet carries large Java/operator footprints and complex mTLS/RBAC surfaces.
* **External data-plane target:** Sharbh never embeds JVM Kafka operators inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF `Apache-2.0` Kafka operator (`6,016` stars, `1,595` forks) supporting Kafka `4.4.0`, KRaft, Connect, and built-in PKI. | Multiple `2026` advisories spanning `entityOperator` (`CVE-2026-55225`), mTLS CA chains (`CVE-2026-27134`), and Connect REST (`GHSA-97gx-2h3j-xxp4`). |
| Clean GitOps CRDs (`KafkaTopic`, `KafkaUser`) and active security patch cadence (`1.4.0`). | High JVM memory demand and intricate operator upgrade choreography. |

| Opportunities | Threats |
| :--- | :--- |
| Standard event-streaming target validated read-only inside Sharbh `srx-verify`. | Managed Kafka services remove operator and certificate-rotation toil for cloud teams. |
| Stronger `1.4.0` defaults (`delegation.token.` ban) improve baseline posture. | Lighter pure-native streaming engines compete on lower RAM and simpler operations. |

* **Strategic takeaway:** Treat Strimzi as optional external `Apache-2.0` `Interop` for Apache Kafka clusters while validating CRDs in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Strimzi (`1.4.0`) | CloudNativePG (`v1.31.0`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Apache Kafka K8s operator | PostgreSQL K8s operator | Read-only CRD/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with image mirror | Supported | Fail-closed local-first default |
| Extensibility | CRDs + Kafka Connect | CRDs + Postgres extensions | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; cluster compute, persistent disks, and mTLS/security patching drive operational cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants self-hosted Apache Kafka `4.4.0` managed declaratively through Kubernetes CRDs.
* **Platform security lead:** Wants automated mTLS listener certificates, ACLs, and patched Connect REST isolation.
* **GitOps SRE:** Wants `KafkaTopic` and `KafkaUser` lifecycles reviewed in pull requests.
* **Switching costs:** High once downstream microservices bind to Kafka topics, ACLs, and Connect pipelines.

---

## STRIDE Threat Model

| Category | Risk in Strimzi (`1.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Custom CA mTLS flaw (`CVE-2026-27134`) | Verify CA bundles strictly and require patched builds |
| **Tampering** | Cross-NS Connect REST API (`GHSA-97gx-2h3j-xxp4`) | Require `1.4.0+` + network policies |
| **Repudiation** | Unaudited topic/user mutations | Review `KafkaTopic`/`KafkaUser` YAML in Git |
| **Information Disclosure** | `HashLoginServiceApiCredentials` leak (`GHSA-mh47-7843-39r6`) | Upgrade to `1.4.0+` and rotate secrets |
| **Denial of Service** | Unbounded Connect/broker resources | Enforce CPU/RAM requests in `srx-verify` |
| **Elevation of Privilege** | `entityOperator` flaw (`CVE-2026-55225`) | Scope RBAC narrowly; keep operators out of `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `entityOperator` flaw (`CVE-2026-55225`) | High | Medium | Namespace/operator abuse | Version + RBAC audit | Upgrade operator; audit CRDs |
| Custom CA mTLS bypass (`CVE-2026-27134`) | High | Low | Forged client certs accepted | CA chain lint | Patch and rotate CA bundles |
| Cross-NS Connect REST access (`GHSA-97gx-2h3j-xxp4`) | Medium | Medium | Unauthorized connector edits | Version + netpol audit | Upgrade to `1.4.0+`; isolate netpol |
| Credentials leaked (`GHSA-mh47-7843-39r6`) | Medium | Low | API credential exposure | Secret scan | Patch to `1.4.0+`; rotate secrets |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises and data platform teams running self-hosted Apache Kafka on Kubernetes under `Apache-2.0`. |
| **Positioning & Messaging** | Markets CNCF-incubating "Apache Kafka on Kubernetes" (`strimzi.io`, `1.4.0`) with GitOps CRDs. |
| **Distribution & Acquisition Channels** | Distributed via `strimzi/strimzi-kafka-operator` (`6,016` stars), OperatorHub, Helm charts, and CNCF events. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise vendor distributions report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Self-hosted cost-avoidance pull: teams migrate off managed Kafka pricing into declarative cluster operators. |
| **Ecosystem, Partnerships & Moats** | CNCF governance, broad Kafka `4.4.0` coverage, and mature Connect/MirrorMaker CRDs. |
| **Retention, Expansion & Risks** | Streaming topology creates sticky retention; operational JVM weight drives cloud teams to managed services. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Strimzi as external `Apache-2.0` `Interop` validated read-only by `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let Sharbh check Kafka CRDs cleanly without embedding Java or Kafka dependencies.
* **Boundary messaging:** Require `1.4.0+` (`GHSA-97gx-2h3j-xxp4`, `GHSA-mh47-7843-39r6`), forbid `delegation.token.`, and isolate operators from `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Strimzi Effective Today

* Leads `Apache-2.0` Kubernetes automation for Apache Kafka `4.4.0` (`6,016` stars, `1.4.0`) with built-in PKI and GitOps CRDs.

### 2. How Sharbh Outperforms or Uses It

* **Static policy gating:** `srx-verify` checks Strimzi CRDs against `delegation.token.` bans and advisory version floors (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero JVM footprint:** Keeps Java operators and Kafka brokers outside Sharbh's Rust ADE runtime.
* **Secret-safe hygiene:** Flags risky custom CA chains and legacy Secret scopes during PR review.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing cross-namespace Connect REST APIs without isolation (`GHSA-97gx-2h3j-xxp4`).
* Leaking `HashLoginServiceApiCredentials` into runtime output or status (`GHSA-mh47-7843-39r6`).
* Requiring heavyweight JVM operators inside local developer workflows.

---

## Primary Sources

* [strimzi/strimzi-kafka-operator Repository (Apache-2.0)](https://github.com/strimzi/strimzi-kafka-operator)
* [Strimzi Official Website](https://strimzi.io)
* [Strimzi `1.4.0` Release Notes](https://github.com/strimzi/strimzi-kafka-operator/releases/tag/1.4.0)
* [GHSA-97gx-2h3j-xxp4 (Connect REST API)](https://github.com/strimzi/strimzi-kafka-operator/security/advisories/GHSA-97gx-2h3j-xxp4)
* [GHSA-mh47-7843-39r6 (`HashLoginServiceApiCredentials`)](https://github.com/strimzi/strimzi-kafka-operator/security/advisories/GHSA-mh47-7843-39r6)
* [GHSA-mw9r-p8xp-wx96 (`CVE-2026-55225`)](https://github.com/strimzi/strimzi-kafka-operator/security/advisories/GHSA-mw9r-p8xp-wx96)
* [GHSA-r427-j2h7-wv3m (`CVE-2026-55226`)](https://github.com/strimzi/strimzi-kafka-operator/security/advisories/GHSA-r427-j2h7-wv3m)
* [GHSA-2qwx-rq6j-8r6j (`CVE-2026-27134`)](https://github.com/strimzi/strimzi-kafka-operator/security/advisories/GHSA-2qwx-rq6j-8r6j)

---

## Cross-References

* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [Vitess Dossier](../vitess/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
