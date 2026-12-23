# kind

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/kind](https://github.com/kubernetes-sigs/kind) *(`kind.sigs.k8s.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`sigs.k8s.io/kind`, `go 1.21` floor) Kubernetes IN Docker local/CI cluster tool (`cmd/`, `pkg/`, `images/`, `site/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kind** (`kubernetes-sigs/kind`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/kind` | SPDX `Apache-2.0` | release `v0.33.0` | stars `15,708` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kind create cluster`, `delete`, `load`, `export`, and `build node-image` Go CLI (`cmd/`). |
| **TUI** | None | CLI output only. |
| **Desktop GUI** | None | Headless CLI running cluster nodes as Docker/Podman containers. |
| **IDE** | None | Standard CLI usage inside IDE terminals and CI scripts. |
| **Web** | None | Docs site (`site/`) only; no control-plane web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Graduated from cluster dossier:** Splits `kind` out of the grouped [k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md) entry into its own standalone deep dossier.
* **Digest-pinned node images (`v0.33.0`):** Defaults to `kindest/node:v1.37.0@sha256:a1ed56cfb0e7b93589bdf97c8cd566405a265939e3620fc4f5de89adff580ae5` with pre-built `v1.36.4`, `v1.35.8`, and `v1.34.11` digests.
* **Go compiler vs module floor (`go.mod`):** Declares `go 1.21` strictly as the language minimum while `.go-version` pins the release build compiler.
* **Multi-provider runtime:** Supports `Docker` and rootless `Podman` providers (`KIND_EXPERIMENTAL_PROVIDER=podman`).

---

## Core Concepts and Technical Mechanisms

* **Kubernetes nodes as containers:** Boots multi-node `kubeadm` clusters inside `Docker` or `Podman` containers (`systemd` + `containerd`) with fast CI teardown.
* **Digest-pinned Kubernetes matrix:** Ships exact `sha256` node image digests (`v1.37.0` down to `v1.34.11`) for deterministic CI conformance runs.
* **Local image sideloading (`kind load`):** Copies locally built `OCI` images directly into cluster nodes without running an external registry.
* **Declarative cluster config:** Supports custom `extraPortMappings`, `extraMounts`, `disableDefaultCNI` (for `cilium` tests), and multi-node topologies via `YAML`.
* **Privileged container caveat:** Running `kubeadm` and `containerd` inside containers requires privileged container flags on the host runtime (`Docker`/`Podman`).
* **Why Sharbh uses it as Interop:** Sharbh executes pure-Rust tests natively (`srx-verify`, `srx-sandbox`) and invokes external `kind` (`Apache-2.0`) strictly as optional `Interop` for isolated Kubernetes CI/integration lanes.

```mermaid
flowchart LR
    CI["Sharbh srx-verify (Isolated KUBECONFIG)"] -.->|"Opt-In Test Lane (Apache-2.0)"| Kind["kind v0.33.0"]
    Kind --> Node["kindest/node:v1.37.0 (sha256 Pinned)"]
    Node --> CNI["Optional Cilium / Helm / Flux Tests"]
```

---

## Release Notes and Feature Evolution

* **`v0.33.0` (`2026-08-26`, pushed `2026-12-22`, `15,708` stars, `Apache-2.0`):** Updated default node image to digest-pinned `kindest/node:v1.37.0`, added pre-built `v1.36.4`, `v1.35.8`, and `v1.34.11` images, and shipped dependency updates.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module sigs.k8s.io/kind`, `go 1.21` language floor (compiler pinned in `.go-version`), `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cmd/`, `pkg/`, `images/`, `hack/`, `site/`, `OWNERS`, `SECURITY_CONTACTS`.
* **Key config fields:** `nodes`, `networking.disableDefaultCNI`, `extraMounts`, `extraPortMappings`, `kubeadmConfigPatches`.

---

## Developer Workflow Analysis

1. **Always pin node image digests:** Use the exact `@sha256:...` digest from `v0.33.0` release notes for reproducible CI runs.
2. **Isolate `--kubeconfig`:** Pass a dedicated scratch kubeconfig path so `kind` never merges contexts into the user's production `~/.kube/config`.
3. **Audit `extraMounts`:** Reject untrusted repo `kind` configs mounting host `/` or `~/.ssh` directories into node containers.
4. **Teardown post-test:** Run `kind delete cluster` at the end of integration lanes to reclaim RAM and container storage.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,708` stars and `1,855` forks on `kubernetes-sigs/kind` (`Apache-2.0`), release `v0.33.0`.
* **Cluster boot time and RAM:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Privileged node containers:** `kind` runs Docker-in-Docker style privileged containers with broad kernel capability access on the host engine.
* **Host path `extraMounts` escape:** Accepting an untrusted repo `kind-config.yaml` with `hostPath: /` exposes the entire host filesystem inside cluster pods.
* **Ambient `~/.kube/config` mutation:** By default, `kind create cluster` edits `~/.kube/config` and switches the active context, risking accidental subsequent prod commands.
* **User pain points:** Large `kindest/node` image downloads; host disk/RAM consumption; Docker Desktop/Colima networking port-forward quirks on macOS.

---

## SWOT Analysis

* **Strengths:** Official `kubernetes-sigs` test harness (`15,708` stars, `Apache-2.0`), digest-pinned `v1.34`–`v1.37` images, multi-node parity, and zero-VM Linux CI speed.
* **Weaknesses:** Privileged container requirement; mutates default `~/.kube/config` unless overridden; `extraMounts` host exposure risk; heavy node images.
* **Opportunities:** Premier optional `Apache-2.0` `Interop` cluster target for testing `cilium`, `cert-manager`, `helm`, and `flux` inside isolated Sharbh lanes.
* **Threats:** Competes with single-binary `k3s` and cloud ephemeral preview clusters.

---

## Competitive Positioning and TCO

| Dimension | kind (`v0.33.0`) | Sharbh Sandbox (`srx-sandbox`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go + Docker/Podman privileged | Pure Rust (`Edition 2024`) |
| Image pinning | Digest-pinned `sha256` | Signed local toolchains |
| Kubeconfig default | Merges `~/.kube/config` | Isolated scratch `--kubeconfig` |
| Host mounts | Optional `extraMounts` | Blocked on untrusted configs |
| Role in Sharbh | Optional K8s test `Interop` | First-party execution sandbox |

* **Operational TCO:** Gives Kubernetes repos conformant multi-node CI parity on demand while keeping non-K8s Sharbh workflows light and container-free.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes operator / controller engineer:** Wants fast multi-node `kubeadm` clusters matching upstream `v1.34`–`v1.37` releases for CI testing.
* **Networking / CNI engineer:** Wants `disableDefaultCNI` clusters to test `cilium` policies and Gateway API manifests locally.
* **Security team:** Wants scratch `--kubeconfig` isolation, digest-pinned node images, and reviewed `extraMounts`.
* **Switching costs:** Low; `kind` uses standard Kubernetes manifests and `kubeadm` configs cleanly.

---

## STRIDE Threat Model

| Category | Risk in kind (`v0.33.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Floating node image tag | Pin `@sha256:` image digests |
| **Tampering** | Untrusted `extraMounts` hits host | Review/block host mounts in config |
| **Repudiation** | Ephemeral cluster state disappears | Save `srx-verify` logs in `srx-audit.db` |
| **Information Disclosure** | Context merged into prod kubeconfig | Force isolated scratch `--kubeconfig` |
| **Denial of Service** | Uncleaned clusters exhaust RAM | Auto-teardown after integration lane |
| **Elevation of Privilege** | Privileged node container escape | Prefer rootless Podman / test VM |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Default `~/.kube/config` context swap | Accidental prod command | Critical | Flag policy | Always pass scratch `--kubeconfig` |
| Malicious `extraMounts: /` in PR | Host file exposure | Critical | Config scan | Block broad hostPath mounts |
| Unpinned `kindest/node` image tag | Flaky or tampered CI | High | Digest check | Pin `@sha256:` from `v0.33.0` |
| Orphaned test clusters linger | Host RAM exhaustion | Low | Lane cleanup | Run `kind delete cluster` in finally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes core contributors, operator authors, CNI developers, and CI engineers running ephemeral integration clusters. |
| **Positioning & Messaging** | Markets running local Kubernetes clusters inside Docker (`kind.sigs.k8s.io`, `v0.33.0`) for testing Kubernetes itself under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/kind` (`15,708` stars), Go install, Homebrew, GitHub releases, and official CI actions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` Kubernetes SIG project (`$0`); no commercial SaaS tier. Upstream funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Official Kubernetes upstream standard pull: CNCF projects (`cilium`, `cert-manager`, `argocd`) use `kind` directly in CI. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs` ownership, digest-pinned release parity, `kubeadm` fidelity, and deep CNCF CI adoption. |
| **Retention, Expansion & Risks** | Very strong CI retention; `k3s` competes for edge/lightweight single-binary use cases. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `kind` as optional `Apache-2.0` `Interop` for Kubernetes test lanes without bundling Go or Docker runtimes inside Sharbh core.
* **Zero-lock-in land-and-expand path:** Run everyday pure-Rust checks in `srx-verify` and spin up digest-pinned `kind` clusters only for K8s integration suites.
* **Boundary messaging:** Enforce scratch `--kubeconfig`, pin `@sha256:` digests, and block unreviewed `extraMounts` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes kind Effective Today

* Sets the upstream CI benchmark for multi-node Kubernetes testing (`15,708` stars, `Apache-2.0`, `v0.33.0`) with digest-pinned `v1.34`–`v1.37` node images.

### How Sharbh Outperforms or Uses It

* **Zero default container overhead:** Runs normal Sharbh tests in pure-Rust `srx-sandbox` without touching Docker.
* **Strict kubeconfig isolation:** Passes scratch `--kubeconfig` paths so production `~/.kube/config` stays untouched.
* **Reproducible digest pins:** Records exact `kindest/node` `sha256` digests inside `srx-audit.db` lane receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mutating the user's primary `~/.kube/config` current context silently.
* Mounting unreviewed host paths via `extraMounts` into privileged containers.
* Running heavy multi-node Docker clusters for non-Kubernetes builds.

---

## Primary Sources

* [kubernetes-sigs/kind Repository (Apache-2.0)](https://github.com/kubernetes-sigs/kind)
* [kind Official Website](https://kind.sigs.k8s.io/)
* [kind `v0.33.0` Release Notes](https://github.com/kubernetes-sigs/kind/releases/tag/v0.33.0)

---

## Cross-References

* [Cluster Dossier: k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [K3s Dossier](../k3s/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Colima Dossier](../colima/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
