# SPIFFE / SPIRE

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [spiffe/spire](https://github.com/spiffe/spire)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go / standard specs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`SPIFFE / SPIRE`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `spiffe/spire` | SPDX `Apache-2.0` | release `v1.16.1` | stars `2,677` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

**SPIFFE** (Secure Production Identity Framework for Everyone) and **SPIRE** (the SPIFFE Runtime Environment) are CNCF Graduated (`Apache-2.0`) standards and Go daemons delivering cryptographic workload identity without long-lived static secrets or API keys:

* **Short-lived SVIDs (X.509 / JWT):** Attests running pods, nodes, or workers and mints automatically rotated, short-lived cryptographic identity documents (`spiffe://<trust-domain>/...`) for mutual TLS (`mTLS`) and service authentication.
* **Scope-attenuated delegation tokens:** Paired inside Sharbh with monotonically attenuated delegation tokens carrying `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}`, ensuring a downstream burst worker or sub-task can never exercise broader authority than its parent task granted.
* **Cluster edge placement:** Operates strictly at the **`srx-cluster`** edge — separate from local laptop Unix Domain Socket (`SO_PEERCRED` / `LOCAL_PEERCRED` + capability token) authentication.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External **Go** control plane (`spire-server` / `spire-agent`) and open Workload API specs, invoked only via **`srx-cluster`** (zero SPIRE dependencies linked into default `srxd`).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Graduated).
* **Offline revocation delay:** Cached short-lived SVIDs or offline delegation tokens remain usable until expiration during network partitions — requiring tight TTLs and explicit expiry checks.
* **Solo-laptop overhead:** Running a full SPIRE server/agent trust infrastructure on a single personal machine adds unnecessary operational weight compared to OS peer credentials + ephemeral per-launch capability tokens.
* **Verdict rationale:** Optional cluster workload identity at `srx-cluster` edge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces fragile static bearer tokens and shared cluster secrets with attested, auto-rotating mTLS workload identities across multi-node Kubernetes and hybrid environments.
* Integrates cleanly with `kube-rs`, `async-nats`, `kgateway`/`agentgateway`, and `OPA`/`Cedar` policy decisions.

### How Sharbh Outperforms or Uses It
* **Dual-scale `Principal` abstraction:** Local laptop sessions authenticate via OS peer creds (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` + `LOCAL_PEERPID` on macOS) plus per-launch cryptographic capability tokens on isolated `client`/`worker`/`admin` Unix sockets. Cluster burst connections through `srx-cluster` upgrade to `SPIFFE` mTLS SVIDs mapped into the same `Principal` trait.
* **Monotonically attenuated delegation tokens:** Every remote dispatch encodes `{sub, task_id, max_autonomy, egress_tier, allowed_tools, exp}`. Compromised burst workers cannot escalate `max_autonomy`, widen `egress_tier`, or invoke unauthorized MCP tools even with a valid pod SVID.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No static long-lived cluster tokens in child env:** Eliminates secret leakage via `/proc/<pid>/environ` or pod manifests.
* **No SPIRE daemon required on solo laptops:** Keeps zero-K8s-tax local execution self-contained.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 18.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
