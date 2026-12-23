# Cilium

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cilium/cilium](https://github.com/cilium/cilium) *(`cilium.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) + **C / eBPF** (`2.8 MB` `bpf/`) CNCF-graduated networking, observability, and security CNI (`cilium-cli/`, `cilium-dbg/`, `bpf/`, `api/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cilium** (`cilium/cilium`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cilium/cilium` | SPDX `Apache-2.0` | release `v1.20.6` | stars `26,053` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cilium` (`cilium-cli/`), `cilium-dbg`, and `hubble` diagnostics CLIs for status, connectivity tests, and flow inspection. |
| **TUI** | None | Streaming CLI logs and flow tables only. |
| **Desktop GUI** | None | Kubernetes DaemonSet/operator control plane. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `.devcontainer/`, `.nvim/`, and `.vscode/`. |
| **Web** | Partial | Optional Hubble UI browser topology view deployed separately in-cluster. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Graduated from cluster dossier:** Splits `cilium` out of the grouped [k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md) entry into its own standalone deep dossier.
* **Runtime socket & HTTP hardening (`v1.20.6`):** Reduced `/var/run/cilium` read permissions (`#50436`) and added timeouts and header limits to HTTP servers (`#50434`).
* **Encrypted traffic tracing (`v1.20.6`):** BPF datapath differentiates `TRACE_REASON_ENCRYPTED` for decrypted vs encrypted packets (`#49548`).
* **Strong governance metadata:** Ships `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `.clomonitor.yml`, `MAINTAINERS.md`, `USERS.md`, and `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **eBPF kernel datapath (`bpf/`):** Replaces legacy `iptables` chains with programmable `eBPF` programs (`2.8 MB` `C`) for L3/L4/L7 routing, load balancing, and policy enforcement.
* **Identity-aware network policy:** Enforces `CiliumNetworkPolicy` and `CEL` (`cel-go v0.33.4`) rules bound to workload identity rather than fragile ephemeral pod IPs.
* **Gateway API & encrypted mesh:** Integrates `Gateway API` (`#49555` status fix) plus transparent `WireGuard`/`IPsec` node encryption (`TRACE_REASON_ENCRYPTED`).
* **Deep `Hubble` observability:** Exports flow traces, DNS/HTTP telemetry, and drop reasons natively to `Prometheus` and `OTLP` sinks without heavy sidecars.
* **Kernel privilege boundary:** Loading `eBPF` programs requires `CAP_BPF`/`CAP_NET_ADMIN` (Linux-only kernel datapath), making Cilium strictly an external cluster infrastructure component.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `srx-sandbox` and `srx-policy` (`Cedar`) for local workstation isolation (`srxd`) and invokes external `cilium` (`Apache-2.0`) strictly as optional `Interop` for Linux/Kubernetes policy review and connectivity tests.

```mermaid
flowchart LR
    Policy["Repo CiliumNetworkPolicy YAML"] --> Review["Sharbh srx-sandbox / Diff Review"]
    Review -.->|"Human Gate Before Apply"| Cil["Cilium v1.20.6 (Apache-2.0, eBPF)"]
    Cil --> K8s["Linux Kernel Datapath + Hubble Flows"]
```

---

## Release Notes and Feature Evolution

* **`v1.20.6` (`2026-12-17`, pushed `2026-12-23`, `26,053` stars, `Apache-2.0`):** Hardened HTTP servers with timeouts and header limits (`#50434`), narrowed `/var/run/cilium` read permissions (`#50436`), differentiated `TRACE_REASON_ENCRYPTED` in BPF (`#49548`), and fixed Gateway API `Invalid` static-address status (`#49555`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/cilium/cilium`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `bpf/`, `api/`, `cilium-cli/`, `cilium-dbg/`, `bugtool/`, `Makefile.kind`, `Documentation/`.
* **Governance & security:** `AGENTS.md`, `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `.clomonitor.yml`, `CODEOWNERS`.

---

## Developer Workflow Analysis

1. **Read-only status & policy review:** Run `cilium status` or YAML schema checks without granting write permissions to cluster namespaces.
2. **Require `v1.20.6+`:** Pick up HTTP header/timeout limits (`#50434`) and narrowed `/var/run/cilium` socket permissions (`#50436`).
3. **Human gate on network policies:** Review `CiliumNetworkPolicy` diffs carefully before apply to avoid accidental cluster-wide lockout.
4. **Consume `Hubble` via open standards:** Forward `Hubble` metrics/flows externally over `Prometheus`/`OTLP` rather than embedding cluster agents in Sharbh.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,053` stars and `4,324` forks on `cilium/cilium` (`Apache-2.0`), release `v1.20.6`.
* **Datapath latency and PPS:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High kernel privilege footprint:** Cilium DaemonSets run with `CAP_BPF`, `CAP_SYS_ADMIN`, or privileged modes, magnifying impact if compromised.
* **Socket read-permission hardening (`#50436`):** Prior releases exposed `/var/run/cilium` more broadly; `v1.20.6` restricts access to necessary users/groups.
* **HTTP server Slowloris/header risk (`#50434`):** Adding explicit timeouts and header limits hardens internal HTTP control endpoints.
* **User pain points:** Linux kernel version compatibility matrix; complex multi-cluster `ClusterMesh` upgrades; large Go + multi-cloud SDK repo (`AWS`, `Azure`, `Alibaba`).

---

## SWOT Analysis

* **Strengths:** CNCF-graduated eBPF leader (`26,053` stars, `4,324` forks, `Apache-2.0`), `Hubble` observability, Gateway API, `SECURITY-INSIGHTS.yml`, and active `v1.20.6` hardening.
* **Weaknesses:** Linux-kernel-only `eBPF` datapath; privileged DaemonSet footprint; steep operational complexity across `ClusterMesh` and upgrades.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion for Kubernetes teams testing `CiliumNetworkPolicy` inside isolated `kind`/`k3s` clusters.
* **Threats:** Competes with `Calico`, cloud-native VPC CNIs, and simpler `kube-router` setups in small clusters.

---

## Competitive Positioning and TCO

| Dimension | Cilium (`v1.20.6`) | Sharbh Policy (`srx-policy` / `srx-sandbox`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`1.27.0`) + C/`eBPF` | Pure Rust (`Edition 2024`) |
| Platform | Linux kernel Kubernetes CNI | Cross-platform workstation ADE |
| Policy language | `CiliumNetworkPolicy` + `CEL` | `Cedar` policy + OS sandbox |
| Observability | `Hubble` flow streams | Local `srx-audit.db` + `OTLP` |
| Role in Sharbh | Optional K8s CNI `Interop` | First-party workstation guard |

* **Operational TCO:** Lets platform teams keep eBPF security in production clusters without forcing Linux-kernel privileges onto local developer workstations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / networking engineer:** Wants high-throughput `eBPF` networking, `Gateway API` routing, and transparent node encryption in Kubernetes.
* **Security engineer:** Wants identity-aware L3/L4/L7 policies, `/var/run/cilium` least-privilege (`#50436`), and `Hubble` drop diagnostics.
* **Developer:** Wants local `srx-sandbox` verification plus optional `cilium` policy lint before merging cluster PRs.
* **Switching costs:** High for production clusters relying on `CiliumNetworkPolicy`, `ClusterMesh`, and `kube-proxy` replacement; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Cilium (`v1.20.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unencrypted pod-to-pod spoofing | Enable `WireGuard`/`IPsec` + check trace |
| **Tampering** | Broad policy edit drops traffic | Diff + human gate before policy apply |
| **Repudiation** | Missing drop audit history | Persist policy receipts in `srx-audit.db` |
| **Information Disclosure** | Overly broad `/var/run/cilium` (`#50436`) | Pin `v1.20.6+` socket permissions |
| **Denial of Service** | Unbounded HTTP headers (`#50434`) | Pin `v1.20.6+` timeout/header limits |
| **Elevation of Privilege** | Privileged `eBPF` DaemonSet escape | Keep Cilium external to workstation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Overly broad `/var/run/cilium` `< v1.20.6` | Local socket abuse | High | Version probe | Require `v1.20.6+` release floor |
| Misconfigured `CiliumNetworkPolicy` | Production outage | Critical | Dry-run / diff | Gate applies with human approval |
| Missing HTTP timeouts `< v1.20.6` | Control endpoint DoS | Medium | Version probe | Track `v1.20.6+` hardening line |
| Incompatible Linux kernel version | Agent crashloop | High | Pre-flight check | Match kernel matrix before upgrade |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams, hyperscalers, and enterprises running large production Kubernetes clusters. |
| **Positioning & Messaging** | Markets eBPF-based networking, observability, and security (`cilium.io`, `v1.20.6`) under CNCF graduated `Apache-2.0` governance. |
| **Distribution & Acquisition Channels** | Distributed via `cilium/cilium` (`26,053` stars), Helm charts, `cilium-cli`, and managed defaults in major clouds (GKE/EKS/AKS integrations). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial enterprise support revenue and ARR (Isovalent/Cisco) are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Hyperscaler default pull plus strong CNCF platform momentum drive bottom-up PoCs into enterprise-wide network standardization. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated brand, `Tetragon`/`Hubble` sibling suite, `26,053` stars, and deep Linux kernel `eBPF` expertise. |
| **Retention, Expansion & Risks** | Very high cluster-layer switching cost; operational complexity challenges smaller teams running simple `kube-router` or default CNIs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `cilium` strictly as optional `Apache-2.0` `Interop` for Kubernetes policy review and `kind`/`k3s` test lanes.
* **Zero-lock-in land-and-expand path:** Enforce local workstation security with cross-platform pure-Rust `srx-policy` (`Cedar`) and `srx-sandbox`, reserving `eBPF` for Linux clusters.
* **Boundary messaging:** Require `v1.20.6+` HTTP and socket hardening, gate live `CiliumNetworkPolicy` applies, and consume `Hubble` via open `OTLP` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Cilium Effective Today

* Sets the CNCF standard for `eBPF` Kubernetes networking (`26,053` stars, `Apache-2.0`, `v1.20.6`) with `Hubble` observability, `Gateway API`, and active socket/HTTP hardening.

### How Sharbh Outperforms or Uses It

* **Cross-platform local safety:** Enforces developer guardrails in pure-Rust `srx-policy` and `srx-sandbox` without requiring Linux `CAP_BPF`.
* **Policy-diff gating:** Requires operator review before applying `CiliumNetworkPolicy` manifests to clusters.
* **Hardened baseline checks:** Flags `< v1.20.6` clusters missing `/var/run/cilium` and HTTP timeout fixes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Linux-only `eBPF` kernel privileges on ordinary developer machines.
* Bundling multi-cloud Go SDKs inside Sharbh's pure-Rust workspace.
* Allowing unreviewed network-policy edits to lock out production workloads.

---

## Primary Sources

* [cilium/cilium Repository (Apache-2.0)](https://github.com/cilium/cilium)
* [Cilium Official Website](https://cilium.io)
* [Cilium `v1.20.6` Release Notes](https://github.com/cilium/cilium/releases/tag/v1.20.6)
* [Cilium `SECURITY-INSIGHTS.yml`](https://github.com/cilium/cilium/blob/main/SECURITY-INSIGHTS.yml)

---

## Cross-References

* [Cluster Dossier: k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [kind Dossier](../kind/README.md)
* [K3s Dossier](../k3s/README.md)
* [cert-manager Dossier](../cert-manager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
