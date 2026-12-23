# Kustomize

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/kustomize](https://github.com/kubernetes-sigs/kustomize) *(`kustomize.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go.work`, `Go 1.27`) template-free Kubernetes YAML overlay customization tool (`api/`, `kyaml/`, `kustomize/`, `cmd/`, `plugin/`, `functions/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kustomize** (`kubernetes-sigs/kustomize`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/kustomize` | SPDX `Apache-2.0` | release `kustomize/v5.8.3` | stars `12,241` | pushed `2026-12-20` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone `kustomize build`, `edit`, and `cfg` CLI plus built-in `kubectl apply -k` integration. |
| **TUI** | None | CLI output and YAML manifests only. |
| **Desktop GUI** | None | Headless CLI and Go SDK (`api/`, `kyaml/`). |
| **IDE** | Partial | Standard Kubernetes YAML/JSON schema support; no dedicated IDE plugin required. |
| **Web** | None | No built-in web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dependency slimming (`kustomize/v5.8.3`):** Removed dependencies and compressed blobs that blocked bumping `kustomize-in-kubectl`, with zero functional behavior changes.
* **Go workspace layout (`go.work`):** Splits `api` (`v0.21.3`), `cmd/config` (`v0.21.3`), `kyaml` (`v0.21.3`), and `kustomize` on `Go 1.27` with latest `kube-openapi` (`#6310`).
* **Exec/Alpha plugins (`--enable-alpha-plugins`, `--enable-exec`):** Allow arbitrary local host binaries or containers to mutate YAML during builds if enabled.
* **Helm chart inflation (`--enable-helm`):** Shells out to external `helm` binaries, expanding trust boundary to chart repositories and templates.

---

## Core Concepts and Technical Mechanisms

* **Template-free `YAML` overlays:** Layers `base/` and `overlays/` directories (`kustomization.yaml`) using strategic merge patches and `JSON6902` patches rather than whitespace-fragile Go templates.
* **Modular `kyaml` AST engine:** Manipulates Kubernetes `YAML` resource trees (`kyaml v0.21.3`, `api v0.21.3`) while preserving comments and formatting.
* **Built into `kubectl`:** Ships directly inside `kubectl` (`-k`) and GitOps controllers (`flux`, `argocd`), giving teams universal zero-install baseline support.
* **KRM `functions/` & `plugin/` model:** Supports containerized or executable manifest transformers when pure declarative patches are insufficient.
* **Offline deterministic rendering:** Runs `kustomize build` cleanly with zero `KUBECONFIG` credentials when exec/Helm plugins remain disabled.
* **Why Sharbh uses it as Interop:** Sharbh keeps config validation fast in pure-Rust `srx-sandbox` (`srx-verify`) and invokes external `kustomize` (`Apache-2.0`) strictly as optional offline `Interop` with exec/alpha/Helm flags disabled by default.

```mermaid
flowchart LR
    Repo["Repo kustomization.yaml Overlays"] --> Sbx["srx-sandbox (No --enable-exec / No KUBECONFIG)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| Kust["kustomize/v5.8.3"]
    Kust --> Diff["Rendered YAML Diff / Review"]
```

---

## Release Notes and Feature Evolution

* **`kustomize/v5.8.3` (`2026-10-08`, pushed `2026-12-20`, `12,241` stars, `Apache-2.0`):** Eliminated dependencies and compressed blobs blocking `kustomize-in-kubectl`, bumped to `Go 1.27` and latest `kube-openapi` (`#6310`), and updated `kyaml`, `cmd/config`, and `api` to `v0.21.3` (`#6318`, `#6320`, `#6321`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`go.work`):** Modules `api`, `cmd/config`, `kyaml`, `kustomize`, `plugin`, `functions` (`LICENSE` `Apache-2.0`).
* **Manifest entrypoint:** `kustomization.yaml` (`resources`, `patches`, `configMapGenerator`, `secretGenerator`, `images`).
* **Governance docs:** `ARCHITECTURE.md`, `OWNERS`, `ROADMAP.md`, `SECURITY_CONTACTS`, `.golangci.yml`.

---

## Developer Workflow Analysis

1. **Offline build without plugins:** Run `kustomize build` inside `srx-sandbox` with `--enable-exec`, `--enable-alpha-plugins`, and `--enable-helm` disabled by default.
2. **Strip `KUBECONFIG` on renders:** Rendering overlays needs zero live cluster credentials.
3. **Inspect rendered diff:** Review generated RBAC, image digests, and `secretGenerator` manifests inside Sharbh's diff pane before committing.
4. **Track `v5.8.3+`:** Benefit from cleaned-up dependencies, `Go 1.27`, and `kube-openapi` updates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,241` stars and `2,456` forks on `kubernetes-sigs/kustomize` (`Apache-2.0`), release `kustomize/v5.8.3`.
* **Overlay render timings:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Remote `resources:` fetches:** `kustomization.yaml` can reference remote Git URLs or HTTP manifests, introducing supply-chain drift unless pinned to commit SHAs.
* **Arbitrary exec via `--enable-exec` / alpha plugins:** Enabling exec plugins runs arbitrary local commands from untrusted repositories.
* **`load-restrictor` bypasses:** Setting `--load-restrictor LoadRestrictionsNone` allows reading files outside the overlay directory (path traversal risk).
* **User pain points:** Deep overlay inheritance becomes hard to trace; feature parity lag between standalone `kustomize` and embedded `kubectl -k`; slow major release cadence.

---

## SWOT Analysis

* **Strengths:** Clean template-free YAML patching (`12,241` stars, `Apache-2.0`), native `kubectl -k` inclusion, `flux`/`argocd` integration, and `v5.8.3` dependency cleanup.
* **Weaknesses:** Exec/alpha plugin host-execution flags; `--load-restrictor` traversal risks; remote unpinned Git `resources:` fetches; Go workspace complexity.
* **Opportunities:** Safer, lower-complexity offline `Interop` complement to `helm` inside Sharbh's `srx-sandbox` YAML review workflows.
* **Threats:** Competes with `helm` (`v4`), CUE, Jsonnet, and typed IaC (`pulumi`, `cdk8s`).

---

## Competitive Positioning and TCO

| Dimension | Kustomize (`v5.8.3`) | Sharbh Sandbox Workflow (`MIT` Core) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`Go 1.27`) multi-module | Pure Rust (`Edition 2024`) |
| Template model | Declarative YAML overlays | Reviews rendered diff safely |
| Plugin safety | Opt-in `--enable-exec` | Disabled by default in `srx-sandbox` |
| Load restrictor | Default root-confined | Keep root-confined strictly |
| Role in Sharbh | Optional K8s `Interop` | First-party review & gate |

* **Operational TCO:** Eliminates fragile Go template syntax errors while preventing unreviewed exec plugins and path escapes during local overlay checks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / GitOps engineer:** Wants clean, template-free environment overlays (`dev`, `staging`, `prod`) compatible with `kubectl`, `flux`, and `argocd`.
* **Security engineer:** Wants root-confined `load-restrictor`, disabled exec plugins, and SHA-pinned remote `resources:` URLs.
* **Backend engineer:** Wants deterministic rendered YAML diffs visible inside Sharbh PR reviews without touching live clusters.
* **Switching costs:** Low to adopt for raw YAML manifests; medium for teams invested in deep overlay hierarchies or custom KRM functions.

---

## STRIDE Threat Model

| Category | Risk in Kustomize (`v5.8.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unpinned remote Git `resources:` | Require pinned commit SHA refs |
| **Tampering** | Overlay patch weakens RBAC/PSS | Inspect rendered `kustomize build` diff |
| **Repudiation** | Unrecorded manual `kubectl -k` | Log build receipts in `srx-audit.db` |
| **Information Disclosure** | `LoadRestrictionsNone` reads host files | Keep default root `load-restrictor` |
| **Denial of Service** | Cyclic overlay / huge generator | Enforce timeout + memory cap |
| **Elevation of Privilege** | `--enable-exec` runs host binary | Block exec/alpha/Helm flags by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `--load-restrictor=None` on untrusted repo | Local file read leak | Critical | Flag policy | Block non-default load restrictor |
| `--enable-exec` runs malicious script | Arbitrary code exec | Critical | Flag policy | Disable exec/alpha plugins in sandbox |
| Unpinned remote Git base changes | Silent drift in prod | High | URL lint | Pin commit SHAs on remote resources |
| Deep patch accidentally drops limits | Cluster instability | Medium | Diff review | Inspect rendered YAML before apply |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, GitOps teams, and SREs preferring declarative YAML overlays over Go templating. |
| **Positioning & Messaging** | Markets template-free Kubernetes YAML customization (`kustomize/v5.8.3`) built directly into `kubectl` under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/kustomize` (`12,241` stars), built-in `kubectl -k`, Homebrew, Go releases, and GitOps controllers. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` Kubernetes SIG project (`$0`); no commercial SaaS tier. Upstream funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction ecosystem distribution: shipping inside `kubectl` makes Kustomize immediately available on every Kubernetes workstation. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs` stewardship, native `flux`/`argocd` integration, and clean `kyaml` AST foundation. |
| **Retention, Expansion & Risks** | Strong baseline stickiness; `helm` dominates third-party app distribution while typed IaC appeals to larger orgs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `kustomize build` as optional offline `Apache-2.0` `Interop` inside `srx-sandbox` without adding Go K8s modules to Sharbh core.
* **Zero-lock-in land-and-expand path:** Let teams validate overlays and review rendered diffs safely while keeping `KUBECONFIG` stripped.
* **Boundary messaging:** Block `--enable-exec`, `--enable-alpha-plugins`, and `LoadRestrictionsNone` by default, and flag unpinned remote Git bases (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Kustomize Effective Today

* Offers template-free, comment-preserving Kubernetes customization (`12,241` stars, `Apache-2.0`, `v5.8.3`) built natively into `kubectl`, `flux`, and `argocd`.

### How Sharbh Outperforms or Uses It

* **Hardened offline `Interop`:** Runs `kustomize build` inside `srx-sandbox` with `KUBECONFIG` stripped and exec/alpha/Helm flags disabled.
* **Path-traversal protection:** Keeps the root-confined `load-restrictor` active to prevent reading files outside the overlay directory.
* **Clear diff review:** Surfaces full rendered YAML diffs for operator sign-off before GitOps pushes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Enabling arbitrary `--enable-exec` plugin execution on untrusted repositories.
* Disabling `load-restrictor` path boundaries during local manifest generation.
* Bundling Go `kubernetes-sigs` libraries inside Sharbh's pure-Rust workspace.

---

## Primary Sources

* [kubernetes-sigs/kustomize Repository (Apache-2.0)](https://github.com/kubernetes-sigs/kustomize)
* [Kustomize `kustomize/v5.8.3` Release Notes](https://github.com/kubernetes-sigs/kustomize/releases/tag/kustomize%2Fv5.8.3)
* [Kustomize Architecture Doc](https://github.com/kubernetes-sigs/kustomize/blob/master/ARCHITECTURE.md)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Flux Dossier](../flux/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
