# Harbor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [goharbor/harbor](https://github.com/goharbor/harbor) *(`goharbor.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`, `beego/v2`, `casbin/v3`) CNCF-graduated OCI container and artifact registry (`api/`, `contrib/`, `docs/`, `make/`, `src/`, `tests/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor** (`goharbor/harbor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `goharbor/harbor` | SPDX `Apache-2.0` | release `v2.16.0` | stars `30,275` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Server daemon + REST API (`api/`); external `harbor` CLI and OCI clients (`docker`, `podman`, `nerdctl`, `oras`). |
| **TUI** | None | No built-in TUI client. |
| **Desktop GUI** | None | Self-hosted web portal only. |
| **IDE** | None | No official IDE client. |
| **Web** | Full | Built-in project, RBAC, scanning, replication, proxy-cache, and webhook management UI. |
| **Mobile** | None | No official mobile client. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `vmware/harbor` redirects to `goharbor/harbor` on GitHub.
* **Distinct from benchmark harness:** Do not confuse this CNCF OCI registry with [Harbor / Terminal-Bench](../harbor-terminal-bench/README.md).
* **Valkey cache migration (`v2.16.0`, `#23157`):** Replaced Redis with Valkey as the default cache backend in `v2.16.0`.
* **Known replication issue (`v2.16.0`, `#24508`):** Release notes disclose that creating a replication policy to an upstream Harbor fails when username and password are empty.

---

## Core Concepts and Technical Mechanisms

* **CNCF-graduated OCI registry (`src/`):** Stores container images, Helm charts, SBOMs, signatures, and OCI artifacts with project-scoped RBAC powered by `casbin/v3` (`v3.11.0`).
* **Web framework stack (`src/go.mod`):** Built on `go 1.27.3` with `github.com/beego/beego/v2` (`v2.3.10`) and `github.com/Masterminds/semver/v3` (`v3.5.0`).
* **Valkey cache backend (`v2.16.0`, `#23157`):** Migrated internal session and job caching away from Redis to Valkey.
* **Full multi-architecture support (`v2.16.0`, `#22311`):** Enables native `amd64` and `arm64` builds across Harbor server components.
* **OCI `ListReferrers` API (`v2.16.0`, `#23170`, `#23237`):** Lists and proxies OCI referrers (signatures, attestations, SBOMs) to upstream registries with paging and local merge.
* **Proxy cache repository filters (`v2.16.0`, `#23527`, `#23536`):** Adds backend API and UI configuration for restricting cached upstream repositories.
* **Custom project roles (`v2.16.0`, `#23970`):** Introduces custom project role definitions in the frontend UI alongside built-in roles.
* **Task error aggregation (`v2.16.0`, `#24028`):** Aggregates execution error messages to surface clearer replication and scan failure details.
* **Accessory source tracking (`v2.16.0`, `#23144`):** Adds a `source` column on `artifact_accessory` to distinguish local vs. upstream accessories.
* **Why Sharbh uses it as Interop:** Sharbh keeps local caches and policy pure Rust (`srxd`, `srx-verify`, `srx-policy`, `srx-sandbox`, `ADR-0008`) and interacts with external `Harbor` (`Apache-2.0`) instances strictly via digest-pinned pulls and scoped least-privilege robot tokens.

```mermaid
flowchart LR
    Agent["Sharbh srx-verify + srx-policy"] -.->|"Digest-Pinned Pull + Scoped Robot Token"| Reg["Harbor v2.16.0 (Apache-2.0, amd64/arm64)"]
    Reg --> Valkey["Valkey Cache + Casbin RBAC"]
    Reg --> Ref["OCI ListReferrers (SBOM + Signatures)"]
```

---

## Release Notes and Feature Evolution

