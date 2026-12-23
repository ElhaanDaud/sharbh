# Sigstore (`sigstore/sigstore`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [sigstore/sigstore](https://github.com/sigstore/sigstore) | [sigstore.dev](https://www.sigstore.dev)
* **Access & License:** Open-source, **Apache-2.0** (OpenSSF)
* **Language / Stack:** **Go** (`cosign`, `Fulcio` CA, `Rekor v2` / `Trillian-Tessera` tile log) + **Protobuf** Sigstore Bundles + **TUF** `SigningConfig` + pure-Rust `sigstore-rs`
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/sigstore` | SPDX `Apache-2.0` | release `v1.11.4` | stars `540` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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

* **Keyless OIDC Signing (`Fulcio`):** Binds ephemeral in-memory keypairs to short-lived `X.509` certificates minted by `Fulcio` from verified `OIDC` tokens (`SPIFFE`, GitHub Actions, Google).
* **Tile-Backed `Rekor v2` (`Trillian-Tessera`):** Replaces heavy `MySQL` and `Spanner` backends with static object-storage tile logs (`majorApiVersion: 2`) to lower database cost.
* **Unified Sigstore Bundle:** Packages the artifact signature, `Fulcio` certificate chain, `SCT`, timestamp, and `Rekor` inclusion proof into one portable `Protobuf` or `JSON` envelope.
* **Signed Certificate Timestamps (`SCT`):** Enforces `SCT` verification against Certificate Transparency logs alongside `Rekor` inclusion proofs to detect rogue `CA` issuance.
* **`TUF` `SigningConfig` Rotation:** Distributes active and historical transparency log keys and endpoints via `cosign initialize` threshold-signed `TUF` metadata across shard rotations.
* **Strict Identity Pinning:** Replaces deprecated `--certificate-email` checks with mandatory `--certificate-identity` and `--certificate-oidc-issuer` policy pins on `cosign` verification.
* **`in-toto` and `DSSE` Attestations:** Wraps `SLSA` build provenance, `SBOM` payloads, and verification receipts inside `DSSE` envelopes for offline verification.
* **Bundle Format Flags:** Activates the portable bundle pipeline and dynamic `TUF` shard lookup via `--new-bundle-format` and `--use-signing-config` in `cosign`.
* **Multi-Language SDK Ecosystem:** Provides native verification libraries across Go (`sigstore-go`), Rust (`sigstore-rs`), Python, and Java with zero shell-out dependencies.
* **Offline Verification Model:** Validates bundled signatures, `SCT` proofs, and `Rekor` Merkle inclusion proofs locally against cached `TUF` roots with zero network calls.
* **Private Repo and `SSHSIG` Boundary:** Separates public-good `sigstore.dev` uploads from private internal artifacts via local `SSHSIG` (`Ed25519`) receipts inside `srx-audit.db`.

```mermaid
flowchart LR
    Ci["CI / Developer (OIDC Token)"] --> Fulcio["Fulcio CA (Short-Lived Cert + SCT)"]
    Ci --> Sign["Ephemeral Key Sign (in-toto / DSSE)"]
    Sign --> Rekor["Rekor v2 (Trillian-Tessera Tile Log)"]
    Tuf["TUF Root + SigningConfig"] --> Ver["Verifier (Offline Sigstore Bundle)"]
    Rekor --> Ver
