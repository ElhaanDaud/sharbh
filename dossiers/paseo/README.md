# Paseo

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/getpaseo/paseo` (`https://paseo.sh`, npm `@getpaseo/cli`, Docker `ghcr.io/getpaseo/paseo`)
* **Access & License:** Open-source, **Apache-2.0** *(relicensed from AGPL-3.0 upstream; clean-room boundary applies)*
* **Language / Stack:** **TypeScript** local daemon (`packages/server`), **Electron** desktop (`packages/desktop`), **Web**, **Expo/React Native** mobile (`packages/app`), **CLI**, local **STT/TTS voice** (Parakeet, Kokoro)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getpaseo/paseo` | SPDX `NOASSERTION` | release `v0.22.1` | stars `28,470` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@getpaseo/cli` starts the daemon and controls parallel agent sessions from the terminal. |
| **TUI** | None | Relies on CLI commands and external agent terminals; no standalone multiplexer TUI. |
| **Desktop GUI** | Native (Electron) | Combines editor, terminal mux, file tree, Git diffs, PR views, and built-in browser. |
| **IDE** | Partial | Bundles a desktop code view and file tree, without a native Rust AST/SCIP index. |
| **Web** | Full | Browser client attaches to the local or Docker-hosted Paseo daemon over WebSocket. |
| **Mobile** | Native (Expo) | iOS and Android apps monitor tasks, approve steps, and review diffs remotely. |
| **Tablet** | Partial | Mobile app adapts to tablet screens; no dedicated multi-pane tablet shell. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Self-hosted local daemon:** `packages/server` runs on a local machine or in Docker (`port 6767`) with zero forced login or telemetry.
* **Multi-client WebSocket sync:** Desktop, Web, iOS, Android, and CLI attach to the same daemon state over WebSocket with optional MCP hooks.
* **Multi-agent engine support:** Runs Claude Code, Codex, GitHub Copilot, OpenCode, and Pi in parallel.
* **Local-first voice mode:** Supports two-way voice control with local speech-to-text (Parakeet) and text-to-speech (Kokoro), plus optional cloud voice APIs.
* **Docker deployment option:** Publishes `ghcr.io/getpaseo/paseo` for isolated headless server hosting protected by `PASEO_PASSWORD`.

---

## Architectural Trade-offs and Limitations

* **Heavy multi-runtime footprint:** Node.js daemon, Electron desktop, and Expo/React Native mobile clients duplicate state and consume high idle RAM.
* **Password-protected HTTP/WS:** Remote Docker deployments rely on a static `PASEO_PASSWORD` secret rather than default E2E-encrypted P2P device keys.
* **Historical license churn:** Prior AGPL-3.0 history makes careful clean-room hygiene mandatory before any design comparison.
* **Missing TUI and TV surfaces:** SSH-only operators lack a native multiplexer TUI and wallboard surface.
* **No sandbox or proof plane:** Delegates execution to third-party CLIs without default-deny `Cedar` policies, CoW worktrees, or blind `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes Paseo Effective Today

* Proves the value of a zero-telemetry, self-hosted daemon with zero mandatory accounts across desktop, web, mobile, and CLI.
* Ships local-first bidirectional voice mode (Parakeet STT and Kokoro TTS) instead of cloud-only dictation.
* Offers a fast Docker deployment path alongside local desktop use.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single pure-Rust stack:** `srxd` (`<15 MB` base RSS) replaces Node.js, Electron, and Expo across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **Built-in E2E P2P transport:** `srx-net` replaces `PASEO_PASSWORD` port exposure with `iroh` QUIC relays, passkey auth, and zero inbound ports.
* **Native local voice pipeline:** `srx-voice` integrates on-device STT/TTS in Rust behind trait seams with sub-frame push-to-talk latency and policy gates.
* **CoW worktrees and blind proofs:** `srx-vcs`, `srx-kernel` Task DAG IR, `Cedar` policies, and `srx-oracle` replace raw external CLI orchestration.

### Structural Weaknesses Sharbh Refuses to Inherit

* Duplicated Node.js, Electron, and React Native runtimes for one daemon product.
* Static password environment variables on exposed WebSocket ports.
* Unmanaged external CLIs with no capability sandboxes or proof checks.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Paseo.

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
