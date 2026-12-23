# Syft

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anchore/syft](https://github.com/anchore/syft)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.8`) CLI and library for generating SBOMs from container images and filesystems (`cyclonedx-go`, `anchore/clio`, SPDX, Syft JSON)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Syft** (`anchore/syft`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anchore/syft` | SPDX `Apache-2.0` | release `v1.58.0` | stars `10,113` | pushed `2026-12-20` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `syft` Go binary (`cmd/`) scanning OCI container images, tarballs, and directories into SPDX, CycloneDX, or Syft JSON. |
| **TUI** | None | Progress bars (`bubbly`) and structured stdout output only. |
| **Desktop GUI** | None | Headless CLI and Go library. |
| **IDE** | None | Integrated via CI pipelines and security scanners (`trivy`, `grype`). |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cataloger listing API (`v1.58.0`):** Exposes an interface to list active catalogers (`#4992` / `#5046`), easing automated coverage audits.
* **Linux ARM64 kernel fix (`v1.58.0`):** Fixes `linux-kernel-cataloger` emitting zero packages for `arm64` kernel images (`#5126`).
* **Non-root container variants:** Ships `Dockerfile`, `Dockerfile.nonroot`, `Dockerfile.debug`, and `Dockerfile.debug-nonroot`.
* **Multi-format SBOM output:** Emits CycloneDX (`github.com/CycloneDX/cyclonedx-go v0.12.0`), SPDX, and native Syft JSON for downstream vulnerability matching.

---

## Core Concepts and Technical Mechanisms

* **Multi-ecosystem catalogers:** Parses lockfiles, OS package databases, ELF/Mach-O metadata, and language manifests across Go, Rust, Python, JS, Java, and Linux distros.
* **OCI image & directory abstraction:** Inspects Docker/OCI registries, local tarballs, and host directories through one uniform source model.
* **Standard SBOM emission:** Serializes CycloneDX (`v0.12.0`) and SPDX documents directly consumable by compliance portals, `cosign` attestations, and Grype.
* **Explicit non-root hardening:** Provides dedicated `Dockerfile.nonroot` images for untrusted CI container scanning.
* **Heavy Go dependency graph (`go.mod`):** Targets `go 1.26.8` with dozens of ecosystem parsers and archive extractors (`anchore/ar`, `sprig/v3`, `toml v1.6.0`).
* **Why Sharbh uses it as Interop:** Sharbh produces pure-Rust Cargo provenance natively via `cargo xtask` and invokes external `syft` (`Apache-2.0`) strictly as optional `Interop` when scanning OCI images or polyglot container artifacts.

```mermaid
flowchart LR
    Img["OCI Image / Polyglot Artifact"] --> Sbx["srx-sandbox (Non-Root)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| Syft["syft v1.58.0 CLI"]
    Syft --> SBOM["SPDX / CycloneDX JSON"]
    SBOM --> Gate["srx-audit.db + Supply-Chain Gate"]
```

---

## Release Notes and Feature Evolution

* **`v1.58.0` (`2026-12-16`, pushed `2026-12-20`, `10,112` stars, `Apache-2.0`):** Adds an interface to list catalogers (`#5046`) and fixes `linux-kernel-cataloger` missing packages on `arm64` kernel images (`#5126`).
* **`v1.57.2` (`2026-11-16`):** Maintenance bug-fix release in the `v1.57.x` line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/anchore/syft`, `go 1.26.8`, `LICENSE` (`Apache-2.0`).
* **Key dependencies:** `cyclonedx-go v0.12.0`, `anchore/ar v0.1.0`, `anchore/bubbly v0.2.2`, `anchore/clio v0.1.2`, `anchore/fangs v0.1.1`, `semver/v3 v3.5.0`.
* **CI & build files:** `Taskfile.yaml`, `Makefile`, `.golangci.yaml`, `.goreleaser.yaml`, `SECURITY.md`, `artifacthub-repo.yml`.

---

## Developer Workflow Analysis

1. **Pure-Rust SBOM for Cargo:** Generate Sharbh's own Rust dependency/license provenance directly from `Cargo.lock` inside `cargo xtask`.
2. **Optional OCI `Interop`:** Run `syft` inside non-root `srx-sandbox` to emit SPDX/CycloneDX SBOMs for external container images.
3. **Disable unnecessary remote fetches:** Keep offline/local scan flags active on air-gapped or private registries.
4. **Verify archive safety:** Bound decompression size and timeout when inspecting untrusted container tarballs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,112` stars and `1,144` forks on `anchore/syft` (`Apache-2.0`), release `v1.58.0`.
* **Scan throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted archive parsing surface:** Extracting arbitrary OCI layers, tarballs, and `ar` archives exposes scanners to zip-bomb DoS and parser bugs unless sandboxed.
* **Registry credential exposure:** Pulling private images requires scoped read-only tokens; ambient Docker credentials should never leak into scan logs.
* **Completeness blind spots (`v1.58.0` fix):** Cataloger bugs (like missing `arm64` kernel packages fixed in `v1.58.0`) can silently omit vulnerable packages from SBOMs.
* **User pain points:** Large Go binary and memory usage on giant container images; SPDX vs CycloneDX schema drift between compliance tools.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`10,112` stars), best-in-class multi-ecosystem catalogers, SPDX/CycloneDX parity, `Dockerfile.nonroot`, and fast `v1.58.0` `arm64` fixes.
* **Weaknesses:** Heavy Go binary and parser attack surface; occasional cataloger blind spots; external dependency outside Sharbh's Rust workspace.
* **Opportunities:** Clean optional `Apache-2.0` `Interop` partner alongside `trivy` and `cosign` for container supply-chain checks inside Sharbh.
* **Threats:** Competes with `trivy`'s built-in SBOM generator and cloud-registry native scanners.