* **`v2.16.0` (`2026-11-10`, pushed `2026-12-23`, `30,275` stars, `5,526` forks, `Apache-2.0`):** Replaced Redis with Valkey (`#23157`); enabled full `amd64` + `arm64` multi-architecture builds (`#22311`); added OCI `ListReferrers` API and upstream proxy merge (`#23170`, `#23237`); added custom project roles UI (`#23970`), proxy cache repository filter API/UI (`#23527`, `#23536`), `artifact_accessory` `source` column (`#23144`), and task error aggregation (`#24028`); disclosed replication empty-credential issue `#24508`.
* **`v2.15.5` (`2026-11-12`):** Maintenance release published two days after `v2.16.0` for teams staying on the `2.15.x` line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`src/go.mod`):** `module github.com/goharbor/harbor/src`, `go 1.27.3`, `beego/v2 v2.3.10`, `casbin/v3 v3.11.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.oss-scanner/`, `api/`, `contrib/`, `docs/`, `icons/`, `make/`, `src/`, `tests/`, `tools/`.
* **Configuration surface:** `harbor.yml` / Helm values governing Valkey cache, PostgreSQL database, Trivy scanner, TLS, immutable tag rules, retention, proxy cache, and robot token TTLs.
* **Keybindings:** Browser portal only (no TUI).

---

## Developer Workflow Analysis

1. **Pull by immutable digest:** Pin OCI image digests (`@sha256:...`) and inspect `ListReferrers` attestations (`v2.16.0`) inside `srx-verify`.
2. **Scope robot accounts narrowly:** Grant read-only single-project pull permissions; never give agents system robots, `user:update`, `robot:update`, or cover-all-projects wildcards.
3. **Lock webhook egress:** Restrict Harbor webhook targets so `ProjectAdmin` users cannot reach internal services or cloud metadata endpoints (`GHSA-2phj-cp9f-qq6w`).
4. **Verify multi-selector immutable tags:** Audit tag-immutability policies carefully (`GHSA-27f2-qg57-2gwg`) before trusting tags alone.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `30,275` stars and `5,526` forks on `goharbor/harbor` (`Apache-2.0`), release `v2.16.0`.
* **Pull throughput, scan latency, and Valkey memory overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-w5fq-xrhj-j7g2` (High, `2026-10-06`):** System robot holding `user:update` can escalate itself to system administrator.
* **`GHSA-xq2m-cj8w-56v5` (High, `2026-10-06`):** Robot `cover all projects` scope collapses into a global wildcard granting `robot:update`, enabling cross-project robot takeover with owner lockout.
* **`GHSA-2phj-cp9f-qq6w` (High, `2026-10-06`):** SSRF in webhook delivery lets `ProjectAdmin` reach internal services and cloud metadata endpoints.
* **`GHSA-27f2-qg57-2gwg` (Medium, `2026-10-06`):** Immutable tag rule matcher evaluates only the first repository/tag selector, letting multi-selector rules be bypassed.
* **`GHSA-wrw5-gmvj-gf23` (Medium, `2026-10-06`):** Vulnerability and Content-Trust pull policies bypassable via an attacker-controlled `User-Agent` header.
* **User pain points:** Complex multi-component ops stack (PostgreSQL, Valkey, core, portal, jobservice, registry, Trivy); robot permission footguns; replication bug `#24508` with empty credentials.

---

## Architectural Trade-offs and Limitations

