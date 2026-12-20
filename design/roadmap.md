# Sharbh Release Roadmap (`v0.1.0` to `v1.0.0`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Status:** Approved (`/egm-brainstorm`, 7 fresh-context Goldfish lenses)
* **Current `VERSION`:** `0.0.1` (held until Rust development starts)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [architecture.md](./architecture.md) | [sharbh.md](./sharbh.md) | [INDEX.md](./INDEX.md) | [specs/README.md](../specs/README.md) | [adr/README.md](../adr/README.md) | [AGENTS.md](../AGENTS.md)

---

## 1. Release Principles

* **Self-hosting first:** `v0.1.0` ships a usable macOS and Linux TUI loop (`16` crates). Sharbh builds `v0.2.0` inside Sharbh.
* **Windows stub discipline:** `v0.1.0` compiles Windows stub modules in CI. Hardened ConPTY and Job Object isolation ships in `v0.2.0`.
* **No premature scaffolding:** `VERSION` stays `0.0.1`. Do not add `Cargo.toml`, `deny.toml`, `ci.yml`, or `crates/` before kickoff.
* **Exact crate conservation:** All `41` crates and binaries from [architecture.md](./architecture.md) map cleanly across four minor releases (`16 + 12 + 5 + 8 = 41`).
* **Fail-closed safety floor:** `v0.1.0` ships zero silent downgrades, zero plaintext secrets, and zero auto-trusted repository configs.

---

## 2. Milestone Flow

```mermaid
flowchart LR
    V00["v0.0.1 (Design Hold)"] --> C0A["v0.1.0-alpha.1 (0A: Kernel, 6 Crates)"]
    C0A --> C0B["v0.1.0-alpha.2 (0B: Sandbox and PTY, 6 Crates)"]
    C0B --> V01["v0.1.0 (0C: TUI MVP, +4 = 16 Crates)"]
    V01 --> V02["v0.2.0 (Desktop, VCS, Verify, +12 = 28 Crates)"]
    V02 --> V03["v0.3.0 (Collab, Voice, Surfaces, +5 = 33 Crates)"]
    V03 --> V04["v0.4.0 (Remote, Cluster, WASM, +8 = 41 Crates)"]
    V04 --> V10["v1.0.0 (GA Soak, Fuzz, Benchmarks)"]
```

---

## 3. Exact 41-Crate Partition (`16 + 12 + 5 + 8 = 41`)

| Release | Checkpoint | Count | Crates / Binaries | Platform Scope |
| :--- | :--- | ---: | :--- | :--- |
| **`v0.1.0`** | `0A` (`0.1.0-alpha.1`) | 6 | `srx-proto`, `srx-proto-sys`, `srx-policy`, `srx-sys`, `srx-kernel`, `srx-store` | macOS + Linux (`Windows` stubs) |
| **`v0.1.0`** | `0B` (`0.1.0-alpha.2`) | 6 | `srx-sandbox-sys`, `srx-sandbox` (`srx-proxy`, `srx-jail`), `srxd`, `srx-pty-sys`, `srx-pty`, `srx` | macOS + Linux (`Windows` stubs) |
| **`v0.1.0`** | `0C` (`0.1.0` MVP) | 4 | `srx-tui`, `srx-llm`, `srx-agent`, `srx-lint` | macOS + Linux (`Windows` stubs) |
| **`v0.2.0`** | Desktop + Verify | 12 | `srx-ui`, `srx-kit`, `srx-drive` (dev/CI), `srx-editor`, `srx-icons`, `srx-vcs`, `srx-index`, `srx-index-sys`, `srx-onnx`, `srx-verify`, `srx-oracle`, `srx-mcp` | macOS + Linux + hardened Windows |
| **`v0.3.0`** | Collab + Surfaces | 5 | `srx-collab`, `srx-relay`, `srx-voice`, `srx-web`, `srx-mobile` (Universal Phone/Tablet/TV) | Six surfaces + P2P + local voice |
| **`v0.4.0`** | Scale-Out + WASM | 8 | `srx-remote`, `srx-cluster`, `srx-telemetry`, `srx-debug`, `srx-dream`, `srx-wasm`, `srx-wit`, `srx-design` | Multi-arch SSH + K8s + AOT WASM + `srx-webview` |
| **`v1.0.0`** | GA Graduation | 0 | All `41` crates frozen under `1.0` wire and DDL compatibility | All supported targets |

