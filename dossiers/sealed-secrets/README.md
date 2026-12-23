# Sealed Secrets

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [bitnami/sealed-secrets](https://github.com/bitnami/sealed-secrets)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) asymmetric Kubernetes secret controller and `kubeseal` CLI (`carvel/`, `cmd/`, `contrib/`, `docker/`, `helm/`, `integration/`, `pkg/`, `scripts/`, `vendor_jsonnet/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sealed Secrets** (`bitnami/sealed-secrets`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bitnami/sealed-secrets` | SPDX `Apache-2.0` | release `v0.41.2` | stars `9,391` | pushed `2026-12-18` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubeseal` Go CLI (`cmd/`) encrypting Kubernetes `Secret` manifests against a cluster public certificate. |
| **TUI** | None | CLI output only. |
| **Desktop GUI** | None | Headless `kube-system` controller + CLI. |
| **IDE** | None | No bundled IDE client. |
| **Web** | None | No built-in web UI (`site/` holds documentation). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `bitnami-labs/sealed-secrets` redirects to `bitnami/sealed-secrets` on GitHub.
* **Offline sealing mode:** `kubeseal --cert <pub.pem>` seals secrets offline without needing live cluster access or admin kubeconfig.
* **Helm chart release train:** Publishes chart tags separately alongside binary releases (`helm-v2.22.0` alongside `v0.41.2`).
* **Controller scope hazard:** Avoid `cluster-wide` sealing scope whenever `strict` (namespace + name bound) scope works (`CVE-2026-22728`).

---

## Core Concepts and Technical Mechanisms

* **One-way asymmetric `SealedSecret` CRD (`pkg/`):** Encrypts Kubernetes `Secret` values client-side using the controller's public key so ciphertext can be committed safely to Git.
* **In-cluster decryption controller (`kube-system`):** Holds the private sealing key inside the cluster and reconciles `SealedSecret` objects into standard Kubernetes `Secret` objects.
* **Strict, namespace-wide, and cluster-wide scopes:** Default `strict` scope binds ciphertext cryptographically to a specific secret name and namespace to prevent cross-namespace replay.
* **Client-side `kubeseal` CLI (`cmd/`):** Supports offline certificate pinning (`--cert`) for air-gapped CI and developer workstations.
* **Template rendering (`go.mod`):** Pulls `github.com/Masterminds/sprig/v3` (`v3.3.0`) to construct target `Secret` metadata and template fields.
* **Key rotation and `/v1/rotate`:** Periodically re-encrypts secrets under newer sealing keys so compromised historical keys lose utility.
* **Template-injection plaintext leak (`CVE-2026-59341`):** Medium-severity `GHSA-qj4p-m373-p2wg` (`2026-09-11`) reports internal POST endpoints leaking sealed-secret plaintext through a template-injection oracle.
* **`/v1/rotate` scope widening (`CVE-2026-22728`):** Medium-severity `GHSA-465p-v42x-3fmj` (`2026-02-25`) documents `/v1/rotate` widening sealing scope to `cluster-wide` via attacker-controlled template annotations.
* **Packaging breadth (`helm/`, `carvel/`):** Distributes raw `controller.yaml`, Helm charts (`helm-v2.22.0`), Carvel packages, Homebrew, MacPorts, and Nixpkgs (unofficial).
* **Why Sharbh uses it as Interop:** Sharbh runs offline `kubeseal` with pinned public certs inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), enforcing `strict` scope, requiring `v0.41.2+`, and never exposing raw plaintext secrets to agent prompts.

```mermaid
flowchart LR
    Plain["Input Secret (Outside Agent Prompt)"] --> KS["kubeseal v0.41.2 Offline (Pinned pub.pem)"]
    KS --> Git["GitOps Repo (SealedSecret CRD, strict Scope)"]
    Git --> Ctrl["In-Cluster Controller (kube-system, Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v0.41.2` (`2026-10-26`, pushed `2026-12-18`, `9,391` stars, `791` forks, `Apache-2.0`):** Latest controller and `kubeseal` binary release paired with `helm-v2.22.0` (`helm-v2.21.0` published same day).
