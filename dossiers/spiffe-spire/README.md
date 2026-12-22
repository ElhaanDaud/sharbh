# SPIFFE / SPIRE

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [spiffe/spire](https://github.com/spiffe/spire)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go control plane (`spire-server`) and node agent (`spire-agent`) implementing open `SPIFFE` Workload API gRPC specifications
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`SPIFFE / SPIRE`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `spiffe/spire` | SPDX `Apache-2.0` | release `v1.16.1` | stars `2,677` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `spire-server` and `spire-agent` binaries for entries, registration, healthchecks, and SVID inspection. |
| **TUI** | None | Standard CLI tables and JSON outputs; no full-screen TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Community dashboards and Kubernetes integrations; core project exposes gRPC/metrics APIs. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Workload API socket:** `SPIFFE_ENDPOINT_SOCKET` points SDK clients (such as `unix:///run/spire/sockets/agent.sock`) to the local `spire-agent` gRPC socket.
* **SVID TTL tuning:** Registration entries configure short TTLs to shrink exposure windows during network partitions.
* **Unix attestor plugin:** Node-local `unix` workload attestors match process UID, GID, and executable path hashes when running outside Kubernetes.
* **Server healthcheck CLI:** `spire-server healthcheck` and `spire-agent healthcheck` expose readiness probes for orchestration.
* **Registration entry CLI:** `spire-server entry create -spiffeID ... -parentID ... -selector ...` binds workload attestation selectors to issued `SPIFFE ID` URIs.
* **Debug bundle inspection:** `spire-agent api fetch x509` and `spire-agent api fetch jwt` verify rotated SVID payloads directly from the local Workload API socket.

---

## Core Concepts and Technical Mechanisms

`SPIFFE` and `SPIRE` (`v1.16.1`, `Apache-2.0`, `2,677` stars) are CNCF Graduated standards and Go daemons delivering cryptographic workload identity across clusters without long-lived static secrets.

* **`SPIFFE ID` URI:** Assigns each workload a canonical identity formatted as `spiffe://<trust-domain>/<path>` decoupled from ephemeral IP addresses or pod names.
* **Short-lived `X509-SVID` and `JWT-SVID`:** Mints and automatically rotates short-lived X.509 certificates and JWT identity documents for mutual TLS (`mTLS`) and service authentication.
* **Local gRPC Workload API:** Serves rotated SVIDs and trust bundles to workloads over a local Unix domain socket without static bootstrap tokens in environment variables.
* **Node and workload attestation:** Verifies host identity (cloud metadata, `TPM`, Kubernetes join tokens) and workload identity (Kubernetes pod UID, Unix UID/PID, `Docker` labels) before issuing SVIDs.
* **Federation across trust domains:** Exchanges trust bundles between distinct clusters so multi-region workers authenticate each other mutually.
* **Cluster-edge scope:** Operates exclusively inside Sharbh's optional `srx-cluster` edge, separate from local laptop OS peer-credential sockets.
* **Attenuation compatibility:** Pairs with Sharbh delegation tokens carrying `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}`.
* **Automatic SVID rotation:** Pushes refreshed `X509-SVID` and `JWT-SVID` bundles over the streaming gRPC Workload API well before expiry so long-lived workers avoid dropped `mTLS` sessions.
* **Pluggable trust stores:** Supports external CA backends, `Vault`, `cert-manager`, cloud KMS signers, and local disk keys through `KeyManager` and `UpstreamAuthority` plugins.
* **Zero static secret injection:** Eliminates long-lived shared bearer tokens from pod manifests and `/proc/<pid>/environ`.

```mermaid
flowchart LR
  Local["Local Laptop Session"] --> Peer["SO_PEERCRED / LOCAL_PEERCRED + Cap Token"]
  Cluster["Remote Burst Worker (srx-cluster)"] --> Agent["spire-agent Workload API (UDS gRPC)"]
  Agent --> SVID["Short-lived X509-SVID / JWT-SVID"]
  SVID --> Server["spire-server (Node and Workload Attestation)"]
  Peer --> Trait["Principal Trait (srx-kernel)"]
  SVID --> Trait
```

---

## Release Notes and Feature Evolution

* **`v1.16.1` (`2,677` stars, pushed `2026-12-17`):** Mature CNCF Graduated `Apache-2.0` release line with hardened attestation plugins, federation, and streaming Workload API rotation.
* **Ecosystem adoption:** Widely deployed alongside Kubernetes, `Envoy`, `kube-rs`, `async-nats`, and `kgateway`/`agentgateway`.
* **Sharbh intake status (verified `2026-12-20`):** Optional cluster-edge **`Interop`** target inside `srx-cluster`; zero Go daemons on solo laptops.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `SPIFFE_ENDPOINT_SOCKET` | Env var | Path to `spire-agent` UDS gRPC socket | Optional `srx-cluster` edge |
| `spire-server entry create` | CLI cmd | Binds selectors to `SPIFFE ID` URI | Managed by cluster ops |
| `X509-SVID` / `JWT-SVID` | Credential | Auto-rotated short-lived identity | Mapped to `Principal` trait |
| `KeyManager` / `UpstreamAuthority` | Plugin | `Vault`, `cert-manager`, KMS, disk | External CA integration |
| `unix` attestor | Node plugin | Matches UID/GID/exe hash | Non-K8s host workers |

---

## Developer Workflow Analysis

1. **Local laptop default:** Sharbh authenticates sessions via `SO_PEERCRED` (Linux) or `LOCAL_PEERCRED` plus `LOCAL_PEERPID` (macOS) with zero SPIRE daemons installed.
2. **Cluster burst promotion:** When jobs burst onto `srx-cluster`, workers fetch short-lived `X509-SVID`/`JWT-SVID` credentials over `SPIFFE_ENDPOINT_SOCKET`.
3. **Delegation enforcement:** Every remote dispatch pairs the `SPIFFE` identity with a monotonically attenuated Sharbh delegation token checked by `Cedar`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,677` GitHub stars, release `v1.16.1`, pushed `2026-12-17`, SPDX license `Apache-2.0` (`spiffe/spire`).
* **Maturity tier:** CNCF Graduated project widely deployed alongside Kubernetes, `Envoy`, and service meshes.
* **Operational footprint:** Running `spire-server`, datastore, and `spire-agent` consumes steady background RAM (`Unmeasured` exact MB in repo) unsuitable for solo laptop defaults (`<50 MB` idle RSS target).

---

## Security Posture, CVEs, and User Pain Points

* **Out-of-process Go control plane:** Requires deploying `spire-server` and `spire-agent`; zero SPIRE code links into default `srxd`.
* **Offline revocation delay:** Cached short-lived SVIDs remain valid until TTL expiration during network partitions, requiring tight TTLs and explicit expiry checks.
* **Solo-laptop complexity:** Operating a trust domain, datastore, and attestation plugins on one developer laptop adds unnecessary weight over OS peer credentials.
* **Attestation misconfiguration risk:** Overly broad Kubernetes selector rules issue privileged SVIDs to unintended pods inside shared namespaces.
* **Clock-skew sensitivity:** Short-lived `X509-SVID` and `JWT-SVID` verification breaks abruptly if cluster node clocks drift beyond tolerance.
* **CVE status:** `Undisclosed` in repo snapshot; monitor upstream CNCF advisories for `spire-server` and `spire-agent`.

---

## SWOT Analysis

* **Strengths:** CNCF Graduated `Apache-2.0` standard; eliminates static cluster secrets; automatic `X509-SVID`/`JWT-SVID` rotation; cross-cluster federation.
* **Weaknesses:** Multi-daemon Go footprint + datastore; offline partition TTL window; complex selectors on solo setups; clock-skew sensitivity.
* **Opportunities:** Cleanly power `srx-cluster` burst identity under Sharbh's dual-scale `Principal` trait without touching local laptop UX.
* **Threats:** Over-broad pod selectors grant unintended identities; NTP clock drift drops `mTLS` sessions; stale TTLs during partitions.

### Strategic Takeaways

* Pair OS peer credentials locally with `SPIFFE`/`SPIRE` remotely behind one unified `Principal` trait in `srx-kernel`.
* Always attach monotonically attenuated delegation tokens so valid pod SVIDs cannot widen tool or egress authority.

---

## Competitive Positioning and TCO

| Dimension | `SPIFFE / SPIRE` (`Apache-2.0`) | Static Bearer Tokens | OS Peer Creds (`SO_PEERCRED`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + cluster ops) | `$0` (high breach risk) | OS built-in (`$0`) | Core strictly `MIT` |
| **Idle Footprint** | Go server + DB + node agents (MBs–GB) | Zero | Zero | `<50 MB` laptop RSS |
| **Secret Rotation** | Automatic short-lived SVIDs | Manual / rare | Per-connection kernel auth | Zero static secrets |
| **Offline / Air-Gap** | Needs local CA + tight TTLs | Static | Full offline default | Dual-scale `Principal` |
| **Sharbh Status** | Optional `srx-cluster` `Interop` | Prohibited | Default local auth | Zero Go in `srxd` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cluster Security Eng** | Eliminate static worker secrets. | Tokens leak in pod env & manifests. | Low; standard CNCF Workload API. | Native `srx-cluster` hookup. |
| **Solo Developer** | Authenticate local ADE daemon. | Running SPIRE on a laptop is overkill. | Zero; OS peer creds default. | Zero daemon overhead. |
| **Compliance Auditor** | Prove workload identity lineage. | IP-based allowlists drift hourly. | Low; `SPIFFE ID` URIs + `Cedar`. | Attenuated audit logs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims privileged `SPIFFE ID`. | Node + workload attestation. | Narrow Kubernetes selector rules strictly. |
| **Tampering** | Compromised `spire-server` datastore. | Pluggable KMS / `UpstreamAuthority`. | Protect server DB and CA root keys. |
| **Repudiation** | Disputed remote worker action. | `SPIFFE ID` in `mTLS` logs. | Record `Principal` + delegation ID in audit. |
| **Information Disclosure** | SVID private key copied off node. | Local UDS socket + short TTLs. | Pair with per-task delegation expiry. |
| **Denial of Service** | Node clock drift invalidates SVIDs. | Short rotation intervals. | Monitor NTP sync across burst nodes. |
| **Elevation of Privilege** | Valid SVID widens allowed tools/egress. | None at raw `mTLS` layer. | Enforce Sharbh delegation token limits. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Broad selector mis-issuance** | Critical | Medium | Privileged SVID on wrong pod | Entry selector audit | Tighten selectors; rotate trust bundle. |
| **Cluster clock skew** | High | Medium | Mass `mTLS` handshake failures | NTP / SVID verify metric | Resync node clocks immediately. |
| **Partition revocation lag** | Medium | Low | Revoked worker runs until TTL | TTL audit & revoke list | Keep SVID TTLs short + check `exp`. |
| **Datastore outage** | High | Low | No new SVIDs minted | `spire-server healthcheck` | HA datastore; cached SVIDs bridge blip. |
| **Accidental laptop install** | Low | Low | Needless RAM/ops tax | `srx doctor` check | Default to OS peer credentials locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform engineers, Kubernetes security architects, and zero-trust infrastructure teams that remove static bearer tokens from clusters. |
| **Positioning & Messaging** | Serves as the CNCF Graduated open standard for cryptographic workload identity (`spiffe://<trust-domain>/<path>`) and auto-rotated `X509-SVID`/`JWT-SVID` credentials. |
| **Distribution & Acquisition Channels** | Open-source `spiffe/spire` (`v1.16.1`, `2,677` stars, `Apache-2.0`), CNCF landscape listings, Kubernetes Helm/daemon deployments, and service-mesh integrations (`Envoy`, `kube-rs`, `async-nats`). |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` CNCF project with zero upstream license fee; total cost lies in cluster operations, HA datastore maintenance, and `spire-server`/`spire-agent` compute. |
| **Sales Motion & Adoption Loop** | Community-driven zero-trust adoption inside Kubernetes and multi-cloud clusters via `SPIFFE_ENDPOINT_SOCKET` gRPC Workload API and `UpstreamAuthority` plugins (`Vault`, `cert-manager`, KMS). |
| **Ecosystem, Partnerships & Moats** | Neutral CNCF Graduated governance, cross-cluster trust-domain federation, and deep integration across service meshes and enterprise KMS vendors. |
| **Retention, Expansion & Risks** | Multi-daemon Go footprint (`Unmeasured` exact MB), selector misconfiguration risks, partition TTL lag, and NTP clock-skew sensitivity make solo-laptop installs heavy. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Integrate `spiffe/spire` strictly as an optional `srx-cluster` burst `Interop` edge behind Sharbh's unified `Principal` trait in `srx-kernel` (`FF-CLS-003`, `ADR-0001`, `ADR-0003`).
* **Zero-lock-in land-and-expand path:** Let solo developers authenticate locally with zero Go daemons via kernel `SO_PEERCRED`/`LOCAL_PEERCRED` plus capability tokens. Upgrade seamlessly to `SPIFFE` `mTLS` SVIDs plus monotonically attenuated delegation tokens (`ADR-0004`, `ADR-0008`) when jobs burst to clusters.
* **Boundary messaging:** Keep `spire-server` and `spire-agent` completely out of `srxd` (`<50 MB` laptop RSS) so single-machine offline workflows stay zero-dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces static shared cluster tokens with attested, auto-rotating `X509-SVID` and `JWT-SVID` identities under CNCF Graduated `Apache-2.0` governance.
* Integrates cleanly with `kube-rs`, `async-nats`, `kgateway`/`agentgateway`, and `Cedar` policy authorization.

### How Sharbh Outperforms or Uses It

* **Dual-scale `Principal` trait:** Local laptops authenticate via `SO_PEERCRED` (Linux) or `LOCAL_PEERCRED` plus `LOCAL_PEERPID` (macOS) and per-launch capability tokens; `srx-cluster` upgrades remote burst jobs to `SPIFFE` mTLS SVIDs (`ADR-0001`, `ADR-0003`, `FF-CLS-003`).
* **Monotonically attenuated delegation:** Remote dispatches bind `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}` so compromised workers cannot widen authority even with a valid pod SVID (`ADR-0004`, `ADR-0008`).
* **Zero solo-laptop tax:** Default local execution never installs or starts `spire-server` or `spire-agent` (`ADR-0002`, `ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No static long-lived cluster tokens injected into child `/proc/<pid>/environ` or pod manifests.
* No mandatory SPIRE control plane on single-machine offline workflows.
* No Go daemon dependencies inside `srxd`'s `MIT` Cargo workspace.

---

## Primary Sources

* [spiffe/spire GitHub repository](https://github.com/spiffe/spire)
* [SPIFFE specification portal](https://spiffe.io/docs/latest/spiffe-about/overview/)
* [SPIRE documentation](https://spiffe.io/docs/latest/spire-about/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
