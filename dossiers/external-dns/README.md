# ExternalDNS

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [kubernetes-sigs/external-dns](https://github.com/kubernetes-sigs/external-dns) *(`kubernetes-sigs.github.io/external-dns`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) Kubernetes controller synchronizing external DNS records from cluster resources (`.github/`, `api/`, `apis/`, `charts/`, `config/`, `controller/`, `docs/`, `e2e/`, `endpoint/`, `internal/`, `kustomize/`, `pkg/`, `plan/`, `provider/`, `registry/`, `scripts/`, `source/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ExternalDNS** (`kubernetes-sigs/external-dns`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/external-dns` | SPDX `Apache-2.0` | release `v0.24.0` | stars `9,193` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `external-dns` Go controller binary configured via flags, env vars, and Helm charts (`charts/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes DNS controller. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Exposes Prometheus metrics and health probes only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `kubernetes-incubator/external-dns` redirects to `kubernetes-sigs/external-dns` on GitHub.
* **Dual release tag convention:** Binary release is `v0.24.0` (`2026-10-23`), while the latest GitHub release tag is Helm chart `external-dns-helm-chart-1.24.0` (`2026-11-19`).
* **Multi-namespace flag (`v0.24.0`):** `--namespace` accepts comma-separated values (`--namespace=a,b`, `#6763`, `#6764`), changing `Config.Namespace` to `Config.Namespaces []string`.
* **In-cluster client change (`v0.24.0`):** Honors `$KUBECONFIG` and applies `--server` even inside clusters (`#6736`).

---

## Core Concepts and Technical Mechanisms

* **Source-plan-registry-provider loop (`controller/`, `plan/`):** Watches Kubernetes Services, Ingresses, Gateway API routes, and `DNSEndpoint` CRDs, computes diffs, and updates external DNS.
* **Multi-provider SDK footprint (`go.mod`):** Bundles AWS Route53/STS, Azure DNS, Google metadata, F5 BIG-IP, Alibaba Cloud, and `bodgit/tsig` (`v1.3.1`) on `go 1.27.5`.
* **Ownership registries (`registry/`):** Tracks record ownership via TXT records (or `noop`) so multiple controllers avoid overwriting unrelated zones.
* **Gateway API v1 migration (`v0.24.0`, `#6755`):** Migrates `TCPRoute` source support to Gateway API `v1`.
* **Hostname listener override (`v0.24.0`, `#6746`):** Lets a hostname annotation suppress listener fallback; under `--policy=sync`, old wildcard records get deleted.
* **`DNSEndpoint` CRD hardening (`v0.24.0`):** Adds admission validation (`#6620`) and status-writer reporting (`#6767`, `#6760`).
* **CoreDNS TXT cleanup (`v0.24.0`, `#6747`):** Deletes the matching TXT registry entry when deleting a CoreDNS record (earlier orphaned TXT entries require manual cleanup).
* **Dual-stack and apex record fixes (`v0.24.0`):** Adds dual-stack AWS Cloud Map aliases (`#6665`) and Scaleway apex `ALIAS` support (`#6543`).
* **Empty-target crash fix (`v0.24.0`, `#6752`):** Skips endpoints without targets instead of crashing provider reconciliation.
* **Multi-value namespace scoping (`#6763`, `#6764`):** Allows `--namespace=a,b` on `service` and `crd` sources cleanly.
* **Why Sharbh uses it as Interop:** Sharbh validates `DNSEndpoint` manifests, `--domain-filter` guards, and `--policy` flags read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), avoiding cloud DNS SDK bloat inside the ADE.

```mermaid
flowchart LR
    Src["Service / Gateway / DNSEndpoint CRDs"] --> EDNS["ExternalDNS v0.24.0 (Apache-2.0)"]
    EDNS --> Prov["Route53 / Azure / CoreDNS / Scaleway"]
    Src --> Srx["Sharbh srx-verify --policy and Domain Audit"]
```

---

## Release Notes and Feature Evolution

