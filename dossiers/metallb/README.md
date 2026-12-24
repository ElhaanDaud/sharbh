# MetalLB

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [metallb/metallb](https://github.com/metallb/metallb) *(`metallb.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`, `toolchain go1.26.11`) bare-metal Kubernetes LoadBalancer using BGP and L2 (ARP/NDP) (`.github/`, `api/`, `charts/`, `config/`, `configmaptocrs/`, `configsamples/`, `controller/`, `design/`, `dev-env/`, `e2etest/`, `frr-tools/`, `internal/`, `speaker/`, `troubleshooting/`, `website/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MetalLB** (`metallb/metallb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `metallb/metallb` | SPDX `Apache-2.0` | release `v0.16.2` | stars `8,446` | pushed `2026-12-22` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Controller and speaker binaries managed through Helm (`charts/`) and Kubernetes CRDs (`api/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes load-balancer operator. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Exposes Prometheus metrics endpoints (can be disabled via port `0` in `v0.16.2`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `google/metallb` redirects to `metallb/metallb` on GitHub.
* **FRR secret passthrough (`v0.16.2`):** `--frrk8s-secret-passthrough` passes BGP secret references directly instead of resolving cleartext (`#3077`).
* **Breaking gossip upgrade note (`v0.16.2`):** Fixed `memberlist` constant key-derivation bug (`#3143`); speakers cannot gossip across the version boundary during rollout.
* **Metrics TLS caveat (`v0.16.2`):** Helm PodMonitor template (`#3081`) sets `insecureSkipVerify: true` on `metricshttps` with a dedicated bearer token.

---

## Core Concepts and Technical Mechanisms

* **Controller and speaker split (`controller/`, `speaker/`):** Allocates external IPs from `IPAddressPool` CRDs and advertises them from node speakers via L2 or BGP.
* **L2 ARP/NDP announcement (`go.mod`):** Uses `mdlayher/arp`, `mdlayher/ndp`, and `mdlayher/ethernet` with `hashicorp/memberlist` (`v0.6.0`) leader election.
* **BGP and `frr-k8s` integration (`go.mod`):** Pairs with `metallb/frr-k8s` (`v0.0.27`) and adds BGP AS-Path Prepending (`#3162`) for inbound traffic engineering.
* **Secret passthrough mode (`v0.16.2`, `#3077`):** `--frrk8s-secret-passthrough` keeps BGP secrets referenced rather than resolved to cleartext.
* **gRPC auth-bypass fix (`v0.16.2`, `#3093`):** Bumps `google.golang.org/grpc` to `v1.79.3` to fix `CVE-2026-33186`.
* **Memberlist key-derivation fix (`v0.16.2`, `#3143`):** Repairs a bug that left part of the gossip encryption key constant instead of hashing the configured secret.
* **Weighted L2 node election (`v0.16.2`, `#3044`):** Extends `L2Advertisement` with `PreferredNodeSelectors` for deterministic speaker placement.
* **Hardened FRR sidecar options (`v0.16.2`, `#3096`):** Exposes `speaker.frr.securityContext`, `tiniPath`, and `dockerStartPath` for hardened images.
* **Non-root and parser fixes (`v0.16.2`):** Fixes non-root speaker startup (`#3130`), rejects mixed-family IP ranges like `::-0.0.0.0` (`#3144`), and denies `allow-shared-ip` with `ServiceSelectors` on L2 (`#3032`).
* **Build and observability additions (`v0.16.2`):** Adds RISC-V builds (`#2964`), periodic ARP/NDP refresh (`#3125`), and metrics disablement via port `0` (`#3101`).
* **Why Sharbh uses it as Interop:** Sharbh validates `IPAddressPool`, `L2Advertisement`, and `BGPAdvertisement` CRDs read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping privileged network speakers outside the ADE.

```mermaid
flowchart LR
    Pool["IPAddressPool / BGPAdvertisement CRDs"] --> MLB["MetalLB v0.16.2 (Apache-2.0)"]
    MLB --> Spk["Speaker (L2 ARP/NDP or frr-k8s BGP)"]
    Pool --> Srx["Sharbh srx-verify CRD and TLS Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.16.2` (`2026-11-04`, pushed `2026-12-22`, `8,445` stars, `1,105` forks, `Apache-2.0`):** Fixed `CVE-2026-33186` (`grpc v1.79.3`, `#3093`), fixed `memberlist` constant key derivation (`#3143`), added `--frrk8s-secret-passthrough` (`#3077`), BGP AS-Path Prepending (`#3162`), `PreferredNodeSelectors` (`#3044`), periodic ARP/NDP refresh (`#3125`), RISC-V builds (`#2964`), non-root speaker startup (`#3130`), `speaker.frr.securityContext` (`#3096`), and mixed-family IP range rejection (`#3144`).
* **Helm chart alignment:** `metallb-chart-0.16.2` ships alongside `v0.16.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `go.universe.tf/metallb`, `go 1.26.0` (`toolchain go1.26.11`), `frr-k8s v0.0.27`, `memberlist v0.6.0`, `k8s.io/api v0.37.1`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `api/`, `charts/`, `config/`, `configmaptocrs/`, `configsamples/`, `controller/`, `design/`, `dev-env/`, `e2etest/`, `frr-tools/`, `internal/`, `speaker/`, `troubleshooting/`, `website/`.
* **Configuration surface:** CRDs (`IPAddressPool`, `L2Advertisement`, `BGPAdvertisement`, `BGPPeer`), Helm values (`speaker.frr.securityContext`, `speaker.bgpDebounceTimeout >= 1`), and flags (`--frrk8s-secret-passthrough`).
* **Keybindings:** None (operator and Helm workflow).

---

## Developer Workflow Analysis

1. **Upgrade to `v0.16.2+` during a planned window:** Close `CVE-2026-33186` and fix `memberlist` gossip encryption (`#3143`), expecting temporary cross-version gossip interruption.
2. **Enable `--frrk8s-secret-passthrough`:** Stop resolving BGP secrets into cleartext when running external `frr-k8s` (`#3077`).
3. **Restrict PodMonitor TLS settings:** Override `insecureSkipVerify: true` (`#3081`) where strict CA verification is required.
4. **Lint IP pools inside Sharbh:** Reject mixed-family ranges (`#3144`) and L2 `allow-shared-ip` conflicts (`#3032`) via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,445` stars and `1,105` forks on `metallb/metallb` (`Apache-2.0`), release `v0.16.2`.
* **Failover convergence latency and speaker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `metallb/metallb` as of `2026-12-24`.
* **`CVE-2026-33186` (patched in `v0.16.2`, `#3093`):** gRPC authorization bypass via `:path` pseudo-header missing leading slash, fixed via `grpc v1.79.3`.
* **`memberlist` crypto bug (fixed in `v0.16.2`, `#3143`):** Part of the derived gossip encryption key stayed constant instead of hashing the secret.
* **PodMonitor TLS caveat (`#3081`):** Default template sets `insecureSkipVerify: true` on `metricshttps`.
* **User pain points:** Rolling-upgrade gossip breaks across `v0.16.2`, FRR sidecar complexity, and raw Layer-2/BGP troubleshooting.

---

## Architectural Trade-offs and Limitations

* **Simple bare-metal `LoadBalancer` vs. privileged speaker pods:** MetalLB fills the bare-metal Kubernetes gap cleanly, yet requires privileged ARP/NDP or BGP speakers and careful FRR container hardening.
* **External network infrastructure:** Sharbh never embeds L2/BGP speakers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard CNCF-sandbox `Apache-2.0` bare-metal LoadBalancer (`8,445` stars, `1,105` forks) supporting L2 and BGP/`frr-k8s`. | `v0.16.2` fixed a weak `memberlist` key-derivation bug (`#3143`) and ships `insecureSkipVerify: true` in PodMonitor (`#3081`). |
| Active hardening: `grpc v1.79.3` (`CVE-2026-33186`), `--frrk8s-secret-passthrough`, non-root speaker, and RISC-V builds. | Cross-version gossip break during `v0.16.2` rollout requires coordinated maintenance windows. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs smoothly with [Envoy Gateway](../envoy-gateway/README.md) and [CoreDNS](../coredns/README.md) on bare-metal clusters. | [Cilium](../cilium/README.md) (`Apache-2.0`) bundles L2/BGP LoadBalancer IPAM directly inside the CNI. |
| Custom `speaker.frr.securityContext` (`#3096`) fits hardened/distroless enterprise clusters. | Managed cloud load balancers remove MetalLB need outside bare-metal/edge deployments. |

* **Strategic takeaway:** Treat MetalLB as external `Apache-2.0` `Interop` bare-metal LB infrastructure pinned to `v0.16.2+` with CRD audits in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | MetalLB (`v0.16.2`) | Cilium LB (`Apache-2.0`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Bare-metal L2/BGP LoadBalancer | Full eBPF CNI + LB | Read-only CRD/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | CRDs + `frr-k8s` + Helm | eBPF + CRDs | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; upstream switch/router BGP coordination and upgrade windows dominate operational effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bare-metal Kubernetes SRE:** Wants native `type: LoadBalancer` services without cloud appliances.
* **Network engineer:** Wants BGP AS-Path Prepending (`#3162`) and strict `frr-k8s` secret hygiene (`#3077`).
* **Edge/homelab operator:** Wants zero-router L2 ARP/NDP failover with weighted `PreferredNodeSelectors` (`#3044`).
* **Switching costs:** Low to moderate; replacing MetalLB updates advertisement CRDs while keeping IP pools intact.

---

## STRIDE Threat Model

| Category | Risk in MetalLB (`v0.16.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Weak `memberlist` gossip key (`< v0.16.2`, `#3143`) | Require `v0.16.2+` for full secret hashing |
| **Tampering** | Invalid mixed-family IP range panic (`#3144`) | Validate `IPAddressPool` CRDs in `srx-verify` |
| **Repudiation** | Unaudited BGP/L2 pool mutations | Gate CRD changes via Git PR reviews |
| **Information Disclosure** | Cleartext BGP secrets or `insecureSkipVerify: true` | Enable `--frrk8s-secret-passthrough`; fix TLS |
| **Denial of Service** | `allow-shared-ip` L2 conflict / crash loops | Reject conflicting L2 configs pre-apply |
| **Elevation of Privilege** | `CVE-2026-33186` gRPC auth bypass (`< v0.16.2`) | Pin `v0.16.2+` and harden `frr.securityContext` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Weak `memberlist` key (`< v0.16.2`) | High | Medium | Compromised speaker gossip | Version audit | Upgrade all speakers to `v0.16.2+` |
| `CVE-2026-33186` gRPC bypass | High | Low | Unauthorized RPC calls | Dependency scan | Pin `v0.16.2+` (`grpc v1.79.3`) |
| Rolling upgrade gossip break (`#3143`) | Medium | High | Temporary L2 leader split | Rollout check | Complete full speaker rollout promptly |
| PodMonitor `insecureSkipVerify: true` | Medium | Medium | Metrics TLS MITM | Chart lint | Supply CA bundle in Helm values |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Bare-metal, edge, telecom, and on-prem Kubernetes operators needing `type: LoadBalancer` without cloud APIs. |
| **Positioning & Messaging** | Markets "A network load-balancer implementation for Kubernetes using standard routing protocols" (`metallb.io`, `v0.16.2`). |
| **Distribution & Acquisition Channels** | Distributed via `metallb/metallb` (`8,445` stars), CNCF community, Helm (`0.16.2`), and bare-metal guides. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Frictionless on-prem pull: engineers install MetalLB first whenever bootstrapping bare-metal Kubernetes. |
| **Ecosystem, Partnerships & Moats** | CNCF-sandbox backing, `frr-k8s` alignment, and `8,445`-star mindshare. |
| **Retention, Expansion & Risks** | BGP peering configs anchor clusters; built-in Cilium LB-IPAM challenges standalone MetalLB adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Audit MetalLB CRDs and Helm charts read-only inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh free of privileged networking speakers while verifying bare-metal cluster manifests.
* **Boundary messaging:** Require `v0.16.2+` (`CVE-2026-33186`, `#3143`), enable `--frrk8s-secret-passthrough`, and flag `insecureSkipVerify: true` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MetalLB Effective Today

* Solves bare-metal Kubernetes `LoadBalancer` services cleanly under `Apache-2.0` (`8,445` stars, `v0.16.2`) using L2 and BGP/`frr-k8s`.

### 2. How Sharbh Outperforms or Uses It

* **Pre-apply manifest verification:** `srx-verify` and `srx-policy` check `IPAddressPool` ranges, `insecureSkipVerify` templates, and `v0.16.2+` version floors (`srxd`, `ADR-0008`).
* **Zero privileged network footprint:** Keeps ARP/NDP/BGP speaker daemons strictly outside Sharbh core.
* **Secret-safe defaults:** Flags deployments that resolve BGP secrets into cleartext instead of using `--frrk8s-secret-passthrough`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving constant bytes inside derived cluster encryption keys (`#3143`).
* Shipping default metrics monitoring templates with `insecureSkipVerify: true` (`#3081`).
* Panicking configuration parsers on mixed-family IP ranges (`#3144`).

---

## Primary Sources

* [metallb/metallb Repository (Apache-2.0)](https://github.com/metallb/metallb)
* [MetalLB Official Website](https://metallb.io)
* [MetalLB `v0.16.2` Release](https://github.com/metallb/metallb/releases/tag/v0.16.2)
* [MetalLB `v0.16.2` Release Notes](https://github.com/metallb/metallb/blob/main/website/content/release-notes/_index.md)

---

## Cross-References

* [Cilium Dossier](../cilium/README.md)
* [CoreDNS Dossier](../coredns/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
