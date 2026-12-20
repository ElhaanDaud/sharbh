# OpenTunnel (`anomalyco/opentunnel`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repository:** `https://github.com/anomalyco/opentunnel` (also inspected in `opencode/packages/cli/src/services/remote-tunnel.ts` and `opencode/packages/cli-rs/crates/service/src/delegate.rs`)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Rust monorepo crates (`opentunnel`, `opentunnel-cli`, `opentunnel-server` on `tokio`, `hyper`, `rustls`, `sqlx`/PlanetScale on Fly.io) plus TypeScript SDK (`@opentunnel/client@0.6.2`, `@opentunnel/protocol@0.6.2` on `Effect`)
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentunnel` | SPDX `MIT` | release `v0.7.0` | stars `693` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

OpenTunnel is an open-source blind-TLS tunnel service by AnomalyCo. It exposes local TCP services over public hostnames without inbound router ports. OpenCode uses OpenTunnel for `opencode pair --remote` and remote mobile access.

### Core Capabilities

* **Blind-TLS SNI relay:** The relay parses TLS `ClientHello` SNI (`<route>.<id>.opentunnel.xyz`). It forwards raw encrypted bytes over an authenticated WebSocket bridge. The local client terminates TLS with its own key, so the relay never sees plaintext HTTP or private keys.
* **Shared device tunnel and wildcard anti-enumeration:** Each device keeps one default tunnel under `${XDG_DATA_HOME}/opentunnel/default/`. That folder stores `tunnel.json`, `token`, `private-key.pem`, `certificate.pem`, and `chain.pem`. Because public Certificate Transparency logs reveal base device hostnames, each service claims a random `<route>` wildcard subdomain.
* **Shared protocol vectors:** Rust and TypeScript clients share wire definitions in `docs/protocol.md` and test vectors in `spec/vectors`. Routes support optional `PROXY` protocol headers to preserve visitor IP addresses.

---

## Architectural Trade-offs and Limitations

* **Plaintext credentials on disk:** OpenCode writes `token` and `private-key.pem` as plaintext files in the XDG data folder. It does not place them inside an OS keyring.
* **Certificate Transparency exposure and slow setup:** Public CT logs expose base device hostnames. Foreground ACME certificate setup waits up to `5 minutes` in `remote-tunnel.ts`.
* **Dual-stack delegation and proxy gaps:** In OpenCode `v2.6.4`, `cli-rs` delegates `opencode service set remote true` back to TypeScript (`@opentunnel/client`). A `socks5://` `HTTPS_PROXY` fails fatally because the bridge rejects that scheme.
* **No native peer-to-peer transport or policy attenuation:** OpenTunnel has no direct `QUIC` NAT hole-punching or offline encrypted mailboxes. It lacks scope-attenuated `Cedar` device permissions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Blind-TLS SNI routing keeps private keys and HTTP plaintext strictly on the user machine.
* Wildcard `<route>` subdomains reduce guessing of internal service endpoints after CT-log publication.
* Shared wire specifications and test vectors keep the Rust and TypeScript clients aligned.

### How Sharbh Outperforms or Uses It

* **Dual-path transport in `srx-collab`:** Sharbh uses `iroh` QUIC peer-to-peer links as the primary path. When corporate firewalls block UDP/QUIC, `srx-collab` falls back to a native pure-Rust blind-TLS TCP/443 SNI relay.
* **OS-keyring key custody:** Sharbh stores tunnel identity keys and tokens inside the OS keyring. Zero plaintext PEM key files sit on disk.
* **Zero public CT-log leaks:** Sharbh authenticates peers with raw Ed25519 NodeIDs and self-signed ephemeral sessions. Devices never publish base hostnames to public CT logs.
* **Zero external SaaS coupling:** Sharbh defines a self-hosted pure-Rust `srx-relay` binary. Teams avoid Fly.io and PlanetScale dependencies.
* **Attenuated `Cedar` capabilities:** Paired phones, tablets, and web sessions receive distinct `Cedar` identities with explicit per-action permissions and instant revocation.

### Structural Weaknesses Sharbh Refuses to Inherit

* Plaintext `token` and `private-key.pem` files under user data directories.
* Mandatory TypeScript SDK delegation from a Rust CLI binary.
* Fatal failure on `socks5://` outbound proxies.
* Base device hostname publication through public Certificate Transparency logs.

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Mobile](../opencode-mobile/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [iroh P2P Transport](../iroh/README.md)
* [ADE Landscape Matrix](../landscape.md)
* [Design Directory Index](../INDEX.md)
* [All Five Interfaces Spec](../../features/surfaces.md)
* [Collaboration Spec](../../features/collaboration.md)
