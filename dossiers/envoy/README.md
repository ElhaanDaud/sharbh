# Envoy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [envoyproxy/envoy](https://github.com/envoyproxy/envoy) *(`envoyproxy.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **C++** (Bazel `MODULE.bazel`) CNCF-graduated L4/L7 edge and service proxy (xDS APIs, HTTP/1-2-3, gRPC, WASM filters)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Envoy** (`envoyproxy/envoy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `envoyproxy/envoy` | SPDX `Apache-2.0` | release `v1.40.2` | stars `29,448` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `envoy` C++ binary supporting `--mode validate`, static YAML/JSON bootstrap, and dynamic xDS control planes. |
| **TUI** | None | Admin HTTP endpoint and structured access logs only. |
| **Desktop GUI** | None | Headless high-throughput proxy daemon. |
| **IDE** | None | Managed via xDS control planes, Kubernetes Gateway API, or YAML configs. |
| **Web** | Partial | Local loopback admin HTTP interface for stats, clusters, and config dumps (never expose publicly). |
| **Mobile** | None | No mobile app (separate Envoy Mobile library exists outside core CLI). |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CA trust bundle security fix (`v1.40.2` / `v1.39.6`):** Both releases (`2026-10-27`) updated the `distroless` base image `ca-certificates` package (`20250419+deb13u1`) to drop compromised eMudhra intermediate CA roots.
* **Offline config validation:** `envoy --mode validate -c <config>` checks static bootstrap schemas before deploying proxy changes.
* **Bazel modular build (`MODULE.bazel`):** Tracks `version = "1.41.0-dev"` on main with massive C++ dependency trees unsuitable for local ADE embedding.
* **Multi-branch LTS posture:** Maintains parallel `v1.40.x` and `v1.39.x` security branches.

---

## Core Concepts and Technical Mechanisms

* **`xDS` dynamic control-plane API:** Standardizes `Listener`, `Route`, `Cluster`, and `Endpoint` discovery across Kubernetes Gateway API, Istio, Cilium, and custom proxies.
* **Extensible `L4`/`L7` filter chain:** Terminates `TLS`/`mTLS`, `HTTP/1.1`, `HTTP/2`, `HTTP/3`, `gRPC`, rate limiting, `ext_authz`, and optional `Wasm`/`Lua` filters on a single event loop.
* **First-class observability:** Exports rich `Prometheus` stats, OpenTelemetry (`OTLP`) traces, and structured access logs natively.
* **High C++ & Bazel build footprint:** Compiles large C++ network/`TLS`/filter stacks via Bazel (`MODULE.bazel`), strictly external to Sharbh's pure-Rust workspace.
* **Supply-chain CA hygiene (`v1.40.2`):** Demonstrates that container base-image trust stores (`ca-certificates`, `distroless`) are as critical as proxy code patches.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `rustls`/`quinn` for its own `srxd` `HTTP/3` and WebTransport edge and invokes external `envoy` (`Apache-2.0`) strictly as optional `Interop` for offline `envoy.yaml` validation inside `srx-sandbox` and service-mesh repos.

```mermaid
flowchart LR
    Cfg["Repo envoy.yaml / xDS Config"] --> Sbx["srx-sandbox (--mode validate)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| Env["Envoy v1.40.2 Proxy"]
    Env --> TLS["Patched Distroless CA + mTLS"]
    TLS --> Mesh["Backend Services / OTel"]
```

---

## Release Notes and Feature Evolution

* **`v1.40.2` (`2026-10-27`, pushed `2026-12-23`, `29,448` stars, `Apache-2.0`):** Security release updating `distroless` base `ca-certificates` (`20250419+deb13u1`) to remove compromised eMudhra intermediate CA roots.
* **`v1.39.6` (`2026-10-27`):** Synchronized eMudhra intermediate CA revocation update on the `v1.39` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build manifest (`MODULE.bazel`):** `name = "envoy"`, `version = "1.41.0-dev"`, `LICENSE` (`Apache-2.0`).
* **Config format:** Versioned protobuf-backed YAML/JSON bootstrap files (`static_resources`, `dynamic_resources`, `admin`).
* **Validation command:** `envoy --mode validate -c <path>`.

