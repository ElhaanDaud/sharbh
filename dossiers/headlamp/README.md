# Headlamp

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/headlamp](https://github.com/kubernetes-sigs/headlamp) *(`headlamp.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`, `toolchain go1.26.12` in `backend/`) + **TypeScript / Electron / Node.js `>=22.12.0`** (`app/`, `frontend/`, `plugins/pluginctl`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Headlamp** (`kubernetes-sigs/headlamp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/headlamp` | SPDX `Apache-2.0` | release `v0.47.0` | stars `7,813` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop/web server binary (`backend/`) controlled via UI and flags rather than interactive CLI verbs. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | Full | Electron app (`app/package.json`) launching bundled `backend/` server and `frontend/` React UI. |
| **IDE** | None | No official IDE client. |
| **Web** | Full | In-cluster web deployment via signed Helm chart (`headlamp-helm-0.47.0`) and `docker-extension/`. |
| **Mobile** | None | No official mobile client. |
| **Tablet** | Partial | Responsive web UI accessible on tablet browsers; no native app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository aliases:** Both `kinvolk/headlamp` and `headlamp-k8s/headlamp` redirect to `kubernetes-sigs/headlamp` on GitHub.
* **Dev server env vars (`app/package.json`):** `ELECTRON_DEV=1`, `ELECTRON_START_URL`, `EXTERNAL_SERVER=true`, and `HEADLAMP_BACKEND_TOKEN` wire Electron dev sessions to external backends.
* **Plugin CLI toolchain (`plugins/pluginctl`):** `postinstall` builds `pluginctl` automatically with `--ignore-scripts` and `node >=22.12.0`, `npm >=11.0.0`.
* **No Electron embedding in Sharbh:** Sharbh supersedes Headlamp's desktop/web UI surface inside pure-Rust `srx-ui` (`ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Split Go backend + TypeScript UI (`backend/`, `frontend/`):** Proxies Kubernetes API requests through a Go HTTP server (`go 1.26.0`, `toolchain go1.26.12`) feeding a web frontend.
* **Electron desktop wrapper (`app/`):** Packages the web UI and local Go backend inside Electron (`electron-builder`) for macOS, Linux, and Windows desktops.
* **Extensible plugin architecture (`plugins/`):** Supports UI and workflow plugins built via `plugins/pluginctl`; `v0.47.0` previews admin org-wide plugin settings and locked defaults.
* **Dynamic Resource Allocation (`DRA`) UI (`v0.47.0`):** Displays GPU and accelerator device assignments per Pod and reports device health.
* **Signed Helm charts and OpenSSF checks (`charts/`):** `v0.47.0` adds signed Helm charts (`headlamp-helm-0.47.0`) and automated PR checks targeting the OpenSSF Gold badge.
* **Render performance and accessibility (`v0.47.0`):** Release notes report `37%` faster time-to-first-render, `29` accessibility improvements, and expanded screen-reader labels.
* **Automated test coverage (`v0.47.0`):** Maintainers report `90%` backend statement coverage and `80.05%` frontend coverage.
* **Docker Extension packaging (`docker-extension/`):** Also distributes Headlamp as a Docker Desktop extension alongside standalone Electron and Helm deployments.
* **macOS code-sign injection lesson (`CVE-2025-53542`):** High-severity advisory `GHSA-34rf-485x-g5h7` (`2025-07-10`) documents arbitrary command injection in the macOS `headlamp@codeSign` process.
* **Why Sharbh supersedes Headlamp:** Sharbh replaces Electron + Node.js (`>=22.12.0`) + separate Go proxy servers with native pure-Rust `srx-ui` backed by `srxd`, `srx-sandbox`, and `srx-policy` (`ADR-0008`) within `<= 180 MiB` PSS.

```mermaid
flowchart LR
    K8s["Kubernetes API Server + DRA Devices"] --> Go["Headlamp Go Backend (toolchain go1.26.12)"]
    Go --> UI["Electron Desktop + Web UI + pluginctl Plugins"]
    Sharbh["Sharbh srx-ui + srxd (Pure Rust, Zero Electron)"] -.->|"Supersedes Desktop UI Surface"| UI
```

---

## Release Notes and Feature Evolution

* **`v0.47.0` (`2026-12-21`, pushed `2026-12-22`, `7,813` stars, `1,375` forks, `Apache-2.0`):** Largest release yet (`609` changes from `177` contributors); added `DRA` GPU/accelerator Pod device visibility; previewed org-wide plugin settings and admin defaults; added `67` security improvements including signed Helm charts (`headlamp-helm-0.47.0`); cut time-to-first-render by `37%`; added `29` accessibility improvements; reached `90%` backend and `80.05%` frontend statement coverage.
* **`v0.47.0-rc.3` (`2026-12-21`):** Final release candidate preceding `v0.47.0` GA.

---

## Application Settings, Keybindings, and Configuration Schema

* **Backend manifest (`backend/go.mod`):** `module github.com/kubernetes-sigs/headlamp/backend`, `go 1.26.0`, `toolchain go1.26.12`, `fsnotify v1.10.1`, `validator/v10 v10.30.5`, `LICENSE` (`Apache-2.0`).
* **Desktop manifest (`app/package.json`):** `headlamp v0.47.0`, `engines.node >=22.12.0`, `npm >=11.0.0`, `electron-builder` packaging.
* **Repository layout:** `app/`, `backend/`, `backstage-test/`, `charts/`, `container/`, `docker-extension/`, `docs/`, `e2e-tests/`, `eslint-config/`, `frontend/`, `load-tests/`, `plugins/`, `tools/`.
* **Configuration surface:** Kubeconfig cluster contexts, OIDC/in-cluster RBAC tokens, and `v0.47.0` preview admin plugin settings.

---

## Developer Workflow Analysis

1. **Inspect cluster state inside `srx-ui`:** Keep pod, log, `DRA`, and context status unified inside the pure-Rust Sharbh window rather than opening an Electron dashboard.
2. **Isolate kubeconfig per session:** Avoid exposing global `~/.kube/config` admin contexts directly to frontend plugins or coding agents.
3. **Adopt `v0.47.0` admin-policy lesson:** Mirror Headlamp's org-wide locked defaults concept natively inside `srx-policy` (`Cedar`).
4. **Harden release signing scripts:** Eliminate shell command interpolation in macOS packaging/code-sign steps (`CVE-2025-53542`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,813` stars and `1,375` forks on `kubernetes-sigs/headlamp` (`Apache-2.0`), release `v0.47.0`.
* **Upstream-reported `v0.47.0` figures:** `37%` faster time-to-first-render, `90%` backend coverage, `80.05%` frontend coverage, CI rebuild feedback `10.2` minutes faster.
* **Electron idle RSS and startup time:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-34rf-485x-g5h7` / `CVE-2025-53542` (High, `2025-07-10`):** Arbitrary command injection in the macOS `headlamp@codeSign` build/packaging process.
* **Electron + plugin TCB:** Bundles Chromium, Node.js (`>=22.12.0`), and JS plugin loading alongside a local Go proxy talking to Kubernetes API servers.
* **Positive security posture (`v0.47.0`):** `67` security improvements, signed Helm charts, and OpenSSF Gold badge progress.
* **User pain points:** Separate Electron runtime footprint alongside IDE/terminal; running a local backend proxy token (`HEADLAMP_BACKEND_TOKEN`); plugin upgrade drift across releases.

---

## Architectural Trade-offs and Limitations

* **In-cluster web UI vs. native local ADE:** Headlamp excels as a browser-accessible, multi-user Kubernetes dashboard (including Backstage integration via `backstage-test/`), whereas its Electron desktop build adds redundant Chromium/Node.js overhead next to Sharbh.
* **JS plugin flexibility vs. capability sandboxing:** JavaScript frontend plugins expand UX rapidly but lack the strict `WASI`/Cedar capability boundary of Sharbh.
* **Coverage vs. runtime footprint:** High test coverage (`90%` backend) improves reliability, yet does not change Electron memory cost on developer laptops.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official Kubernetes SIG-UI project (`7,813` stars, `Apache-2.0`) with active community (`177` contributors in `v0.47.0`). | Electron desktop app requires Node.js (`>=22.12.0`) and Chromium alongside a local Go proxy. |
| Strong `v0.47.0` polish (`DRA` GPU view, signed Helm charts, `37%` faster render, `90%` backend coverage). | Historical macOS code-sign command injection (`CVE-2025-53542`) highlights JS build-script risk. |

| Opportunities | Threats |
| :--- | :--- |
| Pure-Rust `srx-ui` absorbs cluster visibility, `DRA` status, and locked admin defaults cleanly without Electron. | Competes with terminal-native [K9s](../k9s/README.md) (`Apache-2.0`) and commercial GUIs (`Lens`). |
| `DRA` accelerator dashboards grow in demand for AI/inference Kubernetes clusters. | Organizations tighten desktop browser/Electron attack-surface policies. |

* **Strategic takeaway:** Supersede Headlamp's Electron desktop surface inside pure-Rust `srx-ui`, while adopting its `DRA` visibility, accessibility discipline, and admin-locked plugin defaults.

---

## Competitive Positioning and TCO

| Dimension | Headlamp (`v0.47.0`) | K9s (`Apache-2.0` TUI) | Sharbh `srx-ui` (Pure Rust) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| UI runtime | Go proxy + Electron/React | Go TUI | Pure Rust (`Edition 2024`, zero Electron) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (Electron + Go) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported against local cluster | Supported | Fail-closed local-first default |
| Extensibility | JS plugins (`pluginctl`) | YAML plugins | `WASI` + `srx-policy` (`Cedar`) |

* **Operational TCO:** Removes a redundant Electron + Node.js desktop app while keeping Kubernetes cluster inspection accessible inside one native Sharbh window.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / cluster admin:** Wants org-wide locked plugin defaults, signed Helm deployments, and `DRA` GPU device health views.
* **Application developer:** Wants fast pod, log, and event inspection without juggling terminal, IDE, and a heavy Electron dashboard.
* **Security engineer:** Wants pure-Rust signing pipelines (zero shell `codeSign` injection) and capability-isolated plugin settings.
* **Switching costs:** Low for desktop inspection users moving from Headlamp to `srx-ui`; moderate for enterprises embedding Headlamp inside Backstage web portals.

---

## STRIDE Threat Model

| Category | Risk in Headlamp (`v0.47.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Reused local `HEADLAMP_BACKEND_TOKEN` | Typed local IPC inside `srxd` |
| **Tampering** | Build-time command injection (`CVE-2025-53542`) | Pure-Rust packaging (`cargo xtask`) |
| **Repudiation** | Cluster edits through UI plugins unlogged | Append-only action receipts in `srxd` |
| **Information Disclosure** | Broad kubeconfig exposed to plugins | Per-session scratch kubeconfig + redaction |
| **Denial of Service** | Electron/Chromium heap growth on laptops | Native Rust UI within `<= 180 MiB` PSS |
| **Elevation of Privilege** | Plugin overrides org-wide security defaults | Locked `srx-policy` (`Cedar`) precedence |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| macOS `codeSign` injection (`CVE-2025-53542`) | High | Low | Release signing host | Pure-Rust build audit | Replace JS sign scripts with `cargo xtask` |
| Unscoped plugin overrides admin policy | Medium | Medium | Weakened UI defaults | Policy check | Lock defaults in `srx-policy` |
| Electron RAM spike during log tailing | Low | High | Workstation slowdown | RSS telemetry | Render inside pure-Rust `srx-ui` |
| Broad admin kubeconfig active in UI | High | Medium | Accidental cluster delete | Context lock gate | Enforce read-only default context |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams, Backstage adopters, and enterprises leaving commercial Lens licenses for a SIG-UI `Apache-2.0` dashboard. |
| **Positioning & Messaging** | Markets an extensible, user-friendly Kubernetes web and desktop UI (`headlamp.dev`, `v0.47.0`) backed by Kubernetes SIG-UI. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/headlamp` (`7,813` stars), signed Helm charts, Electron installers, and Docker Desktop extension store. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial platform integration revenues are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Community and CNCF-governance pull: enterprises adopt Headlamp as the open-source replacement for commercial Kubernetes GUIs. |
| **Ecosystem, Partnerships & Moats** | Kubernetes SIG-UI stewardship, `DRA` accelerator views, Backstage compatibility, and `177`-contributor momentum (`v0.47.0`). |
| **Retention, Expansion & Risks** | Web/Backstage embedding anchors retention; Electron footprint competes with `K9s` and native ADE panels. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Deliver fast Kubernetes pod, log, and `DRA` inspection natively inside pure-Rust `srx-ui` with zero Electron or Node.js runtime.
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep kubeconfig and `kubectl` compatibility while replacing the separate Electron desktop app.
* **Auditability & governance counter-messaging:** Enforce pure-Rust `cargo xtask` signing (avoiding `CVE-2025-53542`), locked `srx-policy` defaults, and `srxd` audit receipts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Headlamp Effective Today

* Leads open-source Kubernetes GUI dashboards (`7,813` stars, `Apache-2.0`, `v0.47.0`) under Kubernetes SIG-UI with `DRA` visibility, signed Helm charts, and strong accessibility/test discipline.

### 2. How Sharbh Outperforms or Replaces It

* **Zero Electron / Node.js desktop cost:** Supersedes Headlamp's desktop UI surface inside pure-Rust `srx-ui` and `srxd` within `<= 180 MiB` PSS.
* **Locked capability governance:** Mirrors `v0.47.0`'s admin-default concept inside `srx-policy` (`Cedar`) with `WASI`-isolated plugins.
* **Pure-Rust release signing:** Replaces JS packaging scripts (`CVE-2025-53542`) with `cargo xtask` (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping Chromium and Node.js (`>=22.12.0`) alongside a local Go proxy for cluster status inspection.
* Running unisolated JS plugins or shell-based packaging scripts on developer signing machines.
* Splitting terminal, diff review, and Kubernetes inspection across separate desktop apps.

---

## Primary Sources

* [kubernetes-sigs/headlamp Repository (Apache-2.0)](https://github.com/kubernetes-sigs/headlamp)
* [Headlamp Official Website](https://headlamp.dev)
* [Headlamp `v0.47.0` Release Notes](https://github.com/kubernetes-sigs/headlamp/releases/tag/v0.47.0)
* [GHSA-34rf-485x-g5h7 / CVE-2025-53542 (`headlamp@codeSign`)](https://github.com/kubernetes-sigs/headlamp/security/advisories/GHSA-34rf-485x-g5h7)

---

## Cross-References

* [K9s Dossier](../k9s/README.md)
* [Podman Desktop Dossier](../podman-desktop/README.md)
* [kubectx Dossier](../kubectx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
