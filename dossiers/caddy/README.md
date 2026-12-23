# Caddy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [caddyserver/caddy](https://github.com/caddyserver/caddy) *(`caddyserver.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) extensible HTTP/1-2-3 web server and reverse proxy with automatic HTTPS (`certmagic`, `quic-go`, `webtransport-go`, `smallstep/certificates`, `cel-go`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Caddy** (`caddyserver/caddy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `caddyserver/caddy` | SPDX `Apache-2.0` | release `v2.11.9` | stars `80,393` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `caddy` single Go binary (`cmd/`) supporting `run`, `reload`, `validate`, `adapt`, `fmt`, and `file-server`. |
| **TUI** | None | CLI logs and JSON Admin API (`admin.go`, default localhost:2019). |
| **Desktop GUI** | None | Headless server daemon. |
| **IDE** | Partial | Ships `AGENTS.md` in root repo; widely used with `Caddyfile` editor extensions. |
| **Web** | Partial | Serves HTTP/1.1, HTTP/2, HTTP/3, WebTransport, and dynamic JSON Admin API; no built-in graphical console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Redirected repo history:** `mholt/caddy` redirects cleanly to `caddyserver/caddy` on GitHub.
* **Admin API origin & host checks:** Dedicated `admin.go`, `admin_checkhost_case_test.go`, and `admin_origin_case_test.go` guard the local control API against DNS rebinding and CORS attacks.
* **Emerging protocol support (`v2.11.7` + `go.mod`):** Supports HTTP/3 (`quic-go v0.66.0`), WebTransport (`webtransport-go v0.14.0`), and the `Incremental` header field (`RFC 10036`).
* **Placeholder & FastCGI hardening (`v2.11.8`–`v2.11.9`):** Fixes FastCGI security issues, `{host}` file-path handling, and PHP trailing-slash `try_files` index matching; keeps `{env.FOO}` lookup case-sensitive.

---

## Core Concepts and Technical Mechanisms

* **Automatic HTTPS (`certmagic` + `acmez`):** Uses `github.com/caddyserver/certmagic` (`v0.25.6`), `github.com/mholt/acmez/v3` (`v3.1.7`), `zerossl` (`v0.1.6`), and `smallstep/certificates` (`v0.31.0`) for zero-config ACME and local internal TLS.
* **HTTP/3 and WebTransport ready:** Ships `quic-go` (`v0.66.0`), `webtransport-go` (`v0.14.0`), `circl` (`v1.6.5`), and `httpsfv` (`v1.1.1`) for modern transport negotiation.
* **CEL expression matchers:** Embeds `cel.dev/cel-go` (`v0.32.0`) alongside `go-urlpattern` (`v1.0.0`) for programmable request routing and policy guards.
* **Modular JSON config & adapters:** `caddyconfig/` translates `Caddyfile` (and third-party adapters) into one unified JSON config reloaded dynamically through `admin.go`.
* **Runtime tuning & telemetry:** Uses `automemlimit` (`v1.0.0`), `timberjack` (`v1.4.8`) log rotation, and `prometheus/client_golang` (`v1.25.0`).
* **Why Sharbh uses it as Interop:** Sharbh runs its own pure-Rust `rustls`/`quinn` HTTP/3 and WebTransport edge inside `srxd` and treats Caddy (`Apache-2.0`) strictly as an optional external reverse-proxy/edge `Interop` target.

```mermaid
flowchart LR
    Repo["Target Web App (Caddyfile)"] --> Sbx["srx-sandbox (Validate / Format)"]
    Sbx -.->|"Optional Interop"| Cad["Caddy v2.11.9 (Apache-2.0)"]
    Cad --> TLS["certmagic + HTTP/3 + WebTransport"]
    TLS --> Origin["Local or Prod Upstream"]
```

---

## Release Notes and Feature Evolution