---

## Competitive Positioning and TCO

| Dimension | Syft (`v1.58.0`) | Sharbh Cargo Audit (`cargo xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.8`) | Pure Rust (`Edition 2024`) |
| Primary target | OCI images & polyglot trees | Rust workspace `Cargo.lock` |
| SBOM formats | SPDX, CycloneDX, Syft JSON | Deterministic Cargo provenance |
| Sandbox posture | `Dockerfile.nonroot` | Runs inside `srx-sandbox` |
| Role in Sharbh | Optional container `Interop` | Native Rust gate |

* **Operational TCO:** Keeps Sharbh's core free of dozens of Go archive/OS parsers while offering enterprise container SBOM parity via optional `Interop`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants accurate SPDX/CycloneDX SBOMs for every shipped container image across `amd64` and `arm64`.
* **Compliance operator:** Wants deterministic cataloger inventory (`v1.58.0` `#5046`) and non-root scanning containers.
* **Platform team:** Wants seamless pairing with `cosign` attestations and vulnerability scanners without vendor lock-in.
* **Switching costs:** Low; SPDX and CycloneDX are open standard interchange formats.

---

## STRIDE Threat Model

| Category | Risk in Syft (`v1.58.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed package metadata in layer | Cross-check digest + `cosign` signature |
| **Tampering** | Malicious archive overwrites host path | Run strictly in read-only non-root sandbox |
| **Repudiation** | Missing SBOM generation receipt | Store digest + tool version in `srx-audit.db` |
| **Information Disclosure** | Ambient registry creds leaked in logs | Pass scoped tokens + scrub logs |
| **Denial of Service** | Zip-bomb OCI layer exhausts disk/RAM | Bound temp space, RAM, and wall clock |
| **Elevation of Privilege** | Parser bug runs code as root | Enforce `Dockerfile.nonroot` / sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Cataloger omits `arm64` kernel (`< v1.58.0`) | False-clean SBOM | High | Version probe | Require `v1.58.0+` + cataloger audit |
| Giant OCI image exhausts scan disk | Failed CI job | Medium | Disk quota | Stream scan + cap temp dir |
| Ambient Docker creds exposed | Registry token leak | High | Env policy | Strip ambient creds; scope read-only |
| Schema mismatch SPDX vs CycloneDX | Rejected upload | Low | Schema check | Pin explicit format flag in CI |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineers, DevSecOps operators, and regulated enterprises generating SBOMs for container images and polyglot builds. |
| **Positioning & Messaging** | Markets the open-source CLI and Go library for accurate SBOM generation (`v1.58.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `anchore/syft` (`10,112` stars), GitHub releases, Homebrew, Docker images, Artifact Hub, and CI actions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI and library (`$0`); Anchore monetizes commercial Enterprise supply-chain platforms. Commercial ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core PLG motion: teams adopt `syft` + `grype` in CI to meet EO/compliance SBOM mandates, converting enterprises to Anchore Enterprise. |
| **Ecosystem, Partnerships & Moats** | Deep SPDX/CycloneDX compatibility, dedicated cataloger breadth (`#5046`), and tight pairing with `grype`/`cosign`. |
| **Retention, Expansion & Risks** | Standard output formats keep switching costs low; `trivy` overlaps directly with unified scanning + SBOM. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke external `syft` (`Apache-2.0`) inside non-root `srx-sandbox` for OCI container SBOMs while keeping Rust workspace provenance native in `cargo xtask`.
* **Zero-lock-in land-and-expand path:** Emit standard SPDX/CycloneDX artifacts bound to exact image digests inside `srx-audit.db` with zero Anchore SaaS lock-in.
* **Boundary messaging:** Require `v1.58.0+` (`arm64` kernel fix), cap extraction RAM/disk, and block ambient registry credentials (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Syft Effective Today

* Offers `Apache-2.0` accuracy (`10,112` stars, `v1.58.0`), broad ecosystem catalogers, SPDX/CycloneDX output, non-root images, and prompt `arm64` fixes.

### How Sharbh Outperforms or Uses It

* **Optional container `Interop`:** Scans OCI images and polyglot archives inside non-root `srx-sandbox` on demand.
* **Native Rust provenance:** Generates deterministic Cargo workspace license/dependency checks directly in `cargo xtask`.
* **Audit-bound receipts:** Records SBOM digests, tool versions, and cataloger counts inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Running untrusted container-archive parsers outside strict non-root sandboxes.
* Bundling heavy Go multi-ecosystem parser trees into Sharbh core binaries.
* Relying on ambient Docker credentials during automated scans.

---

## Primary Sources

* [anchore/syft Repository (Apache-2.0)](https://github.com/anchore/syft)
* [Syft `go.mod`](https://github.com/anchore/syft/blob/main/go.mod)
* [Syft `v1.58.0` Release Notes](https://github.com/anchore/syft/releases/tag/v1.58.0)

---

## Cross-References

* [Trivy Dossier](../trivy/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