### 3.1 `v0.1.0` Cargo Decoupling Rules

The master DAG in [architecture.md](./architecture.md) shows full-vision Cargo edges. Apply these four decoupling rules in `v0.1.0`:

* **`srx-agent` trait seams:** Define zero-dep `ToolProvider`, `RepoInspector`, `VcsProvider`, `McpProvider`, and `OnnxProvider` traits in `srx-agent`. Gate `mcp`, `onnx`, `vcs`, and `ptc` behind default-off Cargo features until `v0.2.0`.
* **No `srx-onnx` edge from `srx-agent`:** `srx-agent` never links `srx-onnx` directly. `srx-index` (`v0.2.0`), optional `srx-llm` local classifiers, and `srx-voice` (`v0.3.0`) share the single `srx-onnx` pin. `srx-agent` calls `OnnxProvider` over trait or IPC boundaries.
* **No `srx-icons` or `srx-editor` in `v0.1.0`:** `srx` and `srx-tui` depend on `srx-proto` only. They render inline BMP/ASCII chrome and open `$VISUAL`, `$EDITOR`, or `$PAGER` for `ScrollbackEditorHandoff`.
* **Separate `srx-sandbox` binary build:** Build `srx-proxy` and `srx-jail` with `--bins --features proxy,jail` in a separate Cargo command from `srxd`. That prevents feature unification from pulling `rustls`, `argon2`, `landlock`, or `seccompiler` into `srxd`.

### 3.2 `v0.1.0` Dogfooding Safety and UX Floor

Without `srx-vcs`, `srx-verify`, or `srx-telemetry`, `v0.1.0` enforces this minimum safety and usability floor:

* **Edit rollback (`FileTurnCheckpoint`):** Save `CAS` pre-image backups inside `srx-store`, render `LastTurnOnly` diffs, and support `/undo [turn_id]` past the `10 s` `UndoToast`. Add a read-only three-command `git` `RepoInspector` (`rev-parse HEAD`, `show HEAD:<path>`, `status --porcelain`).
* **Autonomy caps:** Disable `TrustedRepoHead` (honor `BuiltIn < UserGlobal < Cli` only). Disable `DarkFactory`, `SupervisedWave`, and `Ship` verdicts. Cap `v0.1.0` outputs at `UnverifiedCandidate` or `Hold`.
* **Protected-path write guard:** Enforce `Srx::Action::"WriteFile"` protection inside `srx-policy` and `srxd` for `.srx/`, `Cargo.toml`, `deny.toml`, and `.github/workflows/`.
* **Shared secret matcher (`K-INV-12`, `V-TEST-38`):** Place the linear-time matcher in `srx-policy` on Day 1. `srx-sandbox`, `srx-agent`, `srx-store`, and `srx-tui` share it before `srx-verify` reuses it in `v0.2.0`.
* **Budget and retry safety:** Reserve worst-case token costs in `srx-kernel.db` `spend_reservations` before every `srx-llm` call. Fail closed with token caps on unpriced models. Cap HTTP `429`/`529` retries at `5` attempts and `120 s` wall time. Keep sparklines in memory only.
* **Pulled-forward UX:** Include `U-04` (`200 ms` cancel + `StdinWaitPrompt`), `U-01` (diff/undo), `U-06` (proportional compaction for `32K–64K` local windows), and `U-07` (`/context` + tok/s). Include slim `U-02` (`AlwaysApply` + `GlobMatch`) and slim `U-10` (CPU/RAM/VRAM).
* **Local model and macOS ergonomics:** Route host-side `llama-server` loopback (`127.0.0.1`) outside the child SSRF proxy. Offer a non-blocking `:setup` picker. Default `ScopedReverseProxy` leaves native macOS and dev toolchains intact; `CaRejectedByClient` help applies under `OptInLocalCaMitm`. Record a persistent one-time `UserGlobal` acknowledgment for macOS `Seatbelt` `EgressEnforcement::BestEffort`.

