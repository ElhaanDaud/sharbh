# cosign

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/cosign](https://github.com/sigstore/cosign)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF / Linux Foundation project)
* **Language / Stack:** Go CLI built on `sigstore-go`, OCI registry client libraries, protobuf bundles, and Fulcio/Rekor/TUF integrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cosign`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/cosign` | SPDX `Apache-2.0` | release `v3.1.7` | stars `6,554` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`cosign` is the OpenSSF Go CLI for signing, verifying, and attaching provenance or SBOM attestations to OCI images and release artifacts. Version `v3.1.7` aligns CLI defaults with the `sigstore-go` specification and protobuf bundle format.

* **Protobuf bundle default (`--new-bundle-format`):** Cosign v3 writes signatures, certificates, and transparency-log inclusion proofs into one unified `.sigstore.json` bundle file (v0.3 protobuf specification) instead of separate `.sig`, `.cert`, and OCI layer files.
* **Keyless OIDC signing:** Binds short-lived Fulcio X.509 certificates to OpenID Connect identity tokens from GitHub Actions, Google, or Microsoft. Verifiers check `--certificate-identity` and `--certificate-oidc-issuer` rather than static long-lived private keys.
* **Trusted root via TUF (`--trusted-root`):** Enables dynamic client-side discovery and verification through The Update Framework and local `trusted_root.json` files. Clients track root and intermediate key rotations without hardcoded binary updates.
* **Signing config discovery (`--use-signing-config`):** Discovers Fulcio, Rekor, and Timestamp Authority URLs from `signing_config.json` instead of legacy per-service flags such as `--rekor-url`.
* **`sigstore-go` refactor:** Routes core signing and verification paths through `sigstore-go` for specification parity across Go, Rust, and Python Sigstore clients.
* **OCI 1.1 referrers and attach:** Stores signatures, SBOMs (`SPDX`, `CycloneDX`), and `in-toto` / `SLSA` attestations using OCI 1.1 referrer descriptors inside standard container registries.
* **Rekor transparency log:** Records cryptographic hashes and certificate metadata in an append-only Merkle log so auditors detect unauthorized signing events.
* **Blob signing (`sign-blob` / `verify-blob`):** Signs arbitrary binaries, tarballs, and manifests outside OCI registries using the same `--bundle` contract.
* **Static key and KMS backends:** Supports local encrypted keys, HashiCorp Vault, AWS KMS, GCP KMS, and Azure Key Vault for air-gapped or hardware-backed workflows.
* **Offline verification mode:** Accepts `--offline` together with pre-fetched `--trusted-root` and `--bundle` payloads to verify signatures without live Fulcio or Rekor network egress.
* **Policy attestation checks:** Evaluates `in-toto` predicate statements with CUE or Rego policies via `verify-attestation`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `cosign` binary (`sign`, `verify`, `sign-blob`, `verify-blob`, `attest`, `verify-attestation`, `triangulate`, `tree`). |
| TUI | None | Command-line output and interactive prompts only; no terminal UI dashboard. |
| Desktop GUI | None | No first-party desktop application. |
| IDE | None | Invoked from CI scripts or terminal panes; no bundled IDE extension. |
| Web | None | No first-party web dashboard; relies on external Rekor search UIs and registry portals. |
| Mobile | None | No iOS or Android client. |
| Tablet | None | No tablet surface. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Legacy fallback flags:** Early v3 releases retain `--new-bundle-format=false` for pipelines tied to legacy detached `.sig` and `.cert` OCI tags.
* **Key and identity env vars:** `COSIGN_PASSWORD`, `COSIGN_PRIVATE_KEY`, `COSIGN_YES`, `COSIGN_EXPERIMENTAL`, and `COSIGN_REPOSITORY` control non-interactive CI runs and alternate signature repositories.
* **Network and TUF controls:** `SIGSTORE_ROOT_FILE`, `TUF_ROOT`, and `--insecure-ignore-tct` / `--insecure-ignore-sct` adjust trust roots or skip transparency checks (unsafe outside isolated testing).
* **Community and CI wrappers:** GitHub Actions (`sigstore/cosign-installer`), Tekton Chains, Kyverno, OPA Gatekeeper, and GoReleaser wrap `cosign` for build signing and Kubernetes admission enforcement.

---

## Architecture

```mermaid
flowchart LR
  CI["CI Job or Developer"] --> CLI["cosign CLI (Go / sigstore-go)"]
  CLI --> OIDC["OIDC Issuer Token"]
  CLI --> Fulcio["Fulcio CA (Ephemeral Cert)"]
  CLI --> Rekor["Rekor Transparency Log"]
  CLI --> TUF["TUF / trusted_root.json"]
  CLI --> Bundle["Sigstore Bundle (.sigstore.json)"]
  Bundle --> OCI["OCI 1.1 Registry Referrers"]
  OCI --> Verify["Verifier / Admission Controller"]
  TUF --> Verify
```

* `cosign` separates identity issuance (Fulcio + OIDC), auditability (Rekor), and root rotation (TUF) into discrete trust services encapsulated inside one protobuf bundle.

---

## Release Notes and Feature Evolution

* **v3.1.7 (`2026-12-18` snapshot):** Aligns the OpenSSF Go CLI with `sigstore-go` and defaults to v0.3 `.sigstore.json` protobuf bundles (`6,548` stars, `Apache-2.0`).
* **Default `--new-bundle-format` shift:** Replaces legacy detached `.sig` and `.cert` OCI tags with unified bundles holding signature, certificate, and Rekor proofs.
* **Dynamic TUF root discovery:** Adds `--trusted-root` and `--use-signing-config` to track Fulcio, Rekor, and TSA rotations without binary upgrades.
* **OCI 1.1 referrers and attestations:** Stores `SPDX`, `CycloneDX`, `in-toto`, and `SLSA` predicates natively alongside container image digests.
* **Offline air-gapped verification:** Pairs `--offline` with pre-fetched `trusted_root.json` and bundle files to verify artifacts without network egress.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `--new-bundle-format` | CLI flag | Enables v0.3 `.sigstore.json` protobuf bundles (set `false` for legacy v2 tags). | Preferred format for `ArtifactSigner` and `sigstore-rs` parity. |
| `--trusted-root` / `SIGSTORE_ROOT_FILE` | Trust config | Pins local `trusted_root.json` for offline or custom TUF root verification. | Required in `Airgap-Local` mode to prevent live TUF fetches. |
| `--use-signing-config` | Service discovery | Reads Fulcio, Rekor, and TSA URLs from `signing_config.json`. | Allowed only through Sharbh's host egress proxy rules. |
| `--offline` | Network flag | Disables live Fulcio, Rekor, and TUF calls during verification. | Injected automatically whenever `Airgap-Local` policy is active. |
| `--certificate-identity` / `--certificate-oidc-issuer` | Identity policy | Binds keyless verification to exact OIDC subject and issuer values. | Mandatory for release verification; never accept wildcards silently. |
| `COSIGN_PASSWORD` / `COSIGN_PRIVATE_KEY` | Key env vars | Supplies encrypted private key credentials in non-interactive CI runs. | Kept outside agent worker shells; brokered in CI signing lanes only. |
| `--insecure-ignore-tct` / `--insecure-ignore-sct` | Unsafe override | Skips Rekor or Fulcio transparency inclusion checks. | Denied unconditionally by `Cedar` outside isolated test fixtures. |

## Developer Workflow Analysis

1. **Prefer in-process Rust checks:** Sharbh verifies local `SKILL.md` and WASI plugin bundles using `sigstore-rs` behind `ArtifactSigner` with zero subprocess spawns.
2. **Discover host `cosign` for OCI:** When a pipeline signs container images, `srx doctor` locates external `cosign` outside Sharbh's `MIT` desktop archive.
3. **Enforce offline or proxied policy:** Sharbh injects `--offline` plus `--trusted-root` in `Airgap-Local` mode, or routes signing traffic through the egress proxy.
4. **Record attestation verdict:** Sharbh captures `verify-attestation` policy results and image digests inside `VerificationEnvelope` before promoting releases.

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `6,548` GitHub stars, release `v3.1.7`, pushed `2026-12-18`, license `Apache-2.0`.
* **Runtime footprint:** External Go binary rather than an in-process Rust library; Sharbh avoids spawning a subprocess on routine local plugin loads.
* **Verification latency:** Not benchmarked against `sigstore-rs` inside this repository; online keyless verification depends on Fulcio, Rekor, and TUF HTTP round trips when offline bundles are absent.
* **Migration breaking change:** Pipelines moving from v2.4/v2.5 face format changes because v3 switches protobuf bundles, trusted-root verification, and signing-config discovery on by default.

---

## Architectural Trade-offs, Security & User Pain Points

* **External Go binary policy:** Bundling a Go CLI conflicts with Sharbh's `MIT` pure-Rust desktop archive policy (Section 17.2).
* **Network egress defaults:** Without explicit `--offline` and `--trusted-root` flags, `cosign` attempts online TUF, Fulcio, or Rekor requests that break `Airgap-Local` sessions.
* **v2-to-v3 transition friction:** Admission controllers and custom registry scrapers built for legacy detached OCI layers must migrate to OCI 1.1 referrers and protobuf bundles.
* **Subprocess overhead:** Forking `cosign` per `SKILL.md` or WASI plugin check adds process spawn latency compared to in-process Rust cryptographic verification.
* **Keyless threat model:** Keyless signing shifts trust from local private keys to OIDC issuer integrity, Fulcio CA availability, and Rekor log consistency.

---

## SWOT Analysis

* **Strengths:** OpenSSF-governed `Apache-2.0` standard (`6,548` stars) with keyless OIDC signing, Rekor audit logs, OCI 1.1 referrers, and v0.3 protobuf bundles.
* **Weaknesses:** External Go binary conflicts with pure-Rust desktop archives, adds subprocess overhead, and attempts network fetches without `--offline`.
* **Opportunities:** v0.3 protobuf bundle parity lets Sharbh share offline verification fixtures cleanly between `sigstore-rs` and CI `cosign` jobs.
* **Threats:** Keyless trust shifts risk onto OIDC issuers, Fulcio CA uptime, and Rekor consistency, while v2-to-v3 defaults break legacy registry scrapers.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Weak `--certificate-identity` regex or rogue OIDC issuer. | Forged image signature passes verification as trusted release. | Require exact identity and issuer values in `Cedar` policies. |
| Tampering | Downgrade to `--new-bundle-format=false` or unsigned OCI tag. | Drops Rekor proof checks and permits swapped container layers. | Reject insecure bypass flags and pin OCI digests by hash. |
| Repudiation | Skipping Rekor via `--insecure-ignore-tct` or local key misuse. | Unauthorized artifact signing leaves no public audit trail. | Block `--insecure-ignore-*` flags and log verification envelopes. |
| Information Disclosure | `COSIGN_PASSWORD` or `COSIGN_PRIVATE_KEY` leaked to agent shells. | Attacker signs malicious artifacts with project release keys. | Keep signing keys inside CI KMS or host proxy, never in workers. |
| Denial of Service | Fulcio, Rekor, or TUF outages stall online CI pipelines. | Releases and admission checks block during external downtime. | Support `--offline` bundle checks with pinned `trusted_root.json`. |
| Elevation of Privilege | Unverified plugin or container image admitted into production. | Executes arbitrary unsigned code inside runtime clusters. | Fail closed in `ArtifactSigner` and `verify-attestation` gates. |

## Competitive Positioning and TCO

| Tool | License | Runtime Stack | Trust Model | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **`cosign` (`v3.1.7`)** | `Apache-2.0` | Go CLI (`sigstore-go`) | Keyless OIDC + TUF/Rekor or KMS | Zero license cost; external Go binary; online round trips by default. |
| **`sigstore-rs`** | `Apache-2.0` | Pure-Rust library | Same v0.3 protobuf bundle spec | Zero subprocess overhead; low RAM footprint; ideal for offline checks. |
| **Notary / Notation** | `Apache-2.0` | Go CLI (CNCF) | X.509 PKI + OCI 1.1 signatures | Zero license cost; PKI certificate management increases ops cost. |
| **GPG detached sigs** | `GPL-3.0` | C CLI | Static Web-of-Trust keys | Copyleft license blocks linking; high key-rotation friction. |
| **Sharbh default + `Interop`** | `MIT` | `sigstore-rs` + optional `cosign` | Offline-first TUF + OCI CI bridge | Minimal local RSS footprint; air-gap safe with zero bundled Go binary. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Release engineer:** Signs OCI images and `SLSA` provenance in CI; switching from `cosign` v2 tags to v3 protobuf bundles creates scraper migration friction.
* **Platform operator:** Enforces Kubernetes admission checks with Kyverno or Gatekeeper; keyless OIDC eliminates static key-rotation churn.
* **Security team:** Demands offline air-gap verification without hidden egress; pairing `cosign --offline` with `sigstore-rs` lowers audit friction.
* **Sharbh plugin team:** Verifies local `SKILL.md` and WASI bundles without spawning Go subprocesses; `sigstore-rs` removes binary lock-in inside `srxd`.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Air-gap check hangs or fails | Missing `--offline` or `--trusted-root` triggers live TUF request. | Blocks local verification inside offline environments. | High | Force `--offline` and local root path in `Airgap-Local` mode. |
| Legacy v2 bundle mismatch | Registry holds detached `.sig`/`.cert` tags against v3 defaults. | Verification fails unexpectedly after upgrading to `v3.1.7`. | Medium | Document `--new-bundle-format=false` strictly for legacy migrations. |
| Bypassed transparency proof | Script passes `--insecure-ignore-tct` or `--insecure-ignore-sct`. | Silently accepts unlogged or tampered certificates. | Critical | Deny `--insecure-ignore-*` flags in `Cedar` policy rules. |
| Subprocess latency spike | Host spawns `cosign` for every plugin or skill load. | Degrades ADE startup time and idle resource budget. | Low | Route local checks to in-process `sigstore-rs` behind `ArtifactSigner`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Release engineers, platform operators, and AppSec teams sign OCI container images, `SLSA` provenance, and `SBOM` (`SPDX`, `CycloneDX`) attestations. Kubernetes platform teams enforce signed admissions through Kyverno or OPA Gatekeeper. |
| **Positioning & Messaging** | `cosign` positions itself as the OpenSSF keyless signature standard that binds Fulcio short-lived certificates to GitHub, Google, or Microsoft OIDC identities. Version `v3.1.7` highlights unified `.sigstore.json` protobuf bundles and TUF root agility. |
| **Distribution & Acquisition Channels** | Distribution runs through `sigstore/cosign` (`Apache-2.0`, `6,554` stars, `v3.1.7`), GitHub Actions (`sigstore/cosign-installer`), Tekton Chains, and GoReleaser integrations. Cloud-native CNCF/OpenSSF adoption drives standard CI inclusion. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` as an OpenSSF Go CLI binary backed by `sigstore-go` and public-good Fulcio/Rekor infrastructure. Enterprise private deployments and KMS hosting costs remain external (`Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | Release pipelines add keyless `cosign sign` and `attest` steps with CI OIDC tokens and zero static key rotation. Teams expand into `verify-attestation` CUE/Rego admission policies and OCI 1.1 referrers. |
| **Ecosystem, Partnerships & Moats** | OpenSSF governance, Kubernetes admission controller hooks, and shared v0.3 protobuf specs across `sigstore-go`, `sigstore-rs`, and Python clients form deep ecosystem lock-in. KMS plugins (Vault, AWS, GCP, Azure) cover enterprise hardware keys. |
| **Retention, Expansion & Risks** | Retention holds firm because OCI registries and cluster admission controllers standardize on Sigstore bundles. Risks include v2-to-v3 format breaks, unexpected Fulcio/Rekor network fetches without `--offline`, and Go subprocess overhead. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Discover user-installed `cosign` through `srx doctor` strictly as an optional `Interop` CLI for OCI container signature workflows and Kubernetes admission checks, with zero Go binaries inside Sharbh `MIT` archives.
* **Zero-lock-in land-and-expand path:** Verify `SKILL.md`, WASI plugins, and Factory bundles in-process with pure-Rust `sigstore-rs` behind `ArtifactSigner`, sharing identical v0.3 `.sigstore.json` bundle parity (`ADR-0007`, `ADR-0010`). Record verdicts in `VerificationEnvelope`.
* **Boundary messaging:** Keep `cosign` optional for external OCI pipelines while enforcing `--offline`, local `--trusted-root`, and `Cedar` denials on `--insecure-ignore-*` flags in `Airgap-Local` mode.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as the de facto standard for OCI container image signing, `in-toto` attestations, and `SLSA` provenance across enterprise CI/CD and Kubernetes admission controllers.
* Governed by OpenSSF under permissive `Apache-2.0` licensing with active `v3.1.7` maintenance.
* Unified v0.3 protobuf bundles simplify offline transport and cross-language verification parity.

### How Sharbh Outperforms or Uses It
* **Pure-Rust default (`sigstore-rs`), optional `cosign` `Interop`:** Uses in-process `sigstore-rs` behind Sharbh's `ArtifactSigner` trait for routine offline bundle verification of `SKILL.md`, WASI plugins, and Factory artifacts.
* **Host-discovered CI target:** Discovers user-installed `cosign` through `srx doctor` strictly for optional OCI registry signing workflows and cluster admission interop.
* **Fail-closed airgap guard:** Passes `--offline` and local `--trusted-root` explicitly and blocks unexpected Fulcio, Rekor, or TUF egress whenever `Airgap-Local` mode is active.

### Structural Weaknesses Sharbh Refuses to Inherit
* No bundled Go binary inside Sharbh `MIT` desktop release archives.
* No subprocess spawn overhead on local plugin or skill load paths.
* No implicit online trust-root fetches during offline verification.

---

## Primary Sources

* [sigstore/cosign GitHub repository](https://github.com/sigstore/cosign)
* [Sigstore documentation and Cosign v3 bundle specification](https://docs.sigstore.dev/)
* [Sigstore blog: Cosign v3 release overview](https://blog.sigstore.dev/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Post-Quantum Cryptography ADR](../../adr/0010-pqc.md)
* [Verification Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
