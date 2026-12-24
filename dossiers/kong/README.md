# Kong

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [Kong/kong](https://github.com/Kong/kong) *(`konghq.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Lua / OpenResty** (`1.27.1.2`) + OpenSSL `3.5.8` + PCRE `10.48` + Bazel API and AI gateway (`.ci/`, `.devcontainer/`, `.github/`, `autodoc/`, `bin/`, `build/`, `changelog/`, `crate_locks/`, `kong/`, `scripts/`, `spec/`, `t/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kong** (`Kong/kong`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kong/kong` | SPDX `Apache-2.0` | release `3.9.5` | stars `44,539` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kong` CLI (`bin/`) managing migrations, DB-less config validation, startup, and health checks. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless gateway daemon with HTTP Admin API. |
| **IDE** | None | No official IDE plugin inside core OSS repo. |
| **Web** | Partial | Core OSS exposes `kong-admin-api.yml` REST API; Kong Manager GUI is separate/packaged externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `mashape/kong` redirects to `Kong/kong` on GitHub.
* **Rust/Bazel build metadata:** Repository root includes `MODULE.bazel`, `WORKSPACE`, and `crate_locks/` alongside `.requirements`.
* **Pinned native runtime stack (`.requirements`):** Bundles OpenResty `1.27.1.2`, OpenSSL `3.5.8`, PCRE `10.48`, LuaRocks `3.12.2`, Ada `2.9.2`, and `libexpat 2.8.4`.
* **Core Nginx modules:** Pins `lua-kong-nginx-module 0.18.0`, `lua-resty-lmdb 1.6.1`, and `lua-resty-events 0.3.1`.

---

## Core Concepts and Technical Mechanisms

* **OpenResty and NGINX data plane (`.requirements`):** Builds on OpenResty `1.27.1.2`, OpenSSL `3.5.8`, and PCRE `10.48` for high-throughput HTTP/gRPC proxying.
* **API and AI gateway positioning:** Routes standard REST/gRPC traffic alongside LLM and AI gateway plugins inside `kong/`.
* **DB-less LMDB config engine (`lua-resty-lmdb`):** Uses `lua-resty-lmdb` (`1.6.1`) for fast declarative configuration swaps without external PostgreSQL.
* **Worker event bus (`lua-resty-events`):** Coordinates config updates and cache invalidation across NGINX workers via `lua-resty-events` (`0.3.1`).
* **Native NGINX bindings (`lua-kong-nginx-module`):** Extends NGINX C hooks through `lua-kong-nginx-module` (`0.18.0`) for TLS and routing control.
* **OpenAPI Admin schema (`kong-admin-api.yml`):** Documents administrative REST endpoints alongside `kong.conf.default`.
* **URL and XML native libraries (`.requirements`):** Pins `Ada 2.9.2` and `libexpat 2.8.4` inside the Bazel-driven runtime build (`MODULE.bazel`, `crate_locks/`).
* **NGINX HTTP/2 security patches (`3.9.5`):** Applies upstream patches for `CVE-2026-123007` and `CVE-2026-123633` (`#15072`).
* **Declarative configuration and CI (`spec/`, `t/`):** Validates routes, services, and Lua plugins with busted test harnesses (`.busted`, `.luacheckrc`).
* **Why Sharbh uses it as Interop:** Sharbh validates Kong declarative YAML and plugin configs read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping OpenResty/Lua/OpenSSL gateways strictly outside the pure-Rust ADE.

```mermaid
flowchart LR
    Cfg["Declarative kong.yml / Admin API"] --> Kong["Kong 3.9.5 (OpenResty 1.27, Apache-2.0)"]
    Kong --> Up["Upstream APIs and AI Endpoints"]
    Cfg --> Srx["Sharbh srx-verify Config and Policy Audit"]
```

---

## Release Notes and Feature Evolution

* **`3.9.5` (`2026-11-19`, pushed `2026-12-23`, `44,539` stars, `5,259` forks, `Apache-2.0`):** Applied upstream NGINX security patches for `CVE-2026-123007` and `CVE-2026-123633` (`#15072`) on OpenResty `1.27.1.2` and OpenSSL `3.5.8`.
* **Previous `3.9.x` cadence:** Follows `3.9.4` (`2026-10-12`) and `3.9.3` (`2026-06-17`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Core config files:** `kong.conf.default`, `kong-admin-api.yml`, `.requirements`, `MODULE.bazel`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.ci/`, `.devcontainer/`, `.github/`, `autodoc/`, `bin/`, `build/`, `changelog/`, `crate_locks/`, `kong/`, `scripts/`, `spec/`, `t/`.
* **Configuration surface:** Key-value `kong.conf`, `KONG_*` env vars, declarative YAML/JSON loaded into LMDB, and plugin schemas.
* **Keybindings:** None (CLI and HTTP gateway).

---

## Developer Workflow Analysis

1. **Pin `3.9.5+` runtime builds:** Pull the NGINX patches for `CVE-2026-123007` and `CVE-2026-123633` (`#15072`).
2. **Prefer DB-less declarative mode:** Review routes, rate limits, and auth plugins in Git PRs instead of mutating live Admin APIs.
3. **Isolate the Admin API:** Bind port `8001` strictly to loopback or mTLS management networks.
4. **Validate configs inside Sharbh:** Audit declarative route manifests read-only via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `44,539` stars and `5,259` forks on `Kong/kong` (`Apache-2.0`), release `3.9.5`.
* **Proxy RPS, p99 latency, and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `Kong/kong` as of `2026-12-24`; upstream NGINX CVEs are tracked in `CHANGELOG.md`.
* **`3.9.5` patches (`#15072`):** Remediates `CVE-2026-123007` and `CVE-2026-123633` in bundled NGINX/OpenResty.
* **Admin API exposure risk:** Misconfigured `admin_listen` bindings allow full route takeover and plugin secret extraction.
* **User pain points:** Heavy OpenResty/LuaJIT/OpenSSL build stack, split OSS vs. Enterprise plugin gates, and tracking C-layer CVEs across NGINX upgrades.

---

## Architectural Trade-offs and Limitations

* **Massive plugin ecosystem vs. C/Lua runtime weight:** Kong gives mature API/AI gateway plugins under `Apache-2.0`, yet carries OpenResty, OpenSSL `3.5.8`, PCRE `10.48`, and LuaJIT maintenance overhead.
* **External edge target:** Sharbh keeps `rustls`/`quinn` inside `srxd` and never embeds OpenResty or OpenSSL.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive `Apache-2.0` API gateway community (`44,539` stars, `5,259` forks) with rich plugin ecosystem and DB-less LMDB mode. | Large C/LuaJIT/OpenSSL/PCRE native surface requires rapid upstream NGINX CVE patching (`3.9.5`). |
| Explicit Bazel dependency pinning (`.requirements`, `crate_locks/`) and OpenAPI Admin spec (`kong-admin-api.yml`). | Open-core split reserves select enterprise auth/GUI features for paid tiers. |

| Opportunities | Threats |
| :--- | :--- |
| AI gateway routing integrates cleanly with multi-provider enterprise LLM governance. | [Envoy](../envoy/README.md), [Envoy Gateway](../envoy-gateway/README.md), and [Apache APISIX](../apisix/README.md) compete fiercely under `Apache-2.0`. |
| Declarative GitOps config fits Sharbh `srx-verify` PR policy checks. | Cloud-native Gateway API adoption shifts Kubernetes teams toward Envoy-based controllers. |

* **Strategic takeaway:** Treat Kong strictly as optional external `Apache-2.0` `Interop` gateway infrastructure validated via declarative config checks in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Kong (`3.9.5`) | Apache APISIX (`3.21.0`) | Sharbh Proxy (`srxd` / `rustls`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` (OSS core) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | API + AI gateway (OpenResty) | Cloud-native API/AI gateway | Local-first ADE RPC/TLS |
| Pricing / cost | `$0` OSS (Ent. tiers separate) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported (DB-less LMDB) | Supported | Fail-closed local-first default |
| Extensibility | Lua / Go / WASM plugins | Lua / Plugin Runner / WASM | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; enterprise plugin licensing and OpenResty/NGINX patch management drive total cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **API platform architect:** Wants centralized auth, rate limiting, and AI gateway routing across microservices.
* **DevOps SRE:** Wants DB-less GitOps deployments powered by fast LMDB config reloads.
* **Security team:** Wants timely NGINX/OpenSSL patch releases (`3.9.5`) and locked-down Admin APIs.
* **Switching costs:** High once custom Lua plugins, Admin API automations, and route schemas span production fleets.

---

## STRIDE Threat Model

| Category | Risk in Kong (`3.9.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Exposed Admin API without mTLS | Flag non-loopback `admin_listen` in `srx-verify` |
| **Tampering** | Unreviewed route/plugin mutations | Enforce DB-less GitOps PR reviews |
| **Repudiation** | Ad-hoc live Admin API changes | Require declarative `kong.yml` diffs |
| **Information Disclosure** | Secret leaks in unredacted plugin configs | Scan declarative YAML for raw keys in `srx` |
| **Denial of Service** | NGINX HTTP/2 flaws (`CVE-2026-123007`/`123633`) | Require `3.9.5+` and bounded rate limits |
| **Elevation of Privilege** | Vulnerable custom Lua plugins running in-process | Isolate gateways completely outside `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched NGINX CVEs (`< 3.9.5`) | High | Medium | Edge DoS or request handling bug | Version check | Upgrade to `3.9.5+` |
| Publicly exposed Admin API (`8001`) | Critical | Low | Full gateway takeover | Config lint | Bind loopback or mTLS only |
| Broken LMDB config reload | Medium | Low | Stale or failed route updates | Healthcheck + schema check | Validate YAML in CI first |
| OpenSSL/PCRE native CVE lag | High | Medium | Transport memory/crypto risk | SBOM scan | Track `.requirements` bumps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises and API platform teams standardizing microservice ingress and AI gateway governance. |
| **Positioning & Messaging** | Markets "The API and AI Gateway" (`konghq.com`, `3.9.5`) with massive community reach under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `Kong/kong` (`44,539` stars), Docker Hub, Helm charts, and commercial cloud packages. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial Konnect and Enterprise revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Classic open-core land-and-expand: engineers deploy OSS Kong, then buy Enterprise plugins, RBAC, and SaaS control planes. |
| **Ecosystem, Partnerships & Moats** | Category-leading `44,539`-star mindshare, huge plugin catalog, and deep enterprise install base. |
| **Retention, Expansion & Risks** | Plugin lock-in drives retention; Apache APISIX and Envoy Gateway compete aggressively with fully open feature sets. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Audit Kong declarative YAML strictly as external `Apache-2.0` `Interop` inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh local networking on pure-Rust `rustls`/`quinn` with zero OpenResty dependency.
* **Boundary messaging:** Require `3.9.5+` (`CVE-2026-123007`, `CVE-2026-123633`), lock Admin APIs down, and keep C/Lua gateways outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kong Effective Today

* Leads OSS API gateway adoption (`44,539` stars, `Apache-2.0`, `3.9.5`) with DB-less LMDB config and a broad plugin ecosystem.

### 2. How Sharbh Outperforms or Uses It

* **Pure-Rust transport boundary:** `srxd` uses memory-safe `rustls` and `quinn` instead of bundling OpenResty, OpenSSL `3.5.8`, or PCRE `10.48` (`ADR-0008`).
* **Declarative config verification:** `srx-verify` audits Kong YAML for exposed Admin APIs, raw secrets, and version floors (`srx-policy`).
* **Zero open-core gating:** Keeps Sharbh core strictly `Apache-2.0`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Carrying C/LuaJIT/OpenSSL native attack surface inside local developer tools (`CVE-2026-123007`, `CVE-2026-123633`).
* Exposing mutable runtime Admin APIs without mandatory GitOps review.
* Relying on split open-core feature gates for baseline governance.

---

## Primary Sources

* [Kong/kong Repository (Apache-2.0)](https://github.com/Kong/kong)
* [Kong Install & Official Site](https://konghq.com/install/)
* [Kong `3.9.5` Release Notes](https://github.com/Kong/kong/releases/tag/3.9.5)
* [Kong `3.9.5` CHANGELOG (`CVE-2026-123007`, `CVE-2026-123633`)](https://github.com/Kong/kong/blob/release/3.9.x/CHANGELOG.md#395)

---

## Cross-References

* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [Apache APISIX Dossier](../apisix/README.md)
* [Envoy Dossier](../envoy/README.md)
* [Traefik Dossier](../traefik/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
