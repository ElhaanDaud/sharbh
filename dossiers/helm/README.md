# Helm

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [helm/helm](https://github.com/helm/helm) *(`helm.sh`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) CNCF-graduated Kubernetes package manager (`helm.sh/helm/v4`, `cmd/`, `pkg/`, `internal/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Helm** (`helm/helm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helm/helm` | SPDX `Apache-2.0` | release `v4.3.3` | stars `30,823` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `helm` Go binary (`cmd/`) managing charts, OCI registries, templating (`template`), validation (`lint`), and cluster releases. |
| **TUI** | None | CLI output and YAML manifests only. |
| **Desktop GUI** | None | Headless CLI and Go SDK (`helm.sh/helm/v4`). |
| **IDE** | Partial | Root repo ships `AGENTS.md` and `testdata/`; widely paired with YAML/chart LSP plugins. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `kubernetes/helm` redirects cleanly to `helm/helm` on GitHub.
* **Dual-branch security releases (`2026-12-06`):** Simultaneously shipped `v4.3.3` (`helm.sh/helm/v4`) and `v3.22.2` mitigating reported security vulnerabilities.
* **Go template & Sprig surface (`go.mod`):** Pulls `github.com/Masterminds/sprig/v3` (`v3.3.0`), `semver/v3` (`v3.5.0`), `squirrel` (`v1.5.4`), `vcs` (`v1.13.3`), and `toml` (`v1.6.0`).
* **Release provenance:** Ships `KEYS`, `SECURITY.md`, `ADOPTERS.md`, and `.goreleaser.yml`.

---

## Core Concepts and Technical Mechanisms

* **Versioned chart packaging:** Bundles Kubernetes YAML manifests, `values.yaml`, schemas, dependencies, and lifecycle hooks into tarballs or OCI artifacts.
* **Offline rendering & validation:** `helm lint` and `helm template` render and check chart YAML locally without requiring live Kubernetes cluster credentials.
* **Cluster release state machine:** Tracks revisions, atomic upgrades, and rollbacks inside cluster Secrets/ConfigMaps (`pkg/`).
* **Helm `v4` transition (`go.mod`):** Advances the primary module path to `helm.sh/helm/v4` on Go `1.27.0` while maintaining security patches on `v3.22.x`.
* **Untrusted template / plugin risk:** Go `text/template` + `sprig` functions (`env`, unbounded recursion) and external `helm` CLI plugins require sandboxing on untrusted repositories.
* **Why Sharbh uses it as Interop:** Sharbh focuses on pure-Rust ADE execution (`srxd`, `srx-xtask`) and invokes external `helm` (`Apache-2.0`) strictly as optional `Interop` for Kubernetes chart validation and human-gated deployments.

```mermaid
flowchart LR
    Chart["Target Repo Helm Chart"] --> Sbx["srx-sandbox (helm lint / template)"]
    Sbx -.->|"Human Gate Before Apply"| Helm["Helm v4.3.3 (Apache-2.0)"]
    Helm --> K8s["Kubernetes API / OCI Chart"]
```

---

## Release Notes and Feature Evolution

* **`v4.3.3` (`2026-12-06`, pushed `2026-12-23`, `30,823` stars, `Apache-2.0`):** Security release on the `v4` line mitigating reported vulnerabilities.
* **`v3.22.2` (`2026-12-06`):** Synchronized security release on the `v3` maintenance line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module helm.sh/helm/v4`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Chart layout:** `Chart.yaml`, `values.yaml`, `values.schema.json`, `templates/`, `charts/`.
* **Governance docs:** `AGENTS.md`, `ADOPTERS.md`, `KEYS`, `SECURITY.md`, `CONTRIBUTING.md`.

---

## Developer Workflow Analysis

1. **Offline lint & template default:** Run `helm lint` and `helm template` inside `srx-sandbox` without ambient `KUBECONFIG` credentials.
2. **Human gate before mutations:** Require explicit approval before `helm install`, `helm upgrade`, `helm rollback`, or `helm uninstall`.
3. **Require `v4.3.3+` / `v3.22.2+`:** Flag older releases missing the `2026-12-06` security patches.
4. **Never auto-install chart plugins:** Block untrusted third-party Helm CLI plugins downloaded from arbitrary URLs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `30,823` stars on `helm/helm` (`Apache-2.0`), release `v4.3.3`.
* **Template render benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Dual-branch security patches (`2026-12-06`):** Both `v4.3.3` and `v3.22.2` are marked security releases, reinforcing tight patch tracking.
* **Go template injection & indentation fragility:** Whitespace-sensitive Go templates inside YAML can produce valid-looking manifests with broken security fields or spoofed blocks.
* **Unbounded `helm` plugins & `KUBECONFIG`:** Ambient cluster-admin `KUBECONFIG` files expose entire Kubernetes clusters to unintended upgrades or deletes.
* **User pain points:** Hard-to-read Go template errors; `v3 -> v4` migration considerations; drift between rendered manifests and live cluster state unless managed via GitOps (`flux`).

---

## SWOT Analysis

* **Strengths:** CNCF-graduated Kubernetes standard (`30,823` stars, `Apache-2.0`), OCI chart support, offline `lint`/`template`, dual-branch security support (`v4.3.3`/`v3.22.2`), and `AGENTS.md`.
* **Weaknesses:** Fragile Go/Sprig YAML templating; ambient `KUBECONFIG` blast radius; external plugin trust model.
* **Opportunities:** Clean `Apache-2.0` `Interop` target pairing naturally with `flux` and `opentofu` inside Sharbh's sandboxed workflows.
* **Threats:** Competes conceptually with Kustomize, CUE, and typed IaC (`pulumi`, `cdk8s`).

---

## Competitive Positioning and TCO

| Dimension | Helm (`v4.3.3`) | Sharbh Sandbox Workflow (`MIT` Core) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.0`) CLI | Pure Rust (`Edition 2024`) |
| Offline checks | `helm lint` / `template` | Run inside `srx-sandbox` |
| Cluster creds | Reads ambient `KUBECONFIG` | Stripped on offline lint/template |
| Mutating ops | `install`/`upgrade`/`uninstall` | Human approval gate required |
| Role in Sharbh | Optional K8s `Interop` | First-party agent orchestration |