---

## 4. Milestone Exit Gates

### Checkpoint `0A` (`v0.1.0-alpha.1`)

* `cargo test -p srx-proto -p srx-policy -p srx-sys -p srx-kernel -p srx-store` passes on macOS and Linux.
* `cargo check --no-default-features -p srx-proto` passes with zero LLM, UI, SQLite, or K8s crates.
* `srx-proto` encodes `#[repr(u8)]` enums via `serde_repr` and passes `N-1`/`N-2` skew plus RFC 8785 `JCS` golden vectors.
* `srx-kernel.db` creates exactly `15` active tables at `PRAGMA user_version = 1` with a downgrade guard.
* `srx-audit.db` creates all `7` append-only tables with abort triggers and passes hash-chain tamper tests.
* `srx-policy` passes `WriteFile` protected-path denial tests and `K-INV-12` secret-matcher parity checks.

### Checkpoint `0B` (`v0.1.0-alpha.2`)

* `srxd` starts in `<150 ms` under `50 MB` idle RSS with zero `.srx/` files and zero Docker.
* `srx-pty` stays under `15 MB` base RSS and survives `srxd` restart (`PTY-*` handover tests).
* `cargo tree -p srxd --no-default-features` excludes `rustls`, `argon2`, `landlock`, `seccompiler`, `wasmtime`, and `openssl-sys`.
* `srx-pty` passes `U-04` cancel escalation (`0`/`80`/`160 ms` within `200 ms`) and `StdinWaitPrompt`.
* Separate build of `srx-sandbox --bins --features proxy,jail` passes SSRF, scoped-proxy, opt-in local-CA, and confinement tests.
* `srx doctor` passes in a clean `HOME` directory on macOS and Linux and prints `EgressEnforcement`.

### `v0.1.0` Self-Hosting TUI MVP (Checkpoint `0C`)

* `srx-tui` launches, edits via `FileTurnCheckpoint`, runs `/undo`, `/context`, and `srx-lint` on Sharbh docs.
* `V-LLM-01..08` (local + BYOK + `429`/`529` + `402` + `AirgapLocal` loopback) and `V-AGT-01..07`, `10`, `12` pass.
* `scripts/cli.sh` bundles all `v0.1.0` runtime binaries: `srxd`, `srx-pty`, `srx-proxy`, `srx-jail`, `srx-llm`, `srx-agent`, `srx-lint`, `srx`, and `srx-tui`.
* Clean-`HOME` archive install passes `srx doctor` and completes one real edit-test-undo task in Sharbh.
* Branch coverage (`cargo llvm-cov --branch`) reaches `>= 75%` on `srx-proto`, `srx-policy`, `srx-kernel`, and `srx-store`.
* `cargo deny check licenses bans sources` passes with zero `Unicode-3.0` global allow and zero `openssl-sys`.

### `v0.2.0` Desktop, Worktrees, Search, Verification, and Extensions

* `v0.2.0` ships `srx-ui`, `srx-kit` (`wasm32`), `srx-drive` (dev/CI UDS), `srx-editor`, `srx-icons`, and `srx-vcs`. It also ships `srx-index`, `srx-index-sys`, `srx-onnx` (`ort = "=2.0.0-rc.15"`), `srx-verify` (`cedar-policy-symcc` + `cvc5`), `srx-oracle`, and `srx-mcp`. `srx-ui` patches `cbindgen` and throttles built-in `AccessKit`.
* `v0.2.0` ships zero embedded OS WebViews (`MCP Apps` use native `tui_fallback`; previews use session-scoped `PreviewProxy`). Linux `ldd` shows zero `libwebkit*`, `libgtk*`, or `libssl*`.
* `srx-kernel.db` migrates forward from `user_version = 1` to `2`. Keep the `VACUUM INTO` `v1` backup until a `10 s` boot health gate passes.
* `PTY-17` (`PackedViewportFrameV1` SHM) and all `V-TEST-01..38`, `V-IDX-01..06`, `ORC-*`, `V-AGT-08..11`, and `VER-SURF-26..36` checks pass.
* `srx-drive` CI GPU matrix passes on Linux X11/Wayland `lavapipe` (`<= 5 MiB` leak slope / `1,000` frames), macOS Metal (`<= 250 MiB` `VmRSS`), and Windows WARP.
* `srx-verify` stays under `40 MB` idle RSS and runs warm `VerifyLane::Lane0` in `<200 ms`.
* `srx-index` scores `55/55` target on `adebench` (`V-IDX-01`) with `srx-advisory.db` freshness checks.
* Desktop scripts (`macos.sh`, `linux.sh`, `windows.sh`, `windows.ps1`) pass dry-run and smoke checks. They bundle all `13` binaries across `3` isolated builds (excluding `srx-drive` and `v0.4.0` `srx-wasm`). macOS signs inside-out (no `--deep`); Windows ships WiX v4 `.msi` (`sharbh.wxs`) and valid `winget` v1.6.0.
* `cargo llvm-cov --branch` reaches `>= 85%` on `srx-proto`, `srx-policy`, `srx-kernel`, `srx-store`, and `srx-oracle`.

