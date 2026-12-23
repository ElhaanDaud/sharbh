# Consul

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [hashicorp/consul](https://github.com/hashicorp/consul) *(`www.consul.io`)*
* **Access & License:** Source-available, **`BSL-1.1`** *(IBM Corp. Business Source License with competitive-offering restriction; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Go** (`go 1.26.11`) distributed service discovery, KV store, and service-mesh control plane (`acl/`, `agent/`, `api/`, `command/`, `connect/`, `envoyextensions/`, `proto-public/`, `sdk/`, `sentinel/`, `snapshot/`, `tlsutil/`, `troubleshoot/`, `ui/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Consul** (`hashicorp/consul`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/consul` | SPDX `NOASSERTION` | release `v2.1.1` | stars `30,161` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `consul` Go CLI (`command/`) for agent lifecycle, catalog queries, KV, ACLs, snapshots, and Connect. |
| **TUI** | None | Streaming stdout logs and `consul monitor` output only. |
| **Desktop GUI** | None | Headless daemon/CLI paired with web UI or HCP Consul Dedicated. |
| **IDE** | None | No official IDE client. |
| **Web** | Full | Built-in web UI under `ui/` served by Consul agents. |
| **Mobile** | None | No official mobile client. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `BSL-1.1` disqualification (`LICENSE`):** Licensor is **International Business Machines Corporation (IBM)**; `Consul 1.17.0+` prohibits hosted or embedded offerings that compete with paid IBM Consul versions (`AGENTS.md` Section 1).
* **Open alternatives recommended:** Use [Linkerd](../linkerd2/README.md), [Istio](../istio/README.md), [Cilium](../cilium/README.md), or [etcd](../etcd/README.md) (`Apache-2.0` external `Interop`).
* **Go toolchain note (`go.mod`):** Targets `go 1.26.11` with local module replaces (`api`, `envoyextensions`, `proto-public`, `sdk`, `troubleshoot`) and excludes broken `go-msgpack v1.1.5`/`v1.1.6`.
* **No source, proto, or runtime linkage:** Sharbh excludes Consul source code, `proto-public/` definitions, Envoy extensions, and binaries from its `Apache-2.0` core.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Consul:** Source-available **`BSL-1.1`** (IBM Corp.) violates the Sharbh `Apache-2.0` clean-room allowlist (`AGENTS.md` Section 1).
* **Serf gossip and Raft consensus (`agent/`):** Pairs SWIM-based gossip membership and health checking with Raft-replicated server state for catalog, ACL, and KV storage.
* **DNS and HTTP service catalog (`api/`):** Exposes service health endpoints over DNS and HTTP APIs for dynamic workload discovery across datacenters.
* **Connect service mesh (`connect/`):** Issues mTLS leaf certificates (`tlsutil/`) and programs Envoy sidecars via xDS and `envoyextensions/`.
* **ACL and Sentinel policy layers (`acl/`, `sentinel/`):** Restricts catalog, KV, and service-intention mutations with bearer tokens and Enterprise Sentinel hooks.
* **Snapshot backup and troubleshooting (`snapshot/`, `troubleshoot/`):** Exports Raft state snapshots and runs mesh diagnostics for multi-datacenter operators.
* **JOSE v4 security migration (`v2.1.1`):** Replaced `github.com/go-jose/go-jose/v3` with `v4` (`v4.1.6`) and updated `github.com/hashicorp/cap` to `v0.16.0` (`GH-24135`, `GH-24149`) to fix `GHSA-mgcc-cww5-fp2q`, `GHSA-vvm8-gf78-28g4`, and `GHSA-4w3g-jfj2-cw2q`.
* **Go network/crypto dependency patch (`v2.1.1`):** Updated `golang.org/x/net` to `v0.62.0` (`GO-2026-6860`, `GO-2026-6866`), `golang.org/x/crypto` to `v0.58.0`, and `golang.org/x/sys` to `v0.49.0`.
* **OpenTelemetry truncation fix (`v2.1.1`):** Upgraded `go.opentelemetry.io/otel` to `v1.47.0` (`GH-24166`) to close a bypass of `AttributeValueLengthLimit` using `U+FFFD` replacement runes.
* **Clean-room `Apache-2.0` pattern in Sharbh:** Keep local control-plane discovery and mTLS transport in pure Rust (`srxd`, `srx-relay`, `srx-policy`, `ADR-0008`), routing cluster mesh needs to CNCF `Apache-2.0` tools.

```mermaid
flowchart LR
    Mesh["Service Mesh / KV Workload"] --> Block["Sharbh Policy: Consul BSL-1.1 Disqualified"]
    Block -.->|"Recommended External Interop"| Alt["Linkerd / Istio / Cilium / etcd (Apache-2.0)"]
    Alt --> Local["Sharbh srxd + srx-relay (Pure-Rust Control Plane)"]
```

---

## Release Notes and Feature Evolution

* **`v2.1.1` (`2026-12-01`, changelog dated `November 30, 2026`, `30,161` stars, `4,646` forks, `NOASSERTION` / `BSL-1.1`):** Migrated `go-jose/v3` to `go-jose/v4 v4.1.6` (`GH-24135`, `GH-24149`); updated `hashicorp/cap` to `v0.16.0`; bumped `golang.org/x/net` to `v0.62.0` (`GO-2026-6860`, `GO-2026-6866`); upgraded `go.opentelemetry.io/otel` to `v1.47.0` (`GH-24166`) fixing `U+FFFD` length-limit bypass.
* **`v2.1.0` (`2026-10-22`):** Prior major-minor release in the `2.1.x` line (preceded by `v2.1.0-rc2` on `2026-10-13`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/hashicorp/consul`, `go 1.26.11`, local `replace` directives for `api`, `envoyextensions`, `proto-public`, `sdk`, and `troubleshoot`; `LICENSE` (`BSL-1.1`, IBM Corp.).
* **Repository layout:** `acl/`, `agent/`, `api/`, `bench/`, `command/`, `connect/`, `envoyextensions/`, `grafana/`, `proto-public/`, `sdk/`, `sentinel/`, `snapshot/`, `tlsutil/`, `troubleshoot/`, `ui/`.
* **Configuration surface:** HCL/JSON agent files governing datacenter name, gossip bind addresses, Raft bootstrap, Connect CA, and ACL default policy (excluded from Sharbh core).
* **Keybindings:** No TUI keybindings; web dashboard under `ui/` uses browser navigation.

---

## Developer Workflow Analysis

1. **Enforce `BSL-1.1` exclusion:** Block Consul source code, Go SDKs, Envoy extensions, and binaries inside Sharbh.
2. **Route service-mesh users to CNCF options:** Direct cluster teams to [Linkerd](../linkerd2/README.md), [Istio](../istio/README.md), or [Cilium](../cilium/README.md), and KV/Raft users to [etcd](../etcd/README.md).
3. **Preserve local zero-daemon discovery:** Run Sharbh multi-agent IPC over `srxd` and `srx-relay` without requiring a gossip cluster or Envoy sidecars.
4. **Track OTel/JOSE hygiene:** Apply length-limit and token-parsing checks learned from `v2.1.1` across Sharbh telemetry boundaries.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `30,161` stars and `4,646` forks on `hashicorp/consul` (`BSL-1.1` / `NOASSERTION`), release `v2.1.1`.
* **Gossip convergence, Raft throughput, and Envoy sidecar overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` commercial/legal risk:** IBM `Additional Use Grant` prohibits hosted or embedded competitive offerings for `Consul 1.17.0+`.
* **Fixed `go-jose` advisories (`v2.1.1`):** Addressed `GHSA-mgcc-cww5-fp2q`, `GHSA-vvm8-gf78-28g4`, and `GHSA-4w3g-jfj2-cw2q` by removing `go-jose/v3` (`GH-24135`, `GH-24149`).
* **Fixed `golang.org/x/net` advisories (`v2.1.1`):** Addressed `GO-2026-6860` and `GO-2026-6866` via `x/net v0.62.0`.
* **OTel truncation bypass (`v2.1.1`):** Closed `U+FFFD` rune bypass of `AttributeValueLengthLimit` (`GH-24166`).
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; track fixes via release notes and `CHANGELOG`.
* **User pain points:** `BSL-1.1` relicensing; complex multi-DC federation and ACL bootstrapping; Envoy version skew across upgrades.

---

## Architectural Trade-offs and Limitations

* **All-in-one discovery + KV + mesh vs. composable CNCF stack:** Consul bundles gossip, Raft KV, DNS, and Envoy Connect control planes, increasing operational blast radius compared to focused `Apache-2.0` tools (`etcd`, `Linkerd`, `Cilium`).
* **Source-available license restriction:** `BSL-1.1` prevents Sharbh from linking or embedding Consul protocols or code.
* **Heavy sidecar model:** Running Envoy proxies per workload adds memory and upgrade overhead relative to pure-Rust in-process `rustls`/`quinn` transport inside `srx-relay`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Established multi-platform discovery and mesh brand (`30,161` stars, `4,646` forks) spanning VMs and containers. | **`BSL-1.1` restriction** (IBM Corp.) blocks embedding or competitive hosting in `Apache-2.0` products. |
| Unified Raft KV, health checks, DNS catalog, and Envoy Connect mTLS in one architecture. | Complex ACL/gossip operations, Envoy version skew, and frequent JOSE/Go dependency churn. |

| Opportunities | Threats |
| :--- | :--- |
| CNCF `Apache-2.0` meshes ([Linkerd](../linkerd2/README.md), [Istio](../istio/README.md), [Cilium](../cilium/README.md)) and [etcd](../etcd/README.md) cover open needs cleanly. | Kubernetes-native discovery and eBPF networking reduce demand for standalone Consul agents. |
| Ambient/sidecarless meshes lower per-pod memory costs across large clusters. | `BSL-1.1` licensing drives enterprise procurement toward CNCF Graduated alternatives. |

* **Strategic takeaway:** Keep Consul `Disqualified` under `BSL-1.1`, run local Sharbh discovery inside `srxd`/`srx-relay`, and guide cluster users to `Apache-2.0` CNCF projects.

---

## Competitive Positioning and TCO

| Dimension | Consul (`v2.1.1`) | CNCF Stack (`Linkerd`/`etcd`) | Sharbh Local Mesh (`srxd`/`srx-relay`) |
| --- | --- | --- | --- |
| Primary license | **`BSL-1.1` (Disqualified)** | `Apache-2.0` (external `Interop`) | Clean-room `Apache-2.0` core |
| Licensor / governance | IBM Corp. (HashiCorp) | CNCF | Open `Apache-2.0` / DCO |
| Pricing / cost | Source-available + paid HCP/Enterprise (`Undisclosed` ARR) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted Raft cluster | Self-hosted cluster | Local-first zero-cluster daemon |
| Extensibility | Envoy extensions + Sentinel | Gateway API / CRDs | `srx-policy` (`Cedar`) + traits |

* **Operational TCO:** Avoids `BSL-1.1` license exposure and removes gossip/Raft/Envoy overhead from developer workstations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / SRE engineer:** Wants reliable service discovery, health checks, and mTLS without `BSL-1.1` license ambiguity.
* **Legal / compliance team:** Wants zero `BSL-1.1` code, proto definitions, or binaries inside Sharbh.
* **Backend developer:** Wants predictable local service routing without maintaining gossip rings or ACL bootstrap tokens.
* **Switching costs:** High for VM-heavy estates tied to Consul KV, DNS, and Consul-Template; lower for Kubernetes-only workloads moving to `Linkerd`, `Istio`, `Cilium`, or `etcd`.

---

## STRIDE Threat Model

| Category | Risk in Consul (`v2.1.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Vulnerable JWT/JOSE verification (`go-jose/v3`) | Pure-Rust signed transport in `srx-relay` |
| **Tampering** | `BSL-1.1` code enters `Apache-2.0` repo | Enforce CI license exclusion gate |
| **Repudiation** | Truncated OTel attributes hide audit text (`GH-24166`) | Byte-safe append-only logs in `srxd` |
| **Information Disclosure** | Overbroad ACL token reads KV secrets | Default-deny `srx-policy` (`Cedar`) rules |
| **Denial of Service** | Gossip storm or Raft leader churn | No gossip/Raft daemon inside local ADE |
| **Elevation of Privilege** | Permissive Connect service intentions | Explicit capability grants per workspace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` Consul code/proto linked in Sharbh | Critical | Low | Legal compliance of repo | CI license scanner | Remove artifact; keep `Disqualified` |
| Stale `go-jose/v3` JWT library in prod | High | Medium | Token/auth bypass risk | Dependency audit | Upgrade to `v2.1.1+` or migrate |
| OTel `U+FFFD` truncation bypass | Medium | Low | Telemetry integrity/memory | OTel version check | Upgrade `otel` to `v1.47.0+` |
| Multi-DC Envoy sidecar skew outage | High | Medium | Mesh traffic drops | Readiness probes | Roll out matching CNCF mesh |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise infrastructure teams managing hybrid VM-plus-Kubernetes service discovery and mTLS across datacenters. |
| **Positioning & Messaging** | Markets distributed service networking and dynamic configuration (`www.consul.io`, `v2.1.1`) under IBM/HashiCorp. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/consul` (`30,161` stars), HashiCorp package repos, container images, and HCP Consul Dedicated. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` binary paired with paid HCP Consul and Enterprise tiers. Post-IBM-acquisition standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer service-discovery adoption upgraded into enterprise multi-DC governance, Sentinel policies, and HCP managed control planes. |
| **Ecosystem, Partnerships & Moats** | VM-to-K8s bridge heritage, `30,161`-star brand, Envoy integration, and IBM enterprise sales channels. |
| **Retention, Expansion & Risks** | Deep Consul KV/DNS coupling sustains brownfield retention; CNCF meshes and `BSL-1.1` limit greenfield wins. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Exclude `BSL-1.1` Consul completely while pointing cluster teams to `Apache-2.0` [Linkerd](../linkerd2/README.md), [Istio](../istio/README.md), [Cilium](../cilium/README.md), and [etcd](../etcd/README.md).
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep local session routing inside `srxd` and `srx-relay` with zero gossip daemon or Envoy sidecar footprint.
* **Auditability & governance counter-messaging:** Guarantee zero IBM `BSL-1.1` competitive-offering restrictions and byte-safe audit logging (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Consul Effective Today

* Unified gossip health checking, Raft KV storage, DNS discovery, and Envoy Connect mTLS across hybrid VM and container fleets (`30,161` stars, `4,646` forks).

### 2. How Sharbh Outperforms or Replaces It

* **Zero `BSL-1.1` legal exposure:** Excludes Consul source, `proto-public/` schemas, SDKs, and binaries from the Sharbh `Apache-2.0` workspace (`AGENTS.md`).
* **Open CNCF alternatives:** Routes Kubernetes mesh and KV workflows to [Linkerd](../linkerd2/README.md), [Istio](../istio/README.md), [Cilium](../cilium/README.md), and [etcd](../etcd/README.md).
* **Pure-Rust local control plane:** Runs session discovery and policy enforcement directly inside `srxd`, `srx-relay`, and `srx-policy` (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Source-available `BSL-1.1` restrictions limiting competitive hosting or embedding.
* Heavy gossip, Raft, and Envoy sidecar stacks on developer workstations.
* Go JOSE/OTel transitive dependency churn inside local ADE components.

---

## Primary Sources

* [hashicorp/consul Repository (BSL-1.1)](https://github.com/hashicorp/consul)
* [Consul `LICENSE` (BSL-1.1, IBM Corp.)](https://github.com/hashicorp/consul/blob/main/LICENSE)
* [Consul `v2.1.1` Release Notes](https://github.com/hashicorp/consul/releases/tag/v2.1.1)
* [Consul Official Website](https://www.consul.io)

---

## Cross-References

* [Linkerd Dossier](../linkerd2/README.md)
* [Istio Dossier](../istio/README.md)
* [Cilium Dossier](../cilium/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
