# Tilt

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [tilt-dev/tilt](https://github.com/tilt-dev/tilt) *(`tilt.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `NOTICE`)
* **Language / Stack:** **Go** (`go 1.27.0`) + **TypeScript/React** (`web/`) + **Starlark** (`Tiltfile`) Kubernetes inner-loop dev orchestrator
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Tilt** (`tilt-dev/tilt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tilt-dev/tilt` | SPDX `Apache-2.0` | release `v0.38.0` | stars `10,172` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tilt up`, `tilt ci`, `tilt down`, `tilt logs`, and `tilt dump` Go CLI (`cmd/`). |
| **TUI** | Partial | Legacy terminal mode replaced largely by the local web UI; stream logs remain accessible via CLI. |
| **Desktop GUI** | None | Localhost web server (`web/`) rather than native desktop app. |
| **IDE** | Partial | Widely used alongside Starlark editor extensions and repo `Tiltfile` manifests (`argocd` ships one). |
| **Web** | Full | Real-time resource DAG, build/log stream console, and manual trigger buttons (`v0.38.0` added Light mode). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `windmilleng/tilt` redirects cleanly to `tilt-dev/tilt` on GitHub.
* **Legacy analytics removed (`v0.38.0`):** Commit `#6896` removed old analytics code alongside adding Light mode (`#6765`) and updating `cross-spawn` (`#6889`) and `containerd/v2` (`#6880`).
* **Compose & Docker deps (`go.mod`):** Pulls `compose-spec/compose-go/v2` (`v2.10.1`), `docker/cli` (`v29.5.3+incompatible`), and `fsnotify/fsevents` (`v0.2.0`) under `go 1.27.0`.
* **Local `local_resource` exec:** `Tiltfile` Starlark scripts can execute arbitrary host shell commands during `tilt up`.

---

## Core Concepts and Technical Mechanisms

* **Code-defined dev environment (`Tiltfile`):** Uses Starlark scripts to declare Docker builds, Compose stacks, Helm/Kustomize manifests, live-update sync rules, and dependencies.
* **Kubernetes inner-loop automation:** Watches filesystem changes, rebuilds or hot-syncs container files, reapplies manifests, and streams unified logs in one browser pane.
* **Manual & CI modes (`tilt ci`):** Supports both continuous local development and one-shot readiness checks in CI pipelines.
* **Type-safe Go/TS bridge (`tygo.yaml`):** Generates TypeScript API definitions directly from Go structs for `web/`.
* **Host exec risk in `Tiltfile`:** `local_resource` and Starlark extensions can run arbitrary commands with developer credentials if opened on an untrusted repo.
* **Why Sharbh uses it as Interop:** Sharbh keeps its own task DAGs pure Rust (`srx-xtask`, `srxd`) and invokes external `tilt` (`Apache-2.0`) strictly as optional `Interop` for repos that already ship a `Tiltfile`.

```mermaid
flowchart LR
    Repo["Target Repo (Tiltfile)"] --> Gate["Human Review (local_resource)"]
    Gate -.->|"Sandboxed Interop"| Tilt["Tilt v0.38.0 (Apache-2.0)"]
    Tilt --> K8s["Local Dev Cluster (k3s / kind)"]
```

---

## Release Notes and Feature Evolution

* **`v0.38.0` (`2026-12-05`, pushed `2026-12-21`, `10,172` stars, `Apache-2.0`):** Added Light mode (`#6765`), removed old analytics code (`#6896`), bumped `cross-spawn` to `6.0.10` in `/web` (`#6889`), and updated `github.com/containerd/containerd/v2` (`#6880`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/tilt-dev/tilt`, `go 1.27.0`, `LICENSE` (`Apache-2.0`), `NOTICE`.
* **Repo layout:** `cmd/`, `internal/`, `pkg/`, `web/`, `integration/`, `tygo.yaml`, `SECURITY.md`.
* **Release automation:** `.goreleaser.yml`, `.circleci/`, `.golangci.yml`.

---

## Developer Workflow Analysis

1. **Review `Tiltfile` before running:** Inspect `local_resource`, `load_dynamic`, and remote `tilt-extensions` references before launching `tilt up`.
2. **Pin local cluster context:** Require an explicit local dev cluster context (`k3s`, `kind`, `colima`) so Tilt never mutates production clusters.
3. **Human gate on untrusted repos:** Block auto-running `tilt up` or `tilt ci` on unreviewed pull requests.
4. **Loopback web binding:** Keep Tilt's local HTTP UI bound strictly to `127.0.0.1`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,172` stars and `430` forks on `tilt-dev/tilt` (`Apache-2.0`), release `v0.38.0`.
* **Live-update loop latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary host execution (`local_resource`):** Starlark `Tiltfile` hooks execute arbitrary commands as the local user outside containers.
* **Remote extension loading:** External `tilt-extensions` fetched from Git URLs create supply-chain exposure unless pinned to commit SHAs.
* **Docker socket and cluster credentials:** Tilt combines local Docker/containerd access with ambient `KUBECONFIG`, magnifying blast radius on compromised repos.
* **User pain points:** High laptop RAM/CPU overhead when paired with local Kubernetes; maintenance pace slowed post-acquisition; Starlark debugging complexity.

---

## SWOT Analysis

* **Strengths:** Mature Kubernetes microservice inner-loop UX (`10,172` stars, `Apache-2.0`), Starlark `Tiltfile` flexibility, live container file sync, and analytics removal in `v0.38.0`.
* **Weaknesses:** Arbitrary `local_resource` host execution; Docker socket + `KUBECONFIG` blast radius; Node/Go/React maintenance footprint (`web/`).
* **Opportunities:** Clean `Apache-2.0` `Interop` target for microservice repos adopting `Tiltfile` workflows alongside local `k3s` clusters.
* **Threats:** Competes with `dagger`, `devspace`, Skaffold, and lighter pure-Docker Compose or native ADE workflows.

---

## Competitive Positioning and TCO

| Dimension | Tilt (`v0.38.0`) | Sharbh Task Runner (`srx-xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`1.27.0`) + React + Starlark | Pure Rust (`Edition 2024`) |
| Config language | Starlark (`Tiltfile`) | Typed Rust + declarative YAML |
| Host exec guard | Full user shell access | `srx-sandbox` + human gate |
| Cluster safety | Ambient `KUBECONFIG` | Local dev context allowlist |
| Role in Sharbh | Optional K8s dev `Interop` | First-party build orchestration |

* **Operational TCO:** Lets existing `Tiltfile` repos keep live-update loops while blocking arbitrary host exec and accidental prod-cluster applies.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Microservice engineer:** Wants fast edit-sync-verify cycles across many Kubernetes services with unified logs in one screen.
* **Platform engineer:** Wants standardized `Tiltfile` dev environments shared across laptops and CI (`tilt ci`).
* **Security team:** Wants remote extensions pinned, `local_resource` hooks reviewed, and production `KUBECONFIG` contexts blocked.
* **Switching costs:** Medium for repos with custom Starlark `Tiltfile` libraries; zero for Sharbh core because Tilt stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Tilt (`v0.38.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Remote unpinned `tilt-extensions` | Require pinned commit SHA |
| **Tampering** | Untrusted `Tiltfile` runs `local_resource` | Review + human gate before `tilt up` |
| **Repudiation** | Unlogged local container rebuilds | Record command + digest in `srx-audit.db` |
| **Information Disclosure** | Ambient env leaked into build args | Scrub unrelated cloud creds in sandbox |
| **Denial of Service** | Parallel image builds exhaust RAM | Enforce local resource budget |
| **Elevation of Privilege** | Raw Docker socket + prod `KUBECONFIG` | Allowlist local dev cluster contexts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `tilt up` runs against prod context | Cluster disruption | Critical | Context allowlist | Refuse non-local K8s contexts |
| Malicious `local_resource` executes | Host compromise | Critical | Static scan + gate | Require review before running `Tiltfile` |
| Outdated `/web` `cross-spawn` | Build-time vuln | Medium | Version check | Require `v0.38.0+` release floor |
| Unbounded Docker build cache growth | Disk exhaustion | Low | Disk probe | Report budget + manual prune hint |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Microservice engineering teams and platform groups developing multi-container Kubernetes apps locally. |
| **Positioning & Messaging** | Markets dev environments as code (`tilt.dev`, `v0.38.0`) for fast multi-service Kubernetes inner loops under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `tilt-dev/tilt` (`10,172` stars), Homebrew, Scoop, Docker, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` binary (`$0`); legacy analytics removed in `v0.38.0`. Post-acquisition commercial ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption: one platform engineer authors a shared `Tiltfile` and teammates launch the whole stack with `tilt up`. |
| **Ecosystem, Partnerships & Moats** | Starlark `Tiltfile` standard, `tilt-extensions` catalog, `argocd` internal dogfooding, and `tilt ci` integration. |
| **Retention, Expansion & Risks** | Good team-level `Tiltfile` stickiness; slower feature velocity and laptop RAM weight challenge expansion. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `tilt` as optional `Apache-2.0` `Interop` for repos shipping `Tiltfile` without embedding Go/React/Docker deps in Sharbh core.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's native build and verification loops lightweight in pure-Rust `srx-xtask`, falling back to `tilt` only when needed.
* **Boundary messaging:** Require `v0.38.0+` (analytics removed), restrict `KUBECONFIG` to local dev clusters, and gate `local_resource` Starlark execution (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Tilt Effective Today

* Simplifies multi-service Kubernetes inner loops (`10,172` stars, `Apache-2.0`, `v0.38.0`) with Starlark `Tiltfile` graphs, live container sync, Light mode, and analytics removal.

### How Sharbh Outperforms or Uses It

* **Zero-bloat default:** Runs native Sharbh checks in pure Rust without launching a local K8s controller or web server unless the repo needs Tilt.
* **Local-context guardrails:** Blocks non-local `KUBECONFIG` targets so inner-loop commands cannot touch production clusters.
* **Untrusted `Tiltfile` gating:** Requires explicit operator approval before running arbitrary `local_resource` host commands.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing unreviewed Starlark `local_resource` hooks with ambient developer credentials.
* Bundling Go, Docker CLI, and React web dashboards inside Sharbh's core workspace.
* Allowing unpinned remote extension scripts inside repeatable dev environments.

---

## Primary Sources

* [tilt-dev/tilt Repository (Apache-2.0)](https://github.com/tilt-dev/tilt)
* [Tilt Official Website](https://tilt.dev/)
* [Tilt `v0.38.0` Release Notes](https://github.com/tilt-dev/tilt/releases/tag/v0.38.0)

---

## Cross-References

* [Argo CD Dossier](../argocd/README.md)
* [K3s Dossier](../k3s/README.md)
* [Dagger Dossier](../dagger/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
