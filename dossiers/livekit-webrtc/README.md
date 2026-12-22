# livekit-webrtc

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [livekit/rust-sdks](https://github.com/livekit/rust-sdks)
* **Access & License:** Open-source, **Apache-2.0** (Rust bindings; prebuilt static `libwebrtc` bundles third-party C/C++ codecs and `BoringSSL` tracked in SBOM)
* **Language / Stack:** Rust FFI crates (`livekit`, `livekit-api`, `livekit-protocol`, `livekit-signaling`, `livekit-rpc`, `livekit-session/v0.1.2`) wrapping prebuilt static C++ `libwebrtc` (`webrtc-sys`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`livekit-webrtc`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/rust-sdks` | SPDX `Apache-2.0` | release `livekit-capture/v0.3.5` | stars `526` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`livekit-webrtc` (`livekit/rust-sdks`) provides official `Apache-2.0` Rust bindings over a prebuilt static C++ `libwebrtc` library tailored for LiveKit Selective Forwarding Unit (`SFU`) rooms across desktop and mobile platforms.

* **Modular Rust workspace:** Separates `livekit`, `livekit-api`, `livekit-protocol`, `livekit-signaling`, `livekit-rpc`, and `livekit-session` (`v0.1.2`) for granular dependency selection.
* **Production multi-party A/V:** Exposes simulcast video tracks, `SVC` codecs (`AV1`, `VP9`), adaptive streaming, and dynacast bandwidth scaling that pure-Rust `webrtc-rs` lacks.
* **Proactive `FlexFEC-03`:** Negotiates forward error correction on video tracks to recover packet loss without waiting on round-trip retransmissions.
* **Audio DSP pipeline:** Ships acoustic echo cancellation (`AEC`), noise suppression (`NS`), and adaptive jitter buffers inside `libwebrtc`.
* **Hardware video acceleration:** Hooks platform encoders/decoders such as Apple `VideoToolbox` on macOS and iOS.
* **Cross-platform targets:** Covers macOS, Linux, Windows, iOS, and Android from one shared Rust core.
* **Build-time fetch (`webrtc-sys-build`):** Downloads a `40–100+ MB` prebuilt static `libwebrtc` tarball by default during compilation unless `LK_CUSTOM_WEBRTC` points to a local SDK archive.
* **Embedded `BoringSSL` conflict:** Static `libwebrtc` bundles `BoringSSL`, which triggers linker symbol collisions if `openssl-sys` enters the same final binary.
* **Data channels:** Supports low-latency peer- or SFU-routed data messages alongside audio/video tracks.
* **Session abstractions (`livekit-session/v0.1.2`):** Structures room connection states, context propagation, and worker handshakes cleanly across Rust clients.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Library crate usable from Rust CLI bots and headless media workers. |
| TUI | None | No built-in TUI surface. |
| Desktop GUI | Partial | Embeddable in macOS, Linux, and Windows desktop apps (`srx-collab` feature). |
| IDE | None | No standalone IDE extension. |
| Web | None | Native `libwebrtc` bindings; browsers use LiveKit JS SDKs instead. |
| Mobile | Full | Targets iOS and Android via `libwebrtc` mobile builds. |
| Tablet | Full | Shares iOS/Android target support. |
| TV | None | No dedicated TV target documentation. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Hermetic SDK override (`LK_CUSTOM_WEBRTC`):** Mandatory env var in air-gapped or reproducible CI pipelines so `webrtc-sys-build` consumes a pre-staged, checksum-verified `libwebrtc` directory instead of fetching online tarballs.
* **TLS linker rule:** Must pair strictly with `rustls` across the Cargo workspace; any transitive `openssl-sys` crate collides with `libwebrtc`'s embedded `BoringSSL`.
* **Workspace feature isolation:** Sharbh gates this stack behind a default-off `collab-livekit` Cargo feature strictly inside `srx-collab`.
* **Restricted weights excluded:** LiveKit's proprietary turn-detection model weights remain excluded from standalone Rust builds.

---

## Architecture

```mermaid
flowchart LR
  Collab["srx-collab (default-off collab-livekit)"] --> Session["livekit / livekit-session v0.1.2"]
  Session --> Sys["webrtc-sys FFI Bridge"]
  Sys --> Lib["Prebuilt Static libwebrtc (LK_CUSTOM_WEBRTC)"]
  Lib --> Boring["Embedded BoringSSL + VideoToolbox + AEC/NS"]
  Lib --> SFU["External LiveKit SFU Server"]
  Broker["srxd Resource Lease Broker"] --> Collab
```

* Isolating `libwebrtc` inside a default-off `srx-collab` worker keeps C++ binary bloat, `BoringSSL` symbols, and decoder crash domains out of `srxd`, `srx-pty`, and `srx-editor`.

---

## Release Notes and Feature Evolution

* **`livekit-session/v0.1.2` (verified `2026-12-20`, `526` stars):** Advances the modular `Apache-2.0` `livekit/rust-sdks` workspace (`livekit`, `livekit-api`, `livekit-protocol`, `livekit-signaling`, `livekit-rpc`, `livekit-session`).
* **Production SFU media stack:** Adds simulcast, `SVC` (`AV1`/`VP9`), `FlexFEC-03` loss recovery, `AEC`/`NS` audio DSP, and Apple `VideoToolbox` hardware acceleration.
* **Hermetic SDK override (`LK_CUSTOM_WEBRTC`):** Lets CI point `webrtc-sys-build` to a checksum-verified local `libwebrtc` tarball instead of fetching online.
* **Session state structuring:** `livekit-session/v0.1.2` organizes room state, context propagation, and worker handshakes cleanly across desktop and mobile.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Feature `collab-livekit` | Cargo build | Default-off gate isolating `libwebrtc` | Restricted strictly to `srx-collab` |
| `LK_CUSTOM_WEBRTC` | Environment | Uses local SDK path instead of HTTP download | Mandatory in reproducible/air-gapped CI |
| Workspace TLS (`rustls` only) | Cargo check | Blocks `openssl-sys` linkage | Prevents `BoringSSL` symbol collisions |
| `ResourceLeaseBroker` media lease | Runtime | Arbitrates hardware encode/decode vs. LLMs | Prevents VRAM starvation on `16 GB` laptops |
| Restricted turn-detection weights | Packaging | Upstream proprietary weights excluded | Never bundled in `MIT` archives |

---

## Developer Workflow Analysis

1. **Default lean build:** Standard `srxd`, `srx-pty`, and `srx-editor` builds leave `collab-livekit` off with zero `libwebrtc` or `BoringSSL` bytes.
2. **Hermetic opt-in CI:** Media-enabled builds set `LK_CUSTOM_WEBRTC` to a SHA-256-verified SDK directory and pass `cargo tree` `rustls` checks.
3. **Multi-party A/V room:** Teams joining LiveKit SFU rooms spawn isolated `srx-collab` with `AEC`/`NS`, simulcast, and `VideoToolbox` acceleration.
4. **Codec crash containment:** If C++ `libwebrtc` hits a decoder fault, only the `srx-collab` worker exits while terminals and `srxd` stay live.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `526` GitHub stars, release `livekit-session/v0.1.2`, pushed `2026-12-20`, license `Apache-2.0`.
* **Artifact size:** Prebuilt static `libwebrtc` archives add roughly `40–100+ MB` at build time and materially inflate binaries compiled with `collab-livekit`.
* **Benchmark note:** Sharbh has not run a local CPU/VRAM comparison of `libwebrtc` hardware encoding vs software codecs inside `srx-collab`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-hermetic default `build.rs`:** Default internet downloads during `cargo build` break offline builds and raise supply-chain verification requirements unless pinned via `LK_CUSTOM_WEBRTC`.
* **`BoringSSL` vs `openssl-sys` collision:** Link-time failures or ABI corruption happen if any crate in the same binary pulls `openssl-sys`.
* **Large C++ SBOM surface:** Bundling `libwebrtc` imports dozens of third-party C/C++ codecs, DSP routines, and `BoringSSL` requiring Section 17.2 non-Cargo SBOM tracking.
* **Memory/codec contention:** Active multi-party video decoding competes with local LLM inference on 16 GB laptops unless arbitrated by the Resource Lease Broker.
* **Crash blast radius:** C++ decoder bugs inside `libwebrtc` must never take down the core daemon or live terminal sessions.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Production SFU media (`FlexFEC-03`, `AV1`/`VP9` `SVC`, simulcast, `AEC`/`NS`, `VideoToolbox`); `Apache-2.0` modular Rust wrappers (`livekit-session/v0.1.2`); desktop + iOS/Android reach. |
| **Weaknesses** | `40–100+ MB` prebuilt static `libwebrtc` tarball; default `build.rs` network fetch; embedded `BoringSSL` collides with `openssl-sys`; large C++ non-Cargo SBOM surface. |
| **Opportunities** | Offloads heavy multi-party A/V cleanly from pure-Rust `webrtc-rs` via opt-in `collab-livekit` feature inside `srx-collab`. |
| **Threats** | C++ decoder crash blast radius if linked into `srxd`; VRAM contention with local LLMs; proprietary turn-detection weights leaking into `MIT` bundles. |

### Strategic Takeaways

* **SO:** Gate `livekit-webrtc` strictly behind default-off `collab-livekit` (`ADR-0005`, `FF-040`) inside `srx-collab` while `webrtc-rs` handles data channels.
* **WO:** Set `LK_CUSTOM_WEBRTC` in CI with SHA-256 verification to eliminate silent `webrtc-sys-build` downloads.
* **ST:** Enforce workspace-wide `rustls` via `cargo tree` so `BoringSSL` never collides with `openssl-sys`, and track `libwebrtc` in non-Cargo SBOMs.
* **WT:** Arbitrate video codecs through `ResourceLeaseBroker` and exclude proprietary turn-detection weights from Sharbh releases.

---

## Competitive Positioning and TCO

| Dimension | `livekit-webrtc` (`v0.1.2`) | Alternatives (`webrtc-rs` pure Rust, Electron/browser WebRTC) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0`); external SFU optional | `webrtc-rs` lacks A/V DSP; Electron heavy | Opt-in `collab-livekit` only |
| **Idle Footprint** | `0 MB` default (feature off); `40–100+ MB` when on | `webrtc-rs` lean Cargo build | Zero bloat in standard builds |
| **Offline / Air-Gap** | Needs `LK_CUSTOM_WEBRTC` for build; self-host SFU | `webrtc-rs` builds offline natively | Hermetic CI + zero solo egress |
| **Extensibility** | Simulcast, `SVC`, `FlexFEC-03`, `AEC`/`NS`, `VideoToolbox` | `webrtc-rs` data channels only | Dual stack: `webrtc-rs` + LiveKit |
| **Governance / License** | `Apache-2.0` + C++ `libwebrtc`/`BoringSSL` SBOM | Pure-Rust `MIT`/`Apache-2.0` | `MIT` core + non-Cargo SBOM |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Remote Team Collaborator** | Run crisp multi-party voice/screen calls | Pure-Rust WebRTC lacks `AEC`/`NS`/`SVC` | Low; opt-in `collab-livekit` feature | `FlexFEC-03` + `VideoToolbox` |
| **Build & Release Engineer** | Keep default binaries lean and offline | `40–100+ MB` `build.rs` online downloads | Low; default-off feature flag | Hermetic `LK_CUSTOM_WEBRTC` |
| **Solo Developer** | Avoid C++ media deps for local work | Mandatory media SDKs bloat installs | Zero; never compiled by default | Clean `srx-collab` separation |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged SFU token joins private call room | Signed LiveKit room tokens + TLS | Compromised token-minting service |
| **Tampering** | Online `build.rs` fetches altered `libwebrtc` | Mandatory `LK_CUSTOM_WEBRTC` + SHA-256 | Unpinned dev laptop builds |
| **Repudiation** | Unrecorded call participant or screen share | Room signaling audit in `srx-audit.db` | External SFU log gaps |
| **Information Disclosure** | Media traffic routed without E2EE/TLS | Encrypted WebRTC SRTP/DTLS + SFU policy | SFU operator sees un-E2EE tracks |
| **Denial of Service** | Video decode saturates CPU/VRAM on `16 GB` host | `ResourceLeaseBroker` codec arbitration | Transient LLM slowdown in call |
| **Elevation of Privilege** | C++ decoder bug inside `libwebrtc` | Airlocked `srx-collab` worker process | OS sandbox escape zero-day |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`BoringSSL` / `openssl-sys` link error** | High | Medium | Build failure | CI `cargo tree` `rustls` check | Strip `openssl-sys` transitive dep |
| **Offline build fails in `webrtc-sys-build`** | Medium | High | `collab-livekit` CI | Offline Cargo build test | Stage SDK via `LK_CUSTOM_WEBRTC` |
| **Video decode crashes `srx-collab`** | High | Low | Active A/V room only | Worker exit monitor | Restart `srx-collab`; `srxd` unaffected |
| **VRAM contention slows local LLM** | Medium | Medium | Parallel chat latency | `ResourceLeaseBroker` telemetry | Drop video tier or use audio-only |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems and desktop/mobile developers who need production WebRTC media (`SVC`, simulcast, `FlexFEC-03`, `AEC`/`NS`, `VideoToolbox`) without building C++ bindings from scratch. |
| **Positioning & Messaging** | Delivers modular `Apache-2.0` Rust FFI crates (`livekit`, `livekit-api`, `livekit-session/v0.1.2`) over prebuilt static `libwebrtc` tailored for LiveKit SFU rooms across five OS targets. |
| **Distribution & Acquisition Channels** | Distributed via `livekit/rust-sdks` (`526` stars, `livekit-capture/v0.3.5`), `crates.io` crates, `docs.rs`, and `webrtc-sys-build` prebuilt binary fetches (`LK_CUSTOM_WEBRTC` override). |
| **Pricing, Packaging & Monetization** | Free open-source `Apache-2.0` Rust SDK workspace that drives client compatibility with self-hosted LiveKit SFU and commercial LiveKit Cloud (`Undisclosed` SaaS rates). |
| **Sales Motion & Adoption Loop** | Rust developers add `livekit` crates for immediate desktop/iOS/Android SFU media parity, then configure `LK_CUSTOM_WEBRTC` and `rustls` alignment as CI security gates tighten. |
| **Ecosystem, Partnerships & Moats** | Production C++ `libwebrtc` codec/DSP depth (`AV1`/`VP9` `SVC`, `AEC`/`NS`, Apple `VideoToolbox`) unmatched by pure-Rust `webrtc-rs`, paired with LiveKit SFU protocol alignment. |
| **Retention, Expansion & Risks** | `40-100+ MB` `build.rs` tarball downloads, `BoringSSL` vs `openssl-sys` link collisions, large C++ non-Cargo SBOM audits, and 16 GB laptop VRAM contention require strict feature gating. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Adopt `livekit-webrtc` (`Apache-2.0`) as a `Foundation` media crate behind default-off `collab-livekit` (`FF-040`, `ADR-0005`) in `srx-collab`. Keep `webrtc-rs` for lightweight data channels.
* **Permissive hedge and supply-chain governance:** Mandate checksum-verified `LK_CUSTOM_WEBRTC` archives in CI and enforce workspace `rustls` via `cargo tree` to block `BoringSSL`/`openssl-sys` collisions. Track `libwebrtc` in non-Cargo SBOMs, arbitrate codecs via `ResourceLeaseBroker`, and exclude proprietary turn-detection weights.
* **Boundary messaging:** Wrap `livekit-webrtc` inside `srx-collab` rather than forking `libwebrtc` prematurely. Standard `srxd`, `srx-pty`, and `srx-editor` binaries stay free of C++ media bytes while opted-in rooms inherit upstream `SVC` and `VideoToolbox` fixes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Supplies production-grade SFU media features (simulcast, `SVC`, `FlexFEC-03`, `AEC`/`NS`, `VideoToolbox`) unavailable in pure-Rust `webrtc-rs`.
* Clean `Apache-2.0` Rust crate wrappers aligned with LiveKit SFU servers and `livekit-session`.
* Broad desktop and mobile platform reach from one shared Rust core.

### How Sharbh Outperforms or Uses It
* **Default-off `collab-livekit` feature (`ADR-0005`, `FF-040`):** Compiled strictly inside `srx-collab` when explicitly enabled. Standard Sharbh builds (`srxd`, `srx-pty`, `srx-editor`) contain zero `libwebrtc` bytes and zero `BoringSSL` symbols.
* **Hermetic `LK_CUSTOM_WEBRTC` staging:** CI and release builds pass checksum-verified local SDK paths, forbidding silent internet fetches inside `build.rs`.
* **CI `cargo tree` `rustls` gate:** Blocks `openssl-sys` workspace-wide so `BoringSSL` never collides with TLS stacks.
* **Resource Lease Broker arbitration:** Schedules hardware video encode/decode leases so calls do not starve local LLM VRAM or unified RAM.

### Structural Weaknesses Sharbh Refuses to Inherit
* No silent internet tarball downloads during `cargo build`.
* No C++ `libwebrtc` crash blast radius inside `srxd` or live `srx-pty` terminals.
* No proprietary LiveKit turn-detection weights bundled inside Sharbh `MIT` archives.

---

## Primary Sources

* [livekit/rust-sdks GitHub repository](https://github.com/livekit/rust-sdks)
* [livekit crate documentation on docs.rs](https://docs.rs/livekit/latest/livekit/)
* [LiveKit Rust SDK documentation](https://docs.livekit.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
