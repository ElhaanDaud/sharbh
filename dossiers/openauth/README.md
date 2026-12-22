# OpenAuth

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/openauth](https://github.com/anomalyco/openauth)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / `Hono` web-standards `OAuth 2.0` / `OIDC` auth server deployable on `Node.js`, `Bun`, `AWS Lambda`, or `Cloudflare Workers`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenAuth** (`anomalyco/openauth`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/openauth` | SPDX `MIT` | release `@openauthjs/openauth@0.4.3` | stars `7,480` | pushed `2026-11-14` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`@openauthjs/openauth@0.4.3`, pushed `2026-11-14`):** Upstream `anomalyco/openauth` holds `7,479` GitHub stars under the permissive `MIT` license.
* **`Hono` web-standards core:** Built on Fetch/Web-Standard APIs so one TypeScript `OAuth 2.0` / `OIDC` issuer runs on `Lambda`, `Cloudflare Workers`, `Node.js`, or `Bun`.
* **Decoupled storage model:** Avoids bundling a proprietary user database, delegating session/KV state to pluggable adapters (DynamoDB, Cloudflare KV, memory, custom).
* **Pluggable identity providers:** Supports third-party OAuth (`GitHub`, `Google`) alongside built-in email/password, magic-link, and PIN-code flows plus themeable UIs.
* **Standard `OIDC`/`JWT` claims:** Emits portable claims mapped cleanly into `Cedar` `Principal` records, `kgateway`/`agentgateway`, and `sigstore` `(issuer, subject, repo)` pins.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| Issuer `iss` URL + JWKS | Edge auth | Identifies deployed OpenAuth token issuer for verification. | Pinned strictly inside `srx-cluster` or `kgateway` edge config. |
| KV storage adapter | Persistence | Pluggable DynamoDB, Cloudflare KV, or custom token store. | External team infra only; zero JS server on solo laptops. |
| `OAuth 2.0` / PKCE flows | Clients | Standard browser/mobile auth-code flows with themeable UI. | Host/edge terminated; never expose refresh tokens to workers. |
| Provider adapters | IdP login | Connects `GitHub`, `Google`, magic-link, or PIN auth flows. | Optional team edge layer; solo mode uses OS peer creds + `Ed25519`. |
| `0.4.x` version pin | Release | Pre-1.0 `@openauthjs/openauth@0.4.3` release cadence. | Pin exact version and verify callbacks before upgrades. |

---

## Developer Workflow Analysis

1. **Deploy team issuer:** Platform teams deploy OpenAuth on `AWS Lambda`, `Cloudflare Workers`, `Node.js`, or `Bun` via `SST` or package scripts.
2. **Pin issuer at cluster edge:** Point `srx-cluster`, remote relays, or `kgateway` at OpenAuth's `iss` URL and JWKS keys.
3. **Map claims to `Cedar`:** Verified `JWT` claims resolve into Sharbh `Principal` records governed by `Cedar` policies, while refresh tokens stay at the host/edge proxy.
4. **Keep solo laptops login-free:** Individual developers skip OpenAuth entirely, authenticating offline via `SO_PEERCRED`/`LOCAL_PEERCRED` and local `Ed25519` keys.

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

## SWOT Analysis

* **Strengths:** Clean `MIT` self-hosted `OAuth 2.0`/`OIDC` server (`7,479` stars at `0.4.3`), serverless `Hono` portability, zero per-MAU fees, and decoupled KV storage.
* **Weaknesses:** Pre-1.0 `0.4.x` maturity lacking full SAML/SCIM compliance suites, external JS/serverless runtime, self-hosted key-rotation burden, and offline breakage if used locally.
* **Opportunities:** Gives small teams running `srx-cluster` or relays a lightweight, vendor-neutral `OIDC` issuer feeding `Cedar` `Principal` policies.
* **Threats:** Passing long-lived OAuth bearer/refresh tokens into agent worker environments drastically widens prompt-injection blast radius.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unpinned `iss` URL or stale JWKS lets forged tokens pass edge auth. | Pin exact `iss` URL and JWKS keys inside `srx-cluster` / `kgateway`. |
| Tampering | Misconfigured CSRF/PKCE callbacks permit auth-code interception. | Enforce strict PKCE verification and pre-1.0 upgrade callback tests. |
| Repudiation | Distributed serverless logs lose correlation to local task actions. | Record mapped `Principal` IDs and policy checks in `srx-audit.db`. |
| Information Disclosure | Long-lived refresh/bearer tokens injected into worker env leak. | Terminate tokens strictly at host egress proxy / `srx-cluster` edge. |
| Denial of Service | Mandatory cloud `OIDC` login stalls offline local coding sessions. | Authenticate solo laptops offline via OS peer creds + `Ed25519`. |
| Elevation of Privilege | Broad `JWT` claims grant excessive tool rights if un-scoped. | Map verified claims to least-privilege `Cedar` `Principal` policies. |

---

## Competitive Positioning and TCO

| Capability / Dimension | OpenAuth (`0.4.3`) | Heavy IAM (`Keycloak`) / SaaS (`Auth0`) | Sharbh (Offline Keys + Optional `OIDC`) |
| --- | --- | --- | --- |
| License | `MIT` | `Apache-2.0` (`Keycloak`) / proprietary | Core `MIT` (zero JS server bundled) |
| Runtime stack | `Hono` TS (`Lambda`/`Workers`/`Node`) | JVM server / closed cloud SaaS | Local `SO_PEERCRED` + `Ed25519` (`iroh`) |
| Local laptop cost | Zero (not run locally) | Heavy if run locally | Zero login or HTTP daemon needed |
| Storage model | Pluggable KV (no forced ORM) | Forced relational DB / vendor DB | OS keyring + local `SQLite` |
| Air-gap / offline mode | Breaks if required locally | Often requires network/JVM | 100% offline solo authentication |
| Operating cost / TCO | Low serverless fee; zero MAU fee | Per-MAU billing or JVM ops cost | Free solo; pluggable team `OIDC` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Small-team platform engineer:** Needs low-cost self-hosted `OAuth 2.0`/`OIDC` for internal relays without per-MAU Auth0/Clerk fees.
* **Solo / air-gapped developer:** Needs zero-login offline editor, terminal, and worktree startup using local OS credentials.
* **Security engineer:** Needs OAuth tokens terminated at the edge so sandboxed agent workers never hold refresh tokens.
* **Switching friction and migration:** Because Sharbh binds to standard `OIDC` claims, teams swap freely between OpenAuth, `Keycloak`, `Dex`, or `Okta`.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Worker token leak | Bearer/refresh token passed into agent env | Prompt injection hijacks team APIs | Critical | Terminate tokens in host egress proxy / `srx-cluster` edge only. |
| Offline developer lockout | ADE forces HTTP `OIDC` login locally | Air-gapped work stops completely | High | Use OS peer creds and local `Ed25519` keys for solo mode. |
| Pre-1.0 upgrade break | Minor `@openauthjs/openauth` callback change | Team login flow fails after deploy | Medium | Pin exact `0.4.3` release and run callback smoke tests in CI. |
| Unrotated signing keys | Self-hoster neglects JWKS key rotation | Stale compromised signing key persists | High | Track rotation schedules externally and pin short-TTL tokens. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Small-team platform engineers, serverless `SST` adopters, and internal relay builders that want self-hosted `OAuth 2.0` and `OIDC` without per-MAU Auth0, Clerk, or Okta fees. |
| **Positioning & Messaging** | Positions as a lightweight `MIT` (`@openauthjs/openauth@0.4.3`, `7,480` stars) `Hono` `OAuth 2.0`/`OIDC` server. Decouples auth from user databases across `Lambda`, `Workers`, `Node.js`, and `Bun`. |
| **Distribution & Acquisition Channels** | Distributed via `anomalyco/openauth` GitHub (`7,480` stars), `npm` (`@openauthjs/openauth`), `SST` infrastructure components, and edge TypeScript developer communities. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open source at `$0` with zero per-MAU SaaS billing (`None` disclosed commercial tiers); operators pay low serverless compute or KV storage fees directly to cloud hosts. |
| **Sales Motion & Adoption Loop** | Self-serve deployment via `SST` connects `GitHub`, `Google`, email, or PIN logins with external KV stores (`DynamoDB`, Cloudflare KV). Edge gateways then verify standard `JWT` claims. |
| **Ecosystem, Partnerships & Moats** | Built by `anomalyco` (`SST` creators); `Hono` multi-runtime portability and zero forced ORM schema create low-cost adoption appeal for TypeScript cloud teams. |
| **Retention, Expansion & Risks** | Pre-`1.0` `0.4.x` API churn, absent enterprise SAML/SCIM compliance suites, self-managed JWKS rotation, and offline breakage if forced onto solo laptops constrain broad enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Zero-MAU edge `OIDC` bridge:** Position `OpenAuth` as an optional team or cluster `Interop` identity issuer for `srx-cluster`, remote relays, and `kgateway` or `agentgateway`. Pin `iss` URLs and JWKS keys cleanly (`ADR-0006`, `ADR-0010`).
* **Zero-lock-in path to local-first auth:** Map standard `OIDC` `JWT` claims into `Cedar` `Principal` records and `srx-audit.db` logs today, swappable across `Keycloak`, `Dex`, or `Okta`. Solo laptops authenticate offline via OS peer creds (`SO_PEERCRED`/`LOCAL_PEERCRED`) and `Ed25519` keys (`iroh`, `ADR-0007`).
* **Clear boundary messaging:** Never bundle `Hono` or Node.js inside `MIT` Sharbh binaries or require cloud login locally. Terminate all OAuth bearer or refresh tokens strictly at the host egress proxy or `srx-cluster` edge.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Post-Quantum Cryptography ADR](../../adr/0010-pqc.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
