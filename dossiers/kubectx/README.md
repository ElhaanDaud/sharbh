# kubectx

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ahmetb/kubectx](https://github.com/ahmetb/kubectx) *(`kubectx.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.25.0`, rewritten from legacy shell scripts) context and namespace switcher CLIs (`kubectx`, `kubens`, `cmd/`, `internal/`, `completion/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **kubectx** (`ahmetb/kubectx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ahmetb/kubectx` | SPDX `Apache-2.0` | release `v0.11.0` | stars `20,218` | pushed `2026-10-11` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectx` and `kubens` binaries switching active Kubernetes context/namespace (plus `kubectx -r` read-only shell in `v0.11.0`). |
| **TUI** | Partial | Optional `fzf` interactive picker integration when `fzf` is installed. |
| **Desktop GUI** | None | CLI utility only. |
| **IDE** | None | Terminal shell helper only. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **New read-only shell (`v0.11.0`):** `kubectx -r` launches a read-only shell preventing cluster mutations via `kubectl`.
* **Global file mutation hazard:** Standard `kubectx <name>` edits the shared `~/.kube/config` file in place, impacting every concurrent terminal tab and agent process simultaneously.
* **Lightweight Go deps (`go.mod`):** Uses `go 1.25.0`, `k8s.io/client-go` (`v0.35.4`), `k8s.io/apimachinery` (`v0.35.4`), and `sigs.k8s.io/kustomize/kyaml` (`v0.21.1`).
* **Shell completion & Krew:** Ships completions (`completion/`) and `.krew/` manifests for plugin distribution.

---

## Core Concepts and Technical Mechanisms

* **Fast context/namespace switching:** Replaces verbose `kubectl config use-context` commands with short `kubectx` / `kubens` invocations and `-` toggle history.
* **Read-only shell mode (`kubectx -r`, `v0.11.0`):** Spawns a scoped shell blocking `kubectl` cluster write verbs — a strong UX validation of read-only defaults.
* **Optional `fzf` fuzzy selection:** Pipes cluster `contexts` and `namespaces` into `fzf` for instant keyboard filtering.
* **Shared `~/.kube/config` race condition:** Mutating one global `current-context` field creates dangerous cross-tab confusion when parallel coding agents run concurrently.
* **Comment-preserving `YAML` edits:** Imports `kyaml` (`v0.21.1`) so switching `current-context` avoids stripping formatting inside `~/.kube/config`.
* **Why Sharbh supersedes it:** Sharbh supersedes global `~/.kube/config` mutators natively inside pure-Rust `srx-ui` / `srx-tui` (`srxd`, `srx-policy`, `srx-sandbox`) with per-session pinned `KUBECONFIG` isolation, visible context badges, and read-only default gates (`AGENTS.md`).

```mermaid
flowchart LR
    Tab["Sharbh Session / Worktree Tab"] --> Pin["Per-Session Scratch KUBECONFIG + Badge"]
    Pin --> Read["srx-policy Read-Only Default (Apache-2.0, Rust)"]
    Read -.->|"No Global ~/.kube/config Mutation"| K8s["Target Kubernetes Cluster"]
```

---

## Release Notes and Feature Evolution

* **`v0.11.0` (`2026-03-27`, pushed `2026-10-11`, `20,218` stars, `Apache-2.0`):** Added `kubectx -r` launching a read-only shell where cluster edits via `kubectl` are blocked.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/ahmetb/kubectx`, `go 1.25.0`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cmd/`, `internal/`, `completion/`, `.krew/`, `test/`, `.goreleaser.yml`.
* **Legacy files:** Root still retains legacy shell wrappers `kubectx` and `kubens`.

---

## Developer Workflow Analysis

1. **Supersede global context switches:** Pin an isolated scratch `KUBECONFIG` and visible context badge per Sharbh session/worktree instead of mutating `~/.kube/config`.
2. **Adopt `kubectx -r` mindset natively:** Default cluster-connected agent sessions to read-only verbs via `srx-policy` (`Cedar`).
3. **Never race parallel agent tabs:** Eliminate shared global `current-context` state across concurrent sessions.
4. **Keep pure-Rust picker UX:** Render fuzzy context/namespace switching directly in `srx-ui` / `srx-tui` without requiring Go or `fzf`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `20,218` stars and `1,397` forks on `ahmetb/kubectx` (`Apache-2.0`), release `v0.11.0`.
* **Switch latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Cross-tab `current-context` hijacking:** Running `kubectx prod` in one terminal silently switches `~/.kube/config` for every other terminal, script, and coding agent on the machine.
* **Incomplete shell-only read-only guards:** A `kubectl`-only shell wrapper (`-r`) cannot stop other tools (`helm`, `argocd`, SDK scripts) from reading ambient `~/.kube/config` write creds unless enforced at the sandbox/token layer.
* **File locking & formatting races:** Concurrent writes to `~/.kube/config` risk corrupted or partial kubeconfig files.
* **User pain points:** Classic "applied to prod instead of staging" incident class caused by global mutable context state.

---

## SWOT Analysis

* **Strengths:** Iconic tiny DX utility (`20,218` stars, `Apache-2.0`), zero learning curve, `fzf` ergonomics, and `v0.11.0` `kubectx -r` read-only shell.
* **Weaknesses:** Mutates global `~/.kube/config` affecting every concurrent tab/agent; shell-level `-r` does not constrain non-`kubectl` binaries.
* **Opportunities:** Sharbh absorbs the fast fuzzy-switch UX into per-session isolated `KUBECONFIG` locks with `Cedar` read-only enforcement.
* **Threats:** Built-in terminal plugins (`kubie`), `k9s`, and ADE context managers replace standalone context switchers.

---

## Competitive Positioning and TCO

| Dimension | kubectx (`v0.11.0`) | Sharbh Session Context (`srx-ui` / `srx-tui`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.25.0`) + shell | Pure Rust (`Edition 2024`) |
| State scope | Global `~/.kube/config` | Per-session isolated `KUBECONFIG` |
| Read-only guard | `-r` shell (`kubectl` only) | `srx-policy` (`Cedar`) + `srx-sandbox` |
| Fuzzy picker | External `fzf` dependency | Built-in native palette |
| Role in Sharbh | **`Supersede`** | First-party context manager |

* **Operational TCO:** Eliminates the cross-tab "wrong cluster" incident class and removes another Go CLI + `fzf` pairing from workstations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / Kubernetes operator:** Wants instant context/namespace switching with zero risk of flipping another open tab to production.
* **Parallel agent engineer:** Wants each worktree/agent session pinned strictly to its own cluster context and read-only scope.
* **Security team:** Wants real token/policy read-only isolation rather than wrapper-only `kubectl` shell blocks.
* **Switching costs:** Near zero; Sharbh keeps fast fuzzy-jump ergonomics while eliminating global kubeconfig mutation.

---

## STRIDE Threat Model

| Category | Risk in kubectx (`v0.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Tab thinks it targets `dev`, hits `prod` | Persistent per-session context badge |
| **Tampering** | Global `~/.kube/config` mutated | Immutable per-session scratch copy |
| **Repudiation** | Silent switch before destructive op | Record context + op in `srx-audit.db` |
| **Information Disclosure** | Ambient tokens visible to all tools | Strip creds in `srx-sandbox` |
| **Denial of Service** | Concurrent `~/.kube/config` race | Per-session read-only file snapshot |
| **Elevation of Privilege** | Non-`kubectl` tool bypasses `-r` | Enforce `Cedar` policy + RBAC token |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Parallel tab flips global to `prod` | Accidental prod mutation | Critical | Context lock | Use isolated per-session `KUBECONFIG` |
| Non-`kubectl` CLI bypasses `-r` | Unintended cluster write | High | Policy gate | Enforce read-only at `srx-policy` layer |
| Concurrent edit corrupts kubeconfig | Broken cluster CLI | Medium | Read-only snap | Stop mutating shared `~/.kube/config` |
| Missing `fzf` degrades UX | Slow manual selection | Low | Native UI | Built-in Rust fuzzy context picker |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, SREs, and DevOps engineers juggling multiple clusters and namespaces daily. |
| **Positioning & Messaging** | Markets faster switching between Kubernetes clusters and namespaces (`kubectx.dev`, `v0.11.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `ahmetb/kubectx` (`20,218` stars), Homebrew, Krew, APT, Chocolatey, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI (`$0`); no commercial SaaS tier. Maintainer funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure bottom-up DevOps virality: nearly every Kubernetes onboarding doc recommends installing `kubectx` and `kubens`. |
| **Ecosystem, Partnerships & Moats** | Iconic `20,218`-star brand, zero-config simplicity, Krew plugin familiarity, and `v0.11.0` `kubectx -r` read-only shell. |
| **Retention, Expansion & Risks** | High habit retention; single-purpose scope and global kubeconfig mutation drive migration to isolated session tools (`kubie`, Sharbh). |

### Sharbh Counter-GTM Playbook

* **Native pure-Rust replacement wedge:** Supersede global `~/.kube/config` switchers natively inside `srx-ui` / `srx-tui` with built-in fuzzy selection and zero external `fzf` dependency.
* **Migration path to pure-Rust Apache-2.0 Sharbh:** Keep instant context/namespace jump speed while isolating each session with its own pinned `KUBECONFIG` copy.
* **Auditability & governance counter-messaging:** Upgrade `kubectx -r` wrapper concepts into true `srx-policy` (`Cedar`) and `srx-sandbox` read-only enforcement (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes kubectx Effective Today

* Makes Kubernetes context/namespace switching effortless (`20,218` stars, `Apache-2.0`, `v0.11.0`) and introduced `kubectx -r` read-only shells.

### How Sharbh Outperforms or Uses It

* **Zero global mutation:** Pins a scratch `KUBECONFIG` snapshot per session/worktree so concurrent tabs never interfere.
* **True read-only enforcement:** Gates cluster writes through `srx-policy` (`Cedar`) and `srx-sandbox`, covering every CLI rather than only `kubectl`.
* **Built-in fuzzy UX:** Replaces Go + `fzf` pairing with a native pure-Rust palette and persistent context badge.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mutating the shared global `~/.kube/config` file across concurrent terminals and agent sessions.
* Relying on shell-only `-r` wrappers that non-`kubectl` tools can bypass.
* Requiring separate Go + `fzf` utilities for basic cluster context switching.

---

## Primary Sources

* [ahmetb/kubectx Repository (Apache-2.0)](https://github.com/ahmetb/kubectx)
* [kubectx Official Website](https://kubectx.dev)
* [kubectx `v0.11.0` Release Notes](https://github.com/ahmetb/kubectx/releases/tag/v0.11.0)

---

## Cross-References

* [K9s Dossier](../k9s/README.md)
* [Stern Dossier](../stern/README.md)
* [fzf Dossier](../fzf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