---

## Developer Workflow Analysis

1. **Validate offline inside sandbox:** Run `envoy --mode validate` inside `srx-sandbox` on repos carrying Envoy bootstrap YAML.
2. **Enforce `v1.40.2+` / `v1.39.6+` CA floor:** Alert operators using older images that still trust compromised eMudhra CA roots.
3. **Lock down admin interface:** Never bind Envoy's `admin` HTTP port beyond loopback; it exposes `/quitquitquit` and live `/config_dump`.
4. **Keep `srxd` pure Rust:** Use `rustls`/`quinn` natively for Sharbh transport instead of bundling C++ Envoy.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `29,448` stars on `envoyproxy/envoy` (`Apache-2.0`), release `v1.40.2`.
* **Proxy latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Base-image CA compromise (`v1.40.2`):** Outdated `distroless` images trusted compromised eMudhra intermediate CAs until `ca-certificates 20250419+deb13u1` rolled out.
* **Admin endpoint blast radius:** Publicly exposed Envoy admin ports leak full routing topology/secrets via `/config_dump` and permit DoS via `/quitquitquit`.
* **C++ memory-safety & filter surface:** Large C++ parser surface across HTTP/1-2-3, gRPC, and optional Lua/Wasm filters requires disciplined LTS patching.
* **User pain points:** Verbose protobuf-YAML configs; heavy Bazel compilation; steep operational complexity outside managed control planes (Envoy Gateway/Istio).

---

## SWOT Analysis

* **Strengths:** CNCF-graduated L4/L7 data-plane standard (`29,448` stars, `Apache-2.0`), universal xDS APIs, deep HTTP/3 + gRPC + OTel support, and fast CA/CVE response (`v1.40.2`).
* **Weaknesses:** Heavy C++/Bazel footprint; verbose raw YAML configs; dangerous admin endpoint if misbound; C++ memory-safety maintenance load.
* **Opportunities:** Clean `Apache-2.0` `Interop` target for cloud-native repos using Envoy Gateway, Istio, or raw Envoy configs.
* **Threats:** Competes with `caddy` and `traefik` on simpler single-node edge deployments.

---

## Competitive Positioning and TCO