* **`v2.11.9` (`2026-11-05`, pushed `2026-12-21`, `80,393` stars, `Apache-2.0`):** Fixes FastCGI security issues and `v2.11.8` PHP directory-index regression; preserves `{env.FOO}` lookup casing in path matchers.
* **`v2.11.8` (`2026-11-04`):** Hardens security for PHP/FastCGI and `{host}` placeholder usage in file paths.
* **`v2.11.7` (`2026-10-03`):** Fixes HTTP/2 proxy crash and 1-minute stream drop regressions; adds `Incremental` header field (`RFC 10036`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/caddyserver/caddy/v2`, `go 1.26.0`, `LICENSE` (`Apache-2.0`).
* **Config formats:** Human-readable `Caddyfile`, native JSON API schema (`caddy adapt`), and CLI flags (`run`, `reload`, `validate`, `fmt`).
* **Maintenance docs:** Includes `AGENTS.md`, `.golangci.yml`, `.goreleaser.yml`, and `.pre-commit-config.yaml`.

---

## Developer Workflow Analysis

1. **Validate configs cleanly:** Run `caddy validate` or `caddy fmt` inside `srx-sandbox` on repos carrying a `Caddyfile`.
2. **Isolate admin API:** Keep Caddy's Admin API bound to loopback with strict Host/Origin verification and never expose it to public interfaces.
3. **Require `v2.11.9+` floor:** Flag older `2.11.x` binaries serving PHP/FastCGI or interpolating `{host}` into filesystem paths.
4. **Keep `srxd` pure Rust:** Do not bundle a Go server binary inside Sharbh core; use `rustls`/`quinn` natively for Sharbh RPC.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `80,393` stars and `5,464` forks on `caddyserver/caddy` (`Apache-2.0`), release `v2.11.9`.
* **Throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **FastCGI & `{host}` path hardening (`v2.11.8`–`v2.11.9`):** Recent patches underscore the risk of interpolating request placeholders like `{host}` directly into filesystem roots.
* **Admin API local control plane:** Unauthenticated loopback Admin API (`localhost:2019`) requires strict origin/host validation to prevent browser DNS-rebinding reconfiguration.
* **Go plugin supply chain:** Custom Caddy modules built via `xcaddy` pull third-party Go code directly into the TLS-terminating binary.
* **User pain points:** Patch regressions (`v2.11.6` HTTP/2 crash, `v2.11.8` PHP directory index) require tight release tracking; `Caddyfile` vs JSON config mental gap for complex rules.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`80,393` stars), clean `Apache-2.0` license, automatic HTTPS default (`certmagic`), native HTTP/3 and WebTransport (`quic-go`), CEL matchers, and `AGENTS.md`.
* **Weaknesses:** Go runtime separate from Rust core; custom modules widen binary trust boundary; occasional point-release regressions (`v2.11.6`, `v2.11.8`).
* **Opportunities:** Ideal `Apache-2.0` edge `Interop` target for web repos deployed alongside Sharbh, plus reference design for automatic TLS UX.
* **Threats:** Competes with `traefik` (`MIT`), nginx, and managed cloud edge proxies.

---

## Competitive Positioning and TCO

| Dimension | Caddy (`v2.11.9`) | Sharbh Transport (`srxd` / `rustls`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.0`) | Pure Rust (`Edition 2024`) |
| Protocols | HTTP/1-2-3, WebTransport, FastCGI | HTTP/3, WebTransport, `iroh` |
| TLS automation | `certmagic` + `acmez` | `rustls` + pinned identities |
| Control API | Loopback HTTP JSON (`:2019`) | Signed daemon IPC |
| Role in Sharbh | Optional web/edge `Interop` | First-party ADE transport |

