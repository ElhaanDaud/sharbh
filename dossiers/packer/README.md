# Packer

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [hashicorp/packer](https://github.com/hashicorp/packer) *(`developer.hashicorp.com/packer`)*
* **Access & License:** Source-available, **`BSL-1.1`** *(IBM Corp. Business Source License with competitive-offering restriction; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Go** (`go 1.26.11`) multi-platform machine image builder (`builder/`, `cmd/`, `command/`, `datasource/`, `hcl2template/`, `helper/`, `packer/`, `post-processor/`, `provisioner/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Packer** (`hashicorp/packer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/packer` | SPDX `NOASSERTION` | release `v1.16.3` | stars `15,859` | pushed `2026-12-08` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `packer` Go CLI (`command/`) for `init`, `validate`, `build`, `fmt`, `fix`, `inspect`, and `plugins`. |
| **TUI** | None | Streaming stdout build logs only. |
| **Desktop GUI** | None | Headless CLI paired commercially with HCP Packer image registry. |
| **IDE** | Partial | External HCL language tooling and editor plugins outside this repo. |
| **Web** | Partial | Commercial HCP Packer SaaS web UI; not part of the core CLI repo. |
| **Mobile** | None | No official mobile client. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `BSL-1.1` disqualification (`LICENSE`):** Licensor is **International Business Machines Corporation (IBM)**; `Packer 1.10.0+` prohibits hosted or embedded offerings that compete with paid IBM Packer versions (`AGENTS.md` Section 1).
* **Open alternatives recommended:** Use [BuildKit](../buildkit/README.md) (`Apache-2.0`) or [Podman](../podman/README.md) (`Apache-2.0`) for immutable OCI image builds.
* **Environment variables (`v1.16.3`):** `PACKER_BUILD_NAME` tracks the overridden HCL2 source name across builders, provisioners, and post-processors (`GH-13723`).
* **No source, HCL2, or runtime linkage:** Sharbh excludes Packer source code, `packer-plugin-sdk` bindings, and binaries from its `Apache-2.0` core.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Packer:** Source-available **`BSL-1.1`** (IBM Corp.) violates the Sharbh `Apache-2.0` clean-room allowlist (`AGENTS.md` Section 1).
* **HCL2 image template graph (`hcl2template/`):** Parses `source`, `build`, `datasource`, `provisioner`, and `post-processor` blocks into reproducible golden-image pipelines.
* **Builder stage (`builder/`):** Spawns ephemeral VMs or containers (for example `builder/null`) to install OS packages and capture artifacts.
* **Provisioner stage (`provisioner/`):** Runs setup scripts (including `provisioner/powershell` and shell provisioners) inside target guests before snapshot capture.
* **Post-processor stage (`post-processor/`):** Packages, tags, compresses, or registers finished images and manifests for downstream deployment.
* **External plugin SDK (`packer-plugin-sdk`):** Out-of-process gRPC plugins decouple cloud providers from the core CLI; `v1.16.3` aligns with `packer-plugin-sdk v0.6.14`.
* **DSA SSH key removal (`v1.16.3`, `GH-13748`, `GH-13754`):** Dropped `ssh-dss` (`temporary_key_pair_type = "dsa"`) after updating `golang.org/x/crypto` to `v0.59.0`; requires `ed25519`, `ecdsa`, or `rsa`.
* **SBOM parser crash fix (`v1.16.3`, `GO-2026-6905`, `GH-13755`):** Fixed a crash when scanning Debian archives containing negative member sizes.
* **PowerShell retry and JOSE hardening (`v1.16.3`, `GH-13735`):** Re-uploads full `environment_vars` files on retry after transient upload failures and bumps `github.com/go-jose/go-jose/v4` to `v4.1.9`.
* **Clean-room `Apache-2.0` pattern in Sharbh:** Build immutable OCI artifacts externally via `BuildKit` or `Podman`, while keeping Sharbh verification and confinement inside `srxd`, `srx-verify`, `srx-sandbox`, and `srx-policy` (`ADR-0008`).

```mermaid
flowchart LR
    Tpl["Machine Image Template (HCL2)"] --> Block["Sharbh Policy: Packer BSL-1.1 Disqualified"]
    Block -.->|"Recommended External Interop"| Alt["BuildKit / Podman (Apache-2.0 OCI)"]
    Alt --> Ver["Sharbh srx-verify + srx-sandbox (Immutable Artifacts)"]
```

---

## Release Notes and Feature Evolution

* **`v1.16.3` (`2026-11-25`, pushed `2026-12-08`, `15,859` stars, `3,363` forks, `NOASSERTION` / `BSL-1.1`):** Removed DSA (`ssh-dss`) SSH key support via `packer-plugin-sdk v0.6.14` and `golang.org/x/crypto v0.59.0` (`GH-13748`, `GH-13754`); restored path completions (`GH-13733`); fixed `packer_build_name` / `PACKER_BUILD_NAME` override (`GH-13723`); fixed PowerShell retry `environment_vars` upload (`GH-13735`); fixed Debian SBOM crash (`GO-2026-6905`, `GH-13755`); bumped `go-jose/v4` to `v4.1.9`.
* **`v1.16.2` (`2026-10-22`):** Preceding patch release on the `1.16.x` line (stale `nightly` prerelease tag dates from `2022-03-10`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/hashicorp/packer`, `go 1.26.11`, `LICENSE` (`BSL-1.1`, IBM Corp.).
* **Repository layout:** `acctest/`, `assets/`, `builder/`, `cmd/`, `command/`, `contrib/`, `datasource/`, `examples/`, `fix/`, `hcl2template/`, `helper/`, `internal/`, `packer/`, `post-processor/`, `provisioner/`, `scripts/`, `version/`.
* **Template configuration:** `.pkr.hcl` files declaring `required_plugins`, `source`, `build`, `provisioner`, and `post-processor` blocks (excluded from Sharbh core).
* **Keybindings:** None (CLI-only workflow).

---

## Developer Workflow Analysis

1. **Block `BSL-1.1` artifacts:** Exclude Packer source code, `hcl2template/`, plugin SDKs, and binaries from Sharbh.
2. **Shift container builds to `BuildKit`/`Podman`:** Recommend `Apache-2.0` external `Interop` targets for reproducible OCI images and SBOM attestations.
3. **Eliminate weak SSH keys:** Follow the `v1.16.3` lesson by banning `ssh-dss` (`DSA`) keys everywhere in favor of `ed25519` or `ecdsa`.
4. **Keep image secrets ephemeral:** Avoid baking cloud credentials, `.env` files, or SSH keys into image layers or retry upload scripts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,859` stars and `3,363` forks on `hashicorp/packer` (`BSL-1.1` / `NOASSERTION`), release `v1.16.3`.
* **Image build duration and plugin startup RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` commercial/legal risk:** IBM `Additional Use Grant` prohibits hosted or embedded competitive offerings for `Packer 1.10.0+`.
* **SBOM archive DoS fix (`v1.16.3`, `GO-2026-6905`, `GH-13755`):** Fixed a crash when parsing Debian archives with negative member sizes.
* **Deprecated crypto removal (`v1.16.3`):** Removed `ssh-dss` (`DSA`) temporary and private key support (`GH-13748`, `GH-13754`) and bumped `go-jose/v4` to `v4.1.9`.
* **Transient retry env-loss bug (`v1.16.3`, `GH-13735`):** PowerShell provisioner retries previously dropped `environment_vars`, risking misconfigured or insecure golden images.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; review release notes for patches.
* **User pain points:** `BSL-1.1` relicensing; plugin version skew after SDK bumps; slow VM bake cycles compared to `BuildKit` DAG caching.

---

## Architectural Trade-offs and Limitations

* **VM golden images vs. content-addressed OCI layers:** Packer excels at full VM snapshots (`AMI`, `VHD`, `qcow2`), yet VM baking is slower and less cacheable than `BuildKit` `LLB` DAG OCI builds.
* **Source-available license restriction:** `BSL-1.1` blocks Sharbh from embedding Packer templates, plugin SDKs, or binaries.
* **Provisioner script fragility:** Imperative shell/PowerShell provisioners drift over time unless paired with strict SBOM, hash pinning, and immutable base images.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Widely adopted multi-cloud VM image builder (`15,859` stars, `3,363` forks) with HCL2 templating. | **`BSL-1.1` restriction** (IBM Corp.) blocks embedding or competitive hosting in `Apache-2.0` Sharbh. |
| Decoupled gRPC plugin model supports many cloud and hypervisor builders. | Slower VM-bake loops, plugin SDK skew, and imperative provisioner drift. |

| Opportunities | Threats |
| :--- | :--- |
| [BuildKit](../buildkit/README.md) and [Podman](../podman/README.md) (`Apache-2.0`) serve fast, cached OCI builds cleanly. | Containerized and Nix/immutable OS pipelines reduce demand for mutable VM baking. |
| SLSA provenance and SBOM checks modernize golden-image verification. | `BSL-1.1` licensing pushes CI/CD platforms toward open image builders. |

* **Strategic takeaway:** Keep Packer `Disqualified` under `BSL-1.1`, use `BuildKit`/`Podman` for OCI builds, and carry forward strict `ed25519`-only SSH and SBOM parser hardening.

---

## Competitive Positioning and TCO

| Dimension | Packer (`v1.16.3`) | BuildKit (`Apache-2.0` Alternative) | Sharbh Verification (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | **`BSL-1.1` (Disqualified)** | `Apache-2.0` (external `Interop`) | Clean-room `Apache-2.0` core |
| Licensor / governance | IBM Corp. (HashiCorp) | Moby / Open `Apache-2.0` | Open `Apache-2.0` / DCO |
| Pricing / cost | Source-available + paid HCP Packer (`Undisclosed` ARR) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Depends on cloud/plugin mirrors | Rootless local cache supported | Fail-closed local-first default |
| Extensibility | External `packer-plugin-sdk` | `LLB` frontends + `# syntax=` | `srx-verify` + `srx-sandbox` |

* **Operational TCO:** Avoids `BSL-1.1` legal exposure while guiding container pipelines to faster cached `Apache-2.0` OCI builders.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Release / infrastructure engineer:** Wants deterministic golden machine images and SBOM outputs across clouds without `BSL-1.1` exposure.
* **Legal / compliance officer:** Wants zero `BSL-1.1` Packer code, HCL2 parsers, or plugin binaries inside Sharbh.
* **Security engineer:** Wants strong SSH keys (`ed25519`/`ecdsa`), crash-safe SBOM scanning, and zero baked-in build secrets.
* **Switching costs:** Low for container images moving to `BuildKit`/`Podman`; high for multi-cloud VM fleets built on custom HCL2 Packer templates and HCP Packer channels.

---

## STRIDE Threat Model

| Category | Risk in Packer (`v1.16.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Weak `ssh-dss` (`DSA`) build keys | Enforce `ed25519`/`ecdsa` keys only |
| **Tampering** | `BSL-1.1` code enters `Apache-2.0` repo | Enforce CI license exclusion gate |
| **Repudiation** | Missing SBOM/build provenance (`PACKER_BUILD_NAME` mismatch) | Record deterministic receipts in `srx-verify` |
| **Information Disclosure** | Secrets left in provisioner retry files | Redact env files and isolate builds in `srx-sandbox` |
| **Denial of Service** | Negative archive member crashes SBOM scan (`GO-2026-6905`) | Strict bounds checks and sandboxed parsers |
| **Elevation of Privilege** | Broad cloud IAM creds during CI bake | Strip ambient creds; gate publish actions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` Packer code/SDK bundled in Sharbh | Critical | Low | Legal compliance of repo | CI license scanner | Remove artifact; keep `Disqualified` |
| PowerShell retry drops `environment_vars` | High | Medium | Broken or insecure VM image | Upgrade check (`v1.16.3+`) | Re-bake image with pinned vars |
| Debian archive SBOM crash (`GO-2026-6905`) | Medium | Low | CI pipeline failure | SBOM scan monitor | Upgrade past `v1.16.3` / sandbox |
| Legacy `dsa` SSH key fails validation | Medium | Medium | Broken CI build jobs | Pre-flight config check | Rotate to `ed25519` or `ecdsa` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud platform teams and regulated enterprises building standardized golden VM images across `AWS`, `Azure`, `GCP`, and hypervisors. |
| **Positioning & Messaging** | Markets single-source multi-platform machine image automation (`developer.hashicorp.com/packer`, `v1.16.3`) paired with HCP Packer. |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/packer` (`15,859` stars), HashiCorp package taps, plugin registry, and HCP Packer SaaS. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` CLI paired with paid HCP Packer registry/governance tiers. Post-IBM-acquisition standalone ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up golden-image CLI adoption converted into HCP Packer metadata, revocation, and compliance tracking subscriptions. |
| **Ecosystem, Partnerships & Moats** | Broad VM/hypervisor plugin catalog (`15,859` stars) and tight integration with HashiCorp/IBM Terraform workflows. |
| **Retention, Expansion & Risks** | Multi-cloud VM template inertia sustains retention; `BSL-1.1` relicensing and container/immutable Linux shifts pressure growth. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Exclude `BSL-1.1` Packer completely while routing container/OCI builds to `Apache-2.0` [BuildKit](../buildkit/README.md) and [Podman](../podman/README.md).
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep verification, SBOM checks, and build sandboxing inside `srx-verify`, `srx-sandbox`, and `srx-policy`.
* **Auditability & governance counter-messaging:** Guarantee zero `BSL-1.1` competitive-offering restrictions, zero `ssh-dss` keys, and deterministic build receipts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Packer Effective Today

* Standardized declarative multi-platform golden VM image pipelines (`15,859` stars, `3,363` forks) using HCL2 templates and external plugins.

### 2. How Sharbh Outperforms or Replaces It

* **Zero `BSL-1.1` legal exposure:** Excludes Packer source, `hcl2template/`, plugin SDKs, and binaries from Sharbh (`AGENTS.md`).
* **Open OCI builder `Interop`:** Routes image build pipelines to [BuildKit](../buildkit/README.md) and [Podman](../podman/README.md) (`Apache-2.0`).
* **Pure-Rust verification gate:** Uses `srxd`, `srx-verify`, `srx-sandbox`, and `srx-policy` (`ADR-0008`) to enforce strong keys and immutable build receipts.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Source-available `BSL-1.1` restrictions from IBM Corp.
* Weak `ssh-dss` (`DSA`) key defaults or unguarded provisioner retry scripts.
* Slow, mutable VM baking loops where content-addressed OCI builds suffice.

---

## Primary Sources

* [hashicorp/packer Repository (BSL-1.1)](https://github.com/hashicorp/packer)
* [Packer `LICENSE` (BSL-1.1, IBM Corp.)](https://github.com/hashicorp/packer/blob/main/LICENSE)
* [Packer `v1.16.3` Release Notes](https://github.com/hashicorp/packer/releases/tag/v1.16.3)
* [Packer Official Documentation](https://developer.hashicorp.com/packer)

---

## Cross-References

* [BuildKit Dossier](../buildkit/README.md)
* [Podman Dossier](../podman/README.md)
* [Terraform Dossier](../terraform/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