| Dimension | Envoy (`v1.40.2`) | Sharbh Transport (`srxd` / `rustls`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | C++ (Bazel `MODULE.bazel`) | Pure Rust (`Edition 2024`) |
| Config model | Verbose xDS / protobuf YAML | Minimal typed TOML/YAML |
| TLS trust store | Distroless `ca-certificates` | Audited `webpki-roots` / `rustls` |
| Control API | Loopback HTTP admin (`config_dump`) | Signed capability IPC |
| Role in Sharbh | Optional edge/mesh `Interop` | First-party ADE transport |

* **Operational TCO:** Lets platform teams keep Envoy's industry-standard mesh data plane without importing C++/Bazel complexity into Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / mesh engineer:** Wants programmable L7 routing, mTLS, xDS control planes, and rich gRPC/HTTP/3 telemetry.
* **SRE operator:** Wants fast offline `--mode validate` checks and timely CA/security image rebuilds (`v1.40.2`).
* **Security team:** Wants revoked compromised CAs (`eMudhra` fix), loopback-only admin endpoints, and vetted Wasm/filter extensions.
* **Switching costs:** High for large xDS/Istio estates; zero for Sharbh core because Envoy stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Envoy (`v1.40.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised eMudhra CA (`< v1.40.2`) | Require `v1.40.2+` / `v1.39.6+` CA bundle |
| **Tampering** | Untrusted xDS/Lua/Wasm filter code | Pin signed images + vetted filters only |
| **Repudiation** | Missing request trace correlation | Preserve OTel trace IDs + access logs |
| **Information Disclosure** | Exposed admin `/config_dump` | Block non-loopback admin bindings in lint |
| **Denial of Service** | Exposed `/quitquitquit` or HTTP flood | Loopback admin + rate-limit filters |
| **Elevation of Privilege** | C++ parser exploit in filter chain | Run non-root distroless containers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Container `< v1.40.2` trusts bad CA | MITM TLS risk | Critical | Image/tag probe | Enforce `v1.40.2+` / `v1.39.6+` rebuild |
| Admin port exposed on `0.0.0.0` | Secret dump / kill | Critical | YAML lint | Require `127.0.0.1` admin address |
| Invalid bootstrap YAML deployed | Proxy crash loop | High | `--mode validate` | Run offline validation in CI |
| Untrusted Lua/Wasm filter loaded | Data-plane tamper | High | Filter audit | Pin digests + review filter code |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams, service-mesh operators, and enterprises running high-scale L4/L7 proxies and API gateways. |
| **Positioning & Messaging** | Markets the CNCF-graduated high-performance C++ edge and service proxy (`envoyproxy.io`, `v1.40.2`) powered by xDS under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `envoyproxy/envoy` (`29,448` stars), distroless OCI images, Envoy Gateway, Istio, Cilium, and major cloud meshes. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` proxy (`$0`); ecosystem vendors sell managed gateways and meshes. Vendor ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Infrastructure standard pull: embedded invisibly beneath Istio, Contour, Ambassador, Cilium, and Envoy Gateway. |
| **Ecosystem, Partnerships & Moats** | De facto xDS API standard, battle-tested cloud scale, CNCF graduated governance, and wide vendor backing. |
| **Retention, Expansion & Risks** | Deep mesh stickiness; `caddy` and `traefik` stay far simpler for solo developers and small Compose stacks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run `envoy --mode validate` offline inside `srx-sandbox` as `Apache-2.0` `Interop` while keeping Sharbh transport pure Rust (`rustls`/`quinn`).
* **Zero-lock-in land-and-expand path:** Let mesh teams keep Envoy data planes untouched while Sharbh flags stale CA bundles and unsafe admin bindings pre-merge.
* **Boundary messaging:** Enforce `v1.40.2+`/`v1.39.6+` CA revocations, loopback-only admin listeners, and non-root distroless execution (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Envoy Effective Today

* Sets the cloud-native proxy standard (`29,448` stars, `Apache-2.0`, `v1.40.2`) with xDS APIs, HTTP/3/gRPC/OTel strength, offline `--mode validate`, and rapid CA revocation updates.

### How Sharbh Outperforms or Uses It

* **Optional mesh `Interop`:** Validates Envoy configs offline inside `srx-sandbox` with zero C++/Bazel build footprint in Sharbh.
* **Pure-Rust native edge:** Uses memory-safe `rustls`/`quinn` directly inside `srxd`.
* **Security linting:** Flags `< v1.40.2` CA trust bundles and non-loopback `admin` ports automatically.

### Structural Weaknesses Sharbh Refuses to Inherit

* Importing C++ and Bazel build chains into local developer tooling.
* Exposing unauthenticated admin endpoints (`/config_dump`, `/quitquitquit`).
* Relying on stale unpatched base-image `ca-certificates` bundles.

---

## Primary Sources

* [envoyproxy/envoy Repository (Apache-2.0)](https://github.com/envoyproxy/envoy)
* [Envoy Official Website](https://www.envoyproxy.io)
* [Envoy `MODULE.bazel`](https://github.com/envoyproxy/envoy/blob/main/MODULE.bazel)
* [Envoy `v1.40.2` Release Notes](https://github.com/envoyproxy/envoy/releases/tag/v1.40.2)

---

## Cross-References

* [Caddy Dossier](../caddy/README.md)
* [Traefik Dossier](../traefik/README.md)
* [Helm Dossier](../helm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
