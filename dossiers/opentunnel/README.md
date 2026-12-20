# OpenTunnel (`anomalyco/opentunnel`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [anomalyco/opentunnel](https://github.com/anomalyco/opentunnel)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** monorepo (`opentunnel`, `opentunnel-cli`, `opentunnel-server` on `tokio`, `hyper`, `rustls`/`ring`, `sqlx`/MySQL on Fly.io) + TypeScript SDK (`@opentunnel/client`, `@opentunnel/protocol` on `Effect`)
* **Sharbh Verdict:** **`Supersede`**
* **Source Entry:** **OpenTunnel** (`anomalyco/opentunnel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentunnel` | SPDX `MIT` | release `v0.7.0` | stars `693` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenTunnel (`anomalyco/opentunnel`) is a blind-TLS SNI relay service that exposes local TCP services under public hostnames without opening router ports or exposing HTTP plaintext to the relay server.

* **Blind-TLS SNI relay:** Server (`crates/opentunnel-server`) reads only TLS `ClientHello` SNI (`<route>.<id>.opentunnel.xyz`) on port `443` and forwards encrypted bytes over a WebSocket bridge.
* **Local TLS termination:** Client owns the TLS private key and terminates encryption locally, preventing the relay from reading plaintext HTTP traffic.
* **Wildcard anti-enumeration:** Assigns random `<route>` subdomains under each device base ID because public Certificate Transparency (`CT`) logs expose base device hostnames.
* **Device tunnel state directory:** Stores `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, and `chain.pem` under `${XDG_DATA_HOME}/opentunnel/default/`.
* **Rust monorepo crates:** Splits `crates/opentunnel` (client library), `opentunnel-cli`, and `crates/opentunnel-server` (`tokio`, `hyper`, `rustls`/`ring`, `sqlx`/MySQL).
* **v0.7 `Tunnel::ready()` lifecycle:** Resolves once the bridge attaches cleanly or returns typed fatal errors (`bad_token`, `cert_not_ready`) before serving traffic.
* **Shared wire spec & vectors:** Aligns Rust and TypeScript (`@opentunnel/client`, `@opentunnel/protocol`) implementations via `docs/protocol.md` and `spec/vectors`.
* **`PROXY` protocol support:** Optionally forwards visitor source IP metadata over the blind stream to local backends.
* **Fly.io + MySQL server stack:** Runs the hosted relay cluster over Fly.io backed by MySQL/PlanetScale via `sqlx`.
* **OpenCode remote pairing target:** Backs `opencode pair --remote` and mobile access workflows from OpenCode.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `opentunnel-cli` binary managing tunnel registration, certs, and bridge runtime. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No standalone desktop app. |
| IDE | Not shipped | Consumed indirectly via OpenCode pairing flows. |
| Web | Relay endpoint only | Blind TLS TCP/443 SNI relay; no browser workspace UI. |
| Mobile | Indirect target | Enables remote mobile browser/app connections into OpenCode hosts. |
| Tablet | Indirect target | Same remote tunnel path as mobile clients. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Data directory:** `${XDG_DATA_HOME}/opentunnel/default/` holds `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, and `chain.pem`.
* **Proxy limitation:** OpenCode's bridge historically rejected `socks5://` `HTTPS_PROXY` schemes fatally.
* **Dual-stack delegation:** In OpenCode `v2.6.4`, `cli-rs` delegated `opencode service set remote true` back to TypeScript (`@opentunnel/client`).

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **Repository baseline:** `v0.7.0` carries `693` GitHub stars with active commits pushed `2026-12-17`.
* **Certificate setup latency:** Foreground ACME certificate provisioning waits up to `5` minutes inside OpenCode's `remote-tunnel.ts` wrapper.
* **Measured throughput benchmarks:** Upstream publishes no public sustained throughput, WebSocket tail-latency, or concurrent-tunnel RSS benchmarks (`unmeasured` relay scaling).

---

## Architectural Trade-offs, Security & User Pain Points

* **Plaintext private keys on disk:** Writes `token` and `private-key.pem` directly into `${XDG_DATA_HOME}/opentunnel/default/` instead of sealing them inside an OS keyring.
* **Certificate Transparency hostname leaks:** Public ACME issuance publishes base device hostnames to global CT logs, forcing random `<route>` subdomains as mitigation.
* **Slow foreground ACME wait:** Waiting up to `5` minutes for initial certificate readiness degrades first-run pairing UX.
* **`socks5://` proxy breakage:** Fails fatally when outbound corporate environments require `socks5://` `HTTPS_PROXY` URLs.
* **No P2P hole-punching or `Cedar` attenuation:** Routes all bytes through hosted Fly.io + MySQL relays with no direct QUIC peer path or per-device capability scopes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Blind-TLS SNI routing ensures relay operators never inspect HTTP plaintext or hold local TLS private keys.
* Shared protocol docs (`docs/protocol.md`) and test vectors (`spec/vectors`) keep multi-language clients consistent.

### How Sharbh Outperforms or Uses It

* **Dual-path P2P + relay (`srx-collab`):** Sharbh uses `iroh` QUIC peer-to-peer links first under `MIT`, falling back to a native pure-Rust blind-TLS TCP/443 SNI relay (`srx-relay`) only when corporate firewalls block UDP.
* **OS-keyring custody & zero CT leaks:** Authenticates peers with Ed25519 NodeIDs and self-signed ephemeral sessions stored in OS keyrings—zero plaintext PEM files and zero CT-log leaks.
* **Attenuated `Cedar` device scopes:** Each paired phone, tablet, or web session receives distinct `Cedar` permissions with instant revocation and zero Fly.io/MySQL dependency.

### Structural Weaknesses Sharbh Refuses to Inherit

* Plaintext `token` and `private-key.pem` files sitting inside XDG directories.
* Delegating Rust CLI pairing commands back to a TypeScript SDK.
* Rejecting `socks5://` outbound proxies or exposing base hostnames via public CT logs.

---

## Primary Sources

* [anomalyco/opentunnel GitHub repository](https://github.com/anomalyco/opentunnel)
* [OpenTunnel v0.7.0 release notes](https://github.com/anomalyco/opentunnel/releases/tag/v0.7.0)
* [OpenTunnel protocol specification](https://github.com/anomalyco/opentunnel/blob/main/docs/protocol.md)

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Mobile](../opencode-mobile/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [iroh P2P Transport](../iroh/README.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Design Directory Index](../README.md)
* [All Five Interfaces Spec](../../features/surfaces.md)
* [Collaboration Spec](../../features/collaboration.md)