* **Self-hosted enterprise registry vs. hosted OCI:** Harbor provides full air-gap sovereignty, scanning, and `ListReferrers` proxy control, at the cost of running PostgreSQL, Valkey, and multiple Go microservices.
* **Header-based policy risk:** Relying on client `User-Agent` strings to enforce pull policies breaks security invariants (`GHSA-wrw5-gmvj-gf23`).
* **External service role:** Sharbh never embeds an enterprise container registry inside its local ADE daemon; Harbor remains strictly external `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated OCI registry (`30,275` stars, `5,526` forks, `Apache-2.0`) with RBAC, proxy cache, signing, and scanning. | Multi-service operational weight (PostgreSQL, Valkey, registry, jobservice, Trivy). |
| `v2.16.0` ships Valkey cache, full `amd64`/`arm64` support, `ListReferrers`, and custom project roles. | Five October `2026` advisories spanning robot privilege escalation, webhook SSRF, and pull-policy bypasses. |

| Opportunities | Threats |
| :--- | :--- |
| Clean air-gap `Apache-2.0` OCI/SBOM mirror paired with `srx-verify` digest pinning inside Sharbh. | Managed registries (`GHCR`, `ECR`, `GAR`, `ACR`) remove self-hosting overhead for cloud-only teams. |
| OCI `ListReferrers` strengthens verifiable supply-chain workflows with Sigstore/Cosign attestations. | Newer minimal registries (`Zot`) offer lighter single-binary deployments for smaller teams. |

* **Strategic takeaway:** Treat Harbor strictly as external `Apache-2.0` `Interop` with digest-pinned pulls, read-only single-project robots, and patched `v2.16.0+` / `v2.15.5+` deployments.

---

## Competitive Positioning and TCO

| Dimension | Harbor (`v2.16.0`) | Managed Registry (`ECR`/`GHCR`) | Sharbh Artifact Gate (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | Proprietary SaaS | Clean-room `Apache-2.0` core |
| Deployment | Self-hosted multi-service cluster | Cloud-managed SaaS | Pure-Rust local verification |
| Pricing / cost | `$0` OSS + infra ops | Per-GB storage & egress | `$0` core |
| Idle RAM / footprint | `Unmeasured` (server stack) | N/A (hosted) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Full self-hosted support | Not available | Fail-closed local-first default |
| Extensibility | Webhooks, Trivy, Cosign, OIDC | Cloud IAM & scanners | `srx-policy` (`Cedar`) + `ListReferrers` |

* **Operational TCO:** Ideal for regulated air-gap enterprises owning their OCI supply chain; unnecessary overhead for single-developer laptops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / DevSecOps engineer:** Wants an air-gap-capable `Apache-2.0` OCI registry with vulnerability gates, proxy cache, and `ListReferrers` SBOM storage.
* **Security engineer:** Wants strict least-privilege robot scoping (`GHSA-w5fq-xrhj-j7g2`, `GHSA-xq2m-cj8w-56v5`) and SSRF-safe webhook delivery (`GHSA-2phj-cp9f-qq6w`).
* **Developer:** Wants read-only digest-pinned image pulls and clear task failure errors (`#24028`) without editing global registry policies.
* **Switching costs:** High for large multi-project estates with custom RBAC, replication rules, and retention policies; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Harbor (`v2.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | `User-Agent` spoofing bypasses pull policy (`GHSA-wrw5-gmvj-gf23`) | Verify digests and attestations client-side in `srx-verify` |
| **Tampering** | Immutable tag rule bypass (`GHSA-27f2-qg57-2gwg`) | Pin `@sha256:` digests, never mutable tags |
| **Repudiation** | Missing artifact provenance on upstream mirrors | Query OCI `ListReferrers` and log pulls in `srxd` |
| **Information Disclosure** | Webhook SSRF hits metadata IP (`GHSA-2phj-cp9f-qq6w`) | Block webhook config writes; keep read-only default |
| **Denial of Service** | Unscoped proxy cache fills disk | Configure repository filters (`#23527`) |
| **Elevation of Privilege** | Robot `user:update` / wildcard takeover (`GHSA-w5fq-xrhj-j7g2`, `GHSA-xq2m-cj8w-56v5`) | Never grant agents admin or wildcard robot tokens |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| System robot with `user:update` escalates | Critical | Medium | Full registry takeover | Robot scope audit | Revoke robot; enforce single-project pull |
| Wildcard robot grants `robot:update` | Critical | Medium | Cross-project lockout | RBAC policy check | Replace with project-scoped robots |
| Webhook SSRF targets cloud metadata | High | Medium | Cloud IAM credential leak | Egress firewall / audit | Patch Harbor + block metadata egress |
| Pull policy bypassed via `User-Agent` | Medium | Medium | Unsigned/vulnerable image pulled | Client-side `srx-verify` | Verify digest and attestation locally |
| Empty-cred replication fails (`#24508`) | Low | Medium | Mirror sync outage | Task error aggregation | Supply explicit creds or track fix |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated enterprises, telecom, financial services, and air-gap platform teams needing self-hosted CNCF-graduated OCI artifact registries. |
| **Positioning & Messaging** | Markets trusted cloud-native registry (`goharbor.io`, `v2.16.0`) with RBAC, signing, scanning, and proxy caching under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `goharbor/harbor` (`30,275` stars), Helm charts, offline installer tarballs, and CNCF ecosystem integrations. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise distributions and managed offerings report `Undisclosed` standalone ARR. |
| **Sales Motion & Adoption Loop** | Compliance and air-gap driven pull: teams adopt Harbor when cloud registries violate residency or scanning governance rules. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated status, `30,275`-star mindshare, Trivy/Cosign integration, and Valkey/multi-arch readiness in `v2.16.0`. |
| **Retention, Expansion & Risks** | High image/RBAC migration inertia; competes against bundled cloud registries (`ECR`, `ACR`, `GAR`, `GHCR`) and lightweight `Zot`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Integrate Harbor strictly as an external `Apache-2.0` OCI registry `Interop` target with zero bundled Go/Valkey/Postgres services.
* **Zero-lock-in land-and-expand path:** Verify pulled digests and `ListReferrers` attestations client-side in `srx-verify` so Sharbh never depends on server-side `User-Agent` checks.
* **Boundary messaging:** Require least-privilege single-project pull robots, forbid `user:update`/wildcard tokens, and enforce human gates before policy or webhook writes (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Harbor Effective Today

* Serves as the leading self-hosted CNCF-graduated `Apache-2.0` OCI registry (`30,275` stars, `v2.16.0`) with Valkey caching, `amd64`/`arm64` support, proxy cache filters, and `ListReferrers`.

### 2. How Sharbh Outperforms or Uses It

* **Client-side digest verification:** Uses `srx-verify` and `srx-policy` (`Cedar`) to verify `@sha256:` digests and `ListReferrers` attestations without trusting `User-Agent` headers.
* **Least-privilege robot boundary:** Keeps Sharbh read-only against Harbor projects inside `srx-sandbox`, blocking `user:update` and wildcard robot scopes.
* **Zero server-stack bloat:** Leaves PostgreSQL, Valkey, and registry services external to Sharbh's pure-Rust `srxd` runtime (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Overbroad robot-account privilege escalation or cross-project wildcard scopes.
* Trusting spoofable `User-Agent` headers to enforce supply-chain pull policies.
* Unrestricted outbound webhook targets reachable by non-admin roles.

---

## Primary Sources

* [goharbor/harbor Repository (Apache-2.0)](https://github.com/goharbor/harbor)
* [Harbor Official Website](https://goharbor.io)
* [Harbor `v2.16.0` Release Notes](https://github.com/goharbor/harbor/releases/tag/v2.16.0)
* [Harbor `v2.15.5` Release Notes](https://github.com/goharbor/harbor/releases/tag/v2.15.5)
* [GHSA-w5fq-xrhj-j7g2 (System Robot Escalation)](https://github.com/goharbor/harbor/security/advisories/GHSA-w5fq-xrhj-j7g2)
* [GHSA-xq2m-cj8w-56v5 (Wildcard Robot Takeover)](https://github.com/goharbor/harbor/security/advisories/GHSA-xq2m-cj8w-56v5)
* [GHSA-2phj-cp9f-qq6w (Webhook SSRF)](https://github.com/goharbor/harbor/security/advisories/GHSA-2phj-cp9f-qq6w)
* [GHSA-27f2-qg57-2gwg (Immutable Tag Bypass)](https://github.com/goharbor/harbor/security/advisories/GHSA-27f2-qg57-2gwg)
* [GHSA-wrw5-gmvj-gf23 (`User-Agent` Pull Policy Bypass)](https://github.com/goharbor/harbor/security/advisories/GHSA-wrw5-gmvj-gf23)

---

## Cross-References

* [Harbor / Terminal-Bench Dossier](../harbor-terminal-bench/README.md)
* [BuildKit Dossier](../buildkit/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