```

---

## Release Notes and Feature Evolution

* **`v1.11.4` (verified `2026-12-18`, `540` stars):** Sustains the OpenSSF `Apache-2.0` signing standard backing PyPI, npm, Homebrew, Kubernetes, and GitHub Actions.
* **Tile-backed `Rekor v2` (`Trillian-Tessera`):** Replaces heavy MySQL/Spanner Trillian DB backends with static object-storage tile logs (`majorApiVersion: 2`).
* **Unified Sigstore Bundle + TUF `SigningConfig`:** Combines signature, short-lived `Fulcio` cert, timestamp, and `Rekor` inclusion proof under dynamic TUF rotation.
* **Strict identity flags:** Replaces deprecated `--certificate-email` with `--certificate-identity` plus `--certificate-oidc-issuer` and mandatory SCT checks.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--new-bundle-format` / `--use-signing-config` | `cosign` CLI | Uses unified Protobuf bundle and TUF shard config | Expected format in `srx-verify` verifier |
| `--certificate-identity` + `--certificate-oidc-issuer` | Policy flags | Pins exact signer workflow and OIDC issuer | Mandatory for Sigstore-verified plugins |
| `cosign initialize` | TUF cache | Refreshes threshold-signed TUF roots/keys | Explicit offline-staged refresh only |
| `SSHSIG` / `Ed25519` local root | `AirgapLocal` | Signs/verifies offline with zero public log upload | Default for Sharbh local release receipts |
| `sigstore-rs` native verifier | Rust crate | Verifies bundles without Go `cosign` binary | Keeps `srxd` free of Go subprocess bloat |

---

## Developer Workflow Analysis

1. **Keyless CI signing:** Public release CI exchanges an OIDC token for a `~10 min` `Fulcio` cert, signs an `in-toto`/`DSSE` envelope, and appends to `Rekor v2`.
2. **Offline verification:** Client machines verify bundled signatures, SCTs, and inclusion proofs locally against TUF roots with zero outbound calls.
3. **Private repo privacy:** Internal builds default to local `SSHSIG` / `Ed25519` receipts inside `srx-audit.db` so private names never hit public logs.
4. **Plugin/MCP admission:** `srx-verify` rejects unpinned TLS key URLs and verifies signed plugin or release manifests before installation.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | OpenSSF `Apache-2.0` standard (`v1.11.4`); eliminates long-lived CI private keys; `Rekor v2` (`Trillian-Tessera`) lowers DB ops cost; unified offline-verifiable Protobuf bundles (`in-toto`/`DSSE`). |
| **Weaknesses** | Keyless signing requires online `Fulcio` + `Rekor`; public log permanently exposes OIDC claims and repo paths; `cosign` Go binary adds heavy footprint; `v1`->`v2` TUF migration friction. |
| **Opportunities** | Closes RSCode's unpinned-TLS Ed25519 gap by pinning Sigstore/OIDC roots and local `SSHSIG` inside `srx-verify` (`ADR-0006`). |
| **Threats** | Misconfigured broad identity regexes accepting spoofed forks; accidental public-log leaks of private enterprise metadata; stale TUF metadata across shard rotations. |

### Strategic Takeaways

* **SO:** Pin Sigstore/OIDC roots in `srx-verify` (`ADR-0006`) for public artifacts, plugins, and MCP binaries via pure-Rust `sigstore-rs`.
* **WO:** Default private/internal receipts to local `SSHSIG` / `Ed25519` inside `srx-audit.db` so zero private repo metadata leaves the host.
* **ST:** Enforce exact `--certificate-identity` + `--certificate-oidc-issuer` + SCT checks instead of deprecated email or broad regex rules.
* **WT:** Never bundle Go `cosign` inside `<50 MB` `srxd` and keep TUF `SigningConfig` updates pinned and tested.

---

## Competitive Positioning and TCO

