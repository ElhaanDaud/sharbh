# Podman Desktop

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [podman-desktop/podman-desktop](https://github.com/podman-desktop/podman-desktop) *(`podman-desktop.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`package.json` `"license": "apache-2.0"`)
* **Language / Stack:** **TypeScript** / **Electron** (`44.4.3`) / **Svelte** (`5.57.1`) / **Node.js** (`>=24.0.0`) desktop container and Kubernetes GUI (`packages/`, `extensions/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Podman Desktop** (`podman-desktop/podman-desktop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `podman-desktop/podman-desktop` | SPDX `Apache-2.0` | release `v1.31.0` | stars `8,293` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external CLIs (`podman`, `docker`, `kubectl`, `kind`, `compose`) rather than replacing them. |
| **TUI** | None | Desktop GUI application only. |
| **Desktop GUI** | Full | Electron (`44.4.3`) + Svelte (`5.57.1`) app for containers, pods, images, volumes, registries, and Kubernetes. |
| **IDE** | None | No code editor; supports opening external terminals/tools. |
| **Web** | None | Local Electron renderer; ships documentation sites (`website/`, `website-argos/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `containers/podman-desktop` redirects to `podman-desktop/podman-desktop` on GitHub.
* **Built-in extensions (`package.json`):** Bundles `compose`, `docker`, `podman-docker-context`, `podman`, `kube-context`, `kind`, `registries`, and `kubectl-cli`.
* **Multi-preload Electron bridge:** Separates `packages/preload`, `packages/preload-docker-extension`, and `packages/preload-webview` with generated TypeScript bindings (`dts-cb`).
* **Build memory flag:** Renderer Vite build sets `NODE_OPTIONS=--max-old-space-size=4096` (`package.json`).

---

## Core Concepts and Technical Mechanisms

* **Electron multi-process architecture (`packages/`):** Splits UI state across `packages/main` (Node.js host), `packages/renderer` (`Svelte 5.57.1`), `packages/ui`, and `packages/api`.
* **Extension API runtime (`packages/extension-api`):** Loads built-in and third-party extensions controlling container engines, Kubernetes contexts, and registries.
* **Multi-context preload bridges:** Isolates IPC surfaces across `preload`, `preload-docker-extension`, and `preload-webview` for core UI, Docker Desktop extensions, and embedded webviews.
* **Container engine abstraction:** Connects simultaneously to `podman` (rootless/machine), `docker` sockets, and `podman-docker-context` compatibility layers.
* **Kubernetes and `kind` workflows:** Bundles `kube-context`, `kind`, and `kubectl-cli` extensions to bootstrap local clusters and inspect pods or logs.
* **Registry and Compose helpers:** Manages image registry auth (`extensions/registries`) and multi-container Compose lifecycles (`extensions/compose`).
* **Electron and Svelte upgrades (`v1.31.0`):** Updated `electron` to `44.4.3`, `svelte` to `5.57.1`, and `eslint` to `10.11.0`, while refactoring renderer stores (`VolumeInfoUI`).
* **WebView server security lesson (`CVE-2026-34045`):** High-severity advisory `GHSA-2q88-39rh-gxvv` (`2026-04-07`) highlights risk in local embedded WebView servers inside Electron shells.
* **Extension auth bypass lesson (`CVE-2026-24835`):** Advisory `GHSA-v3fx-qg34-6g9m` (`2026-01-28`) flags authentication boundary pitfalls inside extension IPC systems.
* **Why Sharbh supersedes Podman Desktop:** Sharbh replaces heavy Electron/Chromium/Node.js container and cluster dashboards with a pure-Rust `srx-ui` panel backed by `srxd`, `srx-sandbox`, and `srx-policy` (`ADR-0008`).

```mermaid
flowchart LR
    UI["Podman Desktop (Electron 44.4.3 + Svelte 5.57.1)"] --> Pre["Multi-Preload IPC (Docker/WebView Extensions)"]
    Pre --> Ext["podman / docker / kind / kubectl / registries"]
    Sharbh["Sharbh srx-ui + srxd (Pure Rust, Zero Electron)"] -.->|"Supersedes GUI Surface"| UI
```

---

## Release Notes and Feature Evolution

* **`v1.31.0` (`2026-11-18`, pushed `2026-12-23`, `8,293` stars, `611` forks, `Apache-2.0`):** Bumped `electron` to `44.4.3` (`#19355`) and `svelte` to `5.57.1` (`#19357`); refactored renderer volume state to `VolumeInfoUI` (`#19317`); standardized `ButtonRow` UI components (`#19272`, `#19274`); fixed an SSH connection regression after the Svelte 5 migration (`#19350`).
* **`v1.30.7` (`2026-11-13`):** Patch release preceding `v1.31.0` (`package.json` main branch tracks `1.32.0-next`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`package.json`):** `podman-desktop` (`1.32.0-next` on main), `license: apache-2.0`, `engines.node >=24.0.0`, `npm >=10.2.3`, Vite + `electron-builder` packaging.
* **Repository layout:** `.agents/`, `.claude/`, `.devcontainer/`, `docs/`, `extensions/`, `packages/`, `patches/`, `schemas/`, `scripts/`, `storybook/`, `tests/`, `types/`, `website/`.
* **Extension config surface:** Per-extension settings manage container engine sockets, VM machines (`Podman Machine`), proxy configs, registries, and Kubernetes kubeconfigs.
* **Keybindings:** Standard Electron/browser shortcuts; no terminal-first vim modal navigation.

---

## Developer Workflow Analysis

1. **Open container/K8s dashboard inside `srx-ui`:** Inspect rootless `podman`/`nerdctl`/`kind` state inside the native Sharbh window rather than launching a second Electron app.
2. **Keep container CLIs optional:** Delegate engine operations to external `Apache-2.0` CLIs (`podman`, `nerdctl`, `kind`) behind `srx-sandbox` and `srx-policy`.
3. **Avoid local WebView extension servers:** Eliminate embedded localhost HTTP/WebView bridges that widen attack surface (`CVE-2026-34045`).
4. **Stay inside the `<= 180 MiB` PSS budget:** Avoid running Chromium + Node.js (`>=24`) just to tail pod logs or toggle contexts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,293` stars and `611` forks on `podman-desktop/podman-desktop` (`Apache-2.0`), release `v1.31.0`.
* **Idle RSS, startup latency, and extension memory overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-2q88-39rh-gxvv` / `CVE-2026-34045` (High, `2026-04-07`):** Security vulnerability reported in the Podman Desktop WebView Server.
* **`GHSA-v3fx-qg34-6g9m` / `CVE-2026-24835` (Low, `2026-01-28`):** Authentication bypass in the Podman Desktop extension system.
* **Electron + extension attack surface:** Frequent Chromium/Electron patch bumps (`44.4.2` to `44.4.3` in `v1.31.0`) plus Docker-extension preload bridges.
* **User pain points:** Separate heavy desktop runtime alongside IDE/terminal; Svelte 5 migration regressions (for example SSH connection break `#19350`); CI/build memory demand (`4096 MiB` Node heap).

---

## Architectural Trade-offs and Limitations

* **Electron convenience vs. native Rust efficiency:** Electron + Svelte speeds up cross-platform web-UI contribution, but carries a full Chromium/Node.js runtime, multi-preload IPC complexity, and WebView CVEs.
* **GUI wrapper vs. integrated ADE:** Running a dedicated container GUI forces window switching away from terminal, diff review, and agent orchestration workflows.
* **Extension compatibility risk:** Supporting external Docker Desktop extensions requires `preload-docker-extension` and `preload-webview` bridges that expand the trusted computing base.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Leading open-source Docker Desktop alternative (`8,293` stars, `Apache-2.0`) supporting `podman`, `docker`, `compose`, `kind`, and `kubectl`. | Electron (`44.4.3`) + Node.js (`>=24`) runtime bloat and multi-preload WebView IPC complexity. |
| Active release cadence (`v1.31.0`, Svelte `5.57.1`) and Red Hat stewardship. | Recent WebView (`CVE-2026-34045`) and extension auth (`CVE-2026-24835`) security advisories. |

| Opportunities | Threats |
| :--- | :--- |
| Clean-room pure-Rust container/K8s panels inside `srx-ui` unify terminal, diff, and sandbox visibility in one window. | [OrbStack](../orbstack/README.md) and [Colima](../colima/README.md) win macOS developers seeking lower footprint and speed. |
| Strict `WASI`/capability-gated plugins avoid Electron WebView server risks. | Docker Desktop retains enterprise procurement inertia despite paid seat licensing. |

* **Strategic takeaway:** Supersede Podman Desktop's Electron GUI inside native pure-Rust `srx-ui`, while keeping `podman` CLI optional external `Interop`.

---

## Competitive Positioning and TCO

| Dimension | Podman Desktop (`v1.31.0`) | Docker Desktop (Commercial) | Sharbh `srx-ui` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | Proprietary (paid seats at scale) | Clean-room `Apache-2.0` core |
| UI runtime | Electron `44.4.3` + Svelte `5.57.1` | Electron + Go backend | Pure Rust (`Edition 2024`, zero Electron) |
| Pricing / cost | `$0` OSS | Paid enterprise tiers | `$0` core |
| Idle RAM / footprint | `Unmeasured` (Chromium + Node) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local engines | Limited by login/policy | Fail-closed local-first default |
| Extensibility | JS/TS + Docker WebView extensions | Proprietary extensions | `WASI` + `srx-policy` (`Cedar`) |

* **Operational TCO:** Eliminates a redundant Electron desktop process and paid Docker Desktop seat fees while reusing external `Apache-2.0` container CLIs cleanly.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Application developer:** Wants one visual view of local containers, pods, registries, and logs without paying Docker Desktop seat fees.
* **Platform engineer:** Wants clean switching across `podman`, `docker`, `kind`, and `kubectl` contexts inside a secure desktop shell.
* **Security engineer:** Wants container GUIs without localhost WebView servers (`CVE-2026-34045`) or weak extension auth (`CVE-2026-24835`).
* **Switching costs:** Low for developers already using `podman`, `nerdctl`, or `kind` CLIs; moderate for teams relying on bespoke Docker Desktop extensions.

---

## STRIDE Threat Model

| Category | Risk in Podman Desktop (`v1.31.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Extension system auth bypass (`CVE-2026-24835`) | Capability-scoped IPC tokens inside `srxd` |
| **Tampering** | Malicious third-party extension code | Sandboxed `WASI` plugins; zero JS preload bridge |
| **Repudiation** | GUI container deletes unlogged | Append-only action receipts in `srxd` |
| **Information Disclosure** | WebView server exposes local state (`CVE-2026-34045`) | Eliminate local WebView HTTP servers in `srx-ui` |
| **Denial of Service** | Electron/Node memory spike slows workstation | Native Rust rendering within `<= 180 MiB` PSS |
| **Elevation of Privilege** | Extension invokes host `docker`/`podman` root socket | Gate mutations via `srx-policy` (`Cedar`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| WebView server exploit (`CVE-2026-34045`) | High | Medium | Local desktop data / sockets | Advisory audit | Remove WebView bridge; use `srx-ui` |
| Extension auth bypass (`CVE-2026-24835`) | Medium | Low | Unauthorized extension calls | Policy / version check | Upgrade past `v1.31.0` |
| Svelte/Electron upgrade breaks SSH (`#19350`) | Medium | Medium | Broken remote engine UX | Integration tests | Keep CLI backend decoupled from UI |
| High Electron RAM on laptop | Low | High | Workstation slowdown | RSS telemetry | Replace GUI surface with pure-Rust `srx-ui` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise developers and Red Hat customers replacing paid Docker Desktop seats with open-source `Apache-2.0` container tooling. |
| **Positioning & Messaging** | Markets the free, open-source container and Kubernetes desktop GUI (`podman-desktop.io`, `v1.31.0`) for Podman, Docker, and OpenShift Local. |
| **Distribution & Acquisition Channels** | Distributed via `podman-desktop.io`, GitHub (`8,293` stars), Homebrew, Flatpak, Winget, and Red Hat Developer portals. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercially backed by Red Hat/IBM (`Undisclosed` standalone revenue or ARR). |
| **Sales Motion & Adoption Loop** | Enterprise compliance/licensing trigger when orgs exceed Docker Desktop free-tier limits and standardize on Podman. |
| **Ecosystem, Partnerships & Moats** | `Apache-2.0` stewardship, Docker-extension compatibility, `kind`/`kubectl` integration, and Red Hat OpenShift ties. |
| **Retention, Expansion & Risks** | Solid OSS alternative moat; challenged on speed and memory footprint by native/VM-first competitors (`OrbStack`, `Colima`). |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship native pure-Rust container and Kubernetes panels inside `srx-ui` with zero Electron, Chromium, or Node.js runtime.
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep developers' existing `podman`, `nerdctl`, and `kind` CLI workflows while removing the second heavy desktop app.
* **Auditability & governance counter-messaging:** Eliminate localhost WebView servers (`CVE-2026-34045`), enforce capability-gated `srx-policy` mutations, and log receipts in `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Podman Desktop Effective Today

* Provides an accessible `Apache-2.0` GUI (`8,293` stars, `v1.31.0`) unifying `podman`, `docker`, `compose`, `kind`, `registries`, and `kubectl-cli` for teams leaving Docker Desktop.

### 2. How Sharbh Outperforms or Replaces It

* **Zero Electron / Chromium overhead:** Renders container and cluster inspection views inside pure-Rust `srx-ui` within the `<= 180 MiB` PSS budget.
* **Eliminated WebView extension risk:** Drops `preload-webview` and local HTTP WebView servers (`CVE-2026-34045`) in favor of `WASI` and typed `srxd` IPC.
* **Unified ADE workflow:** Places terminal, diff review, sandbox controls, and K8s status inside one `srx-policy`-governed window (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping Electron (`44.4.3`) and Node.js (`>=24`) just to display container lists and logs.
* Running embedded WebView extension servers vulnerable to auth bypass or local exposure.
* Mixing UI framework migrations (Svelte 5) directly with SSH/engine control paths.

---

## Primary Sources

* [podman-desktop/podman-desktop Repository (Apache-2.0)](https://github.com/podman-desktop/podman-desktop)
* [Podman Desktop Official Website](https://podman-desktop.io)
* [Podman Desktop `v1.31.0` Release Notes](https://github.com/podman-desktop/podman-desktop/releases/tag/v1.31.0)
* [GHSA-2q88-39rh-gxvv / CVE-2026-34045 (WebView Server)](https://github.com/podman-desktop/podman-desktop/security/advisories/GHSA-2q88-39rh-gxvv)
* [GHSA-v3fx-qg34-6g9m / CVE-2026-24835 (Extension Auth)](https://github.com/podman-desktop/podman-desktop/security/advisories/GHSA-v3fx-qg34-6g9m)

---

## Cross-References

* [Podman Dossier](../podman/README.md)
* [nerdctl Dossier](../nerdctl/README.md)
* [Colima Dossier](../colima/README.md)
* [kind Dossier](../kind/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
