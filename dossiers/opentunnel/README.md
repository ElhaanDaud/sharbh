# OpenTunnel (`anomalyco/opentunnel`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [anomalyco/opentunnel](https://github.com/anomalyco/opentunnel)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** monorepo (`opentunnel`, `opentunnel-cli`, `opentunnel-server` on `tokio`, `hyper`, `rustls`/`ring`, `sqlx`/MySQL on Fly.io) + TypeScript SDK (`@opentunnel/client`, `@opentunnel/protocol` on `Effect`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenTunnel** (`anomalyco/opentunnel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentunnel` | SPDX `MIT` | release `v0.7.0` | stars `702` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `opentunnel-cli` manages tunnel registration, certs, and bridge runtime. |
| **TUI** | None | No interactive terminal UI ships. |
| **Desktop GUI** | None | No standalone desktop app ships. |
| **IDE** | None | Consumed indirectly by OpenCode pairing flows. |
| **Web** | Partial | Blind-TLS `TCP/443` SNI relay endpoint only; no browser workspace UI. |
| **Mobile** | Partial | Enables remote mobile browser/app connections into OpenCode hosts. |
| **Tablet** | Partial | Same remote tunnel path as mobile clients. |
| **TV** | None | No TV interface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Data directory:** `${XDG_DATA_HOME}/opentunnel/default/` holds `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, and `chain.pem`.
* **Proxy limitation:** OpenCode's bridge historically rejected `socks5://` `HTTPS_PROXY` schemes fatally.
* **Dual-stack delegation:** In OpenCode `v2.6.4`, `cli-rs` delegated `opencode service set remote true` back to TypeScript (`@opentunnel/client`).

---

## Core Concepts & Technical Mechanisms

OpenTunnel (`anomalyco/opentunnel`) is a blind-TLS `SNI` relay exposing local `TCP` services publicly without router port forwarding or exposing plaintext `HTTP` to the relay.

