# K9s

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [derailed/k9s](https://github.com/derailed/k9s) *(`k9scli.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `COPYING`)
* **Language / Stack:** **Go** (`go 1.26.10`) terminal UI (`derailed/tview` + `derailed/tcell/v2`) for Kubernetes cluster inspection (`cmd/`, `internal/`, `plugins/`, `skins/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **K9s** (`derailed/k9s`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `derailed/k9s` | SPDX `Apache-2.0` | release `v0.60.0` | stars `35,319` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches via `k9s` CLI flags targeting active `KUBECONFIG` contexts and namespaces. |
| **TUI** | Full | Keyboard-first `tview`/`tcell` cluster console for pods, logs, exec, port-forward, and RBAC views. |
| **Desktop GUI** | None | Terminal UI only. |
| **IDE** | None | No built-in editor or IDE extension. |
| **Web** | None | No browser UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Embedded SBOM and CVE scanners (`go.mod`):** Directly links `github.com/anchore/grype` (`v0.122.1`) and `github.com/anchore/syft` (`v1.57.2`) into the Go binary for container vulnerability scanning.
* **Custom `tview`/`tcell` forks:** Depends on maintainer forks `derailed/tview` (`v0.8.5`) and `derailed/tcell/v2` (`v2.3.1-rc.4`) plus `itchyny/gojq` (`v0.12.21`).
* **YAML plugins & skins (`plugins/`, `skins/`):** External shell-based plugin hooks allow arbitrary local commands against selected cluster resources.
* **Older scanner versions:** `v0.60.0` pins `grype v0.122.1` and `syft v1.57.2`, lagging standalone upstream `grype v0.124.0` and `syft v1.58.0`.

---

## Core Concepts and Technical Mechanisms

* **Keyboard-driven K8s watch loop:** Streams Kubernetes API resource changes into tabular `tview` screens with Vim-style navigation, `:alias` jumps (`jumps/`), and instant filtering over `KUBECONFIG` contexts.
* **One-keystroke operational actions:** Supports pod logs, shell `exec`, port-forward, `YAML` edit, drain, scale, and delete inside one standalone terminal app (`go 1.26.10`).
* **Inline image vulnerability scanning:** Embeds `grype` and `syft` directly to score running container images without shelling out separately.
* **Skin and plugin customization:** Ships built-in `YAML` color themes (`SKINS.md`) and user-defined shell command bindings (`plugins/`).
* **Heavy Go dependency footprint:** Embedding Kubernetes client libraries, `grype`, and `syft` pushes binary size and update churn far above lightweight TUIs.
* **Why Sharbh supersedes it:** Sharbh's native pure-Rust `srx-tui` and `srx-ui` workspace inspectors supersede standalone Go `tview` TUIs with `<30 MB` RSS, `srx-policy` (`Cedar`) gated mutations, `srx-sandbox` isolation, secret redaction, and optional external `Interop` with K8s/`grype`/`syft` CLIs.

```mermaid
flowchart LR
    Operator["Developer / SRE"] --> TUI["Sharbh srx-tui / srx-desktop (MIT, Rust)"]
    TUI -.->|"Read-Only Default + Gated Writes"| K8s["Kubernetes API (Interop)"]
    TUI -.->|"Optional External Scan"| Scan["Standalone grype / syft CLI"]
```

---

## Release Notes and Feature Evolution

* **`v0.60.0` (`2026-12-06`, pushed `2026-12-22`, `35,318` stars, `Apache-2.0`):** Community maintenance release on Go `1.26.10` bundling `derailed/tview v0.8.5`, `grype v0.122.1`, `syft v1.57.2`, and `gojq v0.12.21`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/derailed/k9s`, `go 1.26.10`, `LICENSE` (`Apache-2.0`).
* **Config layout:** `SKINS.md`, `plugins/`, `skins/`, `jumps/`, `change_logs/`, `snap/`.
* **Build tooling:** `Makefile`, `.goreleaser.yml`, `.golangci.yml`, `Dockerfile`.

---

## Developer Workflow Analysis

1. **Supersede standalone TUI chrome:** Present cluster pod, log, and diff panes directly inside Sharbh's `srx-tui` / `srx-desktop` alongside code, git, and agent panes.
2. **Read-only inspection default:** Browse Kubernetes resources without exposing destructive delete, edit, or `exec` hotkeys until explicitly armed.
3. **Avoid pinned embedded scanners:** Invoke latest standalone `grype`/`syft` as optional external `Interop` rather than statically lagging versions inside the TUI binary.
4. **Redact Secret views:** Mask decoded Secret YAML and log lines containing tokens automatically.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `35,318` stars and `2,428` forks on `derailed/k9s` (`Apache-2.0`), release `v0.60.0`.
* **Idle RSS and API watch latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Destructive ambient `KUBECONFIG` hotkeys:** One accidental shortcut in a live prod context can delete pods, edit Deployments, or open shell `exec`.
* **Embedded scanner version lag:** Bundling `grype v0.122.1` and `syft v1.57.2` inside `k9s v0.60.0` trails standalone security scanner releases.
* **Shell plugin execution risk:** Custom YAML `plugins/` execute host shell commands using expanded resource variables, risking injection if fed untrusted cluster labels.
* **User pain points:** Separate standalone TUI disconnected from editor/agent workflows; Secret YAML exposure on screen shares; maintainer bandwidth constraints noted in release notes.

---

## SWOT Analysis

* **Strengths:** Massive Kubernetes mindshare (`35,318` stars, `Apache-2.0`), beloved Vim-style UX, zero-browser speed, and rich plugin/skin ecosystem.
* **Weaknesses:** Standalone Go `tview` app isolated from ADE panes; heavy embedded `grype`/`syft` deps that lag upstream; risky one-key destructive actions.
* **Opportunities:** Sharbh brings K9s-class keyboard speed into a unified pure-Rust `MIT` ADE workspace with `Cedar` write gates and Secret masking.
* **Threats:** Competes with GUI cluster tools (Lens, Headlamp) and browser GitOps UIs (`argocd`).

---

## Competitive Positioning and TCO

| Dimension | K9s (`v0.60.0`) | Sharbh Cluster Pane (`srx-tui`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`1.26.10`) `tview` + `tcell` | Pure Rust (`Edition 2024`) |
| Scanner coupling | Embeds `grype v0.122.1` / `syft v1.57.2` | Optional standalone CLI `Interop` |
| Mutation safety | Read-only flag opt-in | Read-only default + `Cedar` gate |
| Secret masking | Manual / config discipline | Automatic secret redaction |
| ADE integration | Standalone terminal tab | Unified with code, logs, agents |

* **Operational TCO:** Avoids maintaining a separate Go TUI binary with lagging embedded scanners while unifying cluster inspection inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / Kubernetes operator:** Wants instant keyboard navigation across pods, events, logs, and resource health without slow browser dashboards.
* **Backend engineer:** Wants pod logs and port-forward status visible right next to code diffs and agent output.
* **Security team:** Wants read-only defaults, masked Secrets, and audit receipts before any pod `exec`, edit, or delete.
* **Switching costs:** Low for core watch/log habits because Sharbh preserves fast keyboard jump ergonomics; medium for custom YAML `plugins/`.

---

## STRIDE Threat Model

| Category | Risk in K9s (`v0.60.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Wrong ambient `KUBECONFIG` context | Display pinned context badge + lock |
| **Tampering** | One-key edit/delete in live cluster | Read-only default + `Cedar` gate |
| **Repudiation** | Ad-hoc `exec` or delete unlogged | Record actions in `srx-audit.db` |
| **Information Disclosure** | Decoded `Secret` shown in plaintext | Mask Secret values by default |
| **Denial of Service** | Unfiltered API watch flood | Bounded local watch cache + paging |
| **Elevation of Privilege** | Plugin shell injection from labels | Typed Rust commands; no shell plugins |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Operator deletes prod pod via hotkey | Service disruption | Critical | Context lock | Read-only default + confirm gate |
| Plugin expands untrusted pod label | Local command exec | High | Action review | Ban shell-interpolated plugin hooks |
| Lagging embedded `grype`/`syft` | Missed CVE findings | Medium | Version check | Invoke standalone updated CLIs |
| Secret YAML printed in screen share | Credential exposure | High | Redaction filter | Redact Secret payloads automatically |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, SREs, and DevOps engineers who prefer fast keyboard-driven terminal tools over browser dashboards. |
| **Positioning & Messaging** | Markets the terminal UI to manage Kubernetes clusters in style (`k9scli.io`, `v0.60.0`) with zero heavyweight desktop overhead. |
| **Distribution & Acquisition Channels** | Distributed via `derailed/k9s` (`35,318` stars), Homebrew, Snap, winget, Nix, GitHub releases, and container images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` binary (`$0`) supported via GitHub Sponsors. Sponsorship revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure bottom-up open-source virality: engineers replace slow `kubectl` loops with K9s and share skins/plugins across teams. |
| **Ecosystem, Partnerships & Moats** | Iconic `35,318`-star brand, muscle-memory Vim keybindings, built-in `grype`/`syft` popeye habits, and active Slack community. |
| **Retention, Expansion & Risks** | Deep keyboard muscle memory; single-maintainer sustainability risk acknowledged directly in `v0.60.0` release notes. |

### Sharbh Counter-GTM Playbook

* **Native pure-Rust replacement wedge:** Supersede standalone Go `tview` cluster TUIs inside `srx-tui` (`<30 MB` RSS) next to editor, diff, and agent panes.
* **Migration path to pure-Rust MIT Sharbh:** Preserve fast `:alias` jump navigation and log streaming while keeping K8s API access cleanly behind `Interop`.
* **Auditability & governance counter-messaging:** Default read-only with `Cedar` write gates, mask Secret YAML automatically, and call current standalone `grype`/`syft` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes K9s Effective Today

* Defines the gold standard for keyboard-first Kubernetes terminal ergonomics (`35,318` stars, `Apache-2.0`, `v0.60.0`) with instant resource navigation, logs, and skins.

### How Sharbh Outperforms or Uses It

* **Unified ADE pane:** Embeds pure-Rust cluster inspection inside `srx-tui` / `srx-desktop` beside code, git diffs, and agent tasks.
* **Fail-closed safety:** Defaults to read-only cluster watches, masks Secret payloads, and gates mutating commands via `Cedar` + `srx-audit.db`.
* **Decoupled scanners:** Runs current external `grype`/`syft` CLIs instead of statically embedding lagging scanner versions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-key destructive edits and deletes against ambient production `KUBECONFIG` contexts.
* Shell-interpolated YAML plugin hooks executing against untrusted cluster metadata.
* Bundling lagging `grype`/`syft` dependencies inside the terminal UI binary.

---

## Primary Sources

* [derailed/k9s Repository (Apache-2.0)](https://github.com/derailed/k9s)
* [K9s Official Website](https://k9scli.io)
* [K9s `v0.60.0` Release Notes](https://github.com/derailed/k9s/releases/tag/v0.60.0)

---

## Cross-References

* [Argo CD Dossier](../argocd/README.md)
* [Grype Dossier](../grype/README.md)
* [Syft Dossier](../syft/README.md)
* [bottom Dossier](../bottom/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
