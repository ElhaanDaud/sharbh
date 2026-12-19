# OpenCode Mobile (`anomalyco/opencode-mobile`)

* **Category:** Track 11 — Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (also cross-cuts Track 16A Collaboration & Remote Control)
* **Source Repository:** External GitHub repo `https://github.com/anomalyco/opencode-mobile` (consolidates legacy `anomalyco/opencode-android`)
* **Access & License:** Open-source (**MIT** / permissive ecosystem packages; verify per sub-package manifest before reuse)
* **Language / Stack:** Native iOS (`ios/`: SwiftUI + Composable Architecture / TCA + modular Tuist-style layout); Native Android (`android/`: Kotlin + Jetpack Compose + Material 3); shared contracts/packages + notification relay service; connects as a thin client via **HTTP + SSE**
* **Sharbh Verdict:** **Supersede** (first-party mobile companion built atop Sharbh's `iroh` P2P transport, signed capability delegation, and `ade-daemon` RPC)

---

## Core Concepts & Technical Mechanisms

### Thin Remote-Control Client Architecture
* Mobile apps execute **zero agent loops or tool calls locally**. They act as remote supervision consoles over the desktop/server HTTP + SSE streaming API:
  * Monitor live parallel agent sessions and tool output.
  * Inspect file diffs and review changes.
  * Approve or reject blocked permission prompts (shell commands, file edits) away from the desk.

### QR Pairing & Remote Connectivity
* **`opencode pair` / `opencode pair --remote`:** Host CLI generates a one-time payload containing endpoint and auth token rendered as a terminal QR code expiring within ~5 minutes.
* **Direct LAN vs. tunnels:** Uses direct Wi-Fi when co-located, or bridges via user-managed **Tailscale**, **Cloudflare Tunnels**, or custom reverse proxies when remote.
* **Notification relay:** Separate relay package routes push alerts without exposing unencrypted source code to third-party proprietary clouds.

---

## Architectural Trade-offs & Limitations

1. **HTTP + SSE & external tunnel burden:** Requires separate Tailscale/Cloudflare/reverse-proxy configuration for NAT traversal outside local Wi-Fi, with no native end-to-end encrypted P2P hole-punching.
2. **Coarse bearer-token pairing:** Short-lived QR codes bootstrap access, but HTTP token auth lacks fine-grained, monotonically attenuated capability tokens (e.g., view-only vs approve-edit vs deny-force-push/destructive actions).
3. **No native audio/video/CRDT collaboration room:** Focused on single-user session supervision rather than multiplayer text/audio/video/screen-share collaboration.
4. **Dual native mobile codebases (SwiftUI + Kotlin):** High maintenance surface if duplicated from desktop Rust schemas without strict generated wire contracts.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCode Mobile Effective Today
* Native mobile responsiveness (SwiftUI/TCA + Jetpack Compose) with zero local agent bloat, 5-minute expiring QR pairing, diff inspection, and remote permission approvals when agents block.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Built-in `iroh` QUIC P2P + encrypted mailbox relay:** Eliminates mandatory Tailscale/Cloudflare setup via native NAT hole-punching and blind end-to-end encrypted store-and-forward mailboxes on self-hosted `iroh-relay` nodes (for offline devices).
* **Scope-attenuated signed delegation tokens & `Cedar` policy:** Paired mobile devices receive distinct `Ade::Peer { device_id, revoked }` identities with explicit `Cedar` permissions (e.g., read diffs + approve safe edits, while requiring hardware biometric/step-up confirmation for `Tier 3`, `egress` expansion, or merge overrides).
* **Single Rust core library via UniFFI (`ade-proto` + `ade-collab-worker`):** Shares protocol types, diff models, CRDT state, and cryptographic verification across SwiftUI and Jetpack Compose without hand-maintaining duplicate API parsers.
* **Unified remote supervision + multiplayer room:** Combines blocked-agent approvals, `ChangeId` provenance review, voice dictation notes, and `livekit` audio/video calls inside one companion experience.

### Structural Weaknesses Sharbh Refuses to Inherit
* External tunnel setup friction for basic off-LAN access.
* Flat bearer-token trust without per-action `Cedar` attenuation or easy device revocation.
* Separate non-Rust client protocol stacks drifting from the host daemon schema.

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Desktop / opencode-rune](../opencode-desktop/README.md)
* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 11, 16A, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
