# SPIFFE / SPIRE

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [spiffe/spire](https://github.com/spiffe/spire)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go control plane (`spire-server`) and node agent (`spire-agent`) implementing open `SPIFFE` Workload API gRPC specifications
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`SPIFFE / SPIRE`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `spiffe/spire` | SPDX `Apache-2.0` | release `v1.16.1` | stars `2,677` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

**SPIFFE** and **SPIRE** (`v1.16.1`) are CNCF Graduated (`Apache-2.0`) standards and Go daemons delivering cryptographic workload identity across clusters without long-lived static secrets.

* **`SPIFFE ID` URI:** Assigns each workload a canonical identity formatted as `spiffe://<trust-domain>/<path>` decoupled from ephemeral IP addresses or pod names.
* **Short-lived `X509-SVID` and `JWT-SVID`:** Mints and automatically rotates short-lived X.509 certificates and JWT identity documents for mutual TLS (`mTLS`) and service authentication.
* **Local gRPC Workload API:** Serves rotated SVIDs and trust bundles to workloads over a local Unix domain socket without requiring static bootstrap tokens in environment variables.
* **Node and workload attestation:** Verifies host identity (cloud metadata, TPM, Kubernetes join tokens) and workload identity (Kubernetes pod UID, Unix UID/PID, Docker labels) before issuing SVIDs.
* **Federation across trust domains:** Exchanges trust bundles between distinct clusters so multi-region workers authenticate each other mutually.
* **Cluster-edge scope:** Operates exclusively inside Sharbh's optional `srx-cluster` edge, separate from local laptop OS peer-credential sockets.
* **Attenuation compatibility:** Pairs with Sharbh delegation tokens carrying `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}`.
* **Automatic SVID rotation:** Pushes refreshed `X509-SVID` and `JWT-SVID` bundles over the streaming gRPC Workload API well before expiry so long-lived workers avoid dropped `mTLS` sessions.
* **Pluggable trust stores:** Supports external CA backends, `Vault`, `cert-manager`, cloud KMS signers, and local disk keys through `KeyManager` and `UpstreamAuthority` plugins.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `spire-server` and `spire-agent` binaries for entries, registration, healthchecks, and SVID inspection. |
| TUI | None | Standard CLI tables and JSON outputs; no full-screen TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | No IDE extension. |
| Web | Partial | Community dashboards and Kubernetes integrations; core project exposes gRPC/metrics APIs. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Workload API socket:** `SPIFFE_ENDPOINT_SOCKET` points SDK clients (such as `unix:///run/spire/sockets/agent.sock`) to the local `spire-agent` gRPC socket.
* **SVID TTL tuning:** Registration entries configure short TTLs to shrink exposure windows during network partitions.
* **Unix attestor plugin:** Node-local `unix` workload attestors match process UID, GID, and executable path hashes when running outside Kubernetes.
* **Server healthcheck CLI:** `spire-server healthcheck` and `spire-agent healthcheck` expose readiness probes for orchestration.
* **Registration entry CLI:** `spire-server entry create -spiffeID ... -parentID ... -selector ...` binds workload attestation selectors to issued `SPIFFE ID` URIs.
* **Debug bundle inspection:** `spire-agent api fetch x509` and `spire-agent api fetch jwt` let operators verify rotated SVID payloads directly from the local Workload API socket.

---

## Architecture

```mermaid
flowchart LR
  Local["Local Laptop Session"] --> Peer["SO_PEERCRED / LOCAL_PEERCRED + Cap Token"]
  Cluster["Remote Burst Worker (srx-cluster)"] --> Agent["spire-agent Workload API (UDS gRPC)"]
  Agent --> SVID["Short-lived X509-SVID / JWT-SVID"]
  SVID --> Server["spire-server (Node and Workload Attestation)"]
  Peer --> Trait["Principal Trait (srx-kernel)"]
  SVID --> Trait
```

* Dual-scale `Principal` mapping keeps solo laptops free of Go daemons while giving cluster burst jobs attested mTLS identity.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,677` GitHub stars, release `v1.16.1`, pushed `2026-12-17`, SPDX license `Apache-2.0` (`spiffe/spire`).
* **Maturity tier:** CNCF Graduated project widely deployed alongside Kubernetes, Envoy, and service meshes.
* **Operational footprint:** Running `spire-server`, datastore, and `spire-agent` consumes steady background RAM unsuitable for solo laptop defaults.

---

## Architectural Trade-offs, Security & User Pain Points

* **Out-of-process Go control plane:** Requires deploying `spire-server` and `spire-agent`; zero SPIRE code links into default `srxd`.
* **Offline revocation delay:** Cached short-lived SVIDs remain valid until TTL expiration during network partitions, requiring tight TTLs and explicit expiry checks.
* **Solo-laptop complexity:** Operating a trust domain, datastore, and attestation plugins on one developer laptop adds unnecessary weight over OS peer credentials.
* **Attestation misconfiguration risk:** Overly broad Kubernetes selector rules issue privileged SVIDs to unintended pods inside shared namespaces.
* **Clock-skew sensitivity:** Short-lived `X509-SVID` and `JWT-SVID` verification breaks abruptly if cluster node clocks drift beyond tolerance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces static shared cluster tokens with attested, auto-rotating `X509-SVID` and `JWT-SVID` identities under CNCF Graduated `Apache-2.0` governance.
* Integrates cleanly with `kube-rs`, `async-nats`, `kgateway`/`agentgateway`, and `Cedar` policy authorization.

### How Sharbh Outperforms or Uses It
* **Dual-scale `Principal` trait:** Local laptops authenticate via `SO_PEERCRED` (Linux) or `LOCAL_PEERCRED` plus `LOCAL_PEERPID` (macOS) and per-launch capability tokens; `srx-cluster` upgrades remote burst jobs to `SPIFFE` mTLS SVIDs.
* **Monotonically attenuated delegation:** Remote dispatches bind `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}` so compromised workers cannot widen authority even with a valid pod SVID.
* **Zero solo-laptop tax:** Default local execution never installs or starts `spire-server` or `spire-agent`.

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