### `v0.3.0` Collaboration, Voice, and All Six Client Surfaces

* `srx-collab`, `srx-relay`, `srx-voice`, `srx-web` (DOM + Canvas2D PTY), and unified `srx-mobile` ship green.
* Tablet and TV reuse `srx-kit::{breakpoints,tv}`, `srx-ui --kiosk-tv`, and `srx-web?mode=tv` (Apple tvOS gated on `rustc >= 1.95.0`).
* `srx-kernel.db` migrates forward cleanly from `user_version = 2` to `3`.
* `cargo check --target wasm32-unknown-unknown -p srx-web -p srx-editor -p srx-kit` passes (`<8 MB` gzip CI cap).
* `libsrx_mobile.{a,so}` passes the 8-symbol `srx_mobile.h` C-ABI golden test (`Q6`) and Android `16 KB` ELF check.
* `loqui-g2p 0.4` replaces `espeak-ng`; binary scan verifies zero `GPL-3.0` `espeak-ng` linkage.
* `BEP 14` stays disabled in `AirgapLocal`. `VER-SURF-01..52` passes at `390`, `768`, and `1440 px` plus TV focus checks.
* `scripts/web.sh`, `scripts/mobile.sh`, `scripts/tv.sh`, and `scripts/relay.sh` pass build verification.

### `v0.4.0` Routed Compute, Optional Cluster Burst, AOT WASM, and Debug

