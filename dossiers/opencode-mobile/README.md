# OpenCode Mobile (`anomalyco/opencode-mobile`)

* **Category:** Track 11 — Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (also cross-cuts Track 16A Collaboration & Remote Control)
* **Source / Distribution:** [anomalyco/opencode-mobile](https://github.com/anomalyco/opencode-mobile)
* **Access & License:** Open-source, **MIT** (consolidates legacy `anomalyco/opencode-android`)
* **Language / Stack:** Native iOS (`ios/`: Swift, SwiftUI, TCA, Tuist `Project.swift`); Native Android (`android/`: Kotlin, Jetpack Compose, Material 3 Expressive); `relay/` (Cloudflare Workers / Bun `APNs` and `FCM` push relay); `packages/voice-logs/` (TypeScript)
* **Sharbh Verdict:** **Supersede** (first-party mobile companion built atop Sharbh's `iroh` P2P transport, signed capability delegation, and `srxd` RPC)
* **Source Entry:** **OpenCode Mobile (`anomalyco/opencode-mobile`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode-mobile` | SPDX `MIT` | release `android/v0.9.11` | stars `110` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenCode Mobile (`android/v0.9.11`) is a thin native iOS and Android supervision console for steering desktop or server OpenCode coding sessions over HTTP + SSE without running local agents on phones.

* **Zero local agent runtime:** Executes no LLM loops or tool calls on mobile hardware; acts purely as a remote control surface for active host sessions.
* **Live session and diff streaming:** Monitors parallel coding sessions, tool output streams, and file diffs in real time from mobile screens.
* **Remote permission approvals:** Lets developers approve or reject blocked shell-command and file-edit prompts away from their workstation.
* **QR code pairing (`opencode pair`):** Renders an expiring (~5-minute) terminal QR code carrying endpoint and auth bootstrap metadata for local Wi-Fi onboarding.
* **Remote blind-TLS tunneling (`opencode pair --remote`):** Uses `@opentunnel/client` (`anomalyco/opentunnel`) outbound WebSocket/TLS SNI relays (`<route>.<id>.opentunnel.xyz`) to reach NAT-hidden hosts without port forwarding.
* **End-to-end auth separation:** Relays see encrypted TLS/SNI streams while session access still requires the host OpenCode server password.
* **Push notification relay (`relay/`):** Uses Cloudflare Workers and Bun to dispatch completion alerts to `APNs` and `FCM`.
* **Voice-log capture:** Bundles `packages/voice-logs/` and interactive voice calls for speaking instructions to active sessions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Host pairing uses `opencode pair`, `opencode pair --remote`, and `opencode service set remote true`. |
| TUI | None | Mobile-only native clients; desktop hosts render terminal QR codes. |
| Desktop GUI | Partial | Pairing trigger also exposed inside OpenCode Desktop under Settings / Pairing. |
| IDE | None | Not an IDE plugin; supervises remote desktop sessions. |
| Web | None | Relay runs headless on Cloudflare Workers; mobile UIs are native. |
| Mobile | Full | Native SwiftUI/TCA iOS app (`ios/`) and Jetpack Compose Material 3 Expressive Android app (`android/`). |
| Tablet | Partial | Native iOS/Android layouts scale to larger screens without dedicated desktop panes. |
| TV | None | No TV client. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Remote pairing toggle:** `opencode pair --remote` spins up `@opentunnel/client` automatically; `opencode service set remote true` enables persistent remote reachability.
* **Alternative transports:** Users may bypass OpenTunnel using Tailscale, Cloudflare Tunnels, or manual reverse-proxy URLs.
* **Build manifests:** iOS builds generate Xcode workspaces via Tuist (`Project.swift`); Android ships Material 3 Expressive Compose UIs.
* **Consolidated repo:** Supersedes and merges the legacy `anomalyco/opencode-android` repository.

---

## Architecture

```mermaid
flowchart LR
  Host["Sharbh srxd (OS Keyring Ed25519 NodeID)"] --> P2P["iroh QUIC P2P + Encrypted Mailbox"]
  P2P --> Relay["Pure-Rust Blind-TLS Port-443 Fallback"]
  Relay --> ABI["libsrx_mobile C-ABI (srx_mobile.h, postcard)"]
  ABI --> iOS["iOS SwiftUI Companion (P-256 Biometric)"]
  ABI --> And["Android Compose Companion (P-256 Biometric)"]
  iOS --> Cedar["Attenuated Cedar Delegation Token"]
```

* Sharing one Rust wire core over an 8-symbol `extern "C"` C-ABI prevents Swift/Kotlin schema drift and eliminates plaintext PEM keys and CT-log hostname leaks.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `110` GitHub stars, release `android/v0.9.11`, pushed `2026-12-20`, SPDX license `MIT` (`anomalyco/opencode-mobile`).
* **Pairing TTL:** Local and remote QR pairing links expire after roughly 5 minutes.
* **Benchmark note:** Sharbh contains no measured reconnect-latency or battery comparison between `@opentunnel/client` WebSocket relays and `iroh` QUIC hole-punching.

---

## Architectural Trade-offs, Security & User Pain Points

* **Plaintext tunnel key storage:** OpenTunnel writes `token` and `private-key.pem` in XDG plaintext files instead of the OS keyring.
* **Public CT-log leakage:** Subdomain TLS certificates expose base tunnel hostnames inside public Certificate Transparency logs.
* **Coarse bearer-token auth:** Shared HTTP server passwords lack monotonically attenuated capability scopes (for example view-only versus approve-edit versus deny-force-push).
* **Dual native stack drift:** Maintaining separate SwiftUI and Kotlin protocol parsers risks drift without a single generated or shared Rust core library.
* **External relay coupling:** Push notifications rely on Cloudflare Workers and Bun (`relay/`) outside the host daemon binary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Native SwiftUI/TCA and Jetpack Compose clients delivering zero-local-runtime remote supervision, 5-minute QR pairing, diff inspection, and blocked-prompt approvals.
* Practical outbound blind-TLS tunneling UX eliminating manual router port forwarding.

### How Sharbh Outperforms or Uses It
* **Built-in `iroh` QUIC P2P + Rust relay:** Uses direct `iroh` NAT hole-punching and encrypted offline mailboxes first, falling back to a pure-Rust blind-TLS port-443 SNI relay when UDP is blocked.
* **OS-keyring keys without CT leaks:** Keeps tunnel credentials in the OS keyring using raw Ed25519 NodeIDs — zero plaintext PEM files, zero public CT-log exposure, and zero Cloudflare/Bun relay dependency.
* **Attenuated `Cedar` delegation:** Issues `Srx::Peer { device_id, revoked }` identities with granular scopes and hardware P-256 `BiometricAssertion` step-up checks for `Tier 3` actions or merge overrides.
* **Frozen 8-symbol C-ABI core:** Exports `srx_mobile.h` (`postcard` wire format, `libsrx_mobile.{a,so}`, zero banned `MPL-2.0` `UniFFI`) to both SwiftUI and Jetpack Compose from one Rust crate.

### Structural Weaknesses Sharbh Refuses to Inherit
* No plaintext XDG PEM tunnel keys, public CT-log hostname leaks, or Cloudflare/Bun push relays.
* No flat bearer-token passwords lacking per-action `Cedar` attenuation and instant device revocation.
* No duplicate non-Rust protocol parsers drifting from `srxd` wire schemas.

---

## Primary Sources

* [anomalyco/opencode-mobile GitHub repository](https://github.com/anomalyco/opencode-mobile)
* [OpenCode official documentation](https://opencode.ai/docs)
* [OpenTunnel client integration](https://github.com/anomalyco/opentunnel)

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [OpenTunnel](../opentunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 11, 16A, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
