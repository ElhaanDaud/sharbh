# cosign

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/cosign](https://github.com/sigstore/cosign)
* **Access & License:** **OpenSSF** (Linux Foundation), **Apache-2.0**
* **Language / Stack:** Go CLI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cosign`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/cosign` | SPDX `Apache-2.0` | release `v3.1.7` | stars `6,548` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`cosign` is the **OpenSSF** (Linux Foundation, `Apache-2.0`) Go CLI tool for signing, verifying, and attaching SLSA/in-toto/SBOM attestations to OCI container images and generic release blobs using either static keys or keyless Fulcio/Rekor workflows.

* **CI/CD ecosystem standard:** Widely pre-installed in enterprise build pipelines, GitHub Actions, Tekton Chains, and Kubernetes admission controllers for OCI image attestation.
* **Complementary to `sigstore-rs`:** Where `sigstore-rs` handles fast in-process offline bundle verification inside Rust workers, `cosign` covers full OCI registry signing and external CI pipeline interoperability.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External **Go CLI** binary; excluded from Sharbh `MIT` desktop release archives under Section 17.2 external binary policy.
* **Licensing & supply-chain posture:** **Apache-2.0** (OpenSSF / Linux Foundation).
* **Subprocess & network profile:** Shelling out to `cosign` for local plugin verification adds process spawn overhead and may attempt online Fulcio/Rekor/TUF calls unless configured offline.
* **Verdict rationale:** Optional out-of-process signing/verification CLI for cluster CI pipelines.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broadest OCI registry signing, transparency-log, and SBOM/in-toto attestation compatibility across existing enterprise CI/CD and Kubernetes admission systems.
* Maintained directly under OpenSSF governance.

### How Sharbh Outperforms or Uses It
* **Pure-Rust offline default (`sigstore-rs`), optional `cosign` `Interop`:** Uses in-process `sigstore-rs` behind `ArtifactSigner` for local offline bundle checks on `SKILL.md`, WASI plugins, and Factory artifacts. Shells out to user-installed `cosign` (discovered via `srx doctor`) strictly for optional cluster CI OCI-image signing workflows.
* **Airgap guard:** Passes offline/bundle flags explicitly and blocks unexpected Fulcio/Rekor egress when `Airgap-Local` is active.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No bundled Go CLI in desktop archives:** Discovers host-installed `cosign` only when OCI signing pipelines request it.
* **No subprocess overhead on every plugin load:** Routine local verification stays in-process via `sigstore-rs`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
