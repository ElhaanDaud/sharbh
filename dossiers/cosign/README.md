# cosign

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/cosign](https://github.com/sigstore/cosign)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF / Linux Foundation project)
* **Language / Stack:** Go CLI built on `sigstore-go`, OCI registry client libraries, protobuf bundles, and Fulcio/Rekor/TUF integrations
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cosign`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/cosign` | SPDX `Apache-2.0` | release `v3.1.7` | stars `6,548` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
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
* [Design Directory Index](../README.md)
