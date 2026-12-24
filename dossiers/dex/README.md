# Dex

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [dexidp/dex](https://github.com/dexidp/dex) *(`dexidp.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) federated OpenID Connect identity broker (`api/`, `cmd/`, `connector/`, `docs/`, `examples/`, `pkg/`, `scripts/`, `server/`, `storage/`, `web/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dex** (`dexidp/dex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dexidp/dex` | SPDX `Apache-2.0` | release `v2.46.1` | stars `11,337` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dex` Go binary (`cmd/`) with YAML server configuration and gRPC management API (`api/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless OIDC broker service. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Lightweight server-rendered login and connector chooser templates (`web/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | Supports OAuth device flows only via external clients. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `coreos/dex` redirects to `dexidp/dex` on GitHub.
* **eMudhra CA distrust (`v2.46.1`):** Upstream PR `#5095` distrusts compromised eMudhra intermediate certificates inside container builds.
* **Static-client and connector config:** Connectors, gRPC API TLS, and `AllowedConnectors` restrictions live in server YAML.
* **Storage backends (`storage/`):** Supports Kubernetes CRDs, SQLite, PostgreSQL, etcd, and in-memory stores via `entgo.io/ent`.

---

## Core Concepts and Technical Mechanisms

* **Federated OIDC broker (`server/`):** Translates upstream GitHub, GitLab, LDAP, SAML, and OIDC logins into uniform OIDC tokens.
* **Pluggable connectors (`connector/`):** Encapsulates upstream provider quirks behind one connector interface for Kubernetes and CI tools.
* **Go OIDC core dependencies (`go.mod`):** Targets `go 1.27.0` with `coreos/go-oidc/v3` (`v3.22.0`) and `entgo.io/ent` (`v0.14.6`).
* **gRPC administration API (`api/`):** Supports programmatic client creation, password management, and refresh-token inspection.
* **Minimal web login templates (`web/`):** Serves static HTML connector selection and consent screens without heavy SPA assets.
* **Token-exchange connector bypass (`GHSA-7qjx-gp9h-65qj`, `2026-05-20`):** High-severity advisory found missing `AllowedConnectors` enforcement during token exchange.
* **Compromised CA remediation (`v2.46.1`, `#5095`):** Explicitly distrusts compromised eMudhra intermediate certificates.
* **Storage abstraction (`storage/`):** Runs statelessly against Kubernetes CRDs or SQL databases for small cluster footprints.
* **Historical token and auth fixes:** Patched `CVE-2024-23656` (`GHSA-gr79-9v6v-gc9r`), `CVE-2022-39222` (`GHSA-vh7g-p26c-j2cw`), and `CVE-2020-26290` (`GHSA-m9hp-7r99-94h5`).
* **Why Sharbh uses it as Interop:** Sharbh connects to external Dex instances strictly over standard OIDC + PKCE through `srx-auth` and `srx-policy` (`srxd`, `ADR-0008`), avoiding Go broker embedding inside the ADE.

```mermaid
flowchart LR
    Up["GitHub / LDAP / SAML IdP"] --> Dex["Dex v2.46.1 (Apache-2.0 Broker)"]
    Dex --> Tok["Uniform OIDC + PKCE Token"]
    Tok --> Srx["Sharbh srx-auth and srx-policy"]
```

---

## Release Notes and Feature Evolution

* **`v2.46.1` (`2026-10-21`, `11,337` stars, `2,073` forks, `Apache-2.0`):** Distrusted compromised eMudhra intermediate certificates (`#5095`) on `go 1.27.0`.
* **Security lineage:** Follows `GHSA-7qjx-gp9h-65qj` (`2026-05-20`) fixing missing `AllowedConnectors` checks in token exchange.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/dexidp/dex`, `go 1.27.0`, `coreos/go-oidc/v3 v3.22.0`, `entgo.io/ent v0.14.6`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `api/`, `cmd/`, `connector/`, `docs/`, `examples/`, `pkg/`, `scripts/`, `server/`, `storage/`, `web/`.
* **Configuration surface:** YAML defining `issuer`, `storage`, `web`, `grpc`, `staticClients`, `connectors`, and per-client `allowedConnectors`.
* **Keybindings:** None (server daemon and CLI).

---

## Developer Workflow Analysis

1. **Pin `v2.46.1+`:** Require CA-bundle fixes (`#5095`) and `AllowedConnectors` token-exchange checks (`GHSA-7qjx-gp9h-65qj`).
2. **Restrict `allowedConnectors` per client:** Limit each static client to authorized upstream identity providers.
3. **Protect the gRPC admin API:** Enable mutual TLS on `api/` endpoints or disable them when declarative YAML suffices.
4. **Consume OIDC in Sharbh:** Point `srx-auth` at the Dex issuer URL with PKCE and local `Cedar` authorization (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,337` stars and `2,073` forks on `dexidp/dex` (`Apache-2.0`), release `v2.46.1`.
* **Broker latency and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-7qjx-gp9h-65qj` (High, `2026-05-20`):** Missing `AllowedConnectors` validation on token-exchange requests.
* **`GHSA-gr79-9v6v-gc9r` / `CVE-2024-23656`:** Historical authorization/security advisory fixed upstream.
* **`GHSA-vh7g-p26c-j2cw` / `CVE-2022-39222`:** Historical OIDC handler bypass vulnerability fixed upstream.
* **`GHSA-m9hp-7r99-94h5` / `CVE-2020-26290`:** Historical connector/redirect advisory fixed upstream.
* **User pain points:** No full admin web UI, static YAML reload patterns, limited fine-grained RBAC compared with Keycloak, and connector maintenance lag.

---

## Architectural Trade-offs and Limitations

* **Lean OIDC broker vs. full IAM suite:** Dex runs with far less complexity than Keycloak, yet offers no built-in SCIM, password-policy console, or full MFA engine.
* **External broker boundary:** Sharbh avoids embedding Go OIDC server code inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Lean, CNCF-sandbox `Apache-2.0` OIDC broker (`11,337` stars, `2,073` forks) with Kubernetes CRD storage. | Narrow feature set: no admin web UI, SCIM, or native AuthZ policy engine. |
| Broad upstream connectors (GitHub, GitLab, LDAP, SAML, OIDC) behind one clean issuer. | Token-exchange `AllowedConnectors` flaw (`GHSA-7qjx-gp9h-65qj`) shows boundary risks in broker logic. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal lightweight SSO bridge for Kubernetes-native teams running Sharbh. | [Keycloak](../keycloak/README.md) (`Apache-2.0`) dominates when enterprises demand full IAM consoles. |
| Rapid eMudhra CA distrust (`v2.46.1`, `#5095`) reinforces supply-chain responsiveness. | Cloud providers and GitHub OIDC reduce need for self-hosted brokers in simple deployments. |

* **Strategic takeaway:** Support Dex as a lightweight external `Apache-2.0` `Interop` OIDC broker alongside Keycloak without bundling Go server code.

---

## Competitive Positioning and TCO

| Dimension | Dex (`v2.46.1`) | Keycloak (`26.8.4`) | Sharbh Auth (`srx-auth`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Federated OIDC broker | Full IAM suite | Local-first OIDC client |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with static config | Supported | Fail-closed local-first default |
| Extensibility | Go connectors | Java SPI / Quarkus | `Cedar` policies + `WASI` |

* **Operational TCO:** Lower maintenance burden than Keycloak (`$0` license cost) for teams that only need OIDC federation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes platform engineer:** Wants one simple OIDC issuer in front of GitHub, LDAP, or SAML for cluster and developer tools.
* **DevOps SRE:** Wants GitOps-friendly YAML and Kubernetes CRD storage without operating a JVM IAM server.
* **Security engineer:** Wants strict `allowedConnectors` scoping and timely CA distrust updates (`v2.46.1`).
* **Switching costs:** Low to moderate; replacing the OIDC issuer URL updates clients cleanly.

---

## STRIDE Threat Model

| Category | Risk in Dex (`v2.46.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised CA certificates accepted (`#5095`) | Pin `v2.46.1+` and verify TLS chains strictly |
| **Tampering** | Missing `AllowedConnectors` check (`GHSA-7qjx-gp9h-65qj`) | Enforce local `Cedar` group and issuer rules |
| **Repudiation** | Unlogged gRPC client changes | Track external issuer config in Git PRs |
| **Information Disclosure** | Broad static client scopes | Request minimal OIDC scopes with PKCE |
| **Denial of Service** | Upstream connector outage blocks login | Fail closed cleanly inside `srx-auth` |
| **Elevation of Privilege** | Token exchange across disallowed connector | Require `v2.46.1+` + deny-by-default `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Token-exchange bypass (`GHSA-7qjx-gp9h-65qj`) | High | Medium | Cross-connector token minting | Version check | Upgrade to `v2.46.1+`; audit logs |
| Untrusted intermediate CA (`#5095`) | High | Low | TLS interception risk | Image CA audit | Rebuild on `v2.46.1+` base |
| Misconfigured gRPC admin TLS | High | Low | Rogue static client creation | mTLS check | Disable gRPC or enforce mTLS |
| Upstream LDAP outage | Medium | Medium | Developer SSO login blocked | Connector metrics | Restore LDAP; keep local cache bounded |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams running Kubernetes, Argo CD, and developer CLIs that need simple federated OIDC. |
| **Positioning & Messaging** | Markets lightweight federated OpenID Connect identity brokering (`dexidp.io`, `v2.46.1`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `dexidp/dex` (`11,337` stars), CNCF community, Helm charts, and bundled Argo CD deployments. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bundled adoption: teams discover Dex inside Kubernetes tooling and reuse it across internal CLIs. |
| **Ecosystem, Partnerships & Moats** | Strong CNCF footprint (`11,337` stars, `2,073` forks) and low-friction YAML deployment. |
| **Retention, Expansion & Risks** | Low switching cost limits lock-in; teams outgrowing broker simplicity migrate to Keycloak or SaaS IdPs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Dex as an optional external `Apache-2.0` `Interop` OIDC issuer in `srx-auth`.
* **Zero-lock-in land-and-expand path:** Run Sharbh standalone by default and point teams to existing Dex issuers with one config key.
* **Boundary messaging:** Require `v2.46.1+` (`#5095`, `GHSA-7qjx-gp9h-65qj`) and apply local `Cedar` policies inside `srx-policy` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Dex Effective Today

* Offers a clean, minimal `Apache-2.0` OIDC broker (`11,337` stars, `v2.46.1`) that unifies GitHub, LDAP, SAML, and OIDC logins.

### 2. How Sharbh Outperforms or Uses It

* **Zero-overhead client integration:** `srx-auth` speaks OIDC + PKCE directly to Dex without bundling Go dependencies (`srx-policy`, `srxd`, `ADR-0008`).
* **Local policy defense:** Evaluates tool permissions locally in `Cedar` instead of blindly trusting upstream connector claims.
* **Timely trust hygiene:** Checks server TLS chains strictly against current distrust sets (`#5095`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Skipping `AllowedConnectors` enforcement during token-exchange paths (`GHSA-7qjx-gp9h-65qj`).
* Bundling stale CA roots vulnerable to compromised intermediates (`#5095`).
* Requiring an external broker daemon for solo local development.

---

## Primary Sources

* [dexidp/dex Repository (Apache-2.0)](https://github.com/dexidp/dex)
* [Dex Official Website](https://dexidp.io)
* [Dex `v2.46.1` Release Notes](https://github.com/dexidp/dex/releases/tag/v2.46.1)
* [GHSA-7qjx-gp9h-65qj (Token-Exchange `AllowedConnectors`)](https://github.com/dexidp/dex/security/advisories/GHSA-7qjx-gp9h-65qj)
* [GHSA-gr79-9v6v-gc9r (`CVE-2024-23656`)](https://github.com/dexidp/dex/security/advisories/GHSA-gr79-9v6v-gc9r)
* [GHSA-vh7g-p26c-j2cw (`CVE-2022-39222`)](https://github.com/dexidp/dex/security/advisories/GHSA-vh7g-p26c-j2cw)
* [GHSA-m9hp-7r99-94h5 (`CVE-2020-26290`)](https://github.com/dexidp/dex/security/advisories/GHSA-m9hp-7r99-94h5)

---

## Cross-References

* [Keycloak Dossier](../keycloak/README.md)
* [SPIRE Dossier](../spire/README.md)
* [Cert-Manager Dossier](../cert-manager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
