# OpenCode Mobile (`anomalyco/opencode-mobile`)

* **Category:** Track 11 — Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (also cross-cuts Track 16A Collaboration & Remote Control)
* **Source Repository:** External GitHub repo `https://github.com/anomalyco/opencode-mobile` (consolidates legacy `anomalyco/opencode-android`)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Native iOS (`ios/`: Swift, SwiftUI, TCA, Tuist `Project.swift`); Native Android (`android/`: Kotlin, Jetpack Compose, Material 3 Expressive); `relay/` (Cloudflare Workers / Bun `APNs` and `FCM` notification relay); `packages/voice-logs/` (TypeScript developer voice log sink)
* **Sharbh Verdict:** **Supersede** (first-party mobile companion built atop Sharbh's `iroh` P2P transport, signed capability delegation, and `srxd` RPC)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode-mobile` | SPDX `MIT` | release `android/v0.9.11` | stars `110` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Thin Remote-Control Client Architecture
* Mobile apps execute **zero agent loops or tool calls locally**. They act as remote supervision consoles over the desktop/server HTTP + SSE streaming API:
  * Monitor live parallel agent sessions and tool output.
  * Inspect file diffs and review changes.
  * Approve or reject blocked permission prompts (shell commands, file edits) away from the desk.
  * Start interactive voice calls so users speak aloud to active coding sessions.

### QR Pairing & Remote Connectivity
* **`opencode pair` / `opencode pair --remote`:** Host CLI generates a one-time payload containing endpoint and auth token rendered as a terminal QR code expiring within ~5 minutes.
* **Direct LAN vs. OpenTunnel:** Direct Wi-Fi handles co-located devices. Remote pairing (`opencode service set remote true`) uses **`anomalyco/opentunnel`** blind-TLS SNI tunneling (`<route>.<id>.opentunnel.xyz`), or custom reverse proxies and Tailscale.
* **Notification relay:** Separate Cloudflare Workers and Bun `relay/` package routes completion alerts to `APNs` and `FCM` without unencrypted source code in third-party clouds.

---

## Architectural Trade-offs & Limitations

1. **Plaintext OpenTunnel keys and relay dependency:** OpenTunnel stores `token` and `private-key.pem` in XDG plaintext files and exposes base hostnames in public CT logs. Push alerts depend on Cloudflare Workers and Bun `relay/`.
2. **Coarse bearer-token pairing:** Short-lived QR codes bootstrap access, but HTTP token auth lacks fine-grained, monotonically attenuated capability tokens (e.g., view-only vs approve-edit vs deny-force-push/destructive actions).
3. **No native audio/video/CRDT collaboration room:** Focused on single-user session supervision rather than multiplayer text/audio/video/screen-share collaboration.
4. **Dual native mobile codebases (SwiftUI + Kotlin):** High maintenance surface if duplicated from desktop Rust schemas without strict generated wire contracts.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCode Mobile Effective Today
* Native mobile UIs (SwiftUI/TCA + Jetpack Compose) with zero local agent runtime, 5-minute expiring QR pairing, diff inspection, and remote permission approvals when agents block.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Built-in `iroh` QUIC P2P + blind-TLS port-443 fallback:** Sharbh uses direct `iroh` NAT hole-punching and encrypted offline mailboxes first. When firewalls block UDP, `srx-collab` falls back to a native pure-Rust blind-TLS port-443 SNI relay.
* **OS-keyring keys and zero CT-log leaks:** Tunnel credentials stay inside the OS keyring with zero plaintext PEM files. Raw Ed25519 NodeIDs avoid public CT-log exposure and external Cloudflare/Bun relay dependencies.
* **Scope-attenuated signed delegation tokens & `Cedar` policy:** Paired mobile devices receive distinct `Srx::Peer { device_id, revoked }` identities with explicit `Cedar` permissions (e.g., read diffs + approve safe edits, while requiring hardware biometric/step-up confirmation for `Tier 3`, `egress` expansion, or merge overrides).
* **Single Rust core library via pure `extern "C"` C-ABI (`srx-proto` + `srx-collab`):** Exports the frozen 8-symbol `srx_mobile.h` `postcard` C-ABI (`libsrx_mobile.{a,so}`, zero banned `MPL-2.0` `UniFFI`) with hardware P-256 `BiometricAssertion` across SwiftUI and Jetpack Compose without duplicate API parsers.
* **Unified remote supervision + multiplayer room:** Combines blocked-agent approvals, `ChangeId` provenance review, voice dictation notes, and `livekit` audio/video calls inside one companion experience.

### Structural Weaknesses Sharbh Refuses to Inherit
* Plaintext XDG tunnel keys, public CT-log hostname leaks, and Cloudflare/Bun relay coupling for remote access.
* Flat bearer-token trust without per-action `Cedar` attenuation or easy device revocation.
* Separate non-Rust client protocol stacks drifting from the host daemon schema.

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [OpenTunnel](../opentunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 11, 16A, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
