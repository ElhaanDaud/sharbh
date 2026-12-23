# Traefik

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [traefik/traefik](https://github.com/traefik/traefik) *(`traefik.io`)*
* **Access & License:** Open-source, **MIT** (`LICENSE.md`)
* **Language / Stack:** **Go** (`go 1.27.0`, toolchain `go1.27.5`) cloud-native application proxy and Kubernetes Gateway/Ingress controller (`lego/v5`, `docker/cli`, AWS SDK v2, `fsnotify`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Traefik** (`traefik/traefik`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `traefik/traefik` | SPDX `MIT` | release `v3.8.3` | stars `66,130` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `traefik` Go binary (`cmd/`) configured via static flags, YAML/TOML files, or dynamic orchestrator labels. |
| **TUI** | None | Logs and web dashboard only. |
| **Desktop GUI** | None | Headless proxy daemon. |
| **IDE** | Partial | Ships `AGENTS.md` and `CLAUDE.md` in root repo for AI-assisted development. |
| **Web** | Full | Built-in read-only dashboard inspecting routers, services, middlewares, and TLS certificates. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | Responsive dashboard only. |
| **TV** | Partial | Dashboard metrics usable on ops monitors alongside Prometheus/OTel sinks. |

### Hidden Flags, Environment Variables, and Wrappers

* **Redirected repo history:** `containous/traefik` redirects cleanly to `traefik/traefik` on GitHub.
* **Triple-branch CVE patching (`2026-12-17`):** Simultaneously shipped `v3.8.3` (3 GHSAs), `v3.7.23` (3 GHSAs), and `v2.11.67` (`GHSA-7vpc-68c2-vjw4`).
* **TLS observability & TCP timeouts:** `v3.8.3` adds the `TLSCurve` access-log field (`#12714`), bumps `lego/v5` to `v5.10.3`, and `v2.11.67` applies entryPoint `readTimeout` to TCP router TLS handshakes.
* **Agent-aware repo:** Root tree ships both `AGENTS.md`, `CLAUDE.md`, `.claude`, `flake.nix`, and `.golangci.yml`.

---

## Core Concepts and Technical Mechanisms

* **Dynamic provider discovery:** Watches Kubernetes Ingress/Gateway API, Docker (`docker/cli v29.10.2`), AWS ECS/EC2/SSM (`aws-sdk-go-v2`), and local files (`fsnotify v1.10.1`) to reconfigure routes with zero restarts.
* **Automated ACME TLS (`lego/v5`):** Uses `github.com/go-acme/lego/v5` (`v5.10.3`) for automated certificate issuance and renewal across DNS/HTTP/TLS challenges.
* **Middleware pipeline:** Chains auth, rate-limiting, compression (`brotli v1.2.7`), headers, and circuit-breaking middlewares between entrypoints and backend services.
* **Multi-version maintenance:** Maintains active `v3.8`, `v3.7`, and legacy `v2.11` lines with synchronized GHSA backports (`2026-12-17`).
* **Rich Go dependency graph (`go.mod`):** Pulls cloud SDKs (`aws-sdk-go-v2`), Docker client (`v29.10.2+incompatible`), `go-socks5`, `go-http-auth`, and `systemd/v22`.
* **Why Sharbh uses it as Interop:** Sharbh focuses on local/multi-agent ADE execution in pure Rust (`srxd`) and treats Traefik (`MIT`) as an optional cloud-native ingress/proxy `Interop` target for Kubernetes and Docker Compose stacks.

```mermaid
flowchart LR
    K8s["Docker / K8s Gateway Manifests"] --> Sbx["srx-sandbox (Config Lint)"]
    Sbx -.->|"Optional Interop"| Tr["Traefik v3.8.3 (MIT)"]
    Tr --> MW["Middlewares + lego/v5 ACME"]
    MW --> Svc["Backend Services + Access Logs"]
```

---

## Release Notes and Feature Evolution

* **`v3.8.3` (`2026-12-17`, pushed `2026-12-22`, `66,130` stars, `MIT`):** Fixes `GHSA-7vpc-68c2-vjw4`, `GHSA-h7j7-gm2j-mq6j`, and `GHSA-jh7r-pf92-7jp8`; adds `TLSCurve` access-log field; bumps `lego/v5` (`v5.10.3`) and `docker/cli` (`v29.10.2`).
* **`v3.7.23` (`2026-12-17`):** Backports the same three GHSA fixes plus `TLSCurve` and `lego/v5.10.3` onto `v3.7`.
* **`v2.11.67` (`2026-12-17`):** Backports `GHSA-7vpc-68c2-vjw4`, bumps `lego/v5` and `docker/cli`, and applies entryPoint `readTimeout` to TCP router TLS handshakes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/traefik/traefik/v3`, `go 1.27.0`, `toolchain go1.27.5`, `LICENSE.md` (`MIT`, Copyright Containous SAS / Traefik Labs).
* **Config model:** Static configuration (`traefik.yml`/TOML/CLI flags) plus dynamic providers (Docker labels, K8s CRDs/Gateway API, file provider).
* **Commercial boundary:** Core proxy is `MIT`; Traefik Labs also sells Traefik Enterprise / Hub (pricing and ARR `Undisclosed`).

---

## Developer Workflow Analysis

1. **Validate manifests offline:** Lint static/dynamic YAML configs and Docker labels inside `srx-sandbox` without exposing the Docker socket.
2. **Enforce `v3.8.3+` / `v3.7.23+` / `v2.11.67+`:** Alert operators running older releases due to the three `2026-12-17` GHSA advisories.
3. **Never mount raw Docker socket unsafely:** Use read-only socket proxies instead of granting full host Docker socket access to ingress containers.
4. **Keep Sharbh core lean:** Avoid embedding Go cloud-SDK proxy dependencies inside Sharbh binaries.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `66,130` stars and `6,406` forks on `traefik/traefik` (`MIT`), release `v3.8.3`.
* **Proxy latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Recent GHSA wave (`2026-12-17`):** Three advisories patched across `v3.8.3` and `v3.7.23` (one on `v2.11.67`) reinforce the need for rapid edge-proxy patching.
* **Docker socket privilege escalation:** Common Compose examples mount `/var/run/docker.sock` directly into Traefik, granting host-root equivalence if the proxy is compromised.
* **TCP handshake timeout gap (`v2.11.67`):** EntryPoint `readTimeout` was previously omitted on TCP router TLS handshakes, creating Slowloris exposure.
* **User pain points:** Steep `v2 -> v3` migration guide complexity; large dependency tree (`aws-sdk-go-v2`, Docker CLI); insecure dashboard flags if enabled publicly.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`66,130` stars), dynamic Docker/K8s/ECS discovery, `lego/v5` ACME, synchronized triple-branch CVE patching (`2026-12-17`), and `AGENTS.md`/`CLAUDE.md`.
* **Weaknesses:** Heavy Go dependency footprint; Docker socket privilege trap in default guides; complex `v2 -> v3` migration surface.
* **Opportunities:** Clean `MIT` cloud-native ingress `Interop` target alongside `caddy` (`Apache-2.0`) for Sharbh users managing K8s or Compose deployments.
* **Threats:** Competes with `caddy`, Envoy Gateway, nginx, and cloud-managed load balancers.

---

## Competitive Positioning and TCO

| Dimension | Traefik (`v3.8.3`) | Sharbh Transport (`srxd` / `rustls`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.0`) | Pure Rust (`Edition 2024`) |
| Discovery | Docker, K8s Gateway, ECS, files | Local daemon + `iroh` P2P |
| ACME TLS | `lego/v5` (`v5.10.3`) | `rustls` + pinned identities |
| Dashboard | Built-in web UI | Sharbh native observability pane |
| Role in Sharbh | Optional ingress/proxy `Interop` | First-party ADE transport |

* **Operational TCO:** Allows teams to keep Traefik for K8s/Docker ingress without pulling Go cloud SDKs into Sharbh's local ADE runtime.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants zero-restart route discovery across Kubernetes Gateway API, Ingress, Docker Compose, and AWS ECS.
* **DevOps operator:** Wants ACME TLS automation, `TLSCurve` access logging (`v3.8.3`), and predictable CVE patch branches.
* **Security team:** Wants patched `v3.8.3+` releases, disabled insecure dashboards, and restricted Docker socket access.
* **Switching costs:** Medium for large CRD/label estates; zero for Sharbh core because Traefik stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Traefik (`v3.8.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed `X-Forwarded-*` headers | Enforce trusted proxy IP allowlists |
| **Tampering** | Compromised container alters labels | Restrict provider scopes + verify manifests |
| **Repudiation** | Missing TLS metadata in access log | Enable `TLSCurve` (`v3.8.3+`) + structured logs |
| **Information Disclosure** | Public `--api.insecure=true` dashboard | Block insecure API flags in config lint |
| **Denial of Service** | TCP handshake stall (`v2.11.67` fix) | Require patched versions + handshake timeouts |
| **Elevation of Privilege** | Direct `/var/run/docker.sock` mount | Recommend read-only socket proxy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Running `< v3.8.3` / `< v3.7.23` | 3 known GHSAs | High | Version probe | Alert and pin patched release floor |
| `--api.insecure=true` on public bind | Route/config leak | Critical | Config lint | Reject insecure dashboard flags |
| RW Docker socket mounted in container | Host takeover risk | Critical | Compose audit | Require filtered read-only socket proxy |
| `v2 -> v3` rule syntax drift | Dropped routes | Medium | Migration check | Validate static/dynamic YAML pre-deploy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DevOps teams, and Kubernetes/Docker operators needing dynamic ingress, Gateway API, and automated TLS. |
| **Positioning & Messaging** | Markets "The Cloud Native Application Proxy" (`traefik.io`, `v3.8.3`) uniting auto-discovery, middlewares, and ACME under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `traefik/traefik` (`66,130` stars), Docker Hub, Helm charts, GitHub releases, and cloud marketplace listings. |
| **Pricing, Packaging & Monetization** | Free `MIT` proxy (`$0`) paired with commercial Traefik Enterprise / Hub tiers. Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core PLG motion: bottom-up Docker Compose and K8s adoption converting regulated enterprises to Traefik Hub/Enterprise. |
| **Ecosystem, Partnerships & Moats** | Early dynamic-discovery pioneer, broad orchestrator providers (Docker, K8s, ECS), `lego/v5` integration, and long-term `v2`/`v3` support. |
| **Retention, Expansion & Risks** | Heavy K8s CRD/label estates create moderate stickiness; Envoy Gateway and `caddy` compete on performance and simplicity. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support Traefik (`MIT`) YAML/label linting and sandbox testing as optional `Interop` without bundling Go proxy code in Sharbh core.
* **Zero-lock-in land-and-expand path:** Let platform teams keep Traefik for cluster ingress while Sharbh accelerates multi-agent code, audit, and config reviews.
* **Boundary messaging:** Flag `< v3.8.3` / `< v3.7.23` / `< v2.11.67` GHSA exposures, `--api.insecure=true`, and raw Docker socket mounts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Traefik Effective Today

* Combines `MIT` licensing (`66,130` stars, `v3.8.3`), zero-restart provider discovery across Docker/K8s/ECS, `lego/v5` ACME, and disciplined triple-branch CVE patching (`2026-12-17`).

### How Sharbh Outperforms or Uses It

* **Optional ingress `Interop`:** Lints and tests Traefik manifests inside `srx-sandbox` without mounting host Docker sockets.
* **Pure-Rust edge primitives:** Keeps Sharbh's own transport memory-safe and dependency-light in `srxd`.
* **Security guardrails:** Automatically flags GHSA patch floors, insecure dashboards, and overly broad socket mounts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring privileged Docker socket mounts for routine service discovery.
* Enabling insecure unauthenticated dashboards via a single convenience flag.
* Pulling dozens of cloud provider SDKs into local developer tooling.

---

## Primary Sources

* [traefik/traefik Repository (MIT)](https://github.com/traefik/traefik)
* [Traefik Official Website](https://traefik.io)
* [Traefik `go.mod`](https://github.com/traefik/traefik/blob/master/go.mod)
* [Traefik `v3.8.3` Release Notes](https://github.com/traefik/traefik/releases/tag/v3.8.3)

---

## Cross-References

* [Caddy Dossier](../caddy/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [Pulumi Dossier](../pulumi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
