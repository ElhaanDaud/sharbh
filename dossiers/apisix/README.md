# Apache APISIX

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [apache/apisix](https://github.com/apache/apisix) *(`apisix.apache.org`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Lua / OpenResty** (`1.31.8.1`) + APISIX Runtime `1.4.3` (NGINX `1.31.9` core) cloud-native API and AI gateway (`.devcontainer/`, `.github/`, `apisix/`, `autodocs/`, `benchmark/`, `bin/`, `ci/`, `conf/`, `docker/`, `docs/`, `example/`, `logos/`, `t/`, `utils/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache APISIX** (`apache/apisix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/apisix` | SPDX `Apache-2.0` | release `3.21.0` | stars `17,469` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `apisix` CLI (`bin/`) managing initialization, YAML validation, startup, and hot reloads. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless gateway daemon with Admin REST API. |
| **IDE** | Partial | Repository ships `AGENTS.md` and `THREAT_MODEL.md`; no official IDE plugin. |
| **Web** | Partial | Admin REST API built in; APISIX Dashboard runs as a separate companion project. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository aliases:** `iresty/apisix` and `apache/incubator-apisix` redirect to `apache/apisix` on GitHub.
* **First-party threat model:** Repository root includes `THREAT_MODEL.md`, `AGENTS.md`, `apisix-master-0.rockspec`, and `LICENSE` (`Apache-2.0`).
* **Encrypted config marker (`3.21.0`):** Newly encrypted etcd plugin config and metadata values carry a `$ENC$v1$` prefix (`#14162`); back up etcd before upgrading or rolling back to `3.20.0`.
* **Strict Admin API key roles (`3.21.0`):** When `admin_key_required` is enabled, set an explicit `admin` or `viewer` role on every key and quote numeric-looking keys in YAML (`#14203`).

---

## Core Concepts and Technical Mechanisms

* **APISIX Runtime `1.4.3` core (`3.21.0`, `#14223`):** Pairs OpenResty `1.31.8.1` with NGINX `1.31.9` for dynamic HTTP, HTTP/2, HTTP/3, and stream routing.
* **Ten NGINX security patches (`3.21.0`, `#14223`):** Covers HTTP/2 (`CVE-2026-123007`, `CVE-2026-123633`), HTTP/3 (`CVE-2026-121810`), TLS bodies (`CVE-2026-118899`), DNS (`CVE-2026-123634`), Stream TLS/PROXY protocol (`CVE-2026-123640`, `CVE-2026-120967`, `CVE-2026-120993`), static files (`CVE-2026-125283`), and mail proxy (`CVE-2026-113425`, disabled by default).
* **Dynamic etcd control plane:** Watches etcd keys to hot-reload routes, upstreams, SSL certs, and plugins without worker restarts.
* **Credential stripping fix (`3.21.0`, `#14163`):** Under `normalize_uri_like_servlet`, preserves `key-auth` and `jwt-auth` query-arg stripping and applies `data-mask` to `upstream_uri` in access logs.
* **Sensitive config redaction (`3.21.0`, `#14157`):** Stops logging secret config values during etcd validation and plugin execution, and stops echoing submitted values in Admin API errors.
* **Encrypted storage marker (`3.21.0`, `#14162`):** Tags encrypted plugin config and metadata with `$ENC$v1$` in etcd.
* **Admin API key RBAC (`3.21.0`, `#14203`):** Demands explicit `admin` or `viewer` roles on every key when `admin_key_required` is enabled.
* **Stricter HTTP parsing (`3.21.0`, `#14223`):** Rejects header lines missing a colon (`400` client / `502` upstream) and excessive chunked framing overhead.
* **Upstream recovery and loggers (`3.21.0`):** Restarts slow-start ramps on recovered round-robin nodes (`#14188`), isolates Elasticsearch logger batches per plugin config (`#14004`), and fixes Redis recovery TLS reuse (`#14181`).
* **AI gateway and observability (`3.21.0`):** Routes LLM traffic alongside Prometheus metrics (`apisix_stream_bandwidth` fix `#14101`).
* **Why Sharbh uses it as Interop:** Sharbh checks APISIX route YAML, `admin_key_required` roles, and etcd backup posture read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping OpenResty/Lua gateways strictly outside the pure-Rust ADE.

```mermaid
flowchart LR
    Etcd["etcd ($ENC$v1$ Config)"] --> APISIX["Apache APISIX 3.21.0 (Runtime 1.4.3)"]
    APISIX --> Up["Upstream APIs and AI Endpoints"]
    Etcd --> Srx["Sharbh srx-verify Role and Config Audit"]
```

---

## Release Notes and Feature Evolution

* **`3.21.0` (`2026-11-19`, pushed `2026-12-23`, `17,469` stars, `3,041` forks, `Apache-2.0`):** Upgraded to APISIX Runtime `1.4.3` (OpenResty `1.31.8.1` / NGINX `1.31.9`, `10` CVEs fixed, `#14223`), preserved `key-auth`/`jwt-auth` query stripping (`#14163`), redacted sensitive config logs (`#14157`), added `$ENC$v1$` marker (`#14162`), enforced explicit Admin API key roles (`#14203`), and improved logger isolation (`#14192`, `#14004`, `#14012`).
* **Earlier releases:** `3.20.0` (`2026-11-11`) and `3.19.0` (`2026-09-28`) show brisk release velocity.

---

## Application Settings, Keybindings, and Configuration Schema

* **Core files:** `apisix-master-0.rockspec`, `THREAT_MODEL.md`, `AGENTS.md`, `conf/`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.devcontainer/`, `.github/`, `apisix/`, `autodocs/`, `benchmark/`, `bin/`, `ci/`, `conf/`, `docker/`, `docs/`, `example/`, `logos/`, `t/`, `utils/`.
* **Configuration surface:** YAML `config.yaml` (`admin_key_required`, `role`, etcd endpoints), standalone route YAML, and source-install flag `make deps APISIX_RUNTIME=1.4.3`.
* **Keybindings:** None (CLI and HTTP gateway).

---

## Developer Workflow Analysis

1. **Back up etcd before upgrading to `3.21.0`:** Avoid Admin API writes during rolling upgrades because `$ENC$v1$` breaks rollback to `3.20.0` (`#14162`).
2. **Require explicit Admin API roles:** Assign `admin` or `viewer` on every key and quote numeric-looking keys (`#14203`).
3. **Install APISIX Runtime `1.4.3`:** Pull all `10` NGINX `1.31.9` security fixes (`#14223`).
4. **Validate configs inside Sharbh:** Audit route YAML and `normalize_uri_like_servlet` rules read-only via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,469` stars and `3,041` forks on `apache/apisix` (`Apache-2.0`), release `3.21.0`.
* **Proxy RPS, p99 latency, and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `apache/apisix` as of `2026-12-24`; NGINX/Runtime CVEs are tracked in release notes.
* **Ten Runtime `1.4.3` CVEs (`3.21.0`, `#14223`):** `CVE-2026-123007`, `CVE-2026-123633`, `CVE-2026-121810`, `CVE-2026-118899`, `CVE-2026-123634`, `CVE-2026-123640`, `CVE-2026-120967`, `CVE-2026-120993`, `CVE-2026-125283`, and `CVE-2026-113425`.
* **Credential and config hardening (`3.21.0`):** Fixes secret echoing in Admin API errors (`#14157`) and query-arg credential leaks (`#14163`).
* **User pain points:** Operating etcd clusters alongside gateways, careful `$ENC$v1$` rollback constraints, and tracking OpenResty/NGINX C-layer CVEs.

---

## Architectural Trade-offs and Limitations

* **Fully open Apache governance vs. OpenResty/etcd footprint:** APISIX keeps core API/AI gateway features under pure `Apache-2.0` without open-core lockouts, yet carries both OpenResty/NGINX C code and optional etcd operational weight.
* **External edge gateway:** Sharbh never embeds OpenResty, LuaJIT, or etcd inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Top-level Apache Software Foundation `Apache-2.0` gateway (`17,469` stars, `3,041` forks) with zero open-core plugin gating. | Large OpenResty/NGINX C attack surface (`10` CVEs fixed in `3.21.0` Runtime `1.4.3`). |
| Explicit `THREAT_MODEL.md`, strong `3.21.0` secret redaction (`#14157`), and `$ENC$v1$` encryption markers. | etcd upgrade/rollback coupling (`#14162`) and strict YAML key role migration (`#14203`). |

| Opportunities | Threats |
| :--- | :--- |
| Strong fully open alternative to [Kong](../kong/README.md) for AI/API gateway teams prioritizing `Apache-2.0`. | [Kong](../kong/README.md) (`44,539` stars) leads mindshare; [Envoy Gateway](../envoy-gateway/README.md) rides Kubernetes Gateway API momentum. |
| Fast release cadence (`3.19 -> 3.20 -> 3.21`) quickly absorbs upstream NGINX fixes. | Teams avoid LuaJIT/OpenResty maintenance by favoring pure-Go or pure-Rust edge stacks. |

* **Strategic takeaway:** Model Apache APISIX as external `Apache-2.0` `Interop` pinned to `3.21.0+` with role and config checks inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache APISIX (`3.21.0`) | Kong (`3.9.5`) | Sharbh Proxy (`srxd` / `rustls`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` (ASF) | `Apache-2.0` (OSS core) | Clean-room `Apache-2.0` core |
| Focus | Cloud-native API/AI gateway | OpenResty API/AI gateway | Local-first ADE RPC/TLS |
| Pricing / cost | `$0` OSS | `$0` OSS (Ent. tiers separate) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported (standalone mode) | Supported (DB-less) | Fail-closed local-first default |
| Extensibility | Lua / Plugin Runner / WASM | Lua / Go / WASM plugins | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost with zero enterprise plugin toll; etcd and OpenResty patching drive ops effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **API platform engineer:** Wants full `Apache-2.0` API and AI gateway features without open-core licensing cliffs.
* **SRE:** Wants dynamic hot reloads, clean error redaction (`#14157`), and timely NGINX CVE sweeps (`#14223`).
* **Security architect:** Wants explicit `admin`/`viewer` API keys (`#14203`) and a published `THREAT_MODEL.md`.
* **Switching costs:** High once custom Lua plugins, etcd stores, and Admin API automations accumulate.

---

## STRIDE Threat Model

| Category | Risk in Apache APISIX (`3.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Ambiguous Admin API key roles | Enforce explicit `admin`/`viewer` roles (`#14203`) |
| **Tampering** | Colon-less header / chunked smuggling | Upgrade to Runtime `1.4.3` (`#14223`) |
| **Repudiation** | Shared logger batches mix route origins | Require `3.21.0+` batch isolation (`#14004`) |
| **Information Disclosure** | Secret leaks in logs or `upstream_uri` | Upgrade to `3.21.0+` (`#14157`, `#14163`) |
| **Denial of Service** | `10` NGINX HTTP/2/3/TLS/DNS CVEs | Pin Runtime `1.4.3+` (`#14223`) |
| **Elevation of Privilege** | Vulnerable Lua plugins or open Admin API | Keep Admin API private; isolate from `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched Runtime `< 1.4.3` (`10` CVEs) | High | Medium | Edge DoS / TLS / HTTP flaw | Version check | Upgrade to `3.21.0+` |
| Rollback after `$ENC$v1$` writes (`#14162`) | High | Low | Unreadable encrypted config | Upgrade preflight | Restore pre-upgrade etcd backup |
| Secret leaked in Admin API error (`< 3.21.0`) | Medium | Medium | Credential exposure | Log scan | Upgrade to `3.21.0+`; rotate keys |
| Unquoted numeric Admin API key (`#14203`) | Low | Medium | Startup config failure | YAML schema lint | Quote key strings in YAML |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native enterprises and API teams wanting ASF-governed `Apache-2.0` API and AI gateways without open-core limits. |
| **Positioning & Messaging** | Markets "The Cloud-Native API Gateway and AI Gateway" (`apisix.apache.org`, `3.21.0`) under ASF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `apache/apisix` (`17,469` stars), ASF releases, Docker Hub, and Kubernetes Helm charts. |
| **Pricing, Packaging & Monetization** | Free ASF `Apache-2.0` OSS (`$0`); downstream commercial vendor ARR reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-governance pull: teams migrate from open-core gateways to avoid paid plugin walls. |
| **Ecosystem, Partnerships & Moats** | ASF governance, `THREAT_MODEL.md`, `3,041` forks, and rapid NGINX security pickup. |
| **Retention, Expansion & Risks** | Deep plugin and etcd investment retains teams; Kong's brand scale and Envoy Gateway challenge new wins. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Validate APISIX route YAML and roles read-only inside `srx-verify` as external `Apache-2.0` `Interop`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh local networking pure Rust (`rustls`/`quinn`) with zero OpenResty or etcd dependency.
* **Boundary messaging:** Require `3.21.0+` (Runtime `1.4.3`), explicit Admin API roles (`#14203`), and pre-upgrade etcd backups (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache APISIX Effective Today

* Delivers a fully open ASF `Apache-2.0` API and AI gateway (`17,469` stars, `3.21.0`) with rapid NGINX `1.31.9` security pickup and strong secret redaction.

### 2. How Sharbh Outperforms or Uses It

* **Memory-safe Rust transport:** `srxd` uses `rustls` and `quinn` instead of bundling OpenResty, LuaJIT, or C NGINX (`ADR-0008`).
* **Upgrade and role auditing:** `srx-verify` flags `< 3.21.0` images, missing `admin`/`viewer` roles, and `$ENC$v1$` backup requirements (`srx-policy`).
* **No silent secret echoing:** Sharbh errors redact submitted config values by default, matching `#14157`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Echoing raw secret values inside validation errors or etcd logs (`< 3.21.0`, `#14157`).
* Leaving auth credentials inside rewritten upstream query strings (`< 3.21.0`, `#14163`).
* Shipping C-layer HTTP/2/3/TLS parser exposure inside local developer tooling (`#14223`).

---

## Primary Sources

* [apache/apisix Repository (Apache-2.0)](https://github.com/apache/apisix)
* [Apache APISIX Official Blog](https://apisix.apache.org/blog/)
* [Apache APISIX `3.21.0` Release Notes](https://github.com/apache/apisix/releases/tag/3.21.0)
* [Apache APISIX `THREAT_MODEL.md`](https://github.com/apache/apisix/blob/master/THREAT_MODEL.md)
* [NGINX Security Advisories](https://nginx.org/en/security_advisories.html)

---

## Cross-References

* [Kong Dossier](../kong/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