* `srx-remote`, `srx-cluster` (`K8sJobTarget`), `srx-telemetry`, `srx-debug`, `srx-dream`, `srx-wasm`, `srx-wit`, and `srx-design` ship green.
* Optional `srx-relay` blind mailboxes (`mls-rs 0.58`), `/teleport`, `srx-av-livekit`, and lazy `srx-webview` arrive here.
* `srx-kernel.db` migrates forward cleanly from `user_version = 3` to `4` (all `28` tables active).
* Add opt-in signed delta updater (`qbsdiff`/`zstd`, `off` in `AirgapLocal`), Windows thin-launcher (`SetDefaultDllDirectories` plus compile-time SHA-256), and Linux `MADV_NOHUGEPAGE` tuning (only if measured).
* `cargo tree` verifies zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` outside `srx-cluster`.
* `TC-01..25`, `V-DRM-01..02`, and `V-DBG-01..03` pass. `duckdb` stays default-off with `httpfs` disabled.
* `ADE-bench` (`dbt-labs/ade-bench`) and `ADEMark` (`zqkra/ademark`) run in non-blocking scheduled CI.

### `v1.0.0` General Availability Graduation

* Wire protocol `1.0` and all four SQLite schemas freeze with documented deprecation windows.
* `cargo fuzz run` completes `10M` runs each on `frame_codec`, `osc_parser`, `policy_eval`, and `cas_ref`.
* `cargo +nightly miri test` passes on pure logic and mocked FFI suites.
* `72 h` soak test runs across `srxd`, `srx-pty`, `srx-agent`, and `srx-collab` with zero RSS leaks or hash-chain breaks.
* External `cargo-about` and CycloneDX `1.6` SBOM plus `sigstore` attestations sign every release artifact.

---

## 5. Pre-Kickoff Freeze Checklist

Complete these items in the kickoff PR (`v0.1.0-alpha.1`):

### 5.1 Wire Protocol and Storage Freeze

* **Explicit `u8` enum codecs:** Derive `serde_repr` on `#[repr(u8)]` enums because `postcard` ignores `#[repr(u8)]` alone.
* **`RpcEnvelope.ext_bytes` TLV:** Use TLV framing with a `must_understand` bit (`0x01`) for forward-compatible `1.x` extensions.
* **Partitioned `kind: u16` ranges:** Reserve numeric ranges per crate family to prevent ID collisions across releases.
* **Numeric `Reject` error:** Encode `Reject { code: u16, detail: String }` instead of free-text error matching.
* **Frozen `VerifyLane` and receipts:** Freeze `VerifyLane::{Lane0, Lane1, Lane2}` (`0, 1, 2`) and export `ApprovalReceipt` and `IncidentAlert` from `srx-proto`.
* **Handshake and `SHM` freeze:** Freeze `ClientHello::client_caps: u64`, `ShmRingDesc::ring_kind: u8`, and capability bit negotiation in [proto.md](../specs/proto.md).
* **Frozen `7`-table `srx-audit.db`:** Align `availability_hold` as `bool`, add `schema_ver`, `ext_jcs`, `idx_verify_receipts_change_id`, and `idx_compute_receipts_change_id`. Lock RFC 8785 `JCS` golden vectors. Do not run `ALTER TABLE` on `srx-audit.db`.
* **Versioned `srx-kernel.db`:** Ship `15` active tables at `PRAGMA user_version = 1`. Add forward-only migrations (`2`, `3`, `4`) and refuse `user_version > BINARY_MAX`.
* **Config and handover fields:** Set `config_version = 1` with fail-closed security keys (future tables warn and stay inactive). Add `vt_backend` and `vt_blob_format_ver` to `HandoverFrame` and freeze OS-keyring coordinates for `ReconnectSecret`.

### 5.2 License and `cargo-deny` Freeze

* **`Q5` (`Unicode-3.0`) closed:** Add crate-scoped `[[licenses.exceptions]]` in `deny.toml` for transitive data-table crates (`cedar-policy`, `idna`, `ratatui`, `harper-core`, `unicode-ident`, `icu_properties`, `icu_segmenter`). Reproduce notice text in `NOTICE`. Never add `Unicode-3.0` to global `allow`. Watch for legacy `Unicode-DFS-2016`.
* **`ring` clarification:** Add `[[licenses.clarify]]` plus a scoped exception for `ring` (`ISC AND MIT AND OpenSSL`). Keep `openssl-sys` banned.
* **`webpki-roots` floor:** Ban `webpki-roots < 0.26` (`MPL-2.0`). Prefer `rustls-platform-verifier` and set `default-features = false` on `opencode-ai`, `reqwest`, and `tokio-tungstenite`.

### 5.3 Open Question Triggers (`Q2`–`Q4`, `Q6`–`Q7`)

* **`Q2` (`gpui` pin):** [adr/ui.md](../adr/ui.md) notes `gpui` semver on `crates.io`. Pin an exact SHA in `Cargo.lock` before `v0.2.0` if upstream breaks SemVer.
* **`Q3` (macOS sandbox):** Default native Xcode and Metal jobs to `Seatbelt` (`BestEffort`) with one-time `UserGlobal` acknowledgment. Route untrusted jobs to `Tier1MicroVm` (`Strict`).
* **`Q4` (prebuilt C-ABI archives):** Unify `libghostty-vt`, `libonnxruntime`, `sherpa-onnx`, and `libz3` under one SHA-256 and `sigstore` manifest in `v0.2.0`.
* **`Q6` (`srx-mobile` C ABI):** Limit `libsrx_mobile.a` to coarse `postcard` frames plus `srx_abi_version() -> u32` in `v0.3.0`.
* **`Q7` (`16 GB` local weights):** Enforce mutually exclusive `ResourceLeaseBroker` slots inside `srx-llm` manifest.