| Dimension | `Sigstore` (`v1.11.4`) | Alternatives (`SSHSIG`/local `Ed25519`, GPG, unpinned TLS) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OpenSSF OSS (`Apache-2.0`); public good logs | GPG high key-rotation burden; unpinned TLS unsafe | Public Sigstore + local `SSHSIG` |
| **Idle Footprint** | `0 MB` in `srxd` (Rust `sigstore-rs` verify) | Go `cosign` heavy CLI binary | Pure-Rust verification path |
| **Offline / Air-Gap** | Verify offline via bundles; signing needs network | `SSHSIG` signs & verifies `100%` offline | `SSHSIG` default in `AirgapLocal` |
| **Extensibility** | `in-toto`/`DSSE` attestations + SBOMs + SLSA | `SSHSIG` raw blob signatures | Dual root: Sigstore + `SSHSIG` |
| **Governance / License** | OpenSSF `Apache-2.0` + TUF threshold trust | Manual keyring trust | `MIT` core + pinned roots |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Release Engineer** | Sign public releases without static CI keys | Long-lived GPG keys leak or expire | Low; standard `DSSE` bundle | Ephemeral OIDC + `Rekor v2` |
| **Enterprise Security Lead** | Verify artifacts without leaking repo names | Public `sigstore.dev` logs expose metadata | Low; `SSHSIG` stays private | Local `SSHSIG` default in `AirgapLocal` |
| **ADE Plugin Consumer** | Confirm MCP/plugin authenticity offline | Unpinned TLS key URLs invite MITM | Low; pinned TUF + `SigningConfig` | `srx-verify` admission gate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forked repo signs artifact claiming upstream ID | Strict identity + OIDC issuer + SCT pinning | Over-broad regex in user policy |
| **Tampering** | Altered release binary or plugin archive | Offline Sigstore Bundle + `Rekor` proof | Compromised upstream build CI |
| **Repudiation** | Disputed signer identity after release | Immutable `Rekor v2` log or `srx-audit.db` | Deleted private mirror without backup |
| **Information Disclosure** | Private repo hash/OIDC leaked on public log | Default to local `SSHSIG` for private work | User opts into public log by mistake |
| **Denial of Service** | `Fulcio`/`Rekor` outage blocks CI signing | `SSHSIG` fallback; offline verify continues | Public release signing delayed |
| **Elevation of Privilege** | Stale or hijacked TUF root rotates bad keys | Threshold-signed TUF root rotation | Compromised quorum of root keys |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Private metadata pushed to public log** | High | Medium | Permanent metadata leak | `AirgapLocal` / mode check | Use private `Rekor v2` or `SSHSIG` |
| **Broad identity regex allows spoof** | Critical | Low | Fake plugin admitted | Policy lint rejecting wildcards | Pin exact identity + issuer URL |
| **Stale `SigningConfig` misses shard** | Medium | Medium | Verify fails after rotation | TUF refresh age check | Update TUF metadata cleanly |
| **Missing network during signing** | Low | Medium | Release pipeline waits | Online check in CI | Fall back to local `SSHSIG` signing |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Release engineers, package-registry maintainers, and enterprise supply-chain security teams requiring keyless artifact provenance (`540` core stars). |
| **Positioning & Messaging** | OpenSSF standard (`v1.11.4`) replacing static CI signing keys with ephemeral OIDC `Fulcio` certificates, `Rekor v2` tile logs, and `in-toto` bundles. |
| **Distribution & Acquisition Channels** | OpenSSF ecosystem adoption across `PyPI`, `npm`, `Homebrew`, `Kubernetes`, and `GitHub Actions`, plus `cosign`, `sigstore.dev`, and `sigstore-rs`. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` tooling and free public-good `Fulcio`/`Rekor` infrastructure (`$0`); enterprise self-hosting spend and commercial revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ecosystem-driven registry enforcement pulls maintainers into `cosign` OIDC signing and offline Protobuf bundle verification via `TUF` `SigningConfig`. |
| **Ecosystem, Partnerships & Moats** | Linux Foundation / OpenSSF governance, `Trillian-Tessera` tile-log economics, and multi-language SDKs (`Go`, `Python`, `Java`, `Rust`) cement industry lock-in. |
| **Retention, Expansion & Risks** | Public `Rekor` logs expose private repo OIDC claims permanently, online OIDC signing requires network access, and Go `cosign` adds binary weight. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Embed OpenSSF `Sigstore` (`Apache-2.0`, `v1.11.4`) as `srx-verify`'s `Foundation` root (`ADR-0006`) using pure-Rust `sigstore-rs`, pinning `--certificate-identity`, `--certificate-oidc-issuer`, SCTs, and `TUF` `SigningConfig`.
* **Permissive fallback and supply-chain governance:** Route internal and `AirgapLocal` artifacts to local `SSHSIG` / `Ed25519` receipts in `srx-audit.db` so private metadata stays off public `Rekor` logs. Exclude Go `cosign` from `<50 MB` `srxd`.
* **Boundary messaging:** Consume upstream `Sigstore` Protobuf bundles and `TUF` rotation cleanly under `MIT` rather than inventing a custom PKI or trusting unpinned TLS URLs.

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
