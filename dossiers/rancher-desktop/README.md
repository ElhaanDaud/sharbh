# Rancher Desktop

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [rancher-sandbox/rancher-desktop](https://github.com/rancher-sandbox/rancher-desktop) *(`rancherdesktop.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`package.json` `"license": "Apache-2.0"`)
* **Language / Stack:** **TypeScript / Electron / Node.js (`26.13.0`) / Yarn (`4.19.0`)** desktop GUI + Go/shell helpers (`packaging/`, `pkg/`, `resources/`, `scripts/`, `src/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rancher Desktop** (`rancher-sandbox/rancher-desktop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rancher-sandbox/rancher-desktop` | SPDX `Apache-2.0` | release `v1.25.0` | stars `7,451` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `rdctl` companion control CLI alongside bundled `kubectl`, `helm`, `nerdctl`, and `docker` binaries. |
| **TUI** | None | Desktop GUI application only. |
| **Desktop GUI** | Full | Electron desktop app (`src/`) delivering Kubernetes (`k3s`) and container runtime management on macOS, Windows, and Linux. |
| **IDE** | None | No bundled code editor. |
| **Web** | None | Local Electron renderer; no hosted web service. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime selection:** Lets developers toggle between `containerd` (`nerdctl`) and `moby` (`dockerd`) inside a managed Linux VM (`Lima` on macOS/Linux, `WSL` on Windows).
* **Pinned JS toolchain (`package.json`):** Declares `devEngines.runtime.node = 26.13.0` and `yarn = 4.19.0`, with PowerShell (`generate-nerdctl-stub.ps1`) and Bash (`spelling.sh`) helper scripts.
* **Cross-platform installers (`v1.25.0`):** Ships `.msi` (Windows), `.dmg` (`x86_64` and `aarch64` macOS), and Linux package installs (`docs.rancherdesktop.io`).
* **No Electron or VM bundling in Sharbh:** Sharbh supersedes the Electron container/K8s GUI inside pure-Rust `srx-ui` (`ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Electron desktop shell (`src/`):** Wraps container, image, volume, preference, and Kubernetes cluster dashboards in an Electron + Node.js (`26.13.0`) GUI.
* **Embedded `k3s` Kubernetes cluster:** Boots a selectable local `k3s` Kubernetes version inside the VM for laptop-scale manifest testing.
* **Dual container-engine backend:** Switches between `containerd` + `nerdctl` and `moby` + `dockerd` without forcing paid Docker Desktop licensing.
* **VM abstraction (`Lima` / `WSL`):** Uses `Lima` on macOS/Linux and `WSL` on Windows to host the Linux kernel, networking, and filesystem mounts.
* **Companion CLI (`rdctl`):** Automates start, stop, snapshot, reset, and preference changes from scripts and CI checks.
* **Container and volume cleanup UX (`v1.25.0`):** Expands desktop controls for deleting containers and volumes cleanly.
* **Localization expansion (`v1.25.0`, `#11004`):** Adds experimental Vietnamese UI support joining eight languages added in `v1.24.0`, falling back to system fonts for accented glyphs.
* **Bundled CLI shim ecosystem (`pkg/`):** Packages and stubs `nerdctl`, `docker`, `kubectl`, and `helm` binaries into user `PATH`.
* **Historical Dashboard API exposure (`CVE-2022-21947`):** High-severity advisory `GHSA-x5mj-x8h3-9pcc` (`2022-03-24`) records a Dashboard API that was network accessible instead of strictly loopback-bound.
* **Why Sharbh supersedes Rancher Desktop:** Sharbh replaces Electron + Node.js (`26.13.0`) + heavy multi-tool VM desktop wrappers with a pure-Rust `srx-ui` panel backed by `srxd`, `srx-sandbox`, and `srx-policy` (`ADR-0008`) within `<= 180 MiB` PSS.

```mermaid
flowchart LR
    RD["Rancher Desktop v1.25.0 (Electron + Node 26)"] --> VM["Lima / WSL Linux VM"]
    VM --> Eng["k3s + containerd/nerdctl or moby/dockerd"]
    Sharbh["Sharbh srx-ui + srxd (Pure Rust, Zero Electron)"] -.->|"Supersedes Desktop GUI Surface"| RD
```

---

## Release Notes and Feature Evolution

* **`v1.25.0` (`2026-11-05`, pushed `2026-12-23`, `7,451` stars, `408` forks, `Apache-2.0`):** Added experimental Vietnamese localization (`#11004`) using system fonts alongside container/volume deletion improvements; shipped `.msi`, `.dmg` (`x86_64` and `aarch64`), and Linux install packages.
* **`v1.24.0` (`2026-07-29`) and `v1.23.1` (`2026-06-29`):** Preceding minor releases (note `v1.24.0` introduced eight experimental UI languages).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`package.json`):** `rancher-desktop v1.25.0`, `license: Apache-2.0`, `author: SUSE`, `node 26.13.0`, `yarn 4.19.0`.
* **Repository layout:** `.yarn/`, `bats/`, `build/`, `docs/`, `e2e/`, `packaging/`, `pkg/`, `resources/`, `screenshots/`, `scripts/`, `src/`.
* **Configuration surface:** Preferences controlling Kubernetes version, container engine (`containerd`/`moby`), VM CPU/memory, port forwarding, networking, and UI language.
* **Keybindings:** Standard Electron GUI navigation; no terminal modal bindings.

---

## Developer Workflow Analysis

1. **Inspect containers and K8s inside `srx-ui`:** Replace a second Electron window with Sharbh's native pure-Rust runtime dashboard.
2. **Keep local sandboxes daemonless:** Run everyday agent commands in `srx-sandbox` (`Landlock`/`seccomp`/microVM) without keeping a `k3s` VM running constantly.
3. **Reuse external `Apache-2.0` CLIs optionally:** Invoke `nerdctl`, `podman`, `k3s`, or `kind` directly when VM/cluster parity is required.
4. **Lock local control APIs to loopback/IPC:** Follow the `CVE-2022-21947` lesson by binding zero unauthenticated HTTP dashboards on LAN interfaces.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,451` stars and `408` forks on `rancher-sandbox/rancher-desktop` (`Apache-2.0`), release `v1.25.0`.
* **Idle Electron + VM RAM and cold-boot duration:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-x5mj-x8h3-9pcc` / `CVE-2022-21947` (High, `2022-03-24`):** Historical advisory documenting a network-accessible Dashboard API.
* **Bundled runtime TCB:** Combines Electron, Node.js (`26.13.0`), `Lima`/`WSL`, `k3s`, `containerd`/`moby`, `nerdctl`, and `helm` in one desktop installer — multiplying upgrade surface.
* **User pain points:** Large installer size and VM memory footprint; slower release cadence (`~3–4` months between `1.24.0` and `1.25.0`); font fallback gaps for accented scripts (`#11004`); PATH conflicts with Homebrew `docker`/`kubectl` binaries.

---

## Architectural Trade-offs and Limitations

* **All-in-one desktop VM bundle vs. modular ADE:** Shipping `k3s`, `containerd`, `moby`, `Lima`, and Electron simplifies initial onboarding for Docker Desktop refugees, yet adds heavy disk/RAM overhead and bundled dependency drift.
* **Electron GUI vs. pure-Rust `srx-ui`:** Web UI lowers contributor barrier, but sacrifices native latency, memory budget (`<= 180 MiB` PSS), and strict zero-Chromium posture.
* **PATH shim friction:** Writing bundled CLI shims into user `PATH` risks overriding system-installed `kubectl` or `docker` versions unexpectedly.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` Docker Desktop alternative (`7,451` stars, `408` forks) backed by SUSE with `k3s`, `nerdctl`, and `moby`. | Heavy Electron + Node.js (`26.13.0`) + bundled VM runtime and large multi-tool upgrade surface. |
| Cross-platform installers (`.msi`, `.dmg`, Linux) and growing localization (`9` experimental languages by `v1.25.0`). | Historical network-exposed API advisory (`CVE-2022-21947`) and slower `~3–4`-month minor cadence. |

| Opportunities | Threats |
| :--- | :--- |
| Native pure-Rust `srx-ui` replaces heavy desktop container GUIs while keeping `k3s`/`nerdctl` optional external `Interop`. | [Podman Desktop](../podman-desktop/README.md) (`Apache-2.0`), [Colima](../colima/README.md) (`MIT`), and [OrbStack](../orbstack/README.md) compete sharply on speed and UX. |
| Strict typed IPC inside `srxd` removes localhost HTTP dashboard exposure risks. | Developers favor lightweight headless CLI tools (`kind`, `colima`, `lima`) over full Electron suites. |

* **Strategic takeaway:** Supersede Rancher Desktop's Electron GUI inside pure-Rust `srx-ui`, while keeping `k3s`, `nerdctl`, and `lima` strictly optional external `Interop`.

---

## Competitive Positioning and TCO

| Dimension | Rancher Desktop (`v1.25.0`) | Podman Desktop (`Apache-2.0`) | Sharbh `srx-ui` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| UI runtime | Electron + Node `26.13.0` | Electron `44.4.3` + Svelte | Pure Rust (`Edition 2024`, zero Electron) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (Electron + VM) | `Unmeasured` (Electron) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local images | Supported | Fail-closed local-first default |
| Extensibility | External CLIs + `rdctl` | JS/WebView extensions | `WASI` + `srx-policy` (`Cedar`) |

* **Operational TCO:** Avoids paid Docker Desktop seats, yet carries unnecessary Electron/VM overhead compared to native Rust `srx-ui` + on-demand `Interop`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise developer:** Wants free `Apache-2.0` local containers and Kubernetes (`k3s`) after leaving commercial Docker Desktop.
* **Platform engineer:** Wants toggleable `containerd`/`nerdctl` vs. `moby` engines without maintaining manual `Lima` scripts.
* **Security engineer:** Wants loopback/IPC-only control APIs (`CVE-2022-21947` lesson) and predictable `PATH` binaries without unexpected shims.
* **Switching costs:** Low for developers already invoking `kubectl`/`nerdctl`/`docker` CLIs; moderate for teams scripting `rdctl` in internal onboarding docs.

---

## STRIDE Threat Model

| Category | Risk in Rancher Desktop (`v1.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Network-accessible Dashboard API (`CVE-2022-21947`) | Typed local Unix/IPC only inside `srxd` |
| **Tampering** | Bundled `PATH` shim shadows verified CLI | Never hijack user `PATH`; explicit tool paths |
| **Repudiation** | GUI container/cluster resets unlogged | Append-only action receipts in `srxd` |
| **Information Disclosure** | Host mounts shared inside VM | Restrict bind mounts via `srx-policy` (`Cedar`) |
| **Denial of Service** | Electron + `k3s` VM drains laptop RAM | Native Rust UI within `<= 180 MiB` PSS |
| **Elevation of Privilege** | Privileged VM/admin kubeconfig active by default | Default to rootless/read-only `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed local dashboard API (`CVE-2022-21947`) | High | Low | LAN control of local engine | Bind-address audit | Use local IPC inside `srxd` only |
| `PATH` shim overrides system `kubectl` | Medium | Medium | Wrong cluster CLI version | `srx doctor` probe | Pin explicit external CLI paths |
| Electron + VM memory pressure on laptop | Low | High | Workstation slowdown | RSS telemetry | Use `srx-ui` + on-demand `Interop` |
| Bundled `k3s`/`containerd` lags CVE patch | High | Medium | Local guest vulnerability | Version check | Keep runtimes decoupled and updated |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise developers and SUSE/Rancher customers replacing commercial Docker Desktop seats with `Apache-2.0` local containers and `k3s`. |
| **Positioning & Messaging** | Markets open-source container management and Kubernetes on the desktop (`rancherdesktop.io`, `v1.25.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `rancherdesktop.io`, GitHub (`7,451` stars), Homebrew, `.msi`/`.dmg`, and Linux packages. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); backed by SUSE/Rancher (`Undisclosed` standalone desktop revenue or ARR). |
| **Sales Motion & Adoption Loop** | Docker Desktop licensing trigger pulls enterprise dev teams toward SUSE's open-source desktop bundle. |
| **Ecosystem, Partnerships & Moats** | Integrated `k3s`, `containerd`/`nerdctl`, `moby`, `Lima`, and `WSL` under SUSE stewardship. |
| **Retention, Expansion & Risks** | Good enterprise familiarity; pressured by lighter CLI-first `Colima`/`Lima` and faster native `OrbStack`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Render container and Kubernetes inspection views inside pure-Rust `srx-ui` with zero Electron or Node.js (`26.13.0`) runtime.
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep developers' `nerdctl`, `k3s`, and `kubectl` workflows while dropping the separate Electron VM wrapper.
* **Auditability & governance counter-messaging:** Eliminate LAN-exposed local HTTP dashboards (`CVE-2022-21947`), avoid `PATH` hijacking, and keep `srx-sandbox` fail-closed (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Rancher Desktop Effective Today

* Offers a mature `Apache-2.0` desktop bundle (`7,451` stars, `v1.25.0`) pairing selectable `containerd`/`moby` engines with embedded `k3s` over `Lima` and `WSL`.

### 2. How Sharbh Outperforms or Replaces It

* **Zero Electron / Node `26` footprint:** Supersedes the desktop GUI inside pure-Rust `srx-ui` and `srxd` within `<= 180 MiB` PSS.
* **Loopback/IPC-only control:** Eliminates network-accessible HTTP dashboards (`CVE-2022-21947`) using typed `srxd` IPC and `srx-policy` (`Cedar`).
* **Decoupled runtime updates:** Invokes external `nerdctl`, `k3s`, or `lima` directly so users patch runtimes independently without `PATH` shims (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping Electron and Node.js (`26.13.0`) to supervise local container VMs.
* Bundling stale monolithic copies of `k3s`/`containerd`/`helm` inside one desktop installer.
* Writing implicit `PATH` shims that shadow verified system CLIs.

---

## Primary Sources

* [rancher-sandbox/rancher-desktop Repository (Apache-2.0)](https://github.com/rancher-sandbox/rancher-desktop)
* [Rancher Desktop Official Website](https://rancherdesktop.io)
* [Rancher Desktop `v1.25.0` Release Notes](https://github.com/rancher-sandbox/rancher-desktop/releases/tag/v1.25.0)
* [GHSA-x5mj-x8h3-9pcc / CVE-2022-21947 (Dashboard API Exposure)](https://github.com/rancher-sandbox/rancher-desktop/security/advisories/GHSA-x5mj-x8h3-9pcc)

---

## Cross-References

* [Podman Desktop Dossier](../podman-desktop/README.md)
* [Lima Dossier](../lima/README.md)
* [Colima Dossier](../colima/README.md)
* [nerdctl Dossier](../nerdctl/README.md)
* [K3s Dossier](../k3s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
