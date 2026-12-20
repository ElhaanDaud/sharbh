# OpenAuth

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/openauth](https://github.com/anomalyco/openauth)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / `Hono` web-standards `OAuth 2.0` / `OIDC` auth server deployable on `Node.js`, `Bun`, `AWS Lambda`, or `Cloudflare Workers`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenAuth** (`anomalyco/openauth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/openauth` | SPDX `MIT` | release `@openauthjs/openauth@0.4.3` | stars `7,479` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenAuth (`@openauthjs/openauth@0.4.3`), built by `anomalyco` (creators of `SST`), is an `MIT`-licensed, self-hosted, centralized `OAuth 2.0` / `OIDC` authentication server written on `Hono`. It replaces hosted Auth0/Clerk/Okta lock-in with a portable web-standards issuer decoupled from proprietary user databases.

* **Centralized `OAuth 2.0` issuer:** Runs as a standalone auth server issuing access and refresh tokens usable across web apps, mobile clients, SPAs, and backend APIs.
* **`Hono` web-standards runtime:** Built on lightweight Fetch/Web-Standard APIs so one TypeScript app runs unchanged on `AWS Lambda`, `Cloudflare Workers`, `Node.js`, or `Bun`.
* **Pluggable auth providers:** Delegates verification to third-party identity providers (`Google`, `GitHub`) or built-in email/password, magic-link, and PIN-code flows.
* **Decoupled user storage:** Intentionally avoids bundling a proprietary user-management database, preventing schema lock-in and painful migrations.
* **Standard `OIDC` / `JWT` claims:** Emits verifiable claims that map cleanly into `Cedar` `Principal` records, `kgateway`/`agentgateway` policies, and `sigstore` `(issuer, subject, repo)` pinning.
* **Themeable prebuilt UI:** Ships customizable out-of-the-box login screens that teams theme, fork, or bypass completely with custom frontends.
* **Serverless/edge portability:** Supports low-cost serverless hosting via `SST` infrastructure components without running heavy JVM auth servers.
* **Self-hosted fee avoidance:** Removes per-MAU SaaS billing for engineering teams running shared internal ADE relays or cluster gateways.
* **Permissive `MIT` licensing:** Cleanly aligns with open-source enterprise compliance rules.
* **Team/cluster boundary only:** Irrelevant for solo local developer laptops, which authenticate via OS peer credentials and local `Ed25519` keys.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Deployed/configured via JS package scripts (`npm`/`bun`) and `SST` CLI tooling. |
| TUI | None | Web-standards HTTP server library with no TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | External team auth server; no IDE extension. |
| Web | Full | Serves `OAuth 2.0` endpoints and themeable browser login flows over HTTP/HTTPS. |
| Mobile | Partial | Mobile apps consume standard `OAuth 2.0` authorization-code/PKCE flows. |
| Tablet | Partial | Shares standard web/mobile `OAuth 2.0` client flows. |
| TV | None | No dedicated TV UI (device-flow integration left to custom extensions). |

### Hidden Flags, Environment Variables & Community Wrappers

* **Storage adapter selection:** Session/token KV state plugs into external storage backends (such as DynamoDB, Cloudflare KV, memory, or custom adapters) rather than an embedded ORM.
* **Issuer URL pinning:** Downstream gateways (`kgateway`, `agentgateway`, `srx-cluster`) validate exact `iss` URLs and JWKS signing keys from the deployed OpenAuth host.
* **Early `0.4.x` API maturity:** Pre-1.0 `@openauthjs/openauth@0.4.3` cadence warrants pinning exact versions and validating provider callbacks during upgrades.
* **Alternative OIDC parity:** Any compliant OIDC issuer (`Keycloak`, `Dex`, `Okta`) fills the same optional team slot behind Sharbh's `Principal` mapping layer.

---

## Architecture

```mermaid
flowchart LR
  User["Team User / Browser / Client"] --> OA["OpenAuth Server (Hono / TypeScript, MIT)"]
  OA --> IdP["Pluggable IdPs (GitHub / Google / Email PIN)"]
  OA --> KV["External KV Storage Adapter"]
  OA --> JWT["Signed OAuth / OIDC JWTs"]
  JWT --> Edge["srx-cluster / kgateway / agentgateway"]
  Edge --> Cedar["Cedar Principal Policy Evaluation"]
```

* Keeping `OAuth 2.0` token issuance at the team/cluster edge leaves solo local laptops 100% offline with zero JS server dependency.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `7,479` GitHub stars, release `@openauthjs/openauth@0.4.3`, pushed `2026-11-14`, license `MIT`.
* **Local laptop cost:** Zero on solo machines because OpenAuth is never spawned locally; team deployments run externally on serverless or container infra.
* **Benchmark note:** Sharbh contains no internal token-issuance latency benchmark comparing OpenAuth against `Keycloak` or `Dex`.

---

## Architectural Trade-offs, Security & User Pain Points

* **External TypeScript/`Hono` runtime:** Requires `Node.js`, `Bun`, `Lambda`, or `Workers` outside Sharbh's pure-Rust workspace.
* **Offline breakage if required locally:** Forcing an HTTP `OIDC` login server onto single-user laptops breaks `Airgap-Local` coding and adds needless latency.
* **Token leak risk in agent workers:** Passing long-lived OAuth bearer or refresh tokens directly into child agent environments expands prompt-injection blast radius dramatically.
* **Pre-1.0 maturity (`0.4.3`):** Smaller enterprise compliance ecosystem (SAML/SCIM/audit certifications) than mature IAM servers like `Keycloak` or commercial `Okta`.
* **Operational key rotation burden:** Self-hosters own signing-key rotation, KV durability, CSRF/PKCE hardening, and TLS termination.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Compact, `MIT`-licensed, self-hostable `OAuth 2.0` / `OIDC` server running across `Lambda`, `Workers`, `Node.js`, and `Bun`.
* Eliminates per-MAU Auth0/Clerk SaaS fees and avoids proprietary user-DB lock-in.
* Clean standard claims plug into API gateways, `sigstore` pinning, and `Cedar` policies.

### How Sharbh Outperforms or Uses It
* **Optional team/cluster `Interop` only:** Teams point `srx-cluster`, remote collaboration relays, or `kgateway` at OpenAuth (or any compliant OIDC issuer) to map verified JWT claims into Sharbh `Principal` records checked by `Cedar`.
* **100% offline solo authentication:** Solo laptops authenticate via OS socket credentials (`SO_PEERCRED`/`LOCAL_PEERCRED`) and local `Ed25519` keys (`iroh`)—zero account login or HTTP server required.
* **Host-terminated token exchange:** Keeps refresh and bearer tokens strictly inside the host egress proxy / `srx-cluster` edge, never injecting them into sandboxed agent workers.

### Structural Weaknesses Sharbh Refuses to Inherit
* No TypeScript/`Hono` server stack bundled inside Sharbh binaries.
* No mandatory cloud account login to open a local editor, terminal, or worktree.
* No long-lived OAuth bearer or refresh tokens exposed inside child worker environments.

---

## Primary Sources

* [anomalyco/openauth GitHub repository](https://github.com/anomalyco/openauth)
* [anomalyco/openauth releases (@openauthjs/openauth@0.4.3)](https://github.com/anomalyco/openauth/releases)
* [OAuth 2.0 RFC 6749 specification](https://datatracker.ietf.org/doc/html/rfc6749)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
