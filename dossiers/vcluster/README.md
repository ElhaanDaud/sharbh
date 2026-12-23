# vCluster

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [loft-sh/vcluster](https://github.com/loft-sh/vcluster) *(`www.vcluster.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.12`) virtual Kubernetes tenant cluster runtime (`ai-conformance/`, `chart/`, `cmd/`, `config/`, `docs/`, `e2e/`, `pkg/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **vCluster** (`loft-sh/vcluster`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `loft-sh/vcluster` | SPDX `Apache-2.0` | release `v0.38.1` | stars `11,471` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vcluster` CLI (`cmd/`) for create, connect, pause, resume, snapshot, restore, and delete (ships `helm v4.3.2` in CLI image). |
| **TUI** | None | Streaming stdout logs and status tables only. |
| **Desktop GUI** | None | Headless CLI/controller paired commercially with vCluster Platform UI. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Commercial vCluster Platform control plane lives outside this OSS core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **AI / inference tenant focus (`ai-conformance/`):** Repository description and `ai-conformance/` directory explicitly target multi-tenant Kubernetes plus Slurm, Ray, Run:ai, and inference clusters.
* **Telemetry changes (`v0.38.1`):** Changed CLI telemetry to send structured usage rather than the raw command line, and control-plane telemetry to send config summary and error category.
* **Bundled Helm upgrade (`v0.38.1`):** Ships `helm v4.3.2` in the CLI image while keeping Helm 3 compatibility behavior.
* **No embedded cluster control plane:** Sharbh keeps vCluster strictly optional external `Interop` (`srx-sandbox`, `srx-policy`, `srxd`, `ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Virtual tenant control plane (`pkg/`, `cmd/`):** Runs a dedicated Kubernetes API server, CRDs, and RBAC inside a host namespace or standalone on bare metal.
* **Host-to-virtual syncer (`syncer`):** Reconciles workloads onto host nodes while isolating tenant API objects; `v0.38.1` skips host objects owned by another virtual object.
* **Tenant label forgery defense (`v0.38.1`):** Stops tenant labels from forging Helm releases or retargeting `EndpointSlices` on the host cluster.
* **Snapshot label isolation (`v0.38.1`):** Keeps snapshot and restore request labels off synchronized host objects.
* **Scoped `fromHost` secret access (`v0.38.1`):** Backported chart hardening restricting `fromHost` Secret and ConfigMap access strictly to mapped namespaces.
* **Exact `kubeletproxy` subpath matching (`v0.38.1`):** Tightened allowed node-proxy subpath matching to exact matches rather than loose prefix checks.
* **Owner-only credential files (`v0.38.1`):** Enforces `0600`/`0700` permissions when writing credential files locally.
* **Node selector enforcement (`v0.38.1`):** Applies configured node selectors even to tenant pods that explicitly set `nodeName`.
* **Private-nodes konnectivity option (`v0.38.1`):** Adds an opt-in `DaemonSet` kind for the konnectivity agent plus caller-identity forwarding on the resource proxy.
* **Why Sharbh uses it as Interop:** Sharbh uses external `vCluster` (`Apache-2.0`, `v0.38.1+`) only as an opt-in isolated Kubernetes test-tenant `Interop` target with `0600` scratch kubeconfigs and disabled telemetry when air-gapped (`srx-sandbox`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh srx-sandbox (0600 Scratch Kubeconfig)"] -.->|"Opt-In Tenant Interop (v0.38.1+)"| VC["vCluster v0.38.1 (Dedicated API + RBAC)"]
    VC --> Sync["Hardened Syncer (Scoped fromHost + Anti-Forgery)"]
    Sync --> Host["Host Kubernetes Cluster / Bare Metal"]
```

---

## Release Notes and Feature Evolution

* **`v0.38.1` (`2026-12-16`, `11,471` stars, `655` forks, `Apache-2.0`):** Exact `kubeletproxy` subpath matching; owner-only `0600/0700` credential files; scoped `fromHost` Secret/ConfigMap access to mapped namespaces; blocked tenant labels from forging Helm releases or retargeting host `EndpointSlices`; skipped host objects owned by other virtual clusters; structured CLI telemetry (no raw command lines); shipped `helm v4.3.2`; opt-in CoreDNS autoscaling and `DaemonSet` konnectivity agent; signed `helm-unittest` CI verification; CVE dependency bumps.
* **Maintenance prereleases (`2026-12-22` to `2026-12-23`):** `v0.37.10-rc.1` and `v0.37.10-rc.2` continue patching the `0.37.x` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/loft-sh/vcluster`, `go 1.26.12`, `blang/semver/v4`, `evanphx/json-patch/v5 v5.9.11`, `machineid v1.0.1`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `ai-conformance/`, `assets/`, `chart/`, `cmd/`, `config/`, `docs/`, `e2e/`, `hack/`, `load-test/`, `pkg/`, `test/`, `vendor/`.
* **Configuration surface:** `vcluster.yaml` Helm chart values governing syncer rules, `fromHost` mapped namespaces, `nodeSelector`, private-nodes konnectivity, CoreDNS autoscaling, and telemetry flags.
* **Keybindings:** None (CLI/API workflow).

---

## Developer Workflow Analysis

1. **Require `v0.38.1+` for tenant isolation:** Reject older virtual cluster deployments missing label-forgery, `kubeletproxy`, and `fromHost` fixes.
2. **Use per-session `0600` scratch kubeconfigs:** Never overwrite global `~/.kube/config` when running `vcluster connect`.
3. **Disable telemetry in air-gapped rooms:** Turn off CLI and control-plane telemetry explicitly (even though `v0.38.1` stopped sending raw command lines).
4. **Audit `fromHost` mappings:** Limit synced host Secrets and ConfigMaps strictly to mapped tenant namespaces via `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,471` stars and `655` forks on `loft-sh/vcluster` (`Apache-2.0`), release `v0.38.1`.
* **Control-plane RSS, cluster creation time, and syncer latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Substantial `v0.38.1` hardening:** Fixed `kubeletproxy` subpath matching, `0600/0700` credential file modes, `fromHost` namespace scoping, Helm/EndpointSlice label forgery, cross-vCluster host object collisions, and `nodeName` selector bypass.
* **CLI telemetry exposure lesson (`v0.38.1`):** Previous CLI releases sent raw command lines in telemetry (risking accidental flag/secret leakage) before `v0.38.1` switched to structured usage.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; track fixes directly in release changelogs.
* **User pain points:** Subtle host-vs-virtual syncer isolation edge cases; default CLI telemetry needing explicit opt-out in regulated orgs; Helm 3 vs. Helm 4 compatibility transitions.

---

## Architectural Trade-offs and Limitations

* **Virtual tenant density vs. shared host kernel:** vCluster lowers multi-cluster cost compared to spinning up full cloud clusters per PR/team, yet tenants still share the underlying host kernel unless paired with microVMs or isolated bare-metal nodes.
* **Syncer complexity:** Every new Kubernetes resource synchronized between virtual and host clusters introduces label/ownership/RBAC boundary bugs (evidenced across `v0.38.1` fixes).
* **Commercial split:** Core virtual cluster runtime is `Apache-2.0`, while enterprise sleep/wake, templates, and GUI live in commercial vCluster Platform.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular CNCF Certified virtual Kubernetes runtime (`11,471` stars, `655` forks, `Apache-2.0`) supporting AI/inference stacks (`ai-conformance/`). | Shared host kernel and complex syncer isolation boundary requiring steady hardening (`v0.38.1` fixed multiple vectors). |
| Rapid security response (`v0.38.1` fixed `fromHost`, `kubeletproxy`, `0600` creds, and label forgery) and Helm `v4.3.2` support. | Default telemetry (even structured in `v0.38.1`) requires explicit opt-out for strict air-gap usage. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal ephemeral PR/test cluster `Interop` backend alongside [kind](../kind/README.md) and [K3s](../k3s/README.md). | Full microVM/standalone clusters offer stronger tenant kernel boundaries for hostile workloads. |
| Growing demand for isolated tenant clusters over expensive shared GPU/inference bare-metal fleets. | Upstream Kubernetes multi-tenancy improvements could narrow virtual-cluster differentiation. |

* **Strategic takeaway:** Treat vCluster strictly as optional external `Apache-2.0` test/tenant `Interop` requiring `v0.38.1+`, `0600` scratch kubeconfigs, and telemetry disabled offline.

---

## Competitive Positioning and TCO

| Dimension | vCluster (`v0.38.1`) | kind (`Apache-2.0`) | Sharbh `srx-sandbox` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` core (+ commercial Platform) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Isolation model | Virtual API server + host syncer | Containerized K8s nodes | Process/microVM confinement |
| Pricing / cost | `$0` OSS (+ commercial Platform) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (control-plane pod) | `Unmeasured` (Docker nodes) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Needs telemetry off + local images | Supported | Fail-closed local-first default |
| Extensibility | Syncer config + Helm chart | Node mounts + CNI | `SandboxProvider` traits + `srx-policy` |

* **Operational TCO:** Cuts multi-cluster cloud bill overhead dramatically for shared dev/CI/GPU clusters when hardened at `v0.38.1+`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / multi-tenant engineer:** Wants cheap, fast tenant Kubernetes clusters with dedicated API servers, CRDs, and RBAC on shared GPU/bare-metal hosts.
* **Security engineer:** Wants `v0.38.1+` syncer anti-forgery, `0600` local creds, strict `fromHost` namespace scopes, and zero raw-CLI telemetry.
* **Developer / CI team:** Wants disposable isolated Kubernetes namespaces for testing operators without touching shared staging.
* **Switching costs:** Low for ephemeral CI/dev clusters; moderate for production multi-tenant platforms wired to commercial vCluster Platform templates.

---

## STRIDE Threat Model

| Category | Risk in vCluster (`v0.38.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Tenant labels forge Helm release / `EndpointSlice` (`v0.38.1` fix) | Require `v0.38.1+`; audit syncer labels |
| **Tampering** | Syncer mutates another virtual cluster's host object (`v0.38.1` fix) | Require `v0.38.1+`; isolate tenant ownership |
| **Repudiation** | Proxy hides real caller identity | Forward caller identity on proxy + log in `srxd` |
| **Information Disclosure** | Raw CLI telemetry (`pre-v0.38.1`) + broad `fromHost` secrets | Disable telemetry offline; scope `fromHost` namespaces |
| **Denial of Service** | Loose `kubeletproxy` subpath or unscheduled host contention | Require exact subpath matching + `nodeSelector` |
| **Elevation of Privilege** | World-readable kubeconfig or `nodeName` bypass | Enforce `0600` scratch kubeconfig + `v0.38.1+` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-`v0.38.1` raw CLI telemetry leaks secret | High | Medium | External telemetry sink | Version check + egress block | Upgrade to `v0.38.1+`; disable telemetry |
| `fromHost` exposes unmapped host Secrets | High | Medium | Cross-tenant secret theft | Helm chart audit | Upgrade to `v0.38.1+`; pin mapped namespaces |
| Tenant labels forge host `EndpointSlices` | High | Low | Host service hijacking | Syncer version check | Upgrade to `v0.38.1+` |
| Loose credential file permissions | Medium | Low | Local multi-user read | File mode check (`0600`) | Upgrade + rewrite scratch kubeconfig |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams, CI/CD orgs, and AI/GPU cluster operators consolidating many tenant Kubernetes clusters onto shared hosts. |
| **Positioning & Messaging** | Markets CNCF Certified virtual Kubernetes tenant clusters (`www.vcluster.com`, `v0.38.1`) for dev, CI, and AI inference fleets. |
| **Distribution & Acquisition Channels** | Distributed via `loft-sh/vcluster` (`11,471` stars), `vcluster` CLI, Helm charts, and commercial vCluster Platform trials. |
| **Pricing, Packaging & Monetization** | Open-core `Apache-2.0` runtime paired with commercial vCluster Platform enterprise tiers (`Undisclosed` revenue/ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up CI/dev cluster consolidation converting into enterprise multi-tenancy, sleep mode, and GPU bare-metal governance sales. |
| **Ecosystem, Partnerships & Moats** | Category leader (`11,471` stars), CNCF Certified Kubernetes conformance, and AI/Ray/Slurm positioning (`ai-conformance/`). |
| **Retention, Expansion & Risks** | High tenant workflow embedding; syncer security maintenance and open-core boundary govern enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat vCluster strictly as external `Apache-2.0` ephemeral/tenant K8s `Interop` requiring `v0.38.1+` with zero bundled Go runtime.
* **Zero-lock-in land-and-expand path:** Connect via `0600` per-session scratch kubeconfigs inside `srx-sandbox`, keeping global `~/.kube/config` untouched.
* **Boundary messaging:** Disable telemetry by default offline (never sending raw command lines), audit `fromHost` Secret scopes, and enforce `nodeSelector` rules (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes vCluster Effective Today

* Leads virtual Kubernetes multi-tenancy (`11,471` stars, `Apache-2.0`, `v0.38.1`) with CNCF conformance, AI/inference readiness (`ai-conformance/`), and major `v0.38.1` syncer hardening.

### 2. How Sharbh Outperforms or Uses It

* **Zero-telemetry offline default:** Disables CLI/control-plane telemetry explicitly when air-gapped — never leaking raw command lines.
* **Scratch `0600` kubeconfigs:** Connects to tenant clusters safely inside `srx-sandbox` (`srx-policy`, `srxd`, `ADR-0008`) without mutating global `~/.kube/config`.
* **Hardened version floor:** Audits Helm values for `v0.38.1+`, strict `fromHost` namespace scopes, and `nodeSelector` enforcement.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Sending raw CLI command lines in default telemetry (`pre-v0.38.1`).
* Writing local credential files with permissive modes instead of `0600`/`0700`.
* Trusting tenant labels or unmapped `fromHost` Secrets across shared cluster boundaries.

---

## Primary Sources

* [loft-sh/vcluster Repository (Apache-2.0)](https://github.com/loft-sh/vcluster)
* [vCluster Official Website](https://www.vcluster.com)
* [vCluster `v0.38.1` Release Notes](https://github.com/loft-sh/vcluster/releases/tag/v0.38.1)

---

## Cross-References

* [kind Dossier](../kind/README.md)
* [K3s Dossier](../k3s/README.md)
* [minikube Dossier](../minikube/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
