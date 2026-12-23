# dive

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [wagoodman/dive](https://github.com/wagoodman/dive)
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.8`) terminal UI (`gocui` + `bubbletea` + `anchore/stereoscope`) for inspecting OCI/Docker image layers (`cmd/`, `dive/`, `internal/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **dive** (`wagoodman/dive`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wagoodman/dive` | SPDX `MIT` | release `v0.13.1` | stars `54,832` | pushed `2026-12-07` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dive <image>` plus `--ci` mode outputting layer-efficiency and wasted-space threshold checks. |
| **TUI** | Full | Split-pane `gocui` interface showing per-layer file trees, diffs (added/modified/removed), and efficiency scores. |
| **Desktop GUI** | None | Terminal UI only. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Older release cadence:** Latest tagged release is `v0.13.1` (`2025-03-29`), though repository dependency/maintenance commits pushed through `2026-12-07` (`go 1.26.8`).
* **Mixed TUI libraries (`go.mod`):** Carries legacy `awesome-gocui/gocui` (`v1.1.0`) alongside `charmbracelet/bubbletea` (`v1.3.10`) and `anchore/bubbly` (`v0.2.2`).
* **Image parsing backend:** Delegates `OCI`/Docker layer extraction to `github.com/anchore/stereoscope` (`v0.3.4`).
* **`v0.13.1` bug fixes:** Fixed single-layer selection (`#585`), GitLab CI image compatibility (`#580`), container creation regression (`#576`), missing `getent` errors (`#582`), and `ghcr.io` publishing (`#573`).

---

## Core Concepts and Technical Mechanisms

* **Per-layer filesystem diffing:** Unpacks `OCI`/`Docker` image tar layers via `stereoscope` (`v0.3.4`) and highlights added, modified, and deleted paths inside each layer.
* **Image efficiency scoring:** Calculates wasted bytes caused by files overwritten or removed across layers, exposing a single percentage score for `CI` budgets (`--ci`).
* **Split-pane `TUI` workflow:** Displays layer list, cumulative file tree, and metadata side by side inside a `gocui` (`v1.1.0`) terminal layout.
* **Static archive inspection:** Can analyze exported `docker-archive` / `OCI` tarballs without running untrusted container entrypoints.
* **Host daemon risk:** Default mode talks to the local `Docker` socket, exposing privileged daemon access if pointed at unverified images or run from untrusted scripts.
* **Why Sharbh supersedes it:** Sharbh integrates read-only `OCI` layer/size budget inspection directly inside pure-Rust `srx-tui` / `srx-ui` (`srx-verify`, `srx-sandbox`), avoiding Go `gocui` TUIs, lagging `2025` release cadence, and ambient Docker socket dependencies (`AGENTS.md`).

```mermaid
flowchart LR
    Img["Exported OCI / Tar Archive"] --> Sbx["srx-sandbox (Read-Only, No Exec)"]
    Sbx --> Pane["Sharbh srx-ui / srx-tui Layer Inspector (MIT, Rust)"]
    Pane --> CI["srx-verify Size & Waste Budget"]
```

---

## Release Notes and Feature Evolution

* **`v0.13.1` (`2025-03-29`, repo pushed `2026-12-07`, `54,832` stars, `MIT`):** Fixed single-layer selection (`#585`), GitLab CI compatibility (`#580`), container creation after `0.13.0` (`#576`), missing `getent` PATH error (`#582`), and `ghcr.io` publishing (`#573`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/wagoodman/dive`, `go 1.26.8`, `LICENSE` (`MIT`).
* **Repo layout:** `cmd/`, `dive/`, `internal/`, `.binny.yaml`, `.bouncer.yaml`, `Taskfile.yaml`.
* **CI rules:** `.dive-ci` YAML defining `lowestEfficiency`, `highestWastedBytes`, and `highestUserWastedPercent`.

---

## Developer Workflow Analysis

1. **Inspect archives read-only:** Parse exported `OCI`/tar images inside `srx-sandbox` without launching containers or mounting `/var/run/docker.sock`.
2. **Track wasted-space budgets:** Enforce layer efficiency thresholds natively inside `srx-verify` CI lanes.
3. **Never extract symlinks blindly:** Defend layer tar unpackers against zip-slip / symlink traversal paths.
4. **Combine with SBOM/CVE checks:** Pair layer size audits with standalone `syft`/`grype` `Interop` scans.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `54,832` stars and `2,017` forks on `wagoodman/dive` (`MIT`), release `v0.13.1`.
* **Layer diff memory and latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Stale tagged release cadence:** No tagged release since `2025-03-29` (`v0.13.1`), leaving users on older binaries unless building from source (`2026-12-07` commits).
* **Untrusted tarball extraction risk:** Unpacking malicious `OCI` layers with symlinks, hardlinks, or huge sparse files risks path traversal or disk exhaustion.
* **Docker socket coupling:** Interactive defaults lean on the host Docker daemon rather than pure read-only tar archives.
* **User pain points:** Slow unpacking of multi-GB images; macOS `Colima`/`Podman` socket path setup; lagging release tags.

---

## SWOT Analysis

* **Strengths:** Iconic container optimization UX (`54,832` stars, `MIT`), instant wasted-space efficiency metric, and simple `--ci` gate format.
* **Weaknesses:** Tagged release stall (`v0.13.1` from `2025-03`); mixed `gocui` + `bubbletea` Go deps; host Docker socket default.
* **Opportunities:** Sharbh brings clean read-only `OCI` layer trees and byte-budget CI checks directly into pure-Rust `srx-ui`/`srx-tui` with zero Docker socket needed.
* **Threats:** Registry-native dashboards and `syft`/`grype` tooling overlap with standalone layer viewers.

---

## Competitive Positioning and TCO

| Dimension | dive (`v0.13.1`) | Sharbh Layer Pane (`srx-tui` / `srx-ui`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`gocui` + `bubbletea`) | Pure Rust (`Edition 2024`) |
| Latest tag | `v0.13.1` (`2025-03-29`) | Active workspace release |
| Docker socket | Default source | Optional; archive-first read-only |
| Safety | External Go `stereoscope` | Symlink-guarded `srx-sandbox` |
| Role in Sharbh | **`Supersede`** | First-party image/size inspector |

* **Operational TCO:** Avoids shipping a stalled Go `gocui` tool while unifying layer inspection, diff review, and `srx-verify` byte budgets inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Container / DevOps engineer:** Wants to see which `Dockerfile` layer bloated an image and where deleted files still waste bytes.
* **CI maintainer:** Wants automated efficiency gates failing PRs that accidentally bloat container layers.
* **Security engineer:** Wants read-only archive parsing with symlink/path-traversal guards and zero Docker socket exposure.
* **Switching costs:** Very low; `.dive-ci` thresholds map cleanly to declarative `srx-verify` size/efficiency budgets.

---

## STRIDE Threat Model

| Category | Risk in dive (`v0.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Floating image tag pulled | Inspect digest-pinned `OCI` archives |
| **Tampering** | Malicious tar symlink overwrites host | Reject symlink escape in tar parser |
| **Repudiation** | Ad-hoc inspection unrecorded | Log budget receipts in `srx-audit.db` |
| **Information Disclosure** | Deleted secret remains in lower layer | Flag deleted sensitive paths in diff |
| **Denial of Service** | Tar bomb / huge layer exhausts disk | Bounded stream parsing + size cap |
| **Elevation of Privilege** | Ambient Docker socket privileges | Read-only archive mode by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Secret deleted in later layer | Credential still in image | Critical | Layer history scan | Highlight removed secret-named files |
| Symlink tar bomb unpacked | Disk fill or overwrite | Critical | Archive guard | Stream headers without unsafe extract |
| Stale `v0.13.1` binary deps | Missed upstream fixes | Medium | Version check | Supersede inside actively built Rust |
| Missing `docker.sock` on macOS | Broken local UX | Low | Archive fallback | Default to `OCI` tar/dir input |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Docker/Kubernetes developers, DevOps engineers, and CI teams shrinking container image sizes and cutting registry egress costs. |
| **Positioning & Messaging** | Markets exploring every layer in a Docker image (`wagoodman/dive`, `54,832` stars) with instant wasted-space efficiency scoring. |
| **Distribution & Acquisition Channels** | Distributed via `wagoodman/dive`, Homebrew, `ghcr.io` images, OS packages, and GitHub releases (`v0.13.1`). |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`); no commercial SaaS tier. Maintainer sponsorship revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure viral OSS utility: engineers run `dive` once, find hundreds of wasted MBs, and share the efficiency screenshot widely. |
| **Ecosystem, Partnerships & Moats** | Iconic `54,832`-star brand, simple `.dive-ci` contract, and Anchore `stereoscope` pedigree. |
| **Retention, Expansion & Risks** | High mindshare; slow tagged release cadence (`v0.13.1` from `2025-03`) creates an opening for actively maintained native Rust panes. |

### Sharbh Counter-GTM Playbook

* **Native pure-Rust replacement wedge:** Supersede stalled standalone Go `gocui` layer viewers inside `srx-ui` / `srx-tui` with zero host Docker socket requirement.
* **Migration path to pure-Rust MIT Sharbh:** Support `.dive-ci`-style efficiency budgets inside `srx-verify` while adding lower-layer secret-deletion warnings.
* **Auditability & governance counter-messaging:** Stream `OCI` tar headers safely inside `srx-sandbox` without unsafe disk extraction (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes dive Effective Today

* Makes container bloat immediately visible (`54,832` stars, `MIT`, `v0.13.1`) via clean per-layer file diffs and one simple efficiency score.

### How Sharbh Outperforms or Uses It

* **Archive-first safety:** Reads `OCI` tar layers inside `srx-sandbox` with symlink guards and zero `/var/run/docker.sock` requirement.
* **Secret-layer awareness:** Flags sensitive files deleted in upper layers that remain recoverable in lower image layers.
* **Active pure-Rust workspace:** Eliminates reliance on a Go tool without a tagged release since `2025-03`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on a stalled release cadence and dual `gocui`/`bubbletea` Go UI dependencies.
* Defaulting to privileged host Docker socket access for static archive inspection.
* Extracting untrusted container layer tarballs onto host disks without path confinement.

---

## Primary Sources

* [wagoodman/dive Repository (MIT)](https://github.com/wagoodman/dive)
* [dive `v0.13.1` Release Notes](https://github.com/wagoodman/dive/releases/tag/v0.13.1)

---

## Cross-References

* [Syft Dossier](../syft/README.md)
* [Grype Dossier](../grype/README.md)
* [Colima Dossier](../colima/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
