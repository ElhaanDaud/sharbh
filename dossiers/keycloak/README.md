# Keycloak

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [keycloak/keycloak](https://github.com/keycloak/keycloak) *(`www.keycloak.org`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE.txt`)
* **Language / Stack:** **Java** / Quarkus (`3.40.2`) identity and access management server (`authz/`, `authzen/`, `crypto/`, `federation/`, `operator/`, `quarkus/`, `saml-core/`, `scim/`, `server-spi/`, `services/`, `ssf/`, `themes/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Keycloak** (`keycloak/keycloak`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `keycloak/keycloak` | SPDX `Apache-2.0` | release `26.8.4` | stars `38,646` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kc.sh`, `kcadm.sh`, and `kcreg.sh` administration, build, and export tools. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based consoles only. |
| **IDE** | None | No official IDE plugin. |
| **Web** | Full | React Admin Console and Account Console served directly by Quarkus. |
| **Mobile** | Partial | Responsive browser login flows; no native mobile app. |
| **Tablet** | Partial | Responsive web consoles. |
| **TV** | None | Supports OAuth Device Authorization Grant externally; no TV UI. |

### Hidden Flags, Environment Variables, and Wrappers

* **Ignore `nightly` release tag:** Track stable tags such as `26.8.4` rather than the rolling `nightly` tag.
* **Emergent protocol modules:** Source tree contains `authzen/`, `scim/`, and `ssf/` (Shared Signals Framework) modules alongside `saml-core/` and `authz/`.
* **Quarkus build-time flags:** Database drivers, caching, and hostname checks require `kc.sh build` optimization before production startup.
* **Security patch priority:** `26.8.4` patches redirect URI, PKCE, consent bypass, and Undertow HTTP vulnerabilities.

---

## Core Concepts and Technical Mechanisms

* **Multi-protocol IAM server (`services/`, `saml-core/`):** Provides OpenID Connect, OAuth 2.0, SAML 2.0, and fine-grained authorization (`authz/`).
* **Quarkus `3.40.2` runtime (`quarkus/`):** Compiles provider SPI extensions into an optimized Java server distribution.
* **User federation and directory sync (`federation/`, `scim/`):** Connects external LDAP, Active Directory, Kerberos, and SCIM identity stores.
* **Authorization and signal standards (`authzen/`, `ssf/`):** Implements AuthZEN authorization APIs and Shared Signals Framework modules.
* **Operator lifecycle (`operator/`):** Manages Kubernetes cluster deployment, database migrations, and rolling upgrades via CRDs.
* **Redirect URI allowlist fix (`CVE-2026-118425`, `#54413`):** Blocks bypasses in OIDC redirect URI validation shipped in `26.8.4`.
* **Mandatory PKCE enforcement fix (`CVE-2026-125652`, `#55064`):** Stops `login-actions` flows from skipping required PKCE verification.
* **Required-action consent fix (`CVE-2026-133221`, `#55375`):** Prevents attackers from bypassing required actions via `login-actions/consent` without `session_code`.
* **Undertow transport fixes (`26.8.4`):** Updates embedded Undertow to patch `CVE-2026-28367`, `CVE-2026-28368`, and `CVE-2026-28369`.
* **Critical reset-credentials advisory (`GHSA-6qm4-x97f-55fh` / `CVE-2026-18963`):** Critical account-takeover flaw disclosed `2026-11-19` on password reset flows.
* **Why Sharbh uses it as Interop:** Sharbh uses external Keycloak realms strictly as optional OIDC/PKCE identity providers through `srx-auth` and `srx-policy` (`srxd`, `ADR-0008`), never embedding JVM or Quarkus inside the ADE.

```mermaid
flowchart LR
    User["Developer Browser"] --> KC["Keycloak 26.8.4 (Apache-2.0, External IdP)"]
    KC --> OIDC["OIDC + Mandatory PKCE Token"]
    OIDC --> Auth["Sharbh srx-auth and srx-policy"]
```

---

## Release Notes and Feature Evolution

* **`26.8.4` (`2026-12-21`, `38,642` stars, `9,420` forks, `Apache-2.0`):** Fixed `CVE-2026-118425` (`#54413`), `CVE-2026-125652` (`#55064`), `CVE-2026-133221` (`#55375`), and Undertow `CVE-2026-28367`/`28368`/`28369` on Quarkus `3.40.2`.
* **Frequent security cadence:** Heavy enterprise exposure drives regular patch releases across auth flows, DCR, SAML, and LDAP modules.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build and runtime config:** `keycloak.conf`, `KC_*` environment variables, and `kc.sh build` profile flags.
* **Repository layout:** `authz/`, `authzen/`, `crypto/`, `federation/`, `operator/`, `quarkus/`, `saml-core/`, `scim/`, `server-spi/`, `services/`, `ssf/`, `themes/`.
* **Realm configuration:** Exportable JSON realm definitions, client scopes, mandatory PKCE settings, and identity broker mappers.
* **Keybindings:** None (web console and CLI administration).

---

## Developer Workflow Analysis

1. **Pin `26.8.4+` releases:** Block unpatched Keycloak builds affected by `CVE-2026-18963` and `2026-12` login-action bypasses.
2. **Require strict redirect URIs and PKCE:** Lock down client allowlists and verify mandatory PKCE enforcement (`CVE-2026-118425`, `CVE-2026-125652`).
3. **Disable unused Dynamic Client Registration:** Prevent rogue DCR role forgery (`CVE-2026-16102`) unless explicitly governed.
4. **Integrate via OIDC only:** Point Sharbh `srx-auth` at the issuer URL over TLS with short-lived tokens (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `38,642` stars and `9,420` forks on `keycloak/keycloak` (`Apache-2.0`), release `26.8.4`.
* **JVM heap RSS and login latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-6qm4-x97f-55fh` / `CVE-2026-18963` (Critical, `2026-11-19`):** Account takeover flaw in reset-credentials authentication flow.
* **`GHSA-xpwp-2pcm-8xq3` / `CVE-2026-90997` (High):** Replay-protection bypass risk in authentication handling.
* **`GHSA-95cx-vmr5-3cmr` / `CVE-2026-16102` (High):** Dynamic Client Registration (DCR) role forgery exposure.
* **`GHSA-f8m4-v488-rmrm` / `CVE-2026-16443` (High):** SAML metadata signature validation disabled under vulnerable configs.
* **`GHSA-hmr6-pxx9-552p` / `CVE-2026-16071` (Medium):** LDAP DN boundary bypass risk.
* **`26.8.4` fixes:** `CVE-2026-118425` (redirect URI), `CVE-2026-125652` (PKCE skip), `CVE-2026-133221` (consent bypass), and Undertow `CVE-2026-28367`/`28368`/`28369`.
* **User pain points:** High CVE churn requiring rapid upgrades, large JVM memory footprint, intricate realm upgrade migrations, and theme customization friction.

---

## Architectural Trade-offs and Limitations

* **Complete enterprise IAM vs. heavy JVM footprint:** Keycloak solves SSO, SAML, LDAP, and fine-grained AuthZ in one server, yet consumes large memory and demands frequent security patching.
* **External IdP boundary:** Sharbh never embeds a JVM or browser-login server inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant open-source `Apache-2.0` IAM (`38,642` stars, `9,420` forks) covering OIDC, SAML, LDAP, SCIM, and AuthZEN. | High `2026` CVE volume including Critical reset-credentials ATO (`CVE-2026-18963`) and `26.8.4` PKCE/redirect bypasses. |
| Rich Admin Console, Kubernetes operator, and mature SPI extensibility on Quarkus `3.40.2`. | Heavy JVM memory footprint and operational upgrade burden. |

| Opportunities | Threats |
| :--- | :--- |
| Standard enterprise SSO bridge for teams adopting Sharbh with existing realms. | Lightweight Go brokers like [Dex](../dex/README.md) (`Apache-2.0`) reduce footprint when full IAM is unnecessary. |
| Adds emerging standards (`authzen/`, `ssf/`) ahead of proprietary rivals. | SaaS IAM vendors compete on zero-maintenance patching and uptime SLAs. |

* **Strategic takeaway:** Support Keycloak strictly as an optional external OIDC/PKCE `Interop` issuer for enterprise Sharbh teams while keeping core auth local-first.

---

## Competitive Positioning and TCO

| Dimension | Keycloak (`26.8.4`) | Dex (`v2.46.1`) | Sharbh Auth (`srx-auth`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Full IAM + IdP + console | Lightweight OIDC broker | Local-first OIDC client |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | Java SPI / Quarkus | Go connectors | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` license cost, with substantial SRE patch-management and database HA cost driven by rapid security advisories.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise IAM administrator:** Wants self-hosted OIDC, SAML, and LDAP federation under `Apache-2.0` without per-MAU SaaS billing.
* **Platform security lead:** Wants centralized MFA, required actions, and SCIM provisioning across internal developer tools.
* **Developer using Sharbh:** Wants seamless browser SSO into team policies without storing static tokens.
* **Switching costs:** High once enterprise realms, custom Java SPI providers, themes, and SAML metadata are embedded across apps.

---

## STRIDE Threat Model

| Category | Risk in Keycloak (`26.8.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Reset-credentials ATO (`CVE-2026-18963`) | Require `26.8.4+` and MFA on enterprise IdPs |
| **Tampering** | DCR role forgery (`CVE-2026-16102`) | Ignore untrusted token roles; map in `Cedar` |
| **Repudiation** | Missing audit correlation across SSO | Record OIDC `sub` and `jti` in `srxd` logs |
| **Information Disclosure** | Redirect URI bypass (`CVE-2026-118425`) | Pin loopback redirect URIs + mandatory PKCE |
| **Denial of Service** | Undertow HTTP flaws (`CVE-2026-28367`) | Cache bounded sessions; fail closed cleanly |
| **Elevation of Privilege** | Required-action bypass (`CVE-2026-133221`) | Enforce `srx-policy` locally on every action |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched reset-credentials ATO (`CVE-2026-18963`) | Critical | Medium | Full realm account takeover | Version pin audit | Upgrade immediately; rotate sessions |
| PKCE skip (`CVE-2026-125652`) | High | Medium | Authorization code interception | `26.8.4+` gate | Patch and re-test login flow |
| SAML metadata sig disabled (`CVE-2026-16443`) | High | Low | Forged assertion acceptance | Config lint | Enforce signature validation |
| LDAP DN boundary bypass (`CVE-2026-16071`) | Medium | Low | Incorrect directory group mapping | Federation audit | Patch and review group filters |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, governments, and regulated SaaS builders seeking self-hosted `Apache-2.0` IAM with zero per-seat fees. |
| **Positioning & Messaging** | Markets open-source identity and access management (`www.keycloak.org`, `26.8.4`) supporting modern OIDC, SAML, and AuthZEN. |
| **Distribution & Acquisition Channels** | Distributed via `keycloak/keycloak` (`38,642` stars), CNCF ecosystem, container images, and Kubernetes operator. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial distributions report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Self-hosted cost-avoidance pull: teams replace SaaS IAM bills with Keycloak realms and expand via LDAP/SAML brokering. |
| **Ecosystem, Partnerships & Moats** | Massive `38,642`-star community, rich documentation, CNCF governance, and broad protocol compliance. |
| **Retention, Expansion & Risks** | Deep realm customization anchors users; rapid CVE velocity pushes risk-averse teams toward managed services. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Accept Keycloak as an external OIDC/PKCE `Interop` issuer in `srx-auth`.
* **Zero-lock-in land-and-expand path:** Ship Sharbh with zero IAM daemon required for local work, adding team SSO only when needed.
* **Boundary messaging:** Enforce local `Cedar` authorization (`srx-policy`), require `26.8.4+` patched IdPs, and isolate JVM services outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Keycloak Effective Today

* Leads self-hosted `Apache-2.0` IAM (`38,642` stars, `9,420` forks, `26.8.4`) across OIDC, SAML, LDAP, SCIM, and AuthZEN.

### 2. How Sharbh Outperforms or Uses It

* **Slim client boundary:** Sharbh talks standard OIDC + PKCE to external Keycloak realms via `srx-auth` (`srx-policy`, `srxd`, `ADR-0008`).
* **Local-first authorization:** Enforces fine-grained tool permissions locally with `Cedar` instead of trusting upstream DCR role claims.
* **Zero JVM overhead:** Keeps Sharbh's native Rust ADE fast and well within its `<= 180 MiB` PSS budget.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* High-severity `login-actions` bypasses in PKCE (`CVE-2026-125652`), redirect URIs (`CVE-2026-118425`), and consent (`CVE-2026-133221`).
* Reset-credentials account takeover paths (`CVE-2026-18963`) and DCR role forgery (`CVE-2026-16102`).
* Heavy JVM/Quarkus memory budgets inside local developer tooling.

---

## Primary Sources

* [keycloak/keycloak Repository (Apache-2.0)](https://github.com/keycloak/keycloak)
* [Keycloak Official Website](https://www.keycloak.org)
* [Keycloak `26.8.4` Release Notes](https://github.com/keycloak/keycloak/releases/tag/26.8.4)
* [GHSA-6qm4-x97f-55fh (`CVE-2026-18963`)](https://github.com/keycloak/keycloak/security/advisories/GHSA-6qm4-x97f-55fh)
* [GHSA-xpwp-2pcm-8xq3 (`CVE-2026-90997`)](https://github.com/keycloak/keycloak/security/advisories/GHSA-xpwp-2pcm-8xq3)
* [GHSA-95cx-vmr5-3cmr (`CVE-2026-16102`)](https://github.com/keycloak/keycloak/security/advisories/GHSA-95cx-vmr5-3cmr)
* [GHSA-f8m4-v488-rmrm (`CVE-2026-16443`)](https://github.com/keycloak/keycloak/security/advisories/GHSA-f8m4-v488-rmrm)
* [GHSA-hmr6-pxx9-552p (`CVE-2026-16071`)](https://github.com/keycloak/keycloak/security/advisories/GHSA-hmr6-pxx9-552p)

---

## Cross-References

* [Dex Dossier](../dex/README.md)
* [SPIRE Dossier](../spire/README.md)
* [Vault Dossier](../vault/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