* **`external-dns-helm-chart-1.24.0` (`2026-11-19`) and binary `v0.24.0` (`2026-10-23`, `9,193` stars, `2,977` forks, `Apache-2.0`):** Added multi-value `--namespace=a,b` (`#6763`, `#6764`), honored `$KUBECONFIG` and `--server` in-cluster (`#6736`), migrated `TCPRoute` to Gateway API v1 (`#6755`), validated `DNSEndpoint` at admission (`#6620`), fixed CoreDNS TXT cleanup (`#6747`), skipped empty targets (`#6752`), added dual-stack AWS SD aliases (`#6665`), and added Scaleway apex `ALIAS` (`#6543`).
* **API breaking change:** `Config.Namespace` renamed to `Config.Namespaces []string` for Go callers of `pkg/apis/externaldns`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `sigs.k8s.io/external-dns`, `go 1.27.5`, AWS SDK v2, Azure DNS SDK, `bodgit/tsig v1.3.1`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `api/`, `apis/`, `charts/`, `config/`, `controller/`, `docs/`, `e2e/`, `endpoint/`, `internal/`, `kustomize/`, `pkg/`, `plan/`, `provider/`, `registry/`, `scripts/`, `source/`, `tests/`.
* **Configuration surface:** CLI flags (`--provider`, `--source`, `--policy=upsert-only|sync`, `--domain-filter`, `--namespace`, `--txt-owner-id`, `--registry`), env vars (`$KUBECONFIG`), and Helm values (`charts/`).
* **Keybindings:** None (controller and Helm workflow).

---

## Developer Workflow Analysis

