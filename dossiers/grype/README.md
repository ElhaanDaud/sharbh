# Grype

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [anchore/grype](https://github.com/anchore/grype)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.10`) vulnerability scanner for container images, filesystems, and SBOMs (`cyclonedx-go`, `semver/v3`, `syft` ecosystem)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Grype** (`anchore/grype`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anchore/grype` | SPDX `Apache-2.0` | release `v0.124.0` | stars `13,523` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `grype` single Go binary (`cmd/`) scanning OCI images, directories, and SPDX/CycloneDX/Syft SBOMs with SARIF/JSON/table outputs. |
| **TUI** | None | Progress output and structured reports only. |
| **Desktop GUI** | None | Headless CLI and Go library. |
| **IDE** | None | Integrated into CI security gates and SARIF upload pipelines. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Data-driven distro search & arch awareness (`v0.124.0`):** Adds customizable distro-matching search rules (`#3751`) and first-class architecture awareness (`#3917`).
* **Matching accuracy fixes (`v0.122.1`–`v0.124.0`):** Fixes `ijl:orjson` CPE mapping, JVM version comparisons (`#3928`), and false-positive Airflow CVEs matched to `pypi/lightning` (`#3920`).
* **Non-root container variants:** Ships `Dockerfile`, `Dockerfile.nonroot`, and `Dockerfile.debug` alongside `artifacthub-repo.yml`.
* **Native SBOM pairing:** Consumes `syft` SPDX/CycloneDX (`cyclonedx-go v0.12.0`) inputs directly without re-scanning layers.

---

## Core Concepts and Technical Mechanisms

* **Decoupled `SBOM`-to-`CVE` matching:** Separates inventory discovery (`syft`) from vulnerability correlation (`grype`), letting CI pipelines cache `SPDX`/`CycloneDX` `SBOM` files and re-evaluate against fresh advisory DBs offline.
* **Data-driven distro rules (`v0.124.0`):** Matches OS packages using customizable distro lookup rules and CPU architecture tags (`#3751`, `#3917`), reducing false positives on multi-arch `OCI` images.
* **Local vulnerability database:** Downloads and queries a periodically updated advisory DB (`NVD`, `GHSA`, distro feeds) — requiring explicit air-gap/freshness checks.
* **`SARIF` & machine-readable reports:** Emits `SARIF`, `JSON`, and `CycloneDX` `VEX`-compatible outputs consumable by Sharbh's review and audit views.
* **External Go parser/DB footprint:** Targets `go 1.26.10` with large matcher/distro libraries unsuitable for embedding in Sharbh's Rust core.
* **Why Sharbh uses it as Interop:** Sharbh checks its own Rust dependencies natively via `cargo xtask` and invokes external `grype` (`Apache-2.0`) strictly as optional non-root `Interop` when scanning `OCI` images or polyglot `SBOM` artifacts.

```mermaid
flowchart LR
    SBOM["Syft SPDX / CycloneDX SBOM"] --> Sbx["srx-sandbox (Non-Root)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| Grype["grype v0.124.0"]
    Grype --> Out["SARIF / JSON Findings to srx-audit.db"]
```

---

## Release Notes and Feature Evolution

* **`v0.124.0` (`2026-12-17`, pushed `2026-12-22`, `13,523` stars, `Apache-2.0`):** Adds data-driven distro search rules (`#3751`), first-class architecture awareness (`#3917`), and fixes `ijl:orjson` CPE mapping.
* **`v0.122.1` (`2026-11-18`):** Fixes JVM version comparison gaps (`#3928`) and Airflow/`pypi/lightning` false-positive CVE matching (`#3920`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/anchore/grype`, `go 1.26.10`, `LICENSE` (`Apache-2.0`).
* **Key dependencies:** `cyclonedx-go v0.12.0`, `semver/v3 v3.5.0`, `sprig/v3 v3.3.0`, `xxhash v1.2.8`.
* **Repo tooling:** `Makefile`, `.golangci.yaml`, `.goreleaser.yaml`, `SECURITY.md`, `Dockerfile.nonroot`.

---

## Developer Workflow Analysis

1. **Pair with `syft` SBOMs:** Generate immutable SBOMs once per build artifact and re-scan them with `grype` inside non-root `srx-sandbox`.
2. **Track DB freshness:** Verify advisory DB timestamp before trusting zero-finding results in air-gapped CI.
3. **Consume SARIF cleanly:** Ingest structured SARIF findings into Sharbh's review panel with severity thresholds and VEX suppressions reviewed in Git.
4. **Keep Cargo checks native:** Continue running pure-Rust license/dependency checks directly in `cargo xtask`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,523` stars and `1,007` forks on `anchore/grype` (`Apache-2.0`), release `v0.124.0`.
* **Scan throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Stale vulnerability DB blind spot:** Running `grype` offline with an outdated advisory database silently returns false-clean reports.
* **False-positive/negative matching noise (`v0.122.1`–`v0.124.0`):** CPE and ecosystem version bugs (JVM comparisons, Airflow/`lightning`) require frequent upgrades and reviewed ignore rules.
* **Untrusted image extraction:** Direct container scans expose archive parsers unless fed a pre-built SBOM or confined inside `Dockerfile.nonroot` / `srx-sandbox`.
* **User pain points:** Separate tool from `syft` (unlike unified `trivy`); large local DB download cache; CI ignore-file sprawl.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`13,523` stars), crisp SBOM-first pipeline, `v0.124.0` architecture awareness, SARIF output, and `Dockerfile.nonroot`.
* **Weaknesses:** Requires external DB updates; separate CLI from `syft`; periodic CPE/version matching noise; heavy Go runtime outside Rust core.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion to `syft` and `trivy` for enterprise container vulnerability gating inside Sharbh.
* **Threats:** Competes directly with all-in-one `trivy` and cloud-registry native scanners.

---

## Competitive Positioning and TCO

| Dimension | Grype (`v0.124.0`) | Sharbh Cargo Gate (`cargo xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.10`) | Pure Rust (`Edition 2024`) |
| Input scope | OCI images, trees, SPDX/CycloneDX | Rust workspace `Cargo.lock` |
| Report format | SARIF, JSON, table | Native CI gate + audit log |
| Sandbox posture | `Dockerfile.nonroot` | Runs inside `srx-sandbox` |
| Role in Sharbh | Optional container `Interop` | First-party workspace check |

* **Operational TCO:** Avoids embedding Go advisory-DB matchers inside Sharbh core while offering enterprise container CVE gating via optional `Interop`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants accurate, arch-aware CVE matching over container images and SBOMs with low false-positive noise.
* **CI operator:** Wants fast SARIF output and explicit exit-code gates paired with cached `syft` SBOMs.
* **Compliance team:** Wants auditable advisory DB timestamps and Git-reviewed vulnerability suppressions.
* **Switching costs:** Low; SARIF, SPDX, and CycloneDX are open standard interchange formats.

---

## STRIDE Threat Model

| Category | Risk in Grype (`v0.124.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Tampered offline DB mirror | Verify DB checksums + trusted HTTPS |
| **Tampering** | Repo-local ignore file hides high CVE | Require human review on ignore diffs |
| **Repudiation** | Missing scan metadata on pass | Store DB date + image digest in `srx-audit.db` |
| **Information Disclosure** | Ambient registry creds leaked in logs | Pass scoped read-only tokens + scrub logs |
| **Denial of Service** | Giant DB/image exhausts CI disk | Bound disk cache + scan wall clock |
| **Elevation of Privilege** | Direct archive scan runs as root | Enforce non-root sandbox execution |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Stale offline DB yields zero hits | Missed critical CVE | Critical | DB age check | Fail gate if DB exceeds max age |
| JVM/CPE bug misclassifies package | False positive/negative | Medium | Version probe | Pin `v0.124.0+` + track advisories |
| Unreviewed `.grype.yaml` ignores CVE | Hidden exposure | High | Diff review | Gate ignore-list changes via approval |
| Large image download stalls CI | Flaky pipeline | Low | Timeout | Scan pre-generated `syft` SBOMs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevSecOps engineers, container teams, and regulated enterprises running CI vulnerability checks over images and SBOMs. |
| **Positioning & Messaging** | Markets "a vulnerability scanner for container images and filesystems" (`v0.124.0`) pairing cleanly with `syft` under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `anchore/grype` (`13,523` stars), GitHub releases, Homebrew, Artifact Hub, Docker images, and CI actions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI (`$0`); Anchore monetizes commercial Enterprise supply-chain products. Commercial ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core PLG motion alongside `syft`, converting growing compliance-driven organizations to Anchore Enterprise. |
| **Ecosystem, Partnerships & Moats** | Tight `syft` synergy, SARIF/CycloneDX parity, `v0.124.0` arch awareness, and active community advisory curation. |
| **Retention, Expansion & Risks** | Standard output formats keep switching costs low; `trivy` overlaps directly with unified scanning, IaC, and secret checks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke external `grype` (`Apache-2.0`) inside non-root `srx-sandbox` over cached `syft` SBOMs while keeping Rust workspace gates native in `cargo xtask`.
* **Zero-lock-in land-and-expand path:** Ingest standard SARIF findings into Sharbh review panels with image digests and DB dates pinned in `srx-audit.db`.
* **Boundary messaging:** Fail closed on stale advisory DBs, require human review on ignore-file diffs, and strip ambient registry credentials (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Grype Effective Today

* Offers `Apache-2.0` clarity (`13,523` stars, `v0.124.0`), SBOM-first decoupling with `syft`, arch-aware distro matching (`#3917`), SARIF output, and `Dockerfile.nonroot`.

### How Sharbh Outperforms or Uses It

* **Optional container `Interop`:** Runs non-root vulnerability checks over OCI images and cached SBOMs inside `srx-sandbox`.
* **Native Rust workspace gates:** Keeps Sharbh's own Cargo checks fast and self-contained in `cargo xtask`.
* **Staleness & ignore hygiene:** Enforces DB-age checks and human review on suppression changes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Silently reporting clean scans against stale offline advisory databases.
* Embedding large Go advisory-DB matchers inside local ADE binaries.
* Permitting unreviewed repository ignore files to hide critical CVEs.

---

## Primary Sources

* [anchore/grype Repository (Apache-2.0)](https://github.com/anchore/grype)
* [Grype `go.mod`](https://github.com/anchore/grype/blob/main/go.mod)
* [Grype `v0.124.0` Release Notes](https://github.com/anchore/grype/releases/tag/v0.124.0)

---

## Cross-References

* [Syft Dossier](../syft/README.md)
* [Trivy Dossier](../trivy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