* **Key `2026` security milestones:** Advisories `CVE-2026-22728` (`2026-02-25`) and `CVE-2026-59341` (`2026-09-11`) drive upgrading to `v0.41.2+`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/bitnami/sealed-secrets`, `go 1.27.3`, `sprig/v3 v3.3.0`, `go-cmp v0.7.0`, `renameio v0.1.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.vib/`, `carvel/`, `cmd/`, `contrib/`, `docker/`, `docs/`, `githooks/`, `hack/`, `helm/`, `integration/`, `pkg/`, `scripts/`, `site/`, `vendor_jsonnet/`.
* **Configuration surface:** Controller flags (key renewal period, metrics, HTTP endpoints), `SealedSecret` `spec.template`, and scope annotations (`sealedsecrets.bitnami.com/cluster-wide`, `namespace-wide`).
* **Keybindings:** None (CLI + CRD workflow).

---

## Developer Workflow Analysis

1. **Seal offline with pinned certs:** Run `kubeseal --cert <pub.pem>` inside `srx-sandbox` without granting live cluster API credentials.
2. **Enforce `strict` scope only:** Audit `SealedSecret` YAML with `srx-verify` and block `cluster-wide` annotations (`CVE-2026-22728`).
3. **Require `v0.41.2+`:** Reject older controllers vulnerable to the `/v1/rotate` widening flaw or internal POST template-injection plaintext oracle (`CVE-2026-59341`).
4. **Never paste raw Secret YAML into prompts:** Feed plaintext from local secret stdin/files outside LLM context.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,391` stars and `791` forks on `bitnami/sealed-secrets` (`Apache-2.0`), release `v0.41.2`.
* **Seal/unseal latency and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-qj4p-m373-p2wg` / `CVE-2026-59341` (Medium, `2026-09-11`):** Internal POST endpoints leak sealed-secret plaintext through a template-injection oracle.
* **`GHSA-465p-v42x-3fmj` / `CVE-2026-22728` (Medium, `2026-02-25`):** `/v1/rotate` can widen sealing scope to `cluster-wide` via attacker-controlled template annotations.
* **Static etcd secret persistence:** Unsealed targets live as standard Kubernetes `Secret` objects inside etcd (requiring etcd encryption-at-rest).
* **User pain points:** Rotating cluster keys across hundreds of Git repos; losing controller private key breaks decryption recovery; template-annotation pitfalls.

---

## Architectural Trade-offs and Limitations

* **Simple GitOps encryption vs. external vault lifecycle:** Sealed Secrets needs zero external cloud KMS or Vault cluster, yet lacks dynamic short-lived leases, automatic secret rotation from upstream providers, and audit trails per read (unlike [OpenBao](../openbao/README.md) or [External Secrets Operator](../external-secrets/README.md)).
* **Single cluster private key risk:** Compromising the `kube-system` sealing key decrypts the entire Git history of `SealedSecret` manifests.
* **External scope:** Sharbh treats `kubeseal` strictly as optional external `Apache-2.0` `Interop` and embeds zero controller code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Lightweight GitOps-native `Apache-2.0` tool (`9,391` stars, `791` forks) needing zero external KMS/vault server. | Two `2026` advisories (`CVE-2026-59341` plaintext oracle, `CVE-2026-22728` scope widening). |
| Clean offline `kubeseal --cert` sealing and broad packaging (`Helm`, `Carvel`, Homebrew). | Static secrets with manual rotation and single high-value cluster private key in `kube-system`. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `srx-verify` offline annotation checks (`strict` scope, blocked `cluster-wide`). | [SOPS](../sops/README.md) (`MPL-2.0`) and [External Secrets Operator](../external-secrets/README.md) (`Apache-2.0`) dominate multi-cluster and dynamic vault setups. |
| Offline certificate pinning keeps developer laptops isolated from live clusters. | Cloud KMS / workload identity eliminates long-lived encrypted YAML files in Git. |

* **Strategic takeaway:** Keep Sealed Secrets strictly external `Apache-2.0` `Interop`, require `v0.41.2+`, enforce `strict` scope, and block unsealed secret text from agent prompts.

---

## Competitive Positioning and TCO

| Dimension | Sealed Secrets (`v0.41.2`) | External Secrets Operator (`Apache-2.0`) | Sharbh Secret Gate (`srx-policy`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| External vault required | No (in-cluster RSA key) | Yes (AWS/GCP/OpenBao) | N/A (local policy gate) |
| Pricing / cost | `$0` OSS | `$0` OSS (+ vault cost) | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pod) | `Unmeasured` (cluster pods) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Full (`kubeseal --cert`) | Depends on vault network | Fail-closed local-first default |
| Dynamic rotation | Manual re-seal / `/v1/rotate` | Automated + generators | Redaction & prompt blocking |

* **Operational TCO:** Very low infrastructure cost for single-cluster GitOps teams; higher rotation labor at large multi-cluster scale.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **GitOps / platform engineer:** Wants to commit encrypted Kubernetes secrets safely in Git without standing up Vault/OpenBao or cloud KMS.
* **Security engineer:** Wants `v0.41.2+` controllers, `strict` scope enforcement (no `cluster-wide` annotations), and backed-up key rotation policies.
* **Developer:** Wants offline `kubeseal --cert` sealing without exposing plaintext secrets inside coding agent chats.
* **Switching costs:** Moderate for repos holding hundreds of encrypted `SealedSecret` manifests; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Sealed Secrets (`v0.41.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged sealing public cert substituted locally | Pin trusted `--cert` digest in `srx-verify` |
| **Tampering** | `/v1/rotate` widens scope to `cluster-wide` (`CVE-2026-22728`) | Block `cluster-wide` annotations via `srx-policy` |
| **Repudiation** | Ad-hoc secret seals bypass Git review | Require Git PR review + receipts in `srxd` |
| **Information Disclosure** | Internal POST template oracle (`CVE-2026-59341`) | Require `v0.41.2+`; restrict internal endpoints |
| **Denial of Service** | Lost private key halts cluster secret recovery | Maintain offline encrypted key backup externally |
| **Elevation of Privilege** | Broad `cluster-wide` secret copied into dev NS | Enforce `strict` scope only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Template-injection plaintext leak (`CVE-2026-59341`) | High | Low | Decrypted secret disclosure | Version check (`v0.41.2+`) | Patch controller; rotate affected secrets |
| `/v1/rotate` widens to `cluster-wide` (`CVE-2026-22728`) | High | Low | Cross-namespace secret replay | CRD annotation lint | Patch + enforce `strict` scope |
| Raw Secret passed into LLM prompt | Critical | Medium | External secret leakage | Redactor in `srx-sandbox` | Block file; rotate secret |
| Controller private key lost | Critical | Low | Cannot decrypt Git history | Backup verification drill | Restore key backup or re-seal all |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Small-to-mid-size Kubernetes GitOps teams wanting simple encrypted Secrets in Git without operating external secret vaults. |
| **Positioning & Messaging** | Markets one-way encrypted Kubernetes Secrets (`bitnami/sealed-secrets`, `v0.41.2`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `bitnami/sealed-secrets` (`9,391` stars), `controller.yaml`, Helm (`helm-v2.22.0`), Homebrew, and Carvel. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Bitnami/Broadcom stewardship reports `Undisclosed` standalone revenue. |
| **Sales Motion & Adoption Loop** | Zero-infra GitOps pull: teams install Sealed Secrets in minutes when setting up `Argo CD` or `Flux`. |
| **Ecosystem, Partnerships & Moats** | Category pioneer (`9,391` stars), dead-simple `kubeseal` UX, and broad package availability. |
| **Retention, Expansion & Risks** | Sticky Git history; multi-cluster enterprises often migrate toward `SOPS` or `External Secrets Operator`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `kubeseal` strictly as optional offline `Apache-2.0` `Interop` inside `srx-sandbox` — zero controller code in Sharbh.
* **Zero-lock-in land-and-expand path:** Pin public sealing certs locally and audit `SealedSecret` annotations via `srx-verify` before commit.
* **Boundary messaging:** Require `v0.41.2+` (mitigating `CVE-2026-59341` and `CVE-2026-22728`), forbid `cluster-wide` scope, and block unsealed secret text from agent prompts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sealed Secrets Effective Today

* Offers the simplest GitOps-native one-way Kubernetes Secret encryption (`9,391` stars, `Apache-2.0`, `v0.41.2`) with zero external vault dependency.

### 2. How Sharbh Outperforms or Uses It

* **Offline cert-pinned sealing:** Runs `kubeseal --cert` inside `srx-sandbox` with zero live cluster credentials required.
* **Scope and advisory gate:** Uses `srx-verify` and `srx-policy` (`Cedar`) to enforce `strict` scope, flag `cluster-wide` annotations, and check `v0.41.2+` (`ADR-0008`).
* **Prompt-leak protection:** Keeps unsealed plaintext secrets out of agent context and `srxd` logs.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Widening cryptographic sealing scope via untrusted template annotations (`CVE-2026-22728`).
* Exposing internal controller POST template oracles (`CVE-2026-59341`).
* Relying on a single static cluster key for multi-team dynamic secret rotation.

---

## Primary Sources

* [bitnami/sealed-secrets Repository (Apache-2.0)](https://github.com/bitnami/sealed-secrets)
* [Sealed Secrets `v0.41.2` Release Notes](https://github.com/bitnami/sealed-secrets/releases/tag/v0.41.2)
* [GHSA-qj4p-m373-p2wg / CVE-2026-59341 (Template-Injection Oracle)](https://github.com/bitnami/sealed-secrets/security/advisories/GHSA-qj4p-m373-p2wg)
* [GHSA-465p-v42x-3fmj / CVE-2026-22728 (`/v1/rotate` Scope Widening)](https://github.com/bitnami/sealed-secrets/security/advisories/GHSA-465p-v42x-3fmj)

---

## Cross-References

* [External Secrets Operator Dossier](../external-secrets/README.md)
* [SOPS Dossier](../sops/README.md)
* [OpenBao Dossier](../openbao/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
