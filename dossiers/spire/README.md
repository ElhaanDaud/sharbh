# SPIRE

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [spiffe/spire](https://github.com/spiffe/spire) *(`spiffe.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) SPIFFE Runtime Environment for workload identity and attestation (`cmd/`, `conf/`, `doc/`, `examples/`, `pkg/`, `proto/`, `release/`, `script/`, `support/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SPIRE** (`spiffe/spire`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `spiffe/spire` | SPDX `Apache-2.0` | release `v1.17.0` | stars `2,682` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `spire-server` and `spire-agent` Go CLIs (`cmd/`) plus `x509 mint`, `entry`, `agent`, and `healthcheck` subcommands. |
| **TUI** | None | Structured CLI tables, JSON flags, and daemon log streams. |
| **Desktop GUI** | None | Headless identity daemon and control plane. |
| **IDE** | None | No native IDE extension. |
| **Web** | Partial | Exposes HTTP/gRPC endpoints such as `/spiffe/bundle`; no official admin web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Standalone graduation:** Graduates from the grouped [SPIFFE / SPIRE](../spiffe-spire/README.md) overview into a dedicated runtime dossier.
* **`v1.17.0` post-quantum KMS options:** `aws_kms` accepts `ml-dsa-44`, `ml-dsa-65`, and `ml-dsa-87` signing keys (`#7530`) plus `replica_regions` (`#7262`).
* **Linux `pidfd` workload attestation:** `v1.17.0` adds `SO_PEERPIDFD` tracking (`#7499`) and `allow_pidfd_uid_gid_mismatch` for safer peer identity checks.
* **WIT-SVID and mint flags:** Adds `wit_svid_ttl` and `-witSVIDTTL` (`#7538`), `-keyType` on `x509 mint` (`#7541`), and `enable_spiffe_bundle_endpoint` for `/spiffe/bundle` (`#7508`).

---

## Core Concepts and Technical Mechanisms

* **Control-plane and node-agent split (`cmd/`, `pkg/`):** Separates `spire-server` signing authority from per-node `spire-agent` Workload API daemons.
* **X.509-SVID, JWT-SVID, and WIT-SVID issuance:** Issues short-lived cryptographic workload identities over the local Unix domain socket Workload API.
* **Node and workload attestation plugins:** Verifies host and process selectors through pluggable `NodeAttestor`, `WorkloadAttestor`, and `KeyManager` interfaces.
* **Post-quantum `aws_kms` support (`#7530`):** Supports `ml-dsa-44`, `ml-dsa-65`, and `ml-dsa-87` signing algorithms and multi-region key replication via `replica_regions` (`#7262`).
* **Kernel `SO_PEERPIDFD` tracking (`#7499`):** Uses Linux `pidfd` descriptors instead of bare PID lookups to prevent PID-reuse races during attestation.
* **`allow_pidfd_uid_gid_mismatch` knob:** Provides controlled compatibility when peer credentials diverge during container user-namespace transitions.
* **Workload Identity Token TTL control (`#7538`):** Exposes `wit_svid_ttl` configuration and `-witSVIDTTL` CLI flags to bound token lifetime tightly.
* **CLI mint key selection (`#7541`):** Adds `-keyType` on `spire-server x509 mint` for explicit elliptic-curve or RSA key material choice.
* **SPIFFE bundle endpoint (`#7508`):** Exposes trust bundles at `/spiffe/bundle` when `enable_spiffe_bundle_endpoint` is enabled for federation peers.
* **Protocol buffers and trust contracts (`proto/`):** Defines gRPC APIs for registration entries, bundle federation, and delegated identity distribution.
* **Why Sharbh uses it as Interop:** Sharbh consumes issued SVIDs inside `srx-policy` and `srx-sandbox` (`srxd`, `ADR-0008`) through an optional local Workload API client without bundling the Go `spire-server` control plane.

```mermaid
flowchart LR
    Srv["spire-server v1.17.0 (Apache-2.0)"] --> Agent["spire-agent (SO_PEERPIDFD)"]
    Agent --> Sock["Unix Workload API Socket"]
    Sock --> Sbx["Sharbh srx-sandbox and srx-policy"]
```

---

## Release Notes and Feature Evolution

* **`v1.17.0` (`2026-12-21`, `2,682` stars, `742` forks, `Apache-2.0`):** Added `ml-dsa-44`/`65`/`87` in `aws_kms` (`#7530`), `replica_regions` (`#7262`), `SO_PEERPIDFD` tracking (`#7499`), `allow_pidfd_uid_gid_mismatch`, `wit_svid_ttl`/`-witSVIDTTL` (`#7538`), `-keyType` on `x509 mint` (`#7541`), and `enable_spiffe_bundle_endpoint` (`/spiffe/bundle`, `#7508`).
* **Go toolchain baseline:** Targets `go 1.27.5` with modular server, agent, and support binaries.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/spiffe/spire`, `go 1.27.5`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `cmd/`, `conf/`, `doc/`, `examples/`, `pkg/`, `proto/`, `release/`, `script/`, `support/`, `test/`.
* **Configuration surface:** HCL server and agent files defining `trust_domain`, `data_dir`, `plugins`, `wit_svid_ttl`, `enable_spiffe_bundle_endpoint`, and `allow_pidfd_uid_gid_mismatch`.
* **Keybindings:** None (daemon and CLI workflow).

---

## Developer Workflow Analysis

1. **Deploy external SPIRE control plane:** Run `spire-server` and `spire-agent` in the target cluster or host infrastructure.
2. **Enable `SO_PEERPIDFD` attestation:** Require Linux kernels that expose `pidfd` descriptors to avoid PID-reuse races (`#7499`).
3. **Register short-lived workload entries:** Bind selectors strictly and cap `wit_svid_ttl` (`#7538`) for minimal exposure windows.
4. **Consume SVIDs inside Sharbh:** Connect `srx-policy` and `srx-sandbox` to the read-only Unix socket without mounting signing keys (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,682` stars and `742` forks on `spiffe/spire` (`Apache-2.0`), release `v1.17.0`.
* **Attestation latency and agent RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-m7vp-hqwv-7m5x` / `CVE-2021-44716`:** Historical advisory affecting SPIRE server/agent trust handling; remediated in newer releases.
* **`GHSA-q7gm-mjrg-44h9` / `CVE-2021-27099`:** Historical attestation flaw allowing unintended identity issuance under specific plugin configurations.
* **`GHSA-h746-rm5q-8mgq` / `CVE-2021-27098`:** Historical path or selector validation advisory fixed upstream.
* **User pain points:** Complex HCL plugin tuning, bootstrap token hygiene, multi-cluster federation bundle rotation, and kernel version requirements for `SO_PEERPIDFD`.

---

## Architectural Trade-offs and Limitations

* **Strong workload attestation vs. operational weight:** SPIRE provides cryptographically verifiable identity across Kubernetes and VMs, yet requires dedicated CA management, datastore storage, and per-node agents.
* **External control plane:** Sharbh avoids embedding a Go CA server inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated `Apache-2.0` standard with post-quantum `ml-dsa` KMS support (`#7530`) and `SO_PEERPIDFD` attestation (`#7499`). | Complex multi-plugin HCL configuration and datastore lifecycle burden. |
| Supports X.509-SVID, JWT-SVID, WIT-SVID, and `/spiffe/bundle` federation (`#7508`). | Historical attestation CVEs (`CVE-2021-44716`, `CVE-2021-27099`, `CVE-2021-27098`) demand disciplined upgrades. |

| Opportunities | Threats |
| :--- | :--- |
| Supplies zero-secret workload identity to `srx-sandbox` and `srx-policy` sessions. | [Cert-Manager](../cert-manager/README.md) (`Apache-2.0`) and [Istio](../istio/README.md) (`Apache-2.0`) overlap for Kubernetes-only mTLS. |
| Early `ml-dsa-44`/`65`/`87` adoption positions SPIRE for post-quantum compliance mandates. | Cloud-native IAM workload identity systems reduce standalone SPIRE demand in single-cloud shops. |

* **Strategic takeaway:** Use SPIRE as optional `Apache-2.0` `Interop` for workload identity when clusters already operate it, and keep CA management outside `srxd`.

---

## Competitive Positioning and TCO

| Dimension | SPIRE (`v1.17.0`) | Vault (`BSL-1.1`) | Sharbh Identity (`srx-policy`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `BSL-1.1` | Clean-room `Apache-2.0` core |
| Focus | Workload SVID attestation | Secrets engine and PKI | Local capability tokens |
| Pricing / cost | `$0` OSS | Proprietary commercial tiers | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local CA | Supported | Fail-closed local-first default |
| Extensibility | Go plugin RPC | Vault plugins | `Cedar` policies + `WASI` |

* **Operational TCO:** Free `Apache-2.0` software license (`$0`), offset by operator overhead for HA datastores, KMS keys, and federation bundles.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform security engineer:** Wants short-lived, attested workload certificates without static bearer tokens or long-lived secret files.
* **Infrastructure SRE:** Wants automated bundle rotation via `/spiffe/bundle` and post-quantum KMS readiness (`ml-dsa-65`).
* **AI agent runtime operator:** Wants sandboxed processes to prove identity without exposing signing keys.
* **Switching costs:** High once microservices, proxies, and federation peers rely on SPIRE trust domains and registration entries.

---

## STRIDE Threat Model

| Category | Risk in SPIRE (`v1.17.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | PID-reuse race during workload attestation | Require `SO_PEERPIDFD` (`#7499`) on Linux hosts |
| **Tampering** | Compromised node attestor injects rogue entries | Restrict `spire-server` registration API via RBAC |
| **Repudiation** | Unaudited `x509 mint` manual issuance | Log external identity claims in `srxd` audit trail |
| **Information Disclosure** | Exposed Workload API socket or SVID leak | Mount socket read-only inside `srx-sandbox` only |
| **Denial of Service** | CA outage prevents short-lived SVID renewal | Fail closed in `srx-policy` with clear status |
| **Elevation of Privilege** | Broad selector grants privileged SVID | Keep `allow_pidfd_uid_gid_mismatch` off by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| PID-reuse attestation mismatch | High | Low | Wrong SVID issued | Kernel `SO_PEERPIDFD` check | Require `pidfd`-capable kernel |
| Expired SVID during server outage | High | Medium | mTLS connection drops | Healthcheck and TTL metrics | Restore HA server quorum |
| Over-broad registration selector | High | Medium | Unauthorized workload identity | Entry audit in CI | Narrow pod/process selectors |
| Misconfigured `replica_regions` KMS | Medium | Low | Regional signing failure | KMS failover drill | Validate `aws_kms` config |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated enterprises, financial platforms, and multi-cloud Kubernetes teams that require cryptographic workload identity. |
| **Positioning & Messaging** | Markets CNCF-graduated `Apache-2.0` SPIFFE Runtime Environment (`spiffe.io`, `v1.17.0`) with zero vendor lock-in. |
| **Distribution & Acquisition Channels** | Distributed through `spiffe/spire` (`2,682` stars), CNCF community channels, container images, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise vendor distributions report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Architecture-led adoption by platform security teams migrating away from static API keys and long-lived certificates. |
| **Ecosystem, Partnerships & Moats** | Deep CNCF integration with Envoy, Istio, Cilium, and emerging post-quantum `aws_kms` support. |
| **Retention, Expansion & Risks** | Trust-domain lock-in drives retention; competes with cloud-native IAM federation and service-mesh built-in CAs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat SPIRE as an optional `Apache-2.0` `Interop` identity provider for `srx-sandbox` and `srx-policy`.
* **Zero-lock-in land-and-expand path:** Let solo developers run Sharbh with zero CA setup, while enterprises attach existing Workload API sockets.
* **Boundary messaging:** Require `SO_PEERPIDFD` (`#7499`), cap `wit_svid_ttl` (`#7538`), and keep `spire-server` out of `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SPIRE Effective Today

* Delivers vendor-neutral `Apache-2.0` workload attestation (`v1.17.0`, `2,682` stars) with `SO_PEERPIDFD` (`#7499`) and post-quantum `ml-dsa` KMS support (`#7530`).

### 2. How Sharbh Outperforms or Uses It

* **Zero-bloat client boundary:** `srx-policy` consumes SVIDs over the local Workload API socket inside `srx-sandbox` (`srxd`, `ADR-0008`).
* **Local-first default:** Solo Sharbh users need zero SPIRE server or datastore to start coding safely.
* **Strict fail-closed policy:** Maps verified SPIFFE IDs onto declarative `Cedar` policy rules inside Sharbh.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring operators to run a separate Go CA server and datastore for local developer workflows.
* Relying on bare PID lookups vulnerable to reuse races instead of `SO_PEERPIDFD`.
* Leaving permissive `allow_pidfd_uid_gid_mismatch` flags enabled by default.

---

## Primary Sources

* [spiffe/spire Repository (Apache-2.0)](https://github.com/spiffe/spire)
* [SPIFFE / SPIRE Official Website](https://spiffe.io)
* [SPIRE `v1.17.0` Release Notes](https://github.com/spiffe/spire/releases/tag/v1.17.0)
* [GHSA-m7vp-hqwv-7m5x (`CVE-2021-44716`)](https://github.com/spiffe/spire/security/advisories/GHSA-m7vp-hqwv-7m5x)
* [GHSA-q7gm-mjrg-44h9 (`CVE-2021-27099`)](https://github.com/spiffe/spire/security/advisories/GHSA-q7gm-mjrg-44h9)
* [GHSA-h746-rm5q-8mgq (`CVE-2021-27098`)](https://github.com/spiffe/spire/security/advisories/GHSA-h746-rm5q-8mgq)

---

## Cross-References

* [SPIFFE / SPIRE Overview Dossier](../spiffe-spire/README.md)
* [Vault Dossier](../vault/README.md)
* [Cert-Manager Dossier](../cert-manager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