* **Operational TCO:** Lets teams keep Caddy's zero-config HTTPS edge for web apps without adding a Go proxy runtime to Sharbh itself.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Web engineer:** Wants HTTPS by default, simple `Caddyfile` reverse proxying, and local internal TLS without manual certificate scripts.
* **Platform operator:** Wants HTTP/3, WebTransport, Prometheus metrics, automatic log rotation, and zero-downtime JSON reloads.
* **Security team:** Wants patched `v2.11.9+` FastCGI/`{host}` guards, locked-down Admin API origin checks, and vetted Go plugin builds.
* **Switching costs:** Low for config validation/formatting; zero for Sharbh core because Caddy stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Caddy (`v2.11.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Admin API DNS rebinding bypass | Keep `:2019` loopback + verify Host/Origin |
| **Tampering** | Untrusted `xcaddy` third-party module | Pin vetted modules + verify checksums |
| **Repudiation** | Live API reload lacks VCS trace | Prefer reviewed `Caddyfile` in Git |
| **Information Disclosure** | `{host}` path traversal (`v2.11.8` class) | Require `v2.11.9+` + sanitize file roots |
| **Denial of Service** | HTTP/2 proxy crash (`v2.11.6` class) | Enforce `v2.11.9+` patch floor |
| **Elevation of Privilege** | Admin API exposed on `0.0.0.0` | Block non-loopback admin bindings in lint |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Outdated `< v2.11.9` serves PHP/FastCGI | Security/404 regression | High | Version probe | Upgrade to `v2.11.9+` |
| `{host}` interpolated into file root | Path traversal risk | High | Config audit | Reject raw `{host}` in root paths |
| Admin API exposed beyond loopback | Remote proxy hijack | Critical | Bind lint | Require `127.0.0.1` or unix socket |
| `{env.FOO}` lowercased (`< v2.11.9`) | Broken route matcher | Low | Config test | Enforce `v2.11.9+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Web engineers, self-hosters, DevOps operators, and SaaS teams wanting automatic HTTPS, HTTP/3, and simple reverse-proxy configs. |
| **Positioning & Messaging** | Markets "every site on HTTPS" (`caddyserver.com`, `v2.11.9`) with automatic TLS, HTTP/1-2-3, and modular Go extensibility under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `caddyserver/caddy` (`80,393` stars), official binaries, Docker Hub, OS packages, `xcaddy`, and ZeroSSL affiliation. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` server (`$0`); community sponsorships and ZeroSSL ecosystem support. Commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Strong bottom-up PLG adoption driven by 3-line `Caddyfile` reverse-proxy snippets and painless automatic Let's Encrypt/ZeroSSL TLS. |
| **Ecosystem, Partnerships & Moats** | Industry-leading `certmagic` TLS library, early HTTP/3 + WebTransport adoption, `AGENTS.md`, and massive self-hoster brand trust (`80,393` stars). |
| **Retention, Expansion & Risks** | No commercial lock-in; maintenance load from AI-era issue volume (noted in release notes) and occasional minor regressions (`v2.11.8`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support `Caddyfile` validation and sandboxed local testing as `Apache-2.0` `Interop` while keeping Sharbh core pure Rust (`rustls`/`quinn`).
* **Zero-lock-in land-and-expand path:** Let web teams retain Caddy for production edge TLS while Sharbh manages multi-agent builds and audits cleanly.
* **Boundary messaging:** Enforce `v2.11.9+` FastCGI/`{host}` hardening floors and block public Admin API bindings (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Caddy Effective Today

* Pairs `Apache-2.0` simplicity (`80,393` stars, `v2.11.9`) with `certmagic` automatic HTTPS, `quic-go` HTTP/3 and WebTransport, CEL matchers, and `RFC 10036` `Incremental` header support.

### How Sharbh Outperforms or Uses It

* **Optional edge `Interop`:** Validates, formats, and exercises `Caddyfile` setups inside `srx-sandbox` for user web repos.
* **Pure-Rust native transport:** Keeps Sharbh's own HTTP/3 and WebTransport transport memory-safe inside `srxd` (`rustls`/`quinn`).
* **Policy checks:** Flags `< v2.11.9` FastCGI/`{host}` risks and non-loopback Admin API exposure.

### Structural Weaknesses Sharbh Refuses to Inherit

* Exposing an unauthenticated local HTTP control API susceptible to origin/DNS-rebinding misconfiguration.
* Interpolating raw request headers (`{host}`) directly into static filesystem paths.
* Bundling a Go server runtime inside Sharbh core.

---

## Primary Sources

* [caddyserver/caddy Repository (Apache-2.0)](https://github.com/caddyserver/caddy)
* [Caddy Official Website](https://caddyserver.com)
* [Caddy `go.mod`](https://github.com/caddyserver/caddy/blob/master/go.mod)
* [Caddy `v2.11.9` Release Notes](https://github.com/caddyserver/caddy/releases/tag/v2.11.9)

---

## Cross-References

* [Traefik Dossier](../traefik/README.md)
* [OpenTofu Dossier](../opentofu/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
