# nerdctl

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [containerd/nerdctl](https://github.com/containerd/nerdctl)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.11`) Docker-compatible CLI for `containerd` (`cmd/`, `docs/`, `examples/`, `extras/`, `mod/`, `pkg/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **nerdctl** (`containerd/nerdctl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/nerdctl` | SPDX `Apache-2.0` | release `v2.4.5` | stars `10,517` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nerdctl` Docker-compatible CLI for `containerd` (`run`, `build`, `compose`, `image`, `network`, `volume`, `namespace`, `ipfs`). |
| **TUI** | None | Streaming stdout logs and `stats` tables only. |
| **Desktop GUI** | None | Headless CLI; bundled inside third-party GUIs such as Rancher Desktop. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimal vs. Full release bundles (`v2.4.5`):** `nerdctl-2.4.5-linux-amd64.tar.gz` ships `nerdctl`, `containerd-rootless-setuptool.sh`, and `containerd-rootless.sh`; the `nerdctl-full` archive adds `buildctl`, `buildg`, `containerd`, `runc`, and `CNI` plugins.
* **Go supply-chain confinement (`go.mod`):** Uses `//gomodjail:confined` and `//gosocialcheck:trusted` annotations to bound dependency trust in `go.mod`.
* **Containerd compatibility:** Targets `containerd v1.7` or later; `v2.4.5` updates `containerd` to `2.4.4` and `runc` to `1.6.1` (`#5423`).
* **Namespace scoping:** `--namespace` (`-n`, for example `k8s.io` vs. `default`) isolates container views inside one `containerd` daemon.

---

## Core Concepts and Technical Mechanisms

* **Docker-compatible `containerd` CLI (`cmd/`):** Maps familiar container flags directly onto `containerd/v2` (`v2.4.4`) and `runc` (`1.6.1`) without running a Docker daemon.
* **Native namespace isolation (`--namespace`):** Separates Kubernetes pods (`k8s.io`), local dev containers (`default`), and agent sandboxes cleanly inside one runtime.
* **Built-in Compose orchestration (`nerdctl compose`):** Parses Compose files for multi-container local stacks without requiring a separate Python or Docker plugin.
* **Rootless execution scripts (`extras/`):** `containerd-rootless-setuptool.sh` and `containerd-rootless.sh` run `containerd` inside unprivileged Linux user namespaces.
* **Lazy pulling (`eStargz` / `SOCI`):** Streams image layers on demand via `accelerated-container-image` (`v1.4.5`), reducing cold-start pull times for large images.
* **Encrypted images (`OCIcrypt`):** Supports decrypting OCI image layers at pull time for regulated workloads.
* **P2P image distribution (`IPFS`):** Allows pulling and pushing OCI images over IPFS content addressing for decentralized or local caching.
* **BuildKit integration (`buildctl`, `buildg`):** Delegates `nerdctl build` to external `buildctl` and pairs with `buildg` in full release tarballs for interactive Dockerfile debugging.
* **Module confinement metadata (`go.mod`):** Marks root module `//gomodjail:confined` while tagging external OS/runtime dependencies explicitly with `//gomodjail:unconfined`.
* **Why Sharbh uses it as Interop:** Sharbh defaults to native Rust `srx-sandbox` (`Landlock`, `seccomp`, microVMs) inside `srxd`, invoking rootless `nerdctl` (`Apache-2.0`) only as an optional external `SandboxProvider` target gated by `srx-policy` (`ADR-0008`).

```mermaid
flowchart LR
    Sbx["Sharbh srx-sandbox (Default Native Rust)"] -.->|"Optional Rootless Interop"| CLI["nerdctl v2.4.5 (Apache-2.0, --namespace)"]
    CLI --> Ctrd["containerd v2.4.4 + runc 1.6.1"]
    Ctrd --> OCI["OCI / eStargz / OCIcrypt / IPFS Layers"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.5` (`2026-12-23`, pushed `2026-12-23`, `10,517` stars, `855` forks, `Apache-2.0`):** Cherry-picked PR `#5425` updating bundled `containerd` to `2.4.4` and `runc` to `1.6.1` (`#5423`).
* **`v2.4.4` (`2026-12-15`) and `v2.4.3` (`2026-12-04`):** Rapid December `2026` maintenance cadence on the `release/2.4` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/containerd/nerdctl/v2`, `go 1.26.11`, `containerd/v2 v2.4.4`, `containerd/api v1.12.0`, `cgroups/v3 v3.1.3`, `continuity v0.5.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `cmd/`, `Dockerfile.d/`, `docs/`, `examples/`, `extras/`, `hack/`, `mod/`, `pkg/`.
* **Configuration surface:** TOML config (`nerdctl.toml`) selecting `namespace`, `address`, `snapshotter` (`overlayfs`, `stargz`), `cgroup_manager`, and `hosts_dir`.
* **Keybindings:** None (CLI-only workflow).

---

## Developer Workflow Analysis

1. **Default to native `srx-sandbox`:** Run everyday agent commands inside lightweight Rust `Landlock`/`seccomp` or microVM isolation without starting `containerd`.
2. **Opt in to rootless `nerdctl`:** Enable `nerdctl` only when a repository requires OCI runtime parity, `eStargz` lazy pulls, or `k8s.io` namespace debugging.
3. **Lock `--namespace` explicitly:** Always pass a dedicated agent namespace rather than allowing writes into `k8s.io` or shared `default` workloads.
4. **Avoid privileged flags:** Block `--privileged`, host PID/network sharing, and host root bind mounts inside `srx-policy`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,517` stars and `855` forks on `containerd/nerdctl` (`Apache-2.0`), release `v2.4.5`.
* **Binary size (published `v2.4.5` release notes):** `nerdctl` `32,927,906` bytes (`~31.4 MiB`), `buildctl` `35,122,772` bytes (`~33.5 MiB`), `buildg` `29,909,144` bytes (`~28.5 MiB`).
* **Container start latency and `eStargz` speedup:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Rootless vs. rootful boundary:** Rootless mode (`containerd-rootless.sh`) narrows host compromise blast radius, yet Linux `userns` restrictions (for example AppArmor profiles on Ubuntu `24.04+`) can block startup.
* **Go supply-chain hardening:** `//gomodjail:confined` and `//gosocialcheck:trusted` directives in `go.mod` explicitly review dependency confinement.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; track upstream `containerd` and `runc` CVEs separately (bundled `containerd 2.4.4`, `runc 1.6.1`).
* **User pain points:** Separate `buildkitd` daemon needed for `nerdctl build`; macOS requires a Linux VM (`Lima`/`Colima`); namespace confusion when switching between `k8s.io` and `default`.

---

## Architectural Trade-offs and Limitations

* **Linux daemon dependency vs. daemonless Rust confinement:** `nerdctl` still needs a running `containerd` daemon (and `buildkitd` for builds), whereas `srx-sandbox` isolates local subprocesses directly with zero background container daemon.
* **Docker-CLI parity vs. `Podman` daemonless model:** `nerdctl` matches Kubernetes `containerd` internals directly, while [Podman](../podman/README.md) eliminates the daemon via fork/exec.
* **Full tarball footprint:** Bundling `containerd`, `runc`, `buildctl`, `buildg`, and `CNI` exceeds Sharbh core size budgets; keep it strictly optional external `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Native `containerd` CLI (`10,517` stars, `Apache-2.0`) supporting `eStargz`, `OCIcrypt`, `IPFS`, `Compose`, and `--namespace`. | Requires a `containerd` daemon (plus `buildkitd` for builds) and a Linux VM on macOS. |
| Fast maintenance cadence (`v2.4.5` ships `containerd 2.4.4` and `runc 1.6.1`) with `gomodjail` annotations. | Linux `userns` AppArmor restrictions break rootless setup without host tuning. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` external `Interop` target for Kubernetes engineers inspecting `k8s.io` containers directly. | [Podman](../podman/README.md) (`Apache-2.0`) and [Colima](../colima/README.md) (`MIT`) compete strongly on local developer UX. |
| `eStargz`/`SOCI` lazy pulls cut cold-start time for large CI and ML sandboxes. | Hardware-virtualized microVMs (`Firecracker`, `apple/containerization`) offer stronger kernel isolation than namespaces. |

* **Strategic takeaway:** Keep `nerdctl` strictly optional rootless `Interop` behind `srx-sandbox` traits, never a mandatory runtime dependency.

---

## Competitive Positioning and TCO

| Dimension | nerdctl (`v2.4.5`) | Podman (`Apache-2.0`) | Sharbh `srx-sandbox` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime model | Go CLI + `containerd` daemon | Go daemonless (`libpod`) | In-process `Landlock`/`seccomp`/microVM |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Binary footprint | `32.9 MB` minimal (`+buildctl/runc` full) | `Unmeasured` | Shared inside `srxd` (`<= 180 MiB` PSS) |
| Offline / air-gap | Local image cache + `IPFS` | Local OCI store | Fail-closed local-first default |
| Extensibility | `CNI`, `snapshotter`, `OCIcrypt` | `Netavark`, `CRIU`, plugins | `SandboxProvider` traits + `srx-policy` |

* **Operational TCO:** Lets Kubernetes-aligned teams inspect and run `containerd` workloads without paying commercial Docker Desktop seats or bundling Go runtimes into Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes / platform engineer:** Wants direct Docker-style CLI access to `containerd` `k8s.io` namespaces and `eStargz` images.
* **Security engineer:** Wants rootless containers, `OCIcrypt` layers, explicit `namespace` scoping, and blocked `--privileged` flags.
* **Local developer:** Wants fast `Compose`-compatible workflows without commercial desktop licensing.
* **Switching costs:** Low from Docker CLI for basic commands; moderate for teams using macOS-native mounts or Docker Desktop extensions.

---

## STRIDE Threat Model

| Category | Risk in nerdctl (`v2.4.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Pulled unsigned mutable image tag | Pin OCI digests; verify signatures externally |
| **Tampering** | Wrong `--namespace` mutates `k8s.io` pods | Force dedicated agent namespace in `srx-sandbox` |
| **Repudiation** | Ad-hoc `nerdctl exec` unlogged | Record tool invocations in `srxd` audit log |
| **Information Disclosure** | Host secret dir bind-mounted into container | Deny sensitive mounts via `srx-policy` (`Cedar`) |
| **Denial of Service** | Unbounded container memory/CPU/disk | Apply cgroup limits and ephemeral volume quotas |
| **Elevation of Privilege** | `--privileged` or rootful socket exposure | Require rootless mode; block privileged flags |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Agent passes `--privileged` to `nerdctl run` | Critical | Low | Host escape risk | `srx-policy` command check | Block invocation; stay rootless |
| Stale `containerd` / `runc` CVE in Full bundle | High | Medium | Container breakout | Version probe in `srxd` | Upgrade to `v2.4.5+` (`runc 1.6.1`) |
| Rootless `userns` blocked by AppArmor | Medium | Medium | Sandbox startup failure | Preflight doctor check | Fall back to native `srx-sandbox` |
| Agent targets `k8s.io` namespace | High | Low | Disrupts local cluster | Namespace allowlist | Enforce dedicated agent namespace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux platform engineers, Kubernetes maintainers, and CNCF teams already running `containerd` in production. |
| **Positioning & Messaging** | Markets Docker-compatible `containerd` CLI (`github.com/containerd/nerdctl`, `v2.4.5`) with Compose, Rootless, `eStargz`, `OCIcrypt`, and `IPFS`. |
| **Distribution & Acquisition Channels** | Distributed via GitHub releases (minimal and full tarballs), Linux packages, `Lima`, `Colima`, and Rancher Desktop. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone paid vendor tier (`Undisclosed` downstream distribution revenue). |
| **Sales Motion & Adoption Loop** | Technical bottom-up adoption driven by Kubernetes shifting off Dockershim onto `containerd`. |
| **Ecosystem, Partnerships & Moats** | Official `containerd` subproject (`10,517` stars), direct `k8s.io` parity, and `eStargz`/`OCIcrypt` support. |
| **Retention, Expansion & Risks** | Strong CNCF alignment; competes with `Podman` and `Docker` CLI on developer ergonomics and macOS UX. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose rootless `nerdctl` strictly as an opt-in `Apache-2.0` `SandboxProvider` target without bundling `containerd` or `runc` in Sharbh.
* **Zero-lock-in land-and-expand path:** Run fast local isolation directly in Rust `srx-sandbox`, switching cleanly to `nerdctl` only for OCI/`eStargz` jobs.
* **Boundary messaging:** Enforce explicit `--namespace` isolation, block `--privileged`, and require `v2.4.5+` (`runc 1.6.1`) (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes nerdctl Effective Today

* Offers official `containerd` CLI compatibility (`10,517` stars, `Apache-2.0`, `v2.4.5`) with `Compose`, rootless scripts, `eStargz`, `OCIcrypt`, `IPFS`, and `gomodjail` checks.

### 2. How Sharbh Outperforms or Uses It

* **Daemonless default confinement:** Runs daily agent isolation inside pure-Rust `srx-sandbox` (`Landlock`/`seccomp`/microVM) with zero container daemon startup cost.
* **Optional rootless `Interop`:** Calls external `nerdctl` (`Apache-2.0`) only when OCI/`eStargz`/`k8s.io` parity is requested.
* **Policy-locked invocations:** Uses `srx-policy` (`Cedar`) and `srxd` (`ADR-0008`) to lock `--namespace`, block `--privileged`, and deny sensitive host mounts.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a persistent `containerd` and `buildkitd` daemon for local subprocess confinement.
* Exposing `--privileged` or `k8s.io` namespace mutation to autonomous coding agents.
* Bundling `32–95+ MB` of Go container binaries inside the core ADE distribution.

---

## Primary Sources

* [containerd/nerdctl Repository (Apache-2.0)](https://github.com/containerd/nerdctl)
* [nerdctl `v2.4.5` Release Notes](https://github.com/containerd/nerdctl/releases/tag/v2.4.5)
* [nerdctl `go.mod` (`gomodjail` directives)](https://github.com/containerd/nerdctl/blob/main/go.mod)

---

## Cross-References

* [Podman Dossier](../podman/README.md)
* [Colima Dossier](../colima/README.md)
* [BuildKit Dossier](../buildkit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
