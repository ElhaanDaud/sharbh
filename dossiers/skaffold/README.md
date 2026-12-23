# Skaffold

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [GoogleContainerTools/skaffold](https://github.com/GoogleContainerTools/skaffold) *(`skaffold.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) continuous Kubernetes build, test, and deploy CLI (`cmd/`, `pkg/`, `proto/`, `integration/`, `examples/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Skaffold** (`GoogleContainerTools/skaffold`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GoogleContainerTools/skaffold` | SPDX `Apache-2.0` | release `v2.26.0` | stars `15,936` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `skaffold dev`, `run`, `build`, `render`, `verify`, `debug`, and `diagnose` Go CLI (`cmd/`). |
| **TUI** | None | Streaming stdout logs and build progress only. |
| **Desktop GUI** | None | Headless CLI; commonly driven by Cloud Code IDE extensions. |
| **IDE** | Partial | Widely integrated with Cloud Code extensions via `skaffold.yaml` and gRPC `proto/` API. |
| **Web** | None | Docs site only; no built-in web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Pinned `go-containerregistry` deadlock fix (`go.mod`):** Replaces `go-containerregistry` with `v0.21.4` to avoid a limiter deadlock.
* **Windows watcher exclusion (`go.mod`):** Explicitly excludes `karrick/godirwalk v1.17.0` (`#70`) and pins `shellescape v1.4.2` and `mergo v0.3.16`.
* **Build/deploy `custom` hooks:** `skaffold.yaml` supports `build.artifacts[].custom` and lifecycle hooks executing arbitrary local shell commands.
* **Offline rendering (`skaffold render`):** Renders hydrated Kubernetes manifests locally with digest tags without applying to live clusters.

---

## Core Concepts and Technical Mechanisms

* **Single `skaffold.yaml` pipeline:** Unifies `build` (`Docker`, `Buildpacks`, `Jib`, `Ko`), `test` (`structure-tests`), `render` (`Helm`, `Kustomize`), and `deploy` (`kubectl`, `Helm`) into one config.
* **Continuous `skaffold dev` loop:** Watches source trees, rebuilds changed images, syncs hot files into pods, and streams aggregated container logs.
* **Deterministic image tagging:** Tags images by `gitCommit`, `sha256`, or `inputDigest` to avoid mutable `:latest` drift inside `Kubernetes`.
* **Offline `render` & `verify` stages:** Generates final `YAML` manifests (`skaffold render`) cleanly before committing or running `GitOps` syncs.
* **Hook & registry credential risk:** `custom` builders, lifecycle hooks, and ambient `DOCKER_CONFIG` / `KUBECONFIG` carry host-execution and cluster-write blast radius.
* **Why Sharbh uses it as Interop:** Sharbh keeps local builds and checks fast in pure-Rust `srx-xtask` / `srx-verify` and invokes external `skaffold` (`Apache-2.0`) strictly as optional `Interop` inside `srx-sandbox` with local context locks and hook review.

```mermaid
flowchart LR
    Repo["Target Repo (skaffold.yaml)"] --> Gate["Review custom / hooks + Context Lock"]
    Gate -.->|"Optional Interop (Apache-2.0)"| Skaf["Skaffold v2.26.0"]
    Skaf --> Local["Local Dev Cluster (kind / k3s)"]
```

---

## Release Notes and Feature Evolution

* **`v2.26.0` (`2026-12-11`, pushed `2026-12-21`, `15,939` stars, `Apache-2.0`):** Latest `v2` release (`go 1.27.5`) shipping cross-platform Linux/macOS/Windows binaries with pinned `go-containerregistry v0.21.4` and `shellescape v1.4.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/GoogleContainerTools/skaffold/v2`, `go 1.27.5`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cmd/`, `pkg/`, `proto/`, `fs/`, `integration/`, `KEYS`, `SECURITY.md`, `deprecation-policy.md`.
* **Pipeline schema:** `skaffold.yaml` (`build`, `test`, `manifests`, `deploy`, `verify`, `profiles`).

---

## Developer Workflow Analysis

1. **Prefer `skaffold render` offline:** Render and inspect final manifests before allowing cluster applies (`skaffold run` / `dev`).
2. **Audit `custom` builders and hooks:** Require human approval before executing arbitrary shell commands inside `skaffold.yaml` on untrusted repos.
3. **Restrict to local dev contexts:** Pin `--kube-context` to local `kind`/`k3s`/`colima` clusters so commands never touch production.
4. **Verify release provenance:** Check `KEYS` signatures and checksums on downloaded binaries rather than blindly piping `curl`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,939` stars and `1,717` forks on `GoogleContainerTools/skaffold` (`Apache-2.0`), release `v2.26.0`.
* **Rebuild and sync timings:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary host execution (`custom` / `hooks`):** Opening an untrusted repo and running `skaffold dev` executes arbitrary local shell commands with user credentials.
* **Registry & `KUBECONFIG` blast radius:** Combines image push creds (`DOCKER_CONFIG`) with live cluster apply rights (`KUBECONFIG`).
* **Release install curl patterns:** Release notes publish `curl` + `sudo mv` commands without inline hash verification snippets in the header (verify via `KEYS`/checksums).
* **User pain points:** Complex `skaffold.yaml` schema migrations (`v1 -> v2`); heavy Docker build CPU/RAM tax; Cloud Code coupling perception.

---

## SWOT Analysis

* **Strengths:** Mature Google-backed Kubernetes workflow CLI (`15,939` stars, `Apache-2.0`), multi-builder support, deterministic digest tags, and clean `skaffold render`.
* **Weaknesses:** Arbitrary `custom`/lifecycle shell hooks; combined registry + cluster credential scope; Go + multi-tool dependency sprawl.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion for repos already shipping `skaffold.yaml` alongside `kind` or `k3s`.
* **Threats:** Competes with `tilt`, `dagger`, `devspace`, and pure-Rust local workflows.

---

## Competitive Positioning and TCO

| Dimension | Skaffold (`v2.26.0`) | Sharbh Build Lane (`srx-xtask` / `srx-verify`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.5`) CLI | Pure Rust (`Edition 2024`) |
| Config format | `skaffold.yaml` (`v2`) | Typed Rust modules |
| Custom shell hooks | Allowed in YAML | Gated inside `srx-sandbox` |
| Cluster target | Ambient `KUBECONFIG` | Local dev context allowlist |
| Role in Sharbh | Optional K8s dev `Interop` | First-party build automation |

* **Operational TCO:** Lets existing `skaffold.yaml` repos keep inner-loop automation while blocking unreviewed hooks and prod-cluster accidents.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Microservice / Kubernetes engineer:** Wants one command combining container build, digest tagging, manifest render, and local deploy.
* **CI maintainer:** Wants identical `skaffold.yaml` profiles driving `render`, `verify`, and multi-env deploys.
* **Security engineer:** Wants reviewed `custom` hooks, pinned local contexts, and verified binary checksums.
* **Switching costs:** Medium for repos using custom `skaffold.yaml` profiles; zero for Sharbh core because Skaffold remains optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Skaffold (`v2.26.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unverified downloaded binary | Verify `KEYS` + SHA-256 checksums |
| **Tampering** | Untrusted `custom` build hook | Review + human gate before run |
| **Repudiation** | Unlogged manual `skaffold run` | Save receipts in `srx-audit.db` |
| **Information Disclosure** | Ambient cloud creds in build args | Scrub unrelated env in `srx-sandbox` |
| **Denial of Service** | Parallel builds exhaust laptop RAM | Enforce local resource budget |
| **Elevation of Privilege** | Apply hits prod `KUBECONFIG` | Lock to local dev context list |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `skaffold run` hits prod context | Cluster outage | Critical | Context lock | Refuse non-local `--kube-context` |
| Malicious `custom` hook executes | Host compromise | Critical | YAML scan + gate | Require human approval first |
| Unverified `curl` + `sudo mv` | Supply-chain risk | High | Install policy | Verify SHA-256 + `KEYS` signature |
| Build leaks secret via env arg | Credential exposure | High | Env scrub | Allowlist explicit build args |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, Google Cloud/GKE users, and platform teams automating container build-render-deploy loops. |
| **Positioning & Messaging** | Markets easy, repeatable Kubernetes development (`skaffold.dev`, `v2.26.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `GoogleContainerTools/skaffold` (`15,939` stars), GCS release binaries, Homebrew, Cloud SDK, and Cloud Code IDE plugins. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI (`$0`); zero standalone commercial SKU. Indirect Cloud Code / GKE revenue attribution is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ecosystem pull via Google Cloud Code IDE integration and `skaffold.yaml` templates shared across microservice repos. |
| **Ecosystem, Partnerships & Moats** | Broad builder catalog (`Buildpacks`/`Jib`/`Ko`), deterministic tagging, `proto/` API, and GCP ecosystem backing. |
| **Retention, Expansion & Risks** | Solid `skaffold.yaml` stickiness; competes heavily with `tilt`, `helm` workflows, and `dagger`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `skaffold render` and `skaffold dev` as optional `Apache-2.0` `Interop` without bundling Go/Docker deps in Sharbh core.
* **Zero-lock-in land-and-expand path:** Run everyday local checks in pure-Rust `srx-verify` and invoke Skaffold strictly for repos shipping `skaffold.yaml`.
* **Boundary messaging:** Lock `--kube-context` to local dev clusters, gate `custom` hooks, and verify binary signatures against `KEYS` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Skaffold Effective Today

* Unifies Kubernetes build, digest tagging, render, and deploy (`15,939` stars, `Apache-2.0`, `v2.26.0`) across multiple builders (`Docker`, `Jib`, `Ko`, `Buildpacks`).

### How Sharbh Outperforms or Uses It

* **Zero local bloat default:** Keeps non-Kubernetes builds in fast pure-Rust `srx-xtask` / `srx-verify`.
* **Context-locked `Interop`:** Blocks non-local `KUBECONFIG` targets so dev loops cannot mutate production clusters.
* **Hook safety gate:** Requires operator review before running `skaffold.yaml` `custom` builders or lifecycle shell hooks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing unreviewed YAML `custom` build hooks with ambient developer credentials.
* Combining registry push tokens and production cluster credentials in local loops.
* Recommending unverified `curl` + `sudo mv` binary installs without checksum checks.

---

## Primary Sources

* [GoogleContainerTools/skaffold Repository (Apache-2.0)](https://github.com/GoogleContainerTools/skaffold)
* [Skaffold Official Website](https://skaffold.dev/)
* [Skaffold `v2.26.0` Release Notes](https://github.com/GoogleContainerTools/skaffold/releases/tag/v2.26.0)

---

## Cross-References

* [Tilt Dossier](../tilt/README.md)
* [kind Dossier](../kind/README.md)
* [Kustomize Dossier](../kustomize/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
