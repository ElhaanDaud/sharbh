# OpenAuth

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/openauth](https://github.com/anomalyco/openauth)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Hono
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenAuth** (`anomalyco/openauth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/openauth` | SPDX `MIT` | release `@openauthjs/openauth@0.4.3` | stars `7,479` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenAuth (`anomalyco/openauth`, **MIT**) is an open-source, self-hosted, standards-based **OAuth 2.0 / OIDC** authentication provider built with **TypeScript and Hono**.

* **Self-hosted SSO control:** Issues standard OAuth/OIDC tokens against pluggable identity providers and storage backends, letting teams operate single sign-on without mandatory proprietary Auth0/Clerk/Okta SaaS subscriptions.
* **Standard token surface:** Emits standard OIDC claims that integrate cleanly with Sharbh's optional team/cluster edge components (`srx-cluster`, `kgateway`/`agentgateway`, `sigstore` OIDC issuer pinning, and `Cedar` principal mappings).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **TypeScript / Hono** web runtime deployed as an external team/cluster service — never embedded inside Sharbh's pure-Rust desktop binaries or local daemon.
* **Licensing & supply-chain posture:** Permissive **MIT** license (`anomalyco/openauth`).
* **Solo-developer irrelevance:** Local single-user laptops authenticate locally through OS user accounts, `SO_PEERCRED`/`LOCAL_PEERCRED` peer creds, and local Ed25519 keys (`iroh`); requiring an external HTTP OIDC server locally adds needless latency, Node/Bun runtime weight, and offline breakage.
* **Verdict rationale:** Optional external self-hosted SSO provider for team/cluster deployments.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Gives self-hosting engineering teams a lightweight, **MIT**-licensed OAuth/OIDC issuer built on standard web APIs (Hono/TypeScript) without per-MAU SaaS fees.
* Interoperates with standard OIDC clients, API gateways, and `sigstore` `(OIDC issuer, subject, repo)` pinning.

### How Sharbh Outperforms or Uses It
* **Optional team/cluster `Interop` only:** Enterprise or team deployments may point `srx-cluster`, remote collaboration relays, or `kgateway` at a self-hosted OpenAuth instance (or any compliant OIDC provider such as Keycloak/Okta/Dex) mapping verified JWT claims into Sharbh `Principal` records evaluated by `Cedar`.
* **100% offline solo authentication:** Solo laptops never depend on OpenAuth or any external OIDC issuer; local socket peer creds and cryptographic capability tokens work fully offline in `Airgap-Local` mode.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No TypeScript/Hono runtime bundled into Sharbh:** Keeps core binaries pure Rust with zero JS server stack.
* **No mandatory account login to open a local editor or terminal:** Rejects cloud-gated ADE onboarding models; SSO is strictly opt-in for shared team/cluster surfaces.
* **No long-lived OAuth bearer tokens in child agent env:** Terminates token exchange inside the host egress proxy / `srx-cluster` boundary rather than leaking refresh tokens into sandboxed workers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
