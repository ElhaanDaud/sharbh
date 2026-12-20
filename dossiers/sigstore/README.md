# Sigstore (`sigstore/sigstore`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [sigstore/sigstore](https://github.com/sigstore/sigstore) | [sigstore.dev](https://www.sigstore.dev)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF)
* **Language / Stack:** **Go** (`cosign`, `Fulcio` CA, `Rekor v2` / `Trillian-Tessera` tile log) + **Protobuf** Sigstore Bundles + **TUF** `SigningConfig` + pure-Rust `sigstore-rs`
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/sigstore` | SPDX `Apache-2.0` | release `v1.11.4` | stars `540` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cosign` signs/verifies artifacts, blobs, and in-toto attestations (`--new-bundle-format`, `--use-signing-config`). |
| **TUI** | None | Supply-chain signing/verification standard and CLI tooling. |
| **Desktop GUI** | None | Headless verification library/CLI integrated into CI and ADE admission gates. |
| **IDE** | Indirect | Verifies downloaded extensions, MCP binaries, and releases inside ADE installers. |
| **Web** | Service | Public-good `Fulcio` CA, `Rekor` transparency log, and TUF root mirrors (`sigstore.dev`). |
| **Mobile** | None | Server/CI/desktop artifact verification. |
| **Tablet** | None | Same. |
| **TV** | None | Same. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified Sigstore Bundle:** Single portable Protobuf/JSON bundle combining signature, Fulcio short-lived cert, timestamp, and Rekor inclusion proof.
* **TUF `SigningConfig`:** Dynamically distributes active/historical transparency log public keys and endpoints via `cosign initialize`, avoiding hardcoded URLs across shard rotations.
* **Strict identity flags:** Replaced deprecated `--certificate-email` with strict `--certificate-identity` + `--certificate-oidc-issuer` (SPIFFE, GitHub Actions, custom OIDC) plus mandatory SCT checks.
* **Multi-language SDKs:** Go (`sigstore-go`), Python, Java, and Rust (`sigstore-rs`).

---

## Core Concepts and Technical Mechanisms

* **Keyless OIDC signing (`Fulcio`):** Binds ephemeral in-memory keypairs to short-lived X.509 certificates (~10 min) minted from verified OIDC identities (GitHub Actions, Google, SPIFFE) — removing long-lived private signing keys vulnerable to theft.
* **Tile-backed `Rekor v2` (`Trillian-Tessera`):** Replaced legacy Trillian DB backends with static object-storage **tile-backed logs** (`majorApiVersion: 2`), cutting operational cost and simplifying proof serving while public-good instances shard smoothly alongside Rekor v1.
* **Signed Certificate Timestamps (`SCT`):** Requires verifiable inclusion proofs in Certificate Transparency logs alongside Rekor inclusion proofs to detect rogue CA issuance.
* **TUF root rotation:** Protects verifiers against key compromise and endpoint hijack using threshold-signed TUF metadata distributing `SigningConfig`.
* **In-toto / SLSA attestations:** Wraps build provenance, SBOMs, and verification receipts inside DSSE envelopes verified identically offline via bundled proofs.

```mermaid
flowchart LR
    Ci["CI / Developer (OIDC Token)"] --> Fulcio["Fulcio CA (Short-Lived Cert + SCT)"]
    Ci --> Sign["Ephemeral Key Sign (in-toto / DSSE)"]
    Sign --> Rekor["Rekor v2 (Trillian-Tessera Tile Log)"]
    Tuf["TUF Root + SigningConfig"] --> Ver["Verifier (Offline Sigstore Bundle)"]
    Rekor --> Ver
```

---

## Empirical Metrics and Benchmarks

* **Adoption:** Core OpenSSF signing standard securing PyPI, npm, Homebrew, Kubernetes, GitHub Actions, and container registries worldwide.
* **Core repo stars:** `540` (`sigstore/sigstore`, `v1.11.4`, pushed `2026-12-18`; companion `cosign`, `rekor`, `fulcio` hold larger star counts).
* **Cost drop (`Rekor v2`):** Tile-backed `Trillian-Tessera` lowers operational database cost significantly vs. Trillian MySQL/Spanner; exact Sharbh bundle-verify latency remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure cryptographic signing/verification layer. *Critical privacy nuance:* Submitting internal/private artifact metadata to the **public** Rekor log publishes hashes, OIDC identities, and workflow paths permanently — use private Rekor v2 or SSHSIG for air-gapped/private repos.
* **CVEs and advisories:** No critical signature-forgery CVEs dominating core `sigstore/sigstore` as of `2026-12-20`; historical advisories centered on unpinned identity regexes or missing SCT/Rekor checks in older client defaults.
* **Public-log metadata leak (pain point):** Enterprises avoid public-good `sigstore.dev` for private code because OIDC issuer/repo claims become public record.
* **v1 -> v2 migration friction (pain point):** Coordinating legacy Rekor v1 entries alongside Rekor v2 tile logs requires TUF `SigningConfig` updates across all verifiers.

---

## Architectural Trade-offs and Limitations

* **Online signing step:** Keyless OIDC signing requires network access to `Fulcio` + `Rekor` (unlike local SSH `SSHSIG` signing); offline *verification* works cleanly once bundles exist.
* **Public transparency metadata exposure:** Unsuitable for secret internal repo names without self-hosted private instances.
* **Heavy `cosign` Go footprint:** Use native Rust verification (`sigstore-rs` or pinned `SSHSIG`) inside Sharbh rather than bundling the full `cosign` Go binary.

---

## How Sharbh Surpasses or Uses This

### What Makes Sigstore Effective Today

* Eliminates long-lived CI private keys via ephemeral OIDC + `Fulcio` + `Rekor v2` (`Trillian-Tessera`) + TUF `SigningConfig`.
* Bundles verifiable offline proofs (`in-toto` / `DSSE`) compatible with SLSA provenance checks.

### How Sharbh Outperforms or Uses It

* **`Foundation` verification root (`srx-verify` + packaging):** Fixes RSCode's unpinned-TLS Ed25519 gap by pinning **Sigstore/OIDC roots** (and optional local `SSHSIG` for `AirgapLocal` releases inside `scripts/package.sh`) to verify plugin, MCP binary, and release artifacts (`ADR-0006`).
* **Zero forced public-log uploads:** Uses local `SSHSIG` / `Ed25519` receipts inside `srx-audit.db` by default so private repo metadata never leaves the machine. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Trusting unpinned TLS key URLs returned by third-party extension stores (RSCode gap).
* Publishing private enterprise repo claims to public transparency logs by default.
* Bundling heavy Go `cosign` binaries into the minimal `srxd` runtime.

---

## Primary Sources

* [Sigstore GitHub Repository](https://github.com/sigstore/sigstore)
* [Sigstore Official Site & Rekor v2 GA](https://www.sigstore.dev)
* [Sigstore Releases (`v1.11.4`)](https://github.com/sigstore/sigstore/releases)
* [Cosign Documentation](https://docs.sigstore.dev)

---

## Cross-References

* [Cosign Dossier](../cosign/README.md)
* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [RustSec / cargo-audit Dossier](../rustsec-cargo-audit/README.md)
* [RSCode Dossier](../rscode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