* **Blind-TLS `SNI` relay:** `crates/opentunnel-server` reads only `ClientHello` `SNI` (`<route>.<id>.opentunnel.xyz`) on port `443` over `WebSocket`.
* **Local `TLS` termination:** Client holds the `TLS` private key locally so the relay never reads plaintext `HTTP`.
* **Wildcard anti-enumeration:** Assigns random `<route>` subdomains because public Certificate Transparency (`CT`) logs expose base device names.
* **Device tunnel state directory:** Writes `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, and `chain.pem` under `${XDG_DATA_HOME}/opentunnel/default/`.
* **Rust monorepo crates:** Splits `opentunnel`, `opentunnel-cli`, and `opentunnel-server` (`tokio`, `hyper`, `rustls`/`ring`, `sqlx`/`MySQL`).
* **`v0.7` `Tunnel::ready()` lifecycle:** Resolves once attached or returns typed fatal errors (`bad_token`, `cert_not_ready`).
* **Shared wire spec & vectors:** Aligns Rust and TypeScript (`@opentunnel/client`, `@opentunnel/protocol`) via `docs/protocol.md` and `spec/vectors`.
* **`PROXY` protocol support:** Optionally forwards visitor source IP metadata over blind streams to local backends.
* **`Fly.io` + `MySQL` relay stack:** Hosts the relay cluster on `Fly.io` backed by `MySQL`/`PlanetScale` via `sqlx`.
* **OpenCode remote pairing target:** Backs `opencode pair --remote` and mobile access workflows from `OpenCode`.

```mermaid
flowchart LR
    Remote["Remote Mobile / Web Client"] --> TLS["TCP/443 TLS ClientHello (SNI)"]
    TLS --> Relay["opentunnel-server (Blind SNI Relay on Fly.io)"]
    Relay --> WS["Authenticated WebSocket Bridge"]
    WS --> Local["Local opentunnel Client (Tunnel::ready)"]
    Local --> Term["Local TLS Termination (private-key.pem)"]
    Term --> App["Local ADE / HTTP Service"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Shared wire spec & `Effect` SDK** | Aligned Rust crates and `@opentunnel/client` via `spec/vectors`. | Prevented cross-language drift across pairing clients. |
| **`v0.7.0` (pushed `2026-12-17`)** | Added `Tunnel::ready()` lifecycle with typed fatal errors (`693` stars, `MIT`). | Clean readiness contract, still using XDG plaintext PEMs and `Fly.io`/`MySQL`. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `${XDG_DATA_HOME}/opentunnel/default/` | User-local | Stores `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, `chain.pem` in plaintext. |
| `HTTPS_PROXY` | Env var | Historically rejected `socks5://` proxy URLs inside OpenCode bridge. |
| `docs/protocol.md` + `spec/vectors` | Protocol | Shared wire-conformance vectors across Rust and TS SDKs. |
| **Server config schema** | Relay ops | `Fly.io`/`MySQL` deployment env vars live inside `opentunnel-server`. |

---

## Developer Workflow Analysis

1. **Provision device tunnel:** Client creates `${XDG_DATA_HOME}/opentunnel/default/` with `token` and `private-key.pem`.
2. **Wait for ACME cert:** OpenCode wrapper waits up to `5` minutes for foreground ACME certificate issuance.
3. **Attach WebSocket bridge:** `Tunnel::ready()` completes once `opentunnel-server` binds `<route>.<id>.opentunnel.xyz`.
4. **Terminate TLS locally:** Remote mobile/web clients connect over `TCP/443`; local host decrypts traffic.
5. **Operate relay backend:** Self-hosters run `Fly.io` + `MySQL` (`sqlx`) even for small personal teams.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** `v0.7.0` carries `693` GitHub stars with active commits pushed `2026-12-17` (`MIT`).
* **Certificate setup latency:** Foreground ACME provisioning waits up to `5` minutes inside OpenCode's `remote-tunnel.ts`.
* **Sustained throughput & RSS:** No public WebSocket tail-latency or concurrent-tunnel RSS benchmarks are published (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext private keys on disk:** Stores `token` and `private-key.pem` unencrypted in XDG directories instead of OS keyrings.
* **Public CT-log hostname leaks:** ACME certs publish base device hostnames to global CT logs, forcing random `<route>` mitigations.
* **Slow foreground ACME wait:** Up to `5`-minute setup blocks hurt first-run pairing UX.
* **`socks5://` proxy breakage:** Fails fatally when corporate networks mandate `socks5://` `HTTPS_PROXY` URLs.
* **No P2P hole-punching or `Cedar` scopes:** Sends all traffic via `Fly.io`/`MySQL` relays without direct QUIC or per-device attenuation.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Blind-TLS `SNI` keeps plaintext off relays; clean `docs/protocol.md` + `spec/vectors`; `v0.7.0` `Tunnel::ready()`; `MIT` license (`693` stars). |
| **Weaknesses** | Plaintext XDG PEM keys; CT-log leaks; `5`-min ACME wait; `socks5://` breakage; `Fly.io`/`MySQL` coupling; no direct P2P or `Cedar` attenuation. |
| **Opportunities** | Pairing `iroh` QUIC P2P first with a stateless blind-TLS port-443 fallback fixes speed, privacy, and corporate firewall reach. |
| **Threats** | Native pure-Rust `srx-collab` + `srx-relay` removes MySQL, ACME waits, CT leaks, and plaintext disk keys. |

### Strategic Takeaways

* Use `iroh` QUIC peer-to-peer links first, falling back to a pure-Rust stateless blind-TLS `TCP/443` SNI relay (`srx-relay`) only when UDP is blocked.
* Keep Ed25519 NodeIDs inside OS keyrings with zero CT-log leaks and instant `Cedar` device revocation.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **OpenTunnel (`v0.7.0`)** | `MIT` Rust + TS (`Effect`) + `Fly.io`/`MySQL` | Requires hosted DB/relay (`Unmeasured` RSS); zero direct P2P | Relay + MySQL hosting cost; 5-min ACME wait |
| **`Tailscale` / `Cloudflare Tunnel`** | Mixed proprietary/OSS | External control plane & account | Vendor account/network dependency |
| **Sharbh (`iroh` + `srx-relay`)** | Pure-Rust **`MIT`** dual-path | Direct QUIC P2P + stateless port-443 fallback; LAN offline | Zero MySQL/SaaS cost; OS-keyring Ed25519 NodeIDs |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Mobile-supervising dev** | Reach a NAT-hidden dev box fast without opening router ports. | Low switching cost: pair instantly with `iroh` QR code (no 5-min ACME wait). |
| **Corporate firewall user** | Connect outbound over `TCP/443` and `socks5://` proxies cleanly. | High relief moving off broken `socks5://` handling to `srx-relay`. |
| **Security engineer** | Eliminate plaintext disk PEMs and public CT-log hostname leaks. | Strong push to OS-keyring Ed25519 NodeIDs + attenuated `Cedar` tokens. |

---

## STRIDE Threat Model

| Threat | Mechanism in OpenTunnel | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Stolen XDG `token` or `private-key.pem` impersonates host. | Seal Ed25519 NodeIDs inside OS keyring; zero plaintext disk PEMs. |
| **Tampering** | Dual Rust/TS SDKs can diverge without shared wire validation. | Keep pairing 100% pure Rust via `srx-collab` / `libsrx_mobile`. |
| **Repudiation** | Relay streams lack per-device `Cedar` action attribution. | Log peer `device_id` + action receipts in `srx-audit.db`. |
| **Information Disclosure** | Public ACME certs expose base device hostnames in CT logs. | Use ephemeral sessions + Ed25519 NodeIDs (zero CT leaks). |
| **Denial of Service** | `5`-min ACME waits and MySQL relay bottlenecks block pairing. | Hole-punch direct via `iroh` QUIC; keep relay stateless. |
| **Elevation of Privilege** | Broad tunnel access lacks per-device permission scoping. | Enforce attenuated `Cedar` device scopes with instant revocation. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Plaintext XDG PEM key exposed** | High | Medium | Storage audit | Store Ed25519 NodeIDs strictly in OS keyring. |
| **5-minute ACME timeout stalls pairing** | Medium | High | Setup timeout | Pair immediately via `iroh` Ed25519 sessions (no ACME). |
| **`socks5://` proxy crashes bridge** | Medium | Medium | Proxy test | Honor `socks5://` cleanly inside pure-Rust `srx-relay`. |
| **Relay MySQL outage drops all tunnels** | High | Low | Health check | Keep direct QUIC P2P path + stateless relay fallback. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local AI tool builders and `OpenCode` mobile users who need remote NAT traversal over `TCP/443` without router port forwarding. |
| **Positioning & Messaging** | Positions as a blind-TLS `SNI` relay (`<route>.<id>.opentunnel.xyz`) that terminates `TLS` locally so relays never read plaintext HTTP. |
| **Distribution & Acquisition Channels** | Distributes `MIT` Rust crates (`v0.7.0`, 702 stars) via `anomalyco/opentunnel`, npm (`@opentunnel/client`, `@opentunnel/protocol`), and `OpenCode` remote pairing. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` client/server code with self-hosted `Fly.io` + `MySQL` (`sqlx`) relay ops; hosted relay cost and commercial plans stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Embedded companion adoption: users run `opencode pair --remote`, wait up to 5 minutes for ACME issuance, and reach `Tunnel::ready()`. |
| **Ecosystem, Partnerships & Moats** | Shared `docs/protocol.md` and `spec/vectors` keep Rust (`tokio`, `hyper`, `rustls`/`ring`) and TypeScript (`Effect`) clients aligned for `OpenCode`. |
| **Retention, Expansion & Risks** | Default `OpenCode` integration sustains usage, while plaintext XDG PEM keys, CT-log leaks, `socks5://` crashes, and `MySQL` coupling (`Unmeasured` RSS) weaken trust. |

### Sharbh Counter-GTM Playbook

* Target `OpenCode` and remote-IDE operators hit by `5`-minute ACME waits, `socks5://` corporate proxy failures, plaintext XDG PEMs, or `Fly.io`/`MySQL` relay ops.
* Pair devices instantly in `srx-collab` and `libsrx_mobile` via `iroh` QUIC P2P with a stateless pure-Rust `srx-relay` `TCP/443` fallback (`ADR-0001`, `ADR-0002`, `FF-MOB-002`).
* Counter relay-bound tunnels with OS-keyring Ed25519 NodeIDs, zero public CT-log leaks, attenuated `Cedar` device scopes (`ADR-0003`–`ADR-0008`), and an `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Blind-TLS `SNI` routing prevents relay operators from reading `HTTP` plaintext or holding local `TLS` private keys.
* Shared protocol docs (`docs/protocol.md`) and test vectors (`spec/vectors`) keep multi-language clients consistent.

### How Sharbh Outperforms or Uses It

* **Dual-path P2P + relay (`srx-collab` + `srx-relay`):** Uses `iroh` QUIC peer-to-peer links first under `MIT`, falling back to a native pure-Rust blind-TLS `TCP/443` SNI relay only when firewalls block UDP (`ADR-0001`, `ADR-0002`, `FF-MOB-002`).
* **OS-keyring custody & zero CT leaks:** Authenticates peers via Ed25519 NodeIDs and ephemeral sessions inside OS keyrings—zero plaintext PEM files and zero CT-log leaks (`ADR-0004`, `ADR-0006`).
* **Attenuated `Cedar` device scopes:** Gives every phone, tablet, or web session granular permissions with instant revocation and zero `Fly.io`/`MySQL` dependency (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never store plaintext `token` and `private-key.pem` files inside XDG directories.
* Never delegate Rust CLI pairing commands back to a TypeScript SDK.
* Never reject `socks5://` outbound proxies or expose base hostnames via public CT logs.

---

## Primary Sources

* [anomalyco/opentunnel GitHub repository](https://github.com/anomalyco/opentunnel)
* [OpenTunnel v0.7.0 release notes](https://github.com/anomalyco/opentunnel/releases/tag/v0.7.0)
* [OpenTunnel protocol specification](https://github.com/anomalyco/opentunnel/blob/main/docs/protocol.md)

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Mobile](../opencode-mobile/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [iroh P2P Transport](../iroh/README.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Design Directory Index](../README.md)
* [All Five Interfaces Spec](../../features/surfaces.md)
* [Collaboration Spec](../../features/collaboration.md)