* **Operational TCO:** Lets platform teams keep existing chart ecosystems while preventing accidental ambient-cluster mutations during AI-assisted editing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants repeatable, versioned Kubernetes deployments packaged as OCI charts with offline `lint`/`template` validation.
* **SRE operator:** Wants atomic upgrades, rollback history, and timely `v4.3.3`/`v3.22.2` security patches.
* **Security team:** Wants stripped `KUBECONFIG` on local template renders, pinned OCI chart digests, and human approval before live upgrades.
* **Switching costs:** High for large chart estates; zero for Sharbh core because Helm stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Helm (`v4.3.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed chart repo or unsigned OCI tag | Verify chart digests + `cosign` signatures |
| **Tampering** | Go template injects unintended YAML field | Inspect rendered `helm template` diff |
| **Repudiation** | Ad-hoc `helm upgrade` lacks PR link | Log command + chart digest in `srx-audit.db` |
| **Information Disclosure** | Cluster Secrets stored in release obj | Restrict RBAC + redact Secret YAML |
| **Denial of Service** | Unbounded template loop/bomb | Run `template` with timeout + RAM cap |
| **Elevation of Privilege** | Ambient `KUBECONFIG` hits prod cluster | Strip `KUBECONFIG` on lint/template runs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Outdated `< v4.3.3` / `< v3.22.2` | Known security issues | High | Version probe | Alert and pin patched release floor |
| Agent runs `helm upgrade` on prod | Unintended outage | Critical | Action gate | Require human confirmation for writes |
| Untrusted chart template breaks YAML | Bad manifest / RBAC | High | `lint` + schema | Enforce `values.schema.json` + diff review |
| Ambient `KUBECONFIG` exposed in sandbox | Cluster takeover | Critical | Env scrub | Strip cloud/cluster creds by default |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, DevOps teams, and SaaS vendors distributing self-hosted applications onto clusters. |
| **Positioning & Messaging** | Markets the CNCF-graduated package manager for Kubernetes (`helm.sh`, `v4.3.3`) simplifying chart packaging and releases under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `helm/helm` (`30,823` stars), GitHub releases, Homebrew, OS packages, Artifact Hub, and OCI registries. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI and SDK (`$0`); no commercial SaaS tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Universal K8s ecosystem standard pull: nearly every CNCF project ships an official Helm chart. |
| **Ecosystem, Partnerships & Moats** | Unmatched chart catalog, Artifact Hub distribution, OCI support, `v4` modernization, and CNCF graduated stewardship. |
| **Retention, Expansion & Risks** | Very high ecosystem lock-in; template complexity drives partial shifts toward Kustomize or typed IaC (`pulumi`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run `helm lint` and `helm template` as optional `Apache-2.0` `Interop` inside `srx-sandbox` without pulling Go K8s libraries into Sharbh core.
* **Zero-lock-in land-and-expand path:** Let platform teams author, diff, and review charts cleanly while keeping `KUBECONFIG` stripped until human-approved applies.
* **Boundary messaging:** Enforce `v4.3.3+`/`v3.22.2+` patch floors, pin OCI chart digests, and block unreviewed CLI plugin installs (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Helm Effective Today

* Sets the CNCF standard for Kubernetes packaging (`30,823` stars, `Apache-2.0`, `v4.3.3`), combining OCI chart delivery, offline `lint`/`template`, atomic rollbacks, and dual-branch security fixes.

### How Sharbh Outperforms or Uses It

* **Sandboxed offline `Interop`:** Runs `helm lint` and `helm template` with zero ambient `KUBECONFIG` exposure.
* **Human-gated mutations:** Requires explicit operator approval before `install`, `upgrade`, `rollback`, or `uninstall`.
* **Patch & digest checks:** Flags `< v4.3.3`/`< v3.22.2` binaries and logs chart digests in `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Exposing ambient cluster-admin `KUBECONFIG` files to local agent sessions.
* Executing untrusted third-party CLI plugins silently.
* Bundling Go Kubernetes SDKs inside Sharbh's pure-Rust core workspace.

---

## Primary Sources

* [helm/helm Repository (Apache-2.0)](https://github.com/helm/helm)
* [Helm Official Website](https://helm.sh)
* [Helm `v4.3.3` Release Notes](https://github.com/helm/helm/releases/tag/v4.3.3)
* [Helm `v3.22.2` Release Notes](https://github.com/helm/helm/releases/tag/v3.22.2)

---

## Cross-References

* [Flux Dossier](../flux/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
