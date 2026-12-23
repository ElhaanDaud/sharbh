# cert-manager

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/cert-manager](https://github.com/cert-manager/cert-manager) *(`cert-manager.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `LICENSES`)
* **Language / Stack:** **Go** (`go 1.27.4`) CNCF-graduated X.509 certificate lifecycle controller for Kubernetes (`cmd/`, `pkg/`, `internal/`, `deploy/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cert-manager** (`cert-manager/cert-manager`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/cert-manager` | SPDX `Apache-2.0` | release `v1.22.0` | stars `14,222` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Companion `cmctl` CLI for certificate checks, approval, and manifest upgrades (`cert-manager` runs as cluster controllers). |
| **TUI** | None | Headless Kubernetes controllers and CRD status conditions. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Standard Kubernetes CRD YAML editing only. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `jetstack/cert-manager` redirects cleanly to `cert-manager/cert-manager` on GitHub.
* **Post-quantum and curve upgrade (`v1.22.0`):** Changes default `ECDSA` curve to **`P-384`** and adds alpha support for **`ML-DSA` (post-quantum)** private keys.
* **External Vault issuer option (`v1.22.0`):** Adds an experimental Helm option connecting to an external Vault/OpenBao issuer.
* **Stricter ACME & validation (`v1.22.0`):** Adds finer control over ACME Renewal Information (`ARI`) and `DNS-01` checks plus stricter `Certificate`/`Issuer` validation.

---

## Core Concepts and Technical Mechanisms

* **Declarative X.509 lifecycle CRDs:** Manages `Certificate`, `Issuer`, `ClusterIssuer`, and `CertificateRequest` resources automatically across Kubernetes and OpenShift clusters.
* **Pluggable CA issuers:** Supports `ACME` (`Let's Encrypt`), `Vault`/`OpenBao`, `Venafi`, self-signed, and private `CA` backends with automated renewal.
* **Stronger crypto defaults (`v1.22.0`):** Shifts default `ECDSA` key generation to `P-384` and introduces alpha `ML-DSA` post-quantum keys (`go 1.27.4`).
* **`ARI` and `DNS-01` controls:** Gives operators tighter revocation/renewal scheduling via ACME Renewal Information (`ARI`) and scoped `DNS-01` solver validation.
* **Secret and DNS-cred blast radius:** Cluster-wide `ClusterIssuer` objects hold DNS provider API tokens (`Azure DNS`, etc.) and write TLS private keys into Kubernetes `Secret` objects.
* **Why Sharbh uses it as Interop:** Sharbh handles local TLS with pure-Rust `rustls` (`srxd`) and invokes external `cert-manager` (`Apache-2.0`) strictly as optional `Interop` for reviewing CRD manifests and verifying `v1.22.0` upgrade compatibility.

```mermaid
flowchart LR
    CRD["Repo Certificate / Issuer YAML"] --> Review["Sharbh srx-sandbox / Schema Check"]
    Review -.->|"Human Gate Before Apply"| CM["cert-manager v1.22.0 (Apache-2.0)"]
    CM --> TLS["P-384 / Alpha ML-DSA Kubernetes Secrets"]
```

---

## Release Notes and Feature Evolution

* **`v1.22.0` (`2026-12-17`, pushed `2026-12-22`, `14,222` stars, `Apache-2.0`):** Changed default `ECDSA` curve to `P-384` (potentially breaking legacy consumers), added alpha `ML-DSA` post-quantum private keys, experimental external Vault issuer Helm option, improved `ARI` and `DNS-01` controls, and stricter `Certificate`/`Issuer` validation.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/cert-manager/cert-manager`, `go 1.27.4`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cmd/`, `pkg/`, `internal/`, `deploy/`, `design/`, `docs/`, `third_party/`.
* **Security & governance:** `GOVERNANCE.md`, `SECURITY.md`, `SECURITY_CONTACTS.md`, `.clomonitor.yml`, `.trivyignore`.

---

## Developer Workflow Analysis

1. **Audit `P-384` compatibility:** Verify legacy clients and mTLS consumers support `ECDSA P-384` before upgrading to `v1.22.0`.
2. **Validate CRDs offline:** Check `Certificate` and `Issuer` YAML inside `srx-sandbox` with zero live cluster credentials.
3. **Mask generated TLS Secrets:** Configure Sharbh diff panes and logs so they never display decoded `tls.key` payloads from Kubernetes `Secret` objects.
4. **Scope DNS-01 credentials:** Restrict DNS solver tokens strictly to dedicated ACME challenge zones rather than broad cloud admin roles.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,222` stars and `2,553` forks on `cert-manager/cert-manager` (`Apache-2.0`), release `v1.22.0`.
* **Issuance and renewal latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High-value private-key target:** Compromising `cert-manager` or its webhook grants access to DNS API tokens and cluster-wide TLS private keys.
* **Potentially breaking `P-384` default (`v1.22.0`):** Older appliances, embedded clients, or strict allowlists expecting `P-256` may fail handshakes after renewal unless tested.
* **Experimental `ML-DSA` maturity:** Alpha post-quantum key support requires careful staging verification before production TLS endpoints.
* **User pain points:** Debugging stuck `Order`/`Challenge`/`CertificateRequest` chains; `DNS-01` propagation delays; webhook outage cascading during cluster upgrades.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated Kubernetes TLS standard (`14,222` stars, `Apache-2.0`), `P-384` default + alpha `ML-DSA` post-quantum keys (`v1.22.0`), `ARI` support, and broad issuer ecosystem.
* **Weaknesses:** Broad DNS/Secret credential blast radius; potentially breaking `P-384` curve switch for legacy clients; complex multi-CRD troubleshooting.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion with `openbao` (Vault issuer), `envoy`, and `traefik` inside Sharbh's Kubernetes manifest reviews.
* **Threats:** Managed cloud ingress certificates (`ACM`, `Cloud Managed Certs`) reduce self-managed controller demand in single-cloud clusters.

---

## Competitive Positioning and TCO

| Dimension | cert-manager (`v1.22.0`) | Sharbh TLS Edge (`srxd` / `rustls`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.4`) K8s controller | Pure Rust (`Edition 2024`) |
| Default ECDSA | `P-384` (+ alpha `ML-DSA`) | Pure-Rust `rustls` TLS 1.3 |
| Key storage | Kubernetes `Secret` objects | OS keyring / scoped local files |
| Verification | CRD schema + live webhook | Offline `srx-sandbox` manifest check |
| Role in Sharbh | Optional K8s TLS `Interop` | First-party `MIT` transport |

* **Operational TCO:** Lets platform teams automate cluster X.509/post-quantum transitions cleanly while keeping Sharbh's core transport on memory-safe pure-Rust `rustls`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / SRE operator:** Wants automated zero-touch certificate issuance, `ARI` renewal scheduling, and `P-384` defaults across Kubernetes.
* **Security engineer:** Wants early staging for alpha `ML-DSA` post-quantum keys, strict CRD validation, and least-privilege `DNS-01` tokens.
* **Developer:** Wants offline CRD manifest validation and masked `Secret` handling inside Sharbh before pushing changes.
* **Switching costs:** High for clusters with hundreds of `Certificate`/`Issuer` CRDs; zero for Sharbh core because `cert-manager` stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in cert-manager (`v1.22.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised `DNS-01` token issues cert | Scope DNS tokens + monitor `ARI` |
| **Tampering** | Weak `Issuer` config bypasses validation | Pin `v1.22.0+` strict CRD validation |
| **Repudiation** | Unlogged manual cert approvals | Record approvals in `srx-audit.db` |
| **Information Disclosure** | `tls.key` Secret printed in logs | Mask Secret keys in ADE panes |
| **Denial of Service** | `P-384` change breaks legacy client | Test upgrades in staging first |
| **Elevation of Privilege** | Broad `ClusterIssuer` RBAC scope | Prefer namespace-scoped `Issuer` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Legacy client rejects `P-384` cert | TLS handshake outage | High | Staging probe | Override curve or test client matrix |
| `DNS-01` API key leaks in repo | Domain cert hijacking | Critical | Secret scan | Use scoped runtime secrets / `openbao` |
| Alpha `ML-DSA` used prematurely | Interop failure | Medium | Config lint | Restrict `ML-DSA` to test issuers |
| Decoded `tls.key` shown in diff | Private-key exposure | Critical | Output redactor | Mask Kubernetes `Secret` payloads |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, security architects, and enterprises automating internal mTLS and public X.509 certificates. |
| **Positioning & Messaging** | Markets automated Kubernetes/OpenShift certificate management (`cert-manager.io`, `v1.22.0`) with `P-384` defaults and post-quantum readiness. |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/cert-manager` (`14,222` stars), Helm charts, static manifests, `cmctl`, and Red Hat/cloud marketplaces. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CNCF project (`$0`); commercial support offerings (CyberArk/Venafi ecosystem) have `Undisclosed` revenue and ARR. |
| **Sales Motion & Adoption Loop** | Universal Kubernetes add-on pull: nearly every production cluster installs `cert-manager` right after Ingress/Gateway API. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated stewardship, `Let's Encrypt`/`ACME`/`Vault`/`OpenBao` issuer breadth, and early `ML-DSA` post-quantum leadership. |
| **Retention, Expansion & Risks** | Very high cluster-layer stickiness; hyperscaler managed certs compete mainly for simple public Ingress cases. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `cert-manager` as optional `Apache-2.0` `Interop` for CRD validation without pulling Go Kubernetes controllers into Sharbh core.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's own transport TLS on pure-Rust `rustls` while validating `Certificate` and `Issuer` manifests offline in `srx-sandbox`.
* **Boundary messaging:** Flag `v1.22.0` `P-384` compatibility checks, mask decoded `tls.key` Secrets, and scope `DNS-01` tokens tightly (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes cert-manager Effective Today

* Sets the CNCF Kubernetes certificate benchmark (`14,222` stars, `Apache-2.0`, `v1.22.0`) with `P-384` defaults, alpha `ML-DSA` post-quantum keys, `ARI`, and strict validation.

### How Sharbh Outperforms or Uses It

* **Memory-safe native TLS:** Terminates Sharbh daemon connections (`srxd`) with pure-Rust `rustls` rather than cluster controllers.
* **Offline CRD verification:** Validates `Certificate` and `Issuer` manifests inside `srx-sandbox` with stripped `KUBECONFIG`.
* **Private-key redaction:** Masks `tls.key` fields in diffs and logs automatically so key material never leaks into agent context.

### Structural Weaknesses Sharbh Refuses to Inherit

* Displaying raw Kubernetes `tls.key` Secrets inside developer logs or agent transcripts.
* Granting broad cloud DNS admin credentials for routine `DNS-01` challenges.
* Bundling Go Kubernetes controller frameworks inside Sharbh's pure-Rust workspace.

---

## Primary Sources

* [cert-manager/cert-manager Repository (Apache-2.0)](https://github.com/cert-manager/cert-manager)
* [cert-manager Official Website](https://cert-manager.io)
* [cert-manager `v1.22.0` Release Notes](https://github.com/cert-manager/cert-manager/releases/tag/v1.22.0)

---

## Cross-References

* [OpenBao Dossier](../openbao/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Traefik Dossier](../traefik/README.md)
* [Envoy Dossier](../envoy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
