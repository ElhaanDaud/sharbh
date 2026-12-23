# K3s

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k3s-io/k3s](https://github.com/k3s-io/k3s) *(`k3s.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) CNCF-sandbox lightweight single-binary Kubernetes distribution (`cmd/`, `manifests/`, `package/`, `k3s-rootless.service`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **K3s** (`k3s-io/k3s`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k3s-io/k3s` | SPDX `Apache-2.0` | release `v1.37.4+k3s1` | stars `34,793` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single `k3s` Go binary embedding server, agent, `kubectl`, `ctr`, and `crictl` symlinks. |
| **TUI** | None | Headless daemon and systemd units (`k3s.service`, `k3s-rootless.service`). |
| **Desktop GUI** | None | No desktop client; commonly paired with local VM tools (`colima`) or cluster UIs. |
| **IDE** | Partial | Root repo ships `.agents/`, `.clomonitor.yml`, and `BUILDING.md`. |
| **Web** | None | No built-in web dashboard. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `rancher/k3s` redirects cleanly to `k3s-io/k3s` on GitHub.
* **Patched upstream fork pins (`go.mod`):** Replaces `containerd/v2` (`v2.3.8-k3s1`), `kube-router/v2` (`v2.12.1-k3s1`), `cri-dockerd` (`v0.4.11-k3s1`), and `cadvisor/lib` (`v0.61.0-k3s1`) under `go 1.27.5`.
* **Rootless unit shipped:** Includes `k3s-rootless.service` alongside privileged `k3s.service` and verified `install.sh.sha256sum`.
* **December 2026 Kubernetes track:** `v1.37.4+k3s1` bumps Kubernetes to `v1.37.4` with packaged component updates (`#15090`) and `2026-12` backports (`#15148`).

---

## Core Concepts and Technical Mechanisms

* **Single-binary Kubernetes distribution:** Packages API server, controller manager, scheduler, kubelet, kube-proxy, `containerd`, Flannel/kube-router, and CoreDNS into one binary.
* **SQLite or embedded etcd backing:** Uses lightweight SQLite (via Kine) for single-node edge/dev clusters and optional embedded etcd for HA clusters.
* **Auto-deploying manifests directory:** Applies YAML and Helm charts placed in `/var/lib/rancher/k3s/server/manifests/` automatically during reconciliation.
* **Edge, IoT, CI, and dev footprint:** Cuts legacy cloud-provider code paths to fit constrained ARM/x86 nodes and fast ephemeral CI runners.
* **Checksum-verified installer:** Publishes `install.sh.sha256sum` plus `channel.yaml` release tracks (`GOVERNANCE.md`, `ROADMAP.md`, `DCO`).
* **Why Sharbh uses it as Interop:** Sharbh executes pure-Rust builds and `WASI 0.3` sandboxes natively, invoking external `k3s` (`Apache-2.0`) strictly as optional `Interop` when projects require a real local Kubernetes cluster.

```mermaid
flowchart LR
    Test["Sharbh Integration Lane (srx-verify)"] -.->|"Opt-In Isolated KUBECONFIG"| K3s["k3s v1.37.4+k3s1 (Apache-2.0)"]
    K3s --> Runtime["containerd v2.3.8-k3s1 + SQLite"]
    K3s --> Rootless["Rootless Mode Preferred"]
```

---

## Release Notes and Feature Evolution

* **`v1.37.4+k3s1` (`2026-12-16`, pushed `2026-12-22`, `34,793` stars, `Apache-2.0`):** Updates Kubernetes to `v1.37.4`, bumps `k3s-io` images (`#15124`, `#15136`), packaged components (`#15090`), `k3s-io/kubernetes` Go references (`#15132`), and `2026-12` backports (`#15148`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/k3s-io/k3s`, `go 1.27.5`, `LICENSE` (`Apache-2.0`).
* **Service and packaging files:** `k3s.service`, `k3s-rootless.service`, `manifests/`, `channel.yaml`, `install.sh.sha256sum`.
* **Governance docs:** `.agents/`, `.clomonitor.yml`, `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS`, `ROADMAP.md`.

---

## Developer Workflow Analysis

1. **Prefer rootless mode for local dev:** Use `k3s-rootless.service` inside dedicated test VMs or Linux hosts rather than root host daemons when possible.
2. **Isolate test `KUBECONFIG`:** Point ephemeral CI/dev runs at a scratch kubeconfig file rather than the user's primary cluster credentials.
3. **Verify installer checksums:** Check `install.sh.sha256sum` and binary hashes before running `k3s` setup scripts.
4. **Stay on current `k3s1` track:** Track `v1.37.4+k3s1` or newer supported branches to pick up Kubernetes CVEs and `2026-12` backports.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `34,793` stars and `2,840` forks on `k3s-io/k3s` (`Apache-2.0`), release `v1.37.4+k3s1`.
* **Idle RAM and boot timing:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Privileged host daemon risk:** Standard `k3s.service` runs as root with full container runtime privileges and host networking access.
* **Custom forked components (`go.mod`):** Maintaining `-k3s1` forks of `kubernetes`, `containerd`, `kube-router`, and `cri-dockerd` couples CVE response to K3s release cadence.
* **Default packaged add-ons:** Bundled Traefik/CoreDNS/ServiceLB add-ons widen exposed surface if left unconfigured on public-facing interfaces.
* **User pain points:** Linux-only native daemon (macOS/Windows need VMs like `colima`); rootless cgroup v2 setup quirks; auto-deployed manifest surprises on upgrades.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`34,793` stars, `Apache-2.0`), single-binary simplicity, CNCF sandbox stewardship, `k3s-rootless.service`, and timely `v1.37.4+k3s1` Kubernetes tracking.
* **Weaknesses:** Linux-only native runtime; root-daemon default privilege; custom `-k3s1` fork maintenance surface across Kubernetes and `containerd`.
* **Opportunities:** Ideal optional `Apache-2.0` `Interop` test cluster backend for validating `helm`, `flux`, `argocd`, and `tilt` workflows inside isolated CI lanes.
* **Threats:** Competes with `kind`, `minikube`, and desktop VM stacks (`colima`) for developer laptops, plus managed cloud Kubernetes for production.

---

## Competitive Positioning and TCO

| Dimension | K3s (`v1.37.4+k3s1`) | Sharbh Sandbox (`srx-sandbox`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`1.27.5`) + `containerd` | Pure Rust (`Edition 2024`) + OS/WASI |
| Platform | Linux native (VM on macOS/Win) | Cross-platform native |
| Backing store | SQLite/Kine or embedded etcd | Embedded local SQLite (`srx-audit.db`) |
| Privilege default | Root systemd unit (rootless opt) | Least-privilege sandbox default |
| Role in Sharbh | Optional K8s target `Interop` | First-party execution sandbox |

* **Operational TCO:** Gives cloud-native repos a lightweight conformant Kubernetes target without forcing Kubernetes overhead onto non-K8s Sharbh users.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge / IoT platform operator:** Wants conformant Kubernetes packaged in one small binary with SQLite state for constrained hardware.
* **CI / backend engineer:** Wants fast ephemeral Kubernetes clusters to test Helm charts, Operators, and GitOps manifests before merging.
* **Security team:** Wants verified `install.sh.sha256sum` installs, rootless isolation where feasible, and scratch `KUBECONFIG` separation.
* **Switching costs:** Low for standard Kubernetes API workloads; medium when relying on K3s-specific packaged add-ons or auto-manifest directories.

---

## STRIDE Threat Model

| Category | Risk in K3s (`v1.37.4+k3s1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Shared node token or unverified script | Verify `install.sh.sha256sum` + mTLS |
| **Tampering** | Auto-manifest drop-in mutates cluster | Keep manifest dir read-only in tests |
| **Repudiation** | Ephemeral cluster logs lost on teardown | Save test receipts in `srx-audit.db` |
| **Information Disclosure** | Host kubeconfig mixed with prod config | Use isolated scratch `KUBECONFIG` |
| **Denial of Service** | Control plane competes for dev RAM | Opt-in only; stop cluster post-test |
| **Elevation of Privilege** | Default root `k3s.service` daemon | Prefer rootless or isolated VM runner |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Root `k3s` run on dev host directly | Broad host exposure | High | Mode check | Prefer rootless or VM (`colima`) |
| Unpatched `< v1.37.4+k3s1` | Known K8s CVEs | High | Version probe | Pin `v1.37.4+k3s1+` patch floor |
| `install.sh` piped unverified | Supply-chain risk | Critical | Checksum check | Verify `install.sh.sha256sum` first |
| Test overwrites prod `KUBECONFIG` | Accidental outage | Critical | Path isolation | Require scratch `KUBECONFIG` path |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge/IoT teams, homelab builders, CI/CD engineers, and enterprises running lightweight Kubernetes outside hyperscalers. |
| **Positioning & Messaging** | Markets lightweight certified Kubernetes (`k3s.io`, `v1.37.4+k3s1`) packaged in one binary under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `k3s-io/k3s` (`34,793` stars), checksummed install script, GitHub releases, Rancher/SUSE tooling, and Docker/k3d. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` binary (`$0`). Commercial Rancher/SUSE enterprise support revenue and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up OSS momentum: single-command install powers CI, homelabs, and edge POCs, expanding into enterprise fleet management. |
| **Ecosystem, Partnerships & Moats** | CNCF stewardship, `34,793`-star brand, SUSE/Rancher backing, ARM/edge footprint, and tight `k3d` developer synergy. |
| **Retention, Expansion & Risks** | High edge/CI adoption; `kind` and cloud clusters compete on developer laptops and production scale-out. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `k3s` as optional `Apache-2.0` `Interop` for testing Kubernetes manifests without bundling container runtimes in Sharbh core.
* **Zero-lock-in land-and-expand path:** Run fast local checks in pure-Rust `srx-sandbox` and spin up isolated `k3s` test targets strictly on demand.
* **Boundary messaging:** Prefer rootless/VM modes, verify `install.sh.sha256sum`, isolate scratch `KUBECONFIG` paths, and require `v1.37.4+k3s1+` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes K3s Effective Today

* Makes certified Kubernetes portable (`34,793` stars, `Apache-2.0`, `v1.37.4+k3s1`) with single-binary packaging, SQLite mode, rootless systemd support, and rapid Kubernetes tracking.

### How Sharbh Outperforms or Uses It

* **Zero cluster overhead by default:** Keeps non-Kubernetes builds inside lightweight pure-Rust `srx-sandbox`.
* **Isolated test harness:** Targets ephemeral `k3s` clusters via scratch `KUBECONFIG` files so production credentials stay untouched.
* **Supply-chain hygiene:** Verifies checksums and tracks current `k3s1` security backports inside test receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a privileged root Linux daemon for ordinary developer tasks.
* Piping unverified remote install scripts inside automated setups.
* Carrying forked `kubernetes`/`containerd` Go dependencies inside Sharbh's core workspace.

---

## Primary Sources

* [k3s-io/k3s Repository (Apache-2.0)](https://github.com/k3s-io/k3s)
* [K3s Official Website](https://k3s.io)
* [K3s `v1.37.4+k3s1` Release Notes](https://github.com/k3s-io/k3s/releases/tag/v1.37.4%2Bk3s1)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [Tilt Dossier](../tilt/README.md)
* [Colima Dossier](../colima/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