1. **Default to `--policy=upsert-only`:** Avoid accidental mass record deletion during upgrades like `#6746` or `--registry=noop` Scaleway switches (`#6543`).
2. **Pin narrow `--domain-filter` and `--txt-owner-id`:** Prevent cross-zone record hijacking or conflicting controller edits.
3. **Clean orphaned CoreDNS TXT records:** Remove legacy etcd TXT entries created before `v0.24.0` (`#6747`).
4. **Validate manifests in Sharbh:** Audit `DNSEndpoint` CRDs and `--policy=sync` flags inside `srx-verify` before deployment (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,193` stars and `2,977` forks on `kubernetes-sigs/external-dns` (`Apache-2.0`), binary `v0.24.0` / chart `external-dns-helm-chart-1.24.0`.
* **Reconciliation latency and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `kubernetes-sigs/external-dns` as of `2026-12-24`.
* **Blast-radius hazard (`--policy=sync`):** Misconfigured `--domain-filter`, annotation overrides (`#6746`), or `--registry=noop` (`#6543`) can delete live production DNS records.
* **Heavy cloud credential surface:** Bundles AWS, Azure, GCP, Alibaba, and F5 SDKs; compromised controller pods hold DNS zone write power.
* **User pain points:** Separate binary vs. Helm chart versioning, breaking flag/API shifts (`Config.Namespaces`), and destructive `--policy=sync` surprises.

---

## Architectural Trade-offs and Limitations

* **Universal multi-cloud DNS syncer vs. giant SDK graph:** ExternalDNS eliminates manual DNS tickets across dozens of providers, at the cost of massive cloud SDK dependencies and elevated zone-write blast radius.
* **External controller:** Sharbh never embeds cloud DNS controllers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Canonical Kubernetes SIG `Apache-2.0` DNS controller (`9,193` stars, `2,977` forks) spanning dozens of cloud providers. | Massive cloud SDK dependency tree (`AWS`, `Azure`, `GCP`, `Alibaba`, `F5`) and separate chart/binary tags. |
| `v0.24.0` adds `DNSEndpoint` admission validation (`#6620`), Gateway API v1 `TCPRoute`, and multi-namespace scoping. | `--policy=sync` creates severe accidental record-deletion blast radius when filters drift. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs tightly with [CoreDNS](../coredns/README.md) and [Cert-Manager](../cert-manager/README.md) for automated ingress DNS and TLS. | Cloud-native service discovery and static IaC DNS reduce controller demand in locked environments. |
| Admission validation and dry-run plans fit Sharbh `srx-verify` gates cleanly. | Destructive sync incidents encourage teams to cap automation at `upsert-only`. |

* **Strategic takeaway:** Treat ExternalDNS as external `Apache-2.0` `Interop`, flagging `--policy=sync` without `--domain-filter` inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | ExternalDNS (`v0.24.0`) | CoreDNS (`v1.15.0`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | K8s-to-external-DNS sync | Authoritative/forwarding DNS | Read-only flag/CRD policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Needs reachable DNS API | Supported | Fail-closed local-first default |
| Extensibility | Providers + webhooks + CRDs | Go plugins + `Corefile` | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; cloud DNS API rate limits and change-safety guardrails dominate operational cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants DNS records created automatically when developers deploy Ingresses or Gateway API routes.
* **Multi-cloud SRE:** Wants one controller covering Route53, Azure DNS, CoreDNS, and Scaleway via CRDs.
* **Security team:** Wants scoped IAM, `upsert-only` safety, and strict `--domain-filter` allowlists.
* **Switching costs:** Low to moderate; DNS records and TXT ownership markers remain standard DNS entries.

---

## STRIDE Threat Model

| Category | Risk in ExternalDNS (`v0.24.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Rogue Ingress claims unauthorized hostname | Enforce `--domain-filter` and namespace scoping |
| **Tampering** | `--policy=sync` deletes live apex/wildcard records | Default to `upsert-only`; gate `sync` in `srx-policy` |
| **Repudiation** | Unclear record ownership across clusters | Require unique `--txt-owner-id` and audit logs |
| **Information Disclosure** | Internal service names leaked to public DNS | Separate private vs. public ExternalDNS instances |
| **Denial of Service** | Provider API throttling or mass DNS deletion | Validate filters and `--dry-run` before apply |
| **Elevation of Privilege** | Broad DNS zone IAM on controller SA | Scope IAM to single hosted zone via workload ID |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `--policy=sync` wipes production records | Critical | Medium | Domain-wide outage | Flag + dry-run check | Switch to `upsert-only`; restore DNS zone |
| Missing `--domain-filter` hijack | High | Medium | Cross-zone takeover | `srx-verify` policy lint | Restrict `--domain-filter` and IAM |
| Orphaned CoreDNS TXT entries (`< v0.24.0`) | Low | Medium | Stale registry keys | etcd audit | Prune orphaned TXT entries manually |
| Unintended `--server` in-cluster override | Medium | Low | Wrong API target | `$KUBECONFIG` check | Review pod env vars post-upgrade |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams automating external DNS records across public and private cloud zones. |
| **Positioning & Messaging** | Markets "Configure external DNS servers dynamically from Kubernetes resources" (`v0.24.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/external-dns` (`9,193` stars), Kubernetes SIG Network, and Helm (`1.24.0`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Workflow-efficiency pull: platform teams deploy ExternalDNS alongside Ingress/Gateway and Cert-Manager. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs` governance, broad provider ecosystem, and `2,977` forks. |
| **Retention, Expansion & Risks** | Deep cloud-provider integration sustains use; webhook provider split keeps maintenance modular. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Validate ExternalDNS manifests read-only inside `srx-verify` as external `Apache-2.0` `Interop`.
* **Zero-lock-in land-and-expand path:** Let Sharbh catch unsafe `--policy=sync` or missing `--domain-filter` flags without pulling cloud SDKs.
* **Boundary messaging:** Prefer `upsert-only`, require `DNSEndpoint` validation (`v0.24.0+`), and keep DNS controllers outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ExternalDNS Effective Today

* Leads Kubernetes-native `Apache-2.0` DNS automation (`9,193` stars, binary `v0.24.0` / chart `1.24.0`) with Gateway API v1 and admission-validated `DNSEndpoint` CRDs.

### 2. How Sharbh Outperforms or Uses It

* **Fail-safe policy linting:** `srx-verify` and `srx-policy` flag `--policy=sync`, missing `--domain-filter`, and unpinned `--txt-owner-id` before apply (`srxd`, `ADR-0008`).
* **Zero cloud-SDK bloat:** Keeps AWS, Azure, GCP, Alibaba, and F5 SDKs completely outside Sharbh's Rust core.
* **Human-gated destructive shifts:** Mirrors Sharbh's rule that record deletions need explicit review rather than silent reconciliation.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Destructive default-style sync behavior that wipes live records on annotation or config changes (`#6746`, `#6543`).
* Bundling five major cloud-vendor DNS SDKs inside one controller binary.
* Diverging binary (`v0.24.0`) and Helm chart (`1.24.0`) release numbering that confuses version checks.

---

## Primary Sources

* [kubernetes-sigs/external-dns Repository (Apache-2.0)](https://github.com/kubernetes-sigs/external-dns)
* [ExternalDNS Official Documentation](https://kubernetes-sigs.github.io/external-dns/)
* [ExternalDNS `v0.24.0` Release Notes](https://github.com/kubernetes-sigs/external-dns/releases/tag/v0.24.0)
* [ExternalDNS Helm Chart `1.24.0` Release](https://github.com/kubernetes-sigs/external-dns/releases/tag/external-dns-helm-chart-1.24.0)

---

## Cross-References

* [CoreDNS Dossier](../coredns/README.md)
* [Cert-Manager Dossier](../cert-manager/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
