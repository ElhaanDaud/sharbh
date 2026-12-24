# CoreDNS

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [coredns/coredns](https://github.com/coredns/coredns) *(`coredns.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.9` floor in `go.mod`, built with Go `1.27.3`) chained-plugin DNS server (`.circleci/`, `.github/`, `core/`, `coremain/`, `man/`, `notes/`, `pb/`, `plugin/`, `request/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CoreDNS** (`coredns/coredns`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coredns/coredns` | SPDX `Apache-2.0` | release `v1.15.0` | stars `14,534` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `coredns` Go server binary (`coremain/`) driven by `Corefile` configuration and plugin flags. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless DNS daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Exposes Prometheus metrics and health HTTP endpoints only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `miekg/coredns` redirects to `coredns/coredns` on GitHub.
* **Go toolchain baseline (`v1.15.0`):** `go.mod` declares `go 1.26.9` while `v1.15.0` builds with Go `1.27.3` for `7` security fixes.
* **New `v1.15.0` plugin capabilities:** Adds DoQ upstream forwarding, optional JSON query logging, authenticated RFC 2136 dynamic DNS updates, SIIT, `expr-lang` templates, and PROXY protocol v2 metadata.
* **Transport security parity caveat:** Multiple `2026` High advisories hit non-UDP/TCP transports (DoH, DoQ, gRPC, DoH3).

---

## Core Concepts and Technical Mechanisms

* **Chained-plugin DNS pipeline (`core/`, `plugin/`):** Routes queries through ordered plugins compiled over `coredns/caddy` (`v1.1.4`).
* **Kubernetes service discovery:** Serves cluster DNS records for Services, Endpoints, and headless pods across Kubernetes clusters.
* **DoQ upstream forwarding (`v1.15.0`):** Supports DNS-over-QUIC upstreams alongside UDP, TCP, DoT, DoH, and gRPC.
* **Cloud DNS integrations (`go.mod`):** Pulls AWS Route53/Secrets Manager SDKs and Azure DNS SDKs directly into the server binary.
* **Structured logging and `dnstap` (`go.mod`):** Emits optional JSON query logs (`v1.15.0`) and `dnstap` frame streams (`golang-dnstap v0.4.0`).
* **Expression templates and RFC 2136 (`v1.15.0`):** Adds `expr-lang/expr` (`v1.18.1`) template evaluation, SIIT support, and authenticated dynamic DNS updates.
* **Go `1.27.3` security sweep (`v1.15.0`):** Covers `CVE-2026-56865`, `CVE-2026-56864`, `CVE-2026-33818`, `CVE-2026-97032`, `CVE-2026-78659`, `CVE-2026-97031`, and `CVE-2026-111943`.
* **Custom transport auth and DoS fixes (`2026-09`):** `CVE-2026-86003` (`GHSA-9gm5-9rfh-m6vx`) bypassed `UPDATE` rejection on DoH/DoQ/gRPC; `CVE-2026-82399` (`GHSA-mrg3-qvqr-jw29`) caused unauth memory exhaustion.
* **Packet-panic and rewrite fixes (`2026-07`):** `CVE-2026-62309` (`GHSA-9rvv-m5g5-wc8r`) crashed `proxyproto` on a 28-byte packet; `CVE-2026-62299` (`GHSA-9pmm-cxww-rrr7`) panicked `rewrite` EDNS0 revert.
* **TSIG, DoQ, and ACL fixes (`2026-04`):** `CVE-2026-35579` bypassed TSIG on gRPC/QUIC/DoH/DoH3; `CVE-2026-32934` left DoQ backlog unbounded; `CVE-2026-33489` bypassed transfer subzone ACLs.
* **Why Sharbh uses it as Interop:** Sharbh validates `Corefile` policies read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`) without embedding a Go DNS server or cloud SDK tree inside the ADE.

```mermaid
flowchart LR
    CF["Corefile and Zone Config"] --> DNS["CoreDNS v1.15.0 (Apache-2.0)"]
    DNS --> Up["UDP / TCP / DoQ / DoH / K8s DNS"]
    CF --> Srx["Sharbh srx-verify Corefile and ACL Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.15.0` (`2026-10-21`, pushed `2026-12-23`, `14,533` stars, `2,612` forks, `Apache-2.0`):** Added DoQ upstream forwarding, JSON query logging, authenticated RFC 2136 dynamic DNS updates, SIIT, `expr-lang` templates, and PROXY protocol v2 metadata; built with Go `1.27.3` patching `7` CVEs.
* **Preceding `v1.14.x` releases:** `v1.14.7` (`2026-08-19`) and `v1.14.6` (`2026-07-10`) bracketed the July and September `2026` advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/coredns/coredns`, `go 1.26.9` (release built on `1.27.3`), `coredns/caddy v1.1.4`, `expr-lang/expr v1.18.1`, `golang-dnstap v0.4.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.circleci/`, `.github/`, `core/`, `coremain/`, `man/`, `notes/`, `pb/`, `plugin/`, `request/`, `test/`.
* **Configuration surface:** `Corefile` server blocks configuring zones, `forward`, `kubernetes`, `cache`, `transfer`, `rewrite`, `proxyproto`, and TLS/DoQ endpoints.
* **Keybindings:** None (daemon and `Corefile` config).

---

## Developer Workflow Analysis

1. **Pin `v1.15.0+` builds:** Pull Go `1.27.3` security fixes and all `2026` transport/parser CVE remediations.
2. **Audit non-UDP/TCP transports explicitly:** Test `transfer`, `TSIG`, and `UPDATE` ACL rules across DoH, DoQ, DoH3, and gRPC listeners.
3. **Disable unused plugins:** Avoid enabling `proxyproto`, `rewrite`, or cloud DNS plugins unless required and configured safely.
4. **Lint `Corefile` inside Sharbh:** Review zone transfer stanzas and upstream TLS settings read-only via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,533` stars and `2,612` forks on `coredns/coredns` (`Apache-2.0`), release `v1.15.0`.
* **QPS, cache hit latency, and pod RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9gm5-9rfh-m6vx` / `CVE-2026-86003` (High, `2026-09-05`):** DoH, DoQ, and gRPC bypass `UPDATE` rejection enforced on UDP/TCP.
* **`GHSA-mrg3-qvqr-jw29` / `CVE-2026-82399` (High, `2026-09-01`):** Unauthenticated memory exhaustion in custom transports.
* **`GHSA-9rvv-m5g5-wc8r` / `CVE-2026-62309` (High, `2026-07-10`):** `proxyproto` panics on PPv2 non-UDP datagram (28-byte packet remote DoS).
* **`GHSA-vp29-5652-4fw9` / `CVE-2026-35579` (High, `2026-04-25`):** TSIG authentication bypass on gRPC, QUIC, DoH, and DoH3 transports.
* **`GHSA-2wpx-qpw2-g5h5` / `CVE-2026-32934` (High, `2026-04-25`):** Unbounded DoQ worker-pool stream backlog.
* **`GHSA-h8mm-c463-wjq3` / `CVE-2026-33489` (High, `2026-04-25`):** Transfer stanza lexicographic compare bypasses subzone ACLs.
* **`GHSA-9pmm-cxww-rrr7` / `CVE-2026-62299` (Medium, `2026-07-13`):** `rewrite` EDNS0 response-revert nil-pointer panic DoS.
* **`GHSA-74w3-63xv-x9mv` / `CVE-2026-62994` (Low, `2026-07-10`):** `k8s_external` headless AXFR empty batch panic in `transfer`.
* **User pain points:** High `2026` High-severity CVE volume across newer transports, heavy compiled-in cloud SDKs, and subtle `Corefile` plugin ordering bugs.

---

## Architectural Trade-offs and Limitations

* **Modular Go DNS server vs. transport parity surface:** CoreDNS keeps Kubernetes DNS simple and extensible, yet adding DoQ, DoH, DoH3, and gRPC exposed repeated auth/DoS parity bugs relative to UDP/TCP.
* **External cluster DNS:** Sharbh never embeds DNS servers or cloud DNS SDKs inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated default Kubernetes DNS (`14,533` stars, `2,612` forks, `Apache-2.0`) with flexible chained plugins. | Six High `2026` CVEs across DoH/DoQ/gRPC auth bypass, TSIG bypass, `proxyproto` panic, and transfer ACL flaws. |
| `v1.15.0` adds DoQ forwarding, JSON logs, `expr-lang` templates, and Go `1.27.3` CVE sweep. | Heavy compiled-in AWS/Azure SDK footprint and tricky `Corefile` plugin ordering. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs directly with [ExternalDNS](../external-dns/README.md) for hybrid cluster and external DNS automation. | Non-UDP/TCP transport bugs push strict operators to keep DNS on minimal UDP/TCP/DoT profiles. |
| `Corefile` lint rules integrate cleanly into Sharbh `srx-verify` reviews. | Cloud-managed DNS resolvers reduce custom CoreDNS operations outside clusters. |

* **Strategic takeaway:** Treat CoreDNS as external `Apache-2.0` `Interop` cluster DNS pinned to `v1.15.0+` with `Corefile` checks in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | CoreDNS (`v1.15.0`) | ExternalDNS (`v0.24.0`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Authoritative/forwarding DNS | K8s-to-DNS record syncer | Read-only `Corefile`/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Needs DNS provider API | Fail-closed local-first default |
| Extensibility | Go plugins + `Corefile` | Provider plugins + CRDs | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; DNS availability SLAs and rapid security-patch rollouts dominate ops cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes administrator:** Wants reliable in-cluster service discovery with minimal `Corefile` boilerplate.
* **Network SRE:** Wants DoQ upstream forwarding, `dnstap` telemetry, and JSON query logs (`v1.15.0`).
* **Security engineer:** Wants consistent ACL, `TSIG`, and `UPDATE` enforcement across every DNS transport.
* **Switching costs:** Low to moderate; Kubernetes ships CoreDNS by default with simple `Corefile` configs.

---

## STRIDE Threat Model

| Category | Risk in CoreDNS (`v1.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | TSIG bypass on gRPC/QUIC/DoH/DoH3 (`CVE-2026-35579`) | Pin `v1.15.0+`; restrict non-UDP transports |
| **Tampering** | `UPDATE` rejection bypassed on DoH/DoQ/gRPC (`CVE-2026-86003`) | Enforce RFC 2136 auth and disable unused listeners |
| **Repudiation** | Unlogged zone query anomalies | Enable JSON query logs or `dnstap` externally |
| **Information Disclosure** | Subzone transfer ACL bypass (`CVE-2026-33489`) | Audit `transfer` stanzas inside `srx-verify` |
| **Denial of Service** | `proxyproto` 28-byte panic / unbounded DoQ backlog | Pin `v1.15.0+`; cap stream/query limits |
| **Elevation of Privilege** | Broad cloud DNS IAM credentials | Scope Route53/Azure IAM strictly to target zones |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `proxyproto` 28-byte packet panic | High | Medium | Cluster DNS outage | Version + crash alert | Upgrade to `v1.15.0+`; disable unused plugin |
| TSIG / `UPDATE` bypass on DoH/DoQ | High | Medium | Unauthorized zone mutations | Transport ACL audit | Patch and restrict transport listeners |
| Unbounded DoQ memory exhaustion | High | Medium | CoreDNS pod OOM | RSS + backlog metrics | Pin `v1.15.0+`; bound concurrency |
| `rewrite` EDNS0 nil-pointer panic | Medium | Low | Query failure / restart | Error spike | Upgrade and test `rewrite` rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Every Kubernetes platform team and network SRE deploying cluster service discovery or plugin-based DNS. |
| **Positioning & Messaging** | Markets "a DNS server that chains plugins" (`coredns.io`, `v1.15.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed by default inside Kubernetes, `coredns/coredns` (`14,533` stars), and CNCF distributions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-effort default pull: teams inherit CoreDNS inside Kubernetes and extend its `Corefile` as needs grow. |
| **Ecosystem, Partnerships & Moats** | CNCF-graduated status, default Kubernetes inclusion, and `14,533`-star community. |
| **Retention, Expansion & Risks** | Default installation anchors usage; recurring `2026` transport CVEs keep patch scrutiny high. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat CoreDNS as external `Apache-2.0` `Interop` DNS checked read-only by `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let Sharbh lint `Corefile` security posture without pulling Go DNS or cloud SDKs.
* **Boundary messaging:** Require `v1.15.0+`, flag exposed `transfer`/DoQ/DoH/`proxyproto` settings, and isolate daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CoreDNS Effective Today

* Serves as the CNCF-graduated `Apache-2.0` DNS standard (`14,533` stars, `v1.15.0`) with chained plugins, DoQ forwarding, and JSON logging.

### 2. How Sharbh Outperforms or Uses It

* **Static `Corefile` verification:** `srx-verify` and `srx-policy` audit `transfer` ACLs, enabled transports, and version floors (`srxd`, `ADR-0008`).
* **Zero cloud-SDK bloat:** Keeps AWS/Azure DNS SDKs and Go DNS listeners strictly outside Sharbh core.
* **Unified transport discipline:** Confirms Sharbh's own RPC endpoints apply identical authorization rules across every transport.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enforcing `UPDATE` or `TSIG` checks on UDP/TCP while skipping them on DoH, DoQ, or gRPC (`CVE-2026-86003`, `CVE-2026-35579`).
* Leaving custom transport or DoQ worker pools without strict memory and backlog bounds (`CVE-2026-82399`, `CVE-2026-32934`).
* Panicking DNS parsers on malformed 28-byte packets (`CVE-2026-62309`).

---

## Primary Sources

* [coredns/coredns Repository (Apache-2.0)](https://github.com/coredns/coredns)
* [CoreDNS Official Website](https://coredns.io)
* [CoreDNS `v1.15.0` Release Notes](https://github.com/coredns/coredns/releases/tag/v1.15.0)
* [GHSA-9gm5-9rfh-m6vx (`CVE-2026-86003`)](https://github.com/coredns/coredns/security/advisories/GHSA-9gm5-9rfh-m6vx)
* [GHSA-mrg3-qvqr-jw29 (`CVE-2026-82399`)](https://github.com/coredns/coredns/security/advisories/GHSA-mrg3-qvqr-jw29)
* [GHSA-9rvv-m5g5-wc8r (`CVE-2026-62309`)](https://github.com/coredns/coredns/security/advisories/GHSA-9rvv-m5g5-wc8r)
* [GHSA-vp29-5652-4fw9 (`CVE-2026-35579`)](https://github.com/coredns/coredns/security/advisories/GHSA-vp29-5652-4fw9)
* [GHSA-2wpx-qpw2-g5h5 (`CVE-2026-32934`)](https://github.com/coredns/coredns/security/advisories/GHSA-2wpx-qpw2-g5h5)
* [GHSA-h8mm-c463-wjq3 (`CVE-2026-33489`)](https://github.com/coredns/coredns/security/advisories/GHSA-h8mm-c463-wjq3)
* [GHSA-9pmm-cxww-rrr7 (`CVE-2026-62299`)](https://github.com/coredns/coredns/security/advisories/GHSA-9pmm-cxww-rrr7)

---

## Cross-References

* [ExternalDNS Dossier](../external-dns/README.md)
* [MetalLB Dossier](../metallb/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Caddy Dossier](../caddy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
