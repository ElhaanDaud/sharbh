# OAuth2 Proxy

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [oauth2-proxy/oauth2-proxy](https://github.com/oauth2-proxy/oauth2-proxy) *(`oauth2-proxy.github.io/oauth2-proxy`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0` in `go.mod`, built with Go `1.26.10`) reverse proxy authenticating requests via Google, Azure/Entra ID, and OIDC providers (`.devcontainer/`, `.github/`, `.vscode/`, `contrib/`, `docs/`, `pkg/`, `providers/`, `static/`, `testdata/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OAuth2 Proxy** (`oauth2-proxy/oauth2-proxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oauth2-proxy/oauth2-proxy` | SPDX `MIT` | release `v7.15.6` | stars `15,521` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `oauth2-proxy` Go binary configured via flags, env vars, or TOML/YAML config files. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless authentication reverse proxy. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Serves static sign-in and error templates (`static/`) plus OAuth2 callback endpoints. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `pusher/oauth2_proxy` redirects to `oauth2-proxy/oauth2-proxy` on GitHub (`bitly/oauth2_proxy` does not redirect and stays separate).
* **National-cloud Entra ID fix (`v7.15.6`):** Reads the tenant ID from the `tid` claim (`#3584`) for private and sovereign clouds such as Azure US Government.
* **Extra JWT group mapping (`v7.15.6`):** Honors `--oidc-groups-claim` for tokens verified through `--extra-jwt-issuers` (`#3540`).
* **Auth-header trust hazards:** Misconfigured `auth_request` mode, `skip_auth_routes`, or untrusted `X-Forwarded-Uri` headers caused multiple Critical `2026` bypass advisories.

---

## Core Concepts and Technical Mechanisms

* **Reverse-proxy auth gate (`pkg/`, `providers/`):** Intercepts HTTP requests, runs OAuth2/OIDC sign-in flows, and injects identity headers upstream or serves Nginx `auth_request` checks.
* **OIDC and JOSE core (`go.mod`):** Relies on `coreos/go-oidc/v3` (`v3.21.0`), `go-jose/v4` (`v4.1.9`), and `golang-jwt/jwt/v5` (`v5.3.1`).
* **Redis session backing (`redislock`):** Supports stateless cookie sessions or Redis-backed sessions with distributed locking via `bsm/redislock` (`v0.10.0`).
* **Entra ID `tid` extraction (`#3584`):** Validates tenant identity from the `tid` token claim for sovereign and national clouds.
* **Stricter HTTP `403` responses (`#3583`, `#3573`):** Returns `403` instead of `500` on invalid ID token audience or unverified email callbacks.
* **Redirect query preservation (`#3587`, `#3219`):** Escapes OAuth state redirect URLs and keeps trailing-slash query strings intact.
* **Go `1.26.10` security rollup (`v7.15.6`):** Patches `18` Go and dependency CVEs including `CVE-2026-111943`, `CVE-2026-116585`, `CVE-2026-116586`, and `CVE-2026-97030`/`31`/`32`/`45`.
* **Critical path and IP bypasses (`2026-10`):** Advisories cover `skip-auth` path confusion (`GHSA-63jm-59jj-478j`) and spoofed client-IP headers (`GHSA-wr5q-7wxw-x568`).
* **Critical `auth_request` and header bypasses (`2026-04`):** Covers `X-Forwarded-Uri` spoofing (`CVE-2026-40575`) and Health Check `User-Agent` bypass (`CVE-2026-34457`).
* **Fragment and email claim validation flaws:** Covers `skip_auth_routes`/`skip_auth_regex` fragment confusion (`CVE-2026-41059`) and multi-`@` email bypass (`CVE-2026-40574`).
* **Why Sharbh uses it as Interop:** Sharbh uses external `oauth2-proxy` deployments strictly in front of team web surfaces when organizations already operate it, while enforcing local `srx-auth` and `Cedar` policies inside `srx-policy` (`srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["Developer Browser"] --> Proxy["OAuth2 Proxy v7.15.6 (MIT)"]
    Proxy --> IdP["OIDC / Entra ID / Keycloak"]
    Proxy --> Up["Upstream Web Dashboard (Never Sole Auth)"]
    Up --> Srx["Sharbh srx-auth and srx-policy"]
```

---

## Release Notes and Feature Evolution

* **`v7.15.6` (`2026-11-05`, pushed `2026-12-23`, `15,521` stars, `2,294` forks, `MIT`):** Upgraded Go to `v1.26.10`, patched `18` CVEs (`CVE-2026-111943`, `CVE-2026-116585`, `CVE-2026-116586`, `CVE-2026-56857`, `CVE-2026-56866`, `CVE-2026-78659`–`78669`, `CVE-2026-94439`/`40`/`48`, `CVE-2026-97030`/`31`/`32`/`45`), fixed Entra ID `tid` (`#3584`), returned `403` on invalid audience/unverified email (`#3583`, `#3573`), honored `--oidc-groups-claim` with `--extra-jwt-issuers` (`#3540`), and fixed redirect escaping (`#3587`, `#3219`).
* **`v7.15.5` (`2026-10-01`):** Preceded `v7.15.6` alongside the October `2026` Critical advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/oauth2-proxy/oauth2-proxy/v7`, `go 1.26.0` (built with `1.26.10`), `coreos/go-oidc/v3 v3.21.0`, `go-jose/v4 v4.1.9`, `golang-jwt/jwt/v5 v5.3.1`, `LICENSE` (`MIT`).
* **Repository layout:** `.devcontainer/`, `.github/`, `.vscode/`, `contrib/`, `docs/`, `pkg/`, `providers/`, `static/`, `testdata/`.
* **Configuration surface:** TOML/YAML config, flags, and env vars for `provider`, `oidc_issuer_url`, `skip_auth_routes`, `reverse_proxy`, `cookie_secret`, `--oidc-groups-claim`, and `--extra-jwt-issuers`.
* **Keybindings:** None (HTTP proxy daemon).

---

## Developer Workflow Analysis

1. **Pin `v7.15.6+`:** Close all four Critical `2026` advisories and the `18` Go/dependency CVEs rolled into `v7.15.6`.
2. **Disable risky skip-auth patterns:** Avoid broad `skip_auth_routes` and `skip_auth_regex` rules vulnerable to path or fragment confusion.
3. **Strip spoofable headers at ingress:** Sanitize `X-Forwarded-Uri` and client-IP headers strictly at the trusted edge proxy.
4. **Enforce defense-in-depth in Sharbh:** Verify tokens and `Cedar` policies locally in `srx-auth` and `srx-policy` instead of trusting upstream proxy headers alone (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,521` stars and `2,294` forks on `oauth2-proxy/oauth2-proxy` (`MIT`), release `v7.15.6`.
* **Auth proxy latency and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-63jm-59jj-478j` (Critical, `2026-10-01`):** Authentication bypass through inconsistent `skip-auth` path interpretation.
* **`GHSA-wr5q-7wxw-x568` (Critical, `2026-10-01`):** Authentication bypass through spoofed client-IP headers.
* **`GHSA-7x63-xv5r-3p2x` / `CVE-2026-40575` (Critical, `2026-04-14`):** Authentication bypass via `X-Forwarded-Uri` header spoofing.
* **`GHSA-5hvv-m4w4-gf6v` / `CVE-2026-34457` (Critical, `2026-04-14`):** Health Check `User-Agent` matching bypasses auth in `auth_request` mode.
* **`GHSA-pxq7-h93f-9jrg` / `CVE-2026-41059` (High, `2026-04-14`):** Fragment confusion bypass in `skip_auth_routes` and `skip_auth_regex`.
* **`GHSA-hhqp-vx7f-5c6m` (Medium, `2026-10-01`):** Credential disclosure through OAuth callback error logging.
* **`GHSA-c5c4-8r6x-56w3` / `CVE-2026-40574` (Medium, `2026-04-14`):** Email-domain authz bypass via malformed multi-`@` claims.
* **User pain points:** High severity of edge-proxy header/path mismatch bugs, cookie size limits without Redis, and verbose error logging risks.

---

## Architectural Trade-offs and Limitations

* **Drop-in HTTP SSO shim vs. application-aware AuthZ:** `oauth2-proxy` protects legacy internal dashboards quickly, yet cannot reason about fine-grained application capabilities and suffers repeated header/path-normalization bypasses.
* **External edge shim:** Sharbh never relies on `oauth2-proxy` headers as sole trust inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Widely adopted `MIT` reverse-proxy SSO shim (`15,521` stars, `2,294` forks) supporting OIDC, Google, and Entra ID sovereign clouds. | Four Critical `2026` auth-bypass advisories (`skip-auth`, client-IP, `X-Forwarded-Uri`, `User-Agent` health checks). |
| Simple single-binary Go deployment with Redis session support and `v7.15.6` Go `1.26.10` CVE sweep. | Error logging credential leak (`GHSA-hhqp-vx7f-5c6m`) and fragile ingress header trust assumptions. |

| Opportunities | Threats |
| :--- | :--- |
| Protects companion team web UIs during incremental Sharbh adoption alongside [Keycloak](../keycloak/README.md) or [Dex](../dex/README.md). | Native OIDC/PKCE inside apps and API gateways such as [Envoy](../envoy/README.md) reduces standalone proxy demand. |
| Sovereign cloud `tid` support (`#3584`) expands regulated enterprise fit. | Repeated Critical bypasses push security teams toward stricter zero-trust proxies. |

* **Strategic takeaway:** Support `oauth2-proxy` only as an optional external `MIT` `Interop` edge layer at `v7.15.6+`, never as Sharbh's sole authorization gate.

---

## Competitive Positioning and TCO

| Dimension | OAuth2 Proxy (`v7.15.6`) | Keycloak (`26.8.4`) | Sharbh Auth (`srx-auth`) |
| --- | --- | --- | --- |
| Primary license | `MIT` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | HTTP SSO reverse proxy | Full IAM + IdP server | Native local OIDC/PKCE client |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Needs reachable IdP | Supported | Fail-closed local-first default |
| Extensibility | Go providers + flags | Java SPI / Quarkus | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` license cost; patching velocity and ingress header-sanitization reviews represent the primary ongoing cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants quick OIDC login in front of internal web tools that lack native auth.
* **Security engineer:** Wants strict path normalization, clean error logs, and rapid Go CVE patching (`v7.15.6`).
* **Kubernetes SRE:** Wants lightweight `auth_request` integration behind Nginx or Envoy ingress controllers.
* **Switching costs:** Low; replacing a stateless proxy requires updating ingress annotations and redirect URIs.

---

## STRIDE Threat Model

| Category | Risk in OAuth2 Proxy (`v7.15.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed client-IP / `X-Forwarded-Uri` (`GHSA-wr5q-7wxw-x568`, `CVE-2026-40575`) | Strip untrusted headers; verify tokens in `srx-auth` |
| **Tampering** | `skip-auth` path/fragment bypass (`GHSA-63jm-59jj-478j`, `CVE-2026-41059`) | Forbid regex skip rules; gate actions in `Cedar` |
| **Repudiation** | Weak upstream header provenance | Log verified OIDC `sub` and `jti` inside `srxd` |
| **Information Disclosure** | OAuth callback error logs leak creds (`GHSA-hhqp-vx7f-5c6m`) | Require `v7.15.6+` and redact callback logs |
| **Denial of Service** | Health-check UA spoofing / abuse (`CVE-2026-34457`) | Isolate health ports from public ingress routes |
| **Elevation of Privilege** | Multi-`@` email bypass (`CVE-2026-40574`) | Map canonical claims inside `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `skip-auth` path/fragment bypass | Critical | Medium | Unauthenticated web access | Version + route audit | Upgrade to `v7.15.6+`; remove regex skips |
| `X-Forwarded-Uri` / client-IP spoof | Critical | Medium | Full proxy auth bypass | Edge header test | Sanitize at ingress; upgrade |
| Health-check `User-Agent` bypass | Critical | Low | Bypass in `auth_request` mode | `v7.15.6+` gate | Move health checks to private port |
| Callback error log credential leak | Medium | Medium | Token/secret exposure in logs | Log secret scan | Upgrade and scrub log sinks |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps, SRE, and Kubernetes teams securing internal web dashboards behind existing OIDC providers. |
| **Positioning & Messaging** | Markets a simple `MIT` reverse proxy for Google, Azure, and OIDC auth (`v7.15.6`). |
| **Distribution & Acquisition Channels** | Distributed via `oauth2-proxy/oauth2-proxy` (`15,521` stars), Helm charts, container registries, and Nginx docs. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS (`$0`); no commercial vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Utility bottom-up pull: engineers drop one container in front of an internal UI in minutes. |
| **Ecosystem, Partnerships & Moats** | Deep Kubernetes ingress tutorials, broad provider list, and `15,521`-star community recognition. |
| **Retention, Expansion & Risks** | Low switching cost; Critical `2026` bypasses accelerate migration to native app auth and modern gateways. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Accept `oauth2-proxy` only as an external `MIT` `Interop` front door for companion web UIs.
* **Zero-lock-in land-and-expand path:** Authenticate natively inside `srx-auth` using OIDC + PKCE so teams do not need header-trust proxies.
* **Boundary messaging:** Pin `v7.15.6+`, forbid regex `skip_auth_routes`, and enforce local `Cedar` authorization inside `srx-policy` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OAuth2 Proxy Effective Today

* Offers a mature `MIT` drop-in OIDC proxy (`15,521` stars, `v7.15.6`) covering Google, OIDC, and sovereign Entra ID clouds (`#3584`).

### 2. How Sharbh Outperforms or Uses It

* **Native token verification:** `srx-auth` validates signed OIDC + PKCE tokens directly instead of trusting forwarded proxy headers (`srx-policy`, `srxd`, `ADR-0008`).
* **Local `Cedar` enforcement:** Eliminates URL-parsing mismatches between ingress proxies and backend routes.
* **Zero callback secret logging:** Keeps auth errors redacted by default.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Bypassing authentication through inconsistent `skip-auth` path or fragment parsing (`GHSA-63jm-59jj-478j`, `CVE-2026-41059`).
* Trusting spoofable `X-Forwarded-Uri`, client-IP, or `User-Agent` headers (`CVE-2026-40575`, `CVE-2026-34457`, `GHSA-wr5q-7wxw-x568`).
* Logging sensitive OAuth callback credentials on error paths (`GHSA-hhqp-vx7f-5c6m`).

---

## Primary Sources

* [oauth2-proxy/oauth2-proxy Repository (MIT)](https://github.com/oauth2-proxy/oauth2-proxy)
* [OAuth2 Proxy Official Documentation](https://oauth2-proxy.github.io/oauth2-proxy/)
* [OAuth2 Proxy `v7.15.6` Release Notes](https://github.com/oauth2-proxy/oauth2-proxy/releases/tag/v7.15.6)
* [GHSA-63jm-59jj-478j (`skip-auth` Path Confusion)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-63jm-59jj-478j)
* [GHSA-wr5q-7wxw-x568 (Spoofed Client-IP Headers)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-wr5q-7wxw-x568)
* [GHSA-hhqp-vx7f-5c6m (OAuth Callback Error Log Leak)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-hhqp-vx7f-5c6m)
* [GHSA-7x63-xv5r-3p2x (`CVE-2026-40575`)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-7x63-xv5r-3p2x)
* [GHSA-5hvv-m4w4-gf6v (`CVE-2026-34457`)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-5hvv-m4w4-gf6v)
* [GHSA-pxq7-h93f-9jrg (`CVE-2026-41059`)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-pxq7-h93f-9jrg)
* [GHSA-c5c4-8r6x-56w3 (`CVE-2026-40574`)](https://github.com/oauth2-proxy/oauth2-proxy/security/advisories/GHSA-c5c4-8r6x-56w3)

---

## Cross-References

* [Keycloak Dossier](../keycloak/README.md)
* [Dex Dossier](../dex/README.md)
* [Envoy Dossier](../envoy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
