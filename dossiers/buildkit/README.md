# BuildKit

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [moby/buildkit](https://github.com/moby/buildkit) *(`github.com/moby/buildkit`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.8`) concurrent, cache-efficient OCI image builder (`api/`, `cache/`, `client/`, `control/`, `executor/`, `frontend/`, `session/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **BuildKit** (`moby/buildkit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moby/buildkit` | SPDX `Apache-2.0` | release `v0.35.2` | stars `10,499` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `buildkitd` daemon and `buildctl` CLI (also powers `docker buildx` and `dagger`). |
| **TUI** | Partial | Live DAG step progress and timing output in interactive terminals. |
| **Desktop GUI** | None | Headless daemon/client architecture. |
| **IDE** | None | Used through `Dockerfile` / `docker-bake.hcl` tooling. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Two high-severity security fixes (`v0.35.2`):**
  * **`GHSA-629v-58qm-3gw6`:** Rejects malformed `LLB` mount operations from frontends that could crash `buildkitd` and interrupt running builds.
  * **`GHSA-43mw-2ggh-m759`:** Blocks malicious clients or crafted local build contexts from redirecting temporary file writes outside the BuildKit state directory.
* **Rootless mode support:** Supports rootless `buildkitd` execution via user namespaces instead of privileged root daemons.
* **Broad cloud cache backends (`go.mod`):** Pulls `AWS S3` (`transfermanager v0.3.10`), `Azure Blob` (`v1.5.0`), `hcsshim` (`v0.15.0`), and `go-winio` (`v0.6.4`).

---

## Core Concepts and Technical Mechanisms

* **Concurrent `LLB` DAG engine:** Compiles `Dockerfile` or custom `frontend/` grammars into a binary Low-Level Builder (`LLB`) graph supporting parallel stage execution.
* **Content-addressed layer caching:** Deduplicates build layers across `local`, `registry`, `S3`, and `Azure Blob` cache exporters (`cache/`).
* **Secret & SSH forwarding (`session/`):** Mounts build-time `--secret` and `--ssh` sockets into `RUN` steps without baking credentials into final `OCI` image layers.
* **Attestations & provenance (`exporter/`):** Generates `SLSA` provenance and `SBOM` attestations directly alongside built `OCI` manifests.
* **Daemon trust boundary (`v0.35.2`):** Processing untrusted `LLB` graphs and local build contexts requires strict state-dir confinement (`GHSA-43mw-2ggh-m759`) and mount validation (`GHSA-629v-58qm-3gw6`).
* **Why Sharbh uses it as Interop:** Sharbh builds Rust binaries natively with `cargo` and `srx-xtask` (`Apache-2.0`), invoking external `buildkit` (`Apache-2.0`) strictly as optional `Interop` (preferring rootless mode and `v0.35.2+`) when projects build `OCI` container images.

```mermaid
flowchart LR
    Ctx["Repo Dockerfile / Context"] --> Gate["Verify v0.35.2+ & Rootless Mode"]
    Gate -.->|"Optional Interop (Apache-2.0)"| BK["BuildKit v0.35.2 (buildctl / buildkitd)"]
    BK --> OCI["Signed OCI Image + Provenance"]
```

---

## Release Notes and Feature Evolution

* **`v0.35.2` (`2026-12-10`, pushed `2026-12-22`, `10,499` stars, `Apache-2.0`):** Security release fixing malformed `LLB` mount crashes (`GHSA-629v-58qm-3gw6`), temp-file write redirection outside state dir (`GHSA-43mw-2ggh-m759`), and invalid root entries in local source transfers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/moby/buildkit`, `go 1.26.8`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `api/`, `cache/`, `client/`, `cmd/`, `control/`, `executor/`, `exporter/`, `frontend/`, `session/`, `snapshot/`.
* **Governance docs:** `MAINTAINERS`, `PROJECT.md`, `AUTHORS`, `.protolint.yaml`, `.yamllint.yml`.

---

## Developer Workflow Analysis

1. **Enforce `v0.35.2+` patch floor:** Flag older `buildkitd` daemons missing `GHSA-629v-58qm-3gw6` and `GHSA-43mw-2ggh-m759`.
2. **Prefer rootless `buildkitd`:** Run external container builds without privileged root daemon exposure whenever the host OS supports it.
3. **Never leak secrets in `ARG`/`ENV`:** Pass build-time credentials strictly via `--secret` mounts rather than cached layer args.
4. **Audit untrusted `Dockerfile` contexts:** Keep `docker`/`buildctl` invocation gated inside `srx-sandbox` on unreviewed PRs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,499` stars and `1,635` forks on `moby/buildkit` (`Apache-2.0`), release `v0.35.2`.
* **Cache hit and build timings:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Recent state-dir traversal & crash GHSAs (`v0.35.2`):** Crafted local contexts could redirect temp-file writes outside the BuildKit state dir (`GHSA-43mw-2ggh-m759`); malformed `LLB` mounts crashed `buildkitd` (`GHSA-629v-58qm-3gw6`).
* **Remote frontend supply chain:** `# syntax=...` headers in `Dockerfile` pull arbitrary remote frontend images executing build graphs automatically.
* **Privileged daemon exposure:** Traditional root `buildkitd` grants broad host capability access if misconfigured or exposed over unauthenticated TCP.
* **User pain points:** Large build cache disk growth requiring pruning; debugging rootless user-namespace networking/overlayfs quirks; opaque `LLB` error stacks.

---

## SWOT Analysis

* **Strengths:** Industry-standard `OCI` builder (`10,499` stars, `Apache-2.0`), parallel `LLB` DAG, remote caching, secret mounts, attestations, and rapid `v0.35.2` GHSA fixes.
* **Weaknesses:** Recurring state-dir/LLB security surface; `# syntax=` remote frontend trust risk; disk-heavy cache; Go daemon footprint.
* **Opportunities:** Clean `Apache-2.0` `Interop` target backing container image lanes for Sharbh users without embedding Go builder daemons.
* **Threats:** Competes conceptually with rootless `buildah`, `kaniko` forks, and Nix/Bazel reproducible builds.

---

## Competitive Positioning and TCO

| Dimension | BuildKit (`v0.35.2`) | Sharbh Build Engine (`srx-xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.26.8`) daemon/CLI | Pure Rust (`Edition 2024`) |
| Artifact target | `OCI` container images | Native binaries + `.deb`/`.rpm`/`musl` |
| Recent GHSAs | `2` fixed in `v0.35.2` | Zero external builder daemon |
| Privilege default | Rootless opt-in | Unprivileged `srx-sandbox` |
| Role in Sharbh | Optional container `Interop` | First-party build automation |

* **Operational TCO:** Lets container projects keep fast parallel `LLB` builds while protecting Sharbh from Go builder dependencies and unpatched `< v0.35.2` daemons.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / CI engineer:** Wants fast parallel `OCI` builds with shared `S3`/registry caching and `SLSA` provenance.
* **Security engineer:** Wants `v0.35.2+` state-dir/LLB patches, rootless daemons, pinned `# syntax=` digests, and secret mounts.
* **Backend developer:** Wants clean multi-arch builds triggered from familiar `Dockerfile` and `buildctl` workflows.
* **Switching costs:** Medium to high across CI pipelines built on `docker buildx`, `dagger`, and `Dockerfile` cache mounts; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in BuildKit (`v0.35.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Floating `# syntax=` frontend tag | Require pinned digest on frontends |
| **Tampering** | Temp-file escape (`GHSA-43mw-2ggh-m759`) | Enforce `v0.35.2+` patch floor |
| **Repudiation** | Missing build provenance metadata | Attach `SLSA` + `srx-audit.db` receipt |
| **Information Disclosure** | Secrets baked in `ARG`/`ENV` layer | Enforce `--secret` mount guidance |
| **Denial of Service** | Malformed `LLB` crash (`GHSA-629v-58qm-3gw6`) | Require `v0.35.2+` + disk budget |
| **Elevation of Privilege** | Privileged root `buildkitd` daemon | Prefer rootless + loopback/UDS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unpatched `< v0.35.2` `buildkitd` | State-dir escape / DoS | Critical | Version probe | Require `v0.35.2+` release floor |
| Unpinned `# syntax=` in PR `Dockerfile` | Remote code in build | High | Static scan | Flag/pin frontend image digests |
| Secret passed via `--build-arg` | Credential baked in layer | Critical | Dockerfile lint | Use BuildKit `--secret` mounts |
| Unbounded cache fills runner disk | Build failure | Medium | Disk check | Report cache usage + prune policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Container platform engineers, CI/CD teams, and developers building multi-arch `OCI` images across Docker, Kubernetes, and cloud runners. |
| **Positioning & Messaging** | Markets concurrent, cache-efficient, and framework-agnostic builder tooling (`moby/buildkit`, `v0.35.2`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Embedded inside Docker (`buildx`), `dagger`, `containerd` workflows, container images, and GitHub releases (`10,499` stars). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` software (`$0`); commercial BuildKit-as-a-service vendor revenues are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Default-engine ubiquity: nearly every `docker build` executes on BuildKit under the hood automatically. |
| **Ecosystem, Partnerships & Moats** | Deep Moby/Docker/CNCF distribution, `LLB` IR standard, `SLSA` provenance exporters, and strong rootless design. |
| **Retention, Expansion & Risks** | Extremely high ecosystem embed depth; remote cache cost and daemon CVE hygiene remain primary operational concerns. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `buildkit` strictly as optional `Apache-2.0` `Interop` for container-image repos while keeping Sharbh native builds pure Rust (`srx-xtask`).
* **Zero-lock-in land-and-expand path:** Ship native Sharbh artifacts directly via `srx-xtask` packagers without requiring a container daemon.
* **Boundary messaging:** Enforce `v0.35.2+` (`GHSA-629v-58qm-3gw6`, `GHSA-43mw-2ggh-m759`), prefer rootless daemons, and block unpinned `# syntax=` frontends (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes BuildKit Effective Today

* Powers modern `OCI` image building (`10,499` stars, `Apache-2.0`, `v0.35.2`) with parallel `LLB` DAGs, secret mounts, remote caches, and `SLSA` attestations.

### How Sharbh Outperforms or Uses It

* **Zero daemon for native builds:** Packages Sharbh binaries directly in pure-Rust `srx-xtask` without running `buildkitd`.
* **Advisory floor checks:** Flags `< v0.35.2` daemons missing `GHSA-629v-58qm-3gw6` and `GHSA-43mw-2ggh-m759`.
* **Rootless & secret hygiene:** Prefers rootless mode and flags unsafe `ARG`/`ENV` secrets and unpinned `# syntax=` frontends.

### Structural Weaknesses Sharbh Refuses to Inherit

* Running privileged root build daemons for routine local compilation.
* Accepting untrusted local build contexts on unpatched `< v0.35.2` state-dir code.
* Pulling unpinned remote `# syntax=` frontend images automatically on untrusted PRs.

---

## Primary Sources

* [moby/buildkit Repository (Apache-2.0)](https://github.com/moby/buildkit)
* [BuildKit `v0.35.2` Release Notes](https://github.com/moby/buildkit/releases/tag/v0.35.2)
* [GHSA-629v-58qm-3gw6 Advisory](https://github.com/moby/buildkit/security/advisories/GHSA-629v-58qm-3gw6)
* [GHSA-43mw-2ggh-m759 Advisory](https://github.com/moby/buildkit/security/advisories/GHSA-43mw-2ggh-m759)

---

## Cross-References

* [dive Dossier](../dive/README.md)
* [Skaffold Dossier](../skaffold/README.md)
* [Dagger Dossier](../dagger/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
