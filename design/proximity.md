# Orthogonal BLE 5 Proximity Mesh DTN for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Ready for /egm-review)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Target Release:** `v0.3.0+` (`adr/0017-proximity.md`; paired with `v0.2.0` [airgap.md](./airgap.md) / `adr/0016-airgap.md`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Air-Gap Operation](./airgap.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Collaboration Spec](../specs/collab.md) | [Sandbox Spec](../specs/sandbox.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0010](../adr/0010-pqc.md) | [P-02](../principles/confinement.md) | [P-07](../principles/frugality.md) | [P-08](../principles/offline.md)

---

## Overview

During local internet shutdowns, ISP censorship, or infrastructure-free field work, nearby pre-paired developers cannot reach `srx-relay` or LAN Wi-Fi. Those developers still need to exchange small collaboration updates: encrypted `MailboxEntry` messages, `plan/` and `loro` deltas, review comments, offline status records, and tiny diffs.

**Proximity Mesh** provides an optional, default-off BLE 5 GATT/L2CAP authenticated store-and-forward Delay-Tolerant Network (DTN). It runs in a lazy, feature-gated `[[bin]]` inside `srx-collab` (`v0.3.0+`) with `0 MB` idle RSS when disabled. It preserves the frozen `44`-crate workspace cap and `SRX_MOBILE_ABI_VERSION = 1`.

Proximity Mesh stays orthogonal to IP egress (`IpEgress::{None, LanVpnMesh, InternetRelay}`), mutually exclusive with `AirgapStrict`, and session-scoped by default (`--ttl 4h`). Only pre-paired `Srx::Peer` devices and authorized **encrypted carrier peers** (`CarrierPeer`) connect, using team-scoped rotating BLE service UUIDs and versioned `X-Wing`/`SenderChain` E2EE envelopes (never `RFC 9420` MLS `Commit` frames).

---

## The Problem

Five verified architectural, platform, and license barriers block naive Bluetooth mesh integration in Sharbh:

1. **Blackouts strand compact collaboration state without justifying weaker air-gap rules:**
   [airgap.md](./airgap.md) (`v0.2.0`) covers zero-RF removable-media transfer (`.srx-depot/`). [collab.md](../specs/collab.md) covers IP `iroh` QUIC and TCP/443 `srx-relay`. Neither serves nearby paired peers when IP networks fail or face censorship and USB exchange is impractical. Enabling Bluetooth inside `AirgapLocal` or a linear `EgressTier` breaks `P-02` confinement and exposes normal online laptops to OS Bluetooth stacks.
2. **Cross-OS BLE API asymmetry and GPL `libdbus-1` license trap:**
   Windows WinRT exposes zero user-mode BLE L2CAP CoC API (GATT only, `15–60 KiB/s` typical). Existing Rust BLE crates (`btleplug`, `bluer`) fail `P-01` clean-room rules: `btleplug` lacks Peripheral, GATT-server, and L2CAP support, and both pull `libdbus-sys` (`libdbus-1`, `GPL-2.0+ OR AFL-2.1`, rejected by `deny.toml`). Linking `CoreBluetooth` into `srxd` or `srx-ui` triggers macOS TCC Bluetooth dialogs for every user. Embedding BLE inside `srx-mobile` breaks frozen `SRX_MOBILE_ABI_VERSION = 1`.
3. **RF metadata leakage versus mobile OS background scan restrictions:**
   Advertising a global static Sharbh BLE service UUID leaks developer presence to physical sniffers in censored environments. Yet iOS (`CoreBluetooth`) and Android background BLE scanning require static 128-bit service UUID filters. iOS strips Service Data in background into its Overflow Area, and unsynchronized OS RPA MAC rotation lets sniffers correlate rotating app beacons.
4. **BLE physics, slot-DoS, carrier trust, and wormhole attacks:**
   Unauthenticated strangers can exhaust the `4–7` hardware BLE peripheral slots, drain mobile batteries, or exceed `srx-collab`'s `< 40 MB` idle RSS budget. Multi-hour DTN breaks live `ApprovalReceipt` (`120 s` TTL) and live `TransferManifest` (`60 s` TTL). Concurrent `RFC 9420` MLS commits fork group epochs permanently. IP-bridged BLE relays (wormholes) can forge physical proximity.
5. **Sticky radio risk and audio contention:**
   Persistent BLE toggles risk leaving Bluetooth powered on when a developer returns to an `AirgapStrict` environment. Active BLE transfers also contend with `srx-voice` HFP audio (`VOC-01`).

---

## Goals

* **Strict policy isolation and non-sticky UX:**
  * Keep `ProximityPosture::{Disabled, PairedTeamDtn, CarrierRelay}` orthogonal to `IpEgress` and hard-blocked under `AirgapLocal` (`inv-13` in [airgap.md](./airgap.md)).
  * Default to `Disabled` and `carrier_relay = false`. Require explicit session-scoped TTL activation (`--ttl 4h`) with a persistent radio badge and automatic shutdown at expiry.
  * Enforce `PeerRole::CarrierPeer = 6` relay-only authority (`inv-6b-carrier-peer-relay-only`), session opt-in (`inv-13a-proximity-requires-session-optin`), and zero trust elevation from physical proximity (`inv-13b-proximity-no-trust-elevation`).
* **44-crate, `#![forbid(unsafe_code)]`, zero-GPL, and ABI-safe isolation:**
  * Host `ProximityMesh` as an opt-in feature-gated `[[bin]]` (`--features proximity-ble`) inside `srx-collab` (`0 MB` idle RSS when disabled; zero `CoreBluetooth`, `WinRT`, or `zbus` inside `srxd` or `srx-ui`).
  * Separate `~95%` pure-Rust `#![forbid(unsafe_code)]` `srx-dtn-core` from `~5%` isolated `RadioAdapter` shims: pure-Rust `zbus` (`MIT`) over D-Bus to host `BlueZ` (`Interop`, zero `libdbus-sys`) plus optional kernel `AF_BLUETOOTH` on Linux, `objc2-core-bluetooth` on macOS, WinRT GATT on Windows, and host Swift/Kotlin wrappers over unchanged `srx_mobile_send_frame` and `srx_mobile_poll_event` (`SRX_MOBILE_ABI_VERSION = 1`) on iOS and Android.
* **Universal GATT baseline and Bao chunk resume:**
  * Mandate chunked GATT (`MTU 23..512`, `<= 64 KiB` default DTN envelope, `<= 256 KiB` GATT hard ceiling) across all five OSes, with optional L2CAP CoC (`<= 1 MiB`) on macOS/iOS, Android, and Linux.
  * Reuse the Manifest-Over-Bao-BLAKE3 Chunk DAG from [airgap.md](./airgap.md) with SACK chunk resume. When payloads exceed BLE limits, print exact fallback guidance (`srx bundle export --change <id>`).
* **RF privacy and anti-DoS carrier controls:**
  * Eliminate any global Sharbh BLE UUID. Derive team-scoped epoch-rotating 128-bit UUIDs `(t-1, t, t+1)` from pre-shared team discovery key `K_disc`, with explicit `ForegroundManual` (default, zero background ads) versus opt-in `TeamBackgroundDtn` privacy disclosure.
  * Gate connections with an `8`-byte epoch HMAC tag, `<= 2` unauthenticated slots, `2 s` handshake timeout, and a `<= 128 B` signed outer routing header inside authenticated Noise IK/`X-Wing` sessions.
  * Enforce `<= 64 MiB` total carrier spool, `<= 8 MiB` per-sender carrier quota, `max_hops = 4`, and signed `DeliveryTombstone` cleanup.
* **Partition-safe E2EE and audit observability:**
  * Carry versioned `X-Wing` / per-peer `SenderChain` envelopes (optional `mls-rs` application frames in `v0.4.0`; zero `RFC 9420` MLS commits over DTN) plus highest-priority `RevocationFrontier` propagation aligned with [airgap.md](./airgap.md) and [marketplace.md](./marketplace.md).
  * Emit `AuditCategory::ProximityDtn`, `SpanBucket::ProximityRadio = 7`, and `srx proximity status --json` diagnostics with zero MAC addresses, raw beacons, or secret bytes.

---

## Non-Goals

* **Open anonymous crowd-mesh:** No multi-hop flooding through unauthenticated stranger devices.
* **Standard Bluetooth SIG Mesh profile:** Unsuitable `11 B`/`380 B` frames and shared `NetKey` model are excluded.
* **Bulk or real-time streams over BLE:** No live PTY streaming, WebRTC A/V, `BlobSwarm` gigabyte assets, or LLM weights over BLE.
* **Live short-TTL receipts over multi-hour DTN:** No multi-hour carrier transport for live `ApprovalReceipt` (`120 s` TTL) or live `TransferManifest` (`60 s` TTL).
* **Proximity as authority:** Physical BLE reachability never raises `TrustRank`, waives biometrics, or bypasses `Cedar` rules.
* **Disqualified crates, new workspace crates, or ABI breaks:** No `btleplug`, `bluer`, or `libdbus-sys` (`GPL-2.0+`), no 45th crate, and no changes to `SRX_MOBILE_ABI_VERSION = 1`.
* **Remote IP circumvention or custom RF hardware:** No Tor, Snowflake, Meek, or LoRa radios in this design.

---

## Open Questions

None. All policy, trust-topology, cross-OS GATT/L2CAP, license, privacy, and crypto staging decisions from `concepts_brief.md` were resolved before drafting.

---

## Critical User Journeys (CUJs)

### CUJ 1: Blackout Zero-IP Paired Sync (`IpEgress::None` + `ProximityPosture::PairedTeamDtn`)

* **Given:** Two pre-paired developers (macOS and Windows) lose internet and Wi-Fi access during an outage or firewall blockade. Neither enables `LanVpnMesh`.
* **When:** Both run `srx proximity enable --ttl 4h` and queue a `<= 64 KiB` `plan/` `loro` delta and review note.
* **Then:**
  * Both nodes keep `IpEgress::None` with zero IP sockets opened.
  * Devices discover each other via the `(t-1, t, t+1)` team-scoped `K_disc` rotating UUID window and establish an authenticated Noise IK/`X-Wing` session over chunked GATT.
  * The Bao chunk DAG transfers with SACK resume, logs `AuditCategory::ProximityDtn`, and automatically powers down the worker when the `4 h` TTL expires.

### CUJ 2: Encrypted Multi-Hop Relay via `CarrierPeer`

* **Given:** Developer A prepares a `<= 64 KiB` `X-Wing`/`SenderChain` mailbox and small Git patch for Developer C. Teammate B holds `PeerRole::CarrierPeer` with `carrier_relay = true` enabled for the current session.
* **When:** B walks past A, stores the encrypted envelope, and later walks past C.
* **Then:**
  * B verifies the `<= 128 B` signed outer routing header inside the authenticated BLE session without holding decryption keys.
  * B stores Bao chunks within the `<= 8 MiB` per-sender and `<= 64 MiB` total spool caps (`max_hops = 4`).
  * When B encounters C, chunks transfer and verify against `root_blake3`; C decrypts the payload and emits a signed `DeliveryTombstone` that clears B's spool.

### CUJ 3: Fail-Closed Airgap Exclusion, Slot-DoS Defense, and Wormhole Rejection

* **Given:** Case A runs under `AirgapStrict`. Case B faces an unauthenticated BLE connection flood. Case C faces an attacker bridging BLE traffic over IP to spoof proximity during a destructive command prompt.
* **When:** The respective action or attack occurs.
* **Then:**
  * Case A denies `srx proximity enable` through `inv-13-airgap-excludes-proximity` with `0 MB` worker RSS.
  * Case B drops frames before payload parsing using the `8`-byte epoch HMAC gate, `<= 2` unauthenticated slots, and `2 s` handshake timeout.
  * Case C enforces `inv-13b-proximity-no-trust-elevation` and `inv-8-peer-biometric-required`; BLE proximity grants zero trust elevation or biometric bypass.

### CUJ 4: Oversized Payload Fallback and Mobile Background Disclosure

* **Given:** Case A queues a `2 MiB` Git diff while only GATT is available. Case B enables background BLE sync on iOS or Android.
* **When:** Case A submits the transfer and Case B toggles `TeamBackgroundDtn`.
* **Then:**
  * Case A fails closed against the `256 KiB` GATT cap and prints `srx bundle export --change <id>` for removable-media transfer via [airgap.md](./airgap.md).
  * Case B keeps `ForegroundManual` as default and shows a plain-English privacy disclosure covering the `(t-1, t, t+1)` team UUID background scan filter before enabling `TeamBackgroundDtn`.

## Technical Plan (Architecture)

### 1. System Topology and Isolation Boundary

```mermaid
flowchart LR
    Srxd["srxd Kernel (forbid unsafe_code, zero BLE/TCC)"] -->|"Lazy IPC (when TTL active)"| Worker["srx-collab --bin srx-proximity (0 MB idle)"]
    subgraph WorkerBox["Isolated Feature-Gated Binary (--features proximity-ble)"]
        DtnCore["srx-dtn-core (forbid unsafe_code, MIT, turmoil)"] -->|"UDS / socketpair byte frames"| Shim["RadioAdapter Shim (deny unsafe_code, zero plaintext keys)"]
    end
    Worker --> DtnCore
    Shim --> Linux["Linux: zbus MIT (BlueZ D-Bus) + opt AF_BLUETOOTH"]
    Shim --> Mac["macOS: objc2-core-bluetooth"]
    Shim --> Win["Windows: WinRT GATT Only"]
    Shim --> Mobile["iOS/Android: Swift/Kotlin Bridge (ABI v1 unchanged)"]
```

---

### 2. Decoupled Policy Posture, `Cedar` Invariants, and Session TTL

Reuse `IpEgress`, `ProximityPosture`, and `CapFlags::PROXIMITY_V1 = 1 << 21` (`RpcEnvelope.ext_bytes` TLV) defined in [airgap.md](./airgap.md). Add `PeerRole::CarrierPeer = 6` in [surfaces.rs](../crates/srx-proto/src/surfaces.rs) (following live `ClusterNode = 5`).

* **Default posture:** `ProximityPosture::Disabled`, `carrier_relay = false`, `ForegroundManual` discovery.
* **Non-sticky session TTL:** `srx proximity enable --ttl 4h` activates the lazy worker only for the requested duration. At expiry (or if any layer sets `AirgapLocal`), `srxd` terminates the worker (`0 MB` idle RSS). All UI, TUI, and CLI headers display a persistent radio badge while active.
* **Zero IP leakage:** Per [collab.md](../specs/collab.md) Section 3.2, `ProximityMode` never enables `BEP 14`, `BEP 5`, `PEX`, or `iroh` UDP sockets.
* **`Cedar` invariants (`baseline.cedar`):**
  * `inv-6b-carrier-peer-relay-only`: forbid `PeerRole::CarrierPeer` from every action except `ProximityRelayMule`.
  * `inv-13a-proximity-requires-session-optin`: forbid `ProximitySync` and `ProximityRelayMule` when `context.axes.proximityMode == "Disabled"` or the session TTL expired.
  * `inv-13b-proximity-no-trust-elevation`: forbid `ConfirmDestructive`, `PromoteTier`, `ForcePush`, `MutatePlan`, and `DispatchPlanTask` without `hardwareBiometricVerified` (`inv-8`). BLE proximity never elevates `TrustRank` or waives consent.
  * `inv-13-airgap-excludes-proximity` (defined in [airgap.md](./airgap.md)): forbid `ProximitySync` and `ProximityRelayMule` under `AirgapLocal`.

---

### 3. Cross-OS BLE 5 `RadioAdapter` Matrix and Clean-Room License Wall

| Platform | Baseline Transport | Optional Fast Path | Adapter Mechanism | License & `unsafe` Wall | Background / Platform Constraint |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Linux** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | L2CAP CoC (`<= 1 MiB`) | Pure-Rust `zbus` (`BlueZ` D-Bus `Interop`) + kernel `AF_BLUETOOTH` `SOCK_SEQPACKET` | `MIT` (`zbus`); zero `libdbus-sys` or `libbluetooth` | Host `BlueZ` (`GPL-2.0`) runs out-of-process only |
| **macOS** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | L2CAP CoC (`<= 1 MiB`) | `objc2-core-bluetooth` inside isolated `[[bin]]` | `MIT OR Apache-2.0 OR Zlib`; `deny(unsafe_code)` leaf | `srxd` and `srx-ui` never link `CoreBluetooth` (zero global TCC popups) |
| **Windows** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | None (WinRT lacks user-mode L2CAP CoC) | `windows` crate WinRT GATT client/server | `MIT OR Apache-2.0`; `deny(unsafe_code)` leaf | Real GATT throughput is `15–60 KiB/s` (`2–8 KiB/s` congested) |
| **iOS** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | L2CAP CoC (`<= 1 MiB`) | Host Swift `CoreBluetooth` wrapper over `srx_mobile_send_frame` / `srx_mobile_poll_event` | Host app; `SRX_MOBILE_ABI_VERSION = 1` frozen (`8` symbols) | Background ads strip Service Data into Apple Overflow Area |
| **Android** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | L2CAP CoC (`<= 1 MiB`) | Host Kotlin `BluetoothGatt` wrapper over `srx_mobile_send_frame` / `srx_mobile_poll_event` | Host app; `SRX_MOBILE_ABI_VERSION = 1` frozen (`8` symbols) | Background scanning requires static UUID filters and disclosure |

`btleplug` (`BSD-3-Clause`) and `bluer` (`BSD-2-Clause`) stay banned in `deny.toml` because `btleplug` lacks Peripheral/GATT-server/L2CAP support and both pull `libdbus-sys` (`libdbus-1`, `GPL-2.0+ OR AFL-2.1`).

---

### 4. Discovery Privacy (`K_disc` Rotating UUIDs) and Handshake Anti-DoS Gate

* **No global Sharbh UUID:** Eliminate any static vendor UUID that identifies Sharbh users to sniffers.
* **Team-scoped epoch UUIDs:** Derive 128-bit Service UUIDs per coarse `1–6 h` time epoch `t` from a pre-shared team discovery key `K_disc`:
  `UUID_team(t) = MaskRFC4122v4(Trunc128(BLAKE3_keyed(K_disc, "srx-ble-uuid-v1" || t)))`
* **Scan filter window:** Register `(t-1, t, t+1)` in OS hardware scan filters to absorb clock skew.
* **Discovery modes:**
  * `ForegroundManual` (default): advertise and scan only while the user opens the sync sheet; zero background ads.
  * `TeamBackgroundDtn` (opt-in): register the `(t-1, t, t+1)` team window with a plain-English disclosure explaining iOS Overflow Area limits and OS RPA MAC rotation correlation risks.
* **Offline pairing:** Exchange `K_disc` and Ed25519/`X-Wing` public keys via QR v40 `PairingTicket` or signed peer card.
* **Anti-DoS gate and identity-hiding handshake:**
  1. Require an `8`-byte epoch HMAC tag before allocating session buffers.
  2. Cap unauthenticated peripheral slots at `<= 2` concurrent connections with a `2 s` handshake timeout and exponential backoff.
  3. Run an initiator-first `Noise IK` / `X-Wing` hybrid handshake so the initiator proves `K_disc` before either peer reveals its `NodeID`.

---

### 5. Signed Outer Routing Header, Bao Chunk Resume, and Carrier Spool Quotas

Reuse the Manifest-Over-Bao-BLAKE3 Chunk DAG (`32`-byte `bao-tree` leaf hashes) from [airgap.md](./airgap.md).

**`<= 128 B` signed outer routing header (transmitted only inside authenticated Noise/`X-Wing` BLE sessions):**
* Fields: `recipient_blind_tag`, `msg_id`, `root_blake3`, `priority_class`, `ttl_epoch`, `hop_count`, `payload_len`, `header_sig`.
* Carriers validate `header_sig`, `payload_len`, `hop_count <= 4`, and `RevocationFrontier` status at byte `128` without decryption keys.
* Incoming chunks verify immediately against `root_blake3` and track progress via a SACK chunk bitfield per `(msg_id, chunk_idx)`.

**Payload limits, spool quotas, and fallback:**

| Control | Limit | Behavior When Exceeded |
| :--- | :--- | :--- |
| Default DTN envelope | `<= 64 KiB` | Reject or require explicit interactive transfer |
| GATT hard ceiling | `<= 256 KiB` | Fail closed; print `srx bundle export --change <id>` |
| L2CAP CoC fast path | `<= 1 MiB` | Fail closed; print `srx bundle export --change <id>` |
| Carrier total spool | `<= 64 MiB` (outside `.git/`) | Priority eviction: keep `RevocationFrontier` > `DeliveryTombstone` > `MailboxEntry` > `loro`/diff |
| Carrier per-sender quota | `<= 8 MiB` | Reject sender overflow with backpressure frame |
| Hop limit & TTL | `max_hops = 4`, `14`-day TTL | Drop expired or over-hop envelopes |

* **`DeliveryTombstone`:** When a recipient decrypts a message, it emits a signed compact tombstone that clears carried copies from encountered `CarrierPeer` spools.
* **Voice contention (`VOC-01`):** Coordinate via `ResourceLeaseBroker` to pause or throttle non-critical background GATT transfers while `srx-voice` holds an active HFP audio lease.

---

### 6. Partition-Safe E2EE (`X-Wing` / `SenderChain`) and `RevocationFrontier`

* **Zero `RFC 9420` MLS commits over DTN:** Mirror `ADR-0002` single-writer per-peer ownership. Offline envelopes use `X-Wing` hybrid KEM sealed-sender or single-writer `SenderChain(peer_id, base_epoch, seq)` ratchets in `v0.3.0` (optional `mls-rs 0.58.1` application frames in `v0.4.0`).
* **Out-of-order decryption:** Keep a bounded skipped-key cache (`<= 256` keys per sender, `14`-day TTL).
* **Revocation priority:** Propagate signed monotonic `RevocationFrontier` updates (aligned with [airgap.md](./airgap.md) and [marketplace.md](./marketplace.md) `< 4 KiB` emergency revocation delta capsules, `min_seen_epoch`) at highest spool priority.
* **Short-TTL exclusion:** Live `ApprovalReceipt` (`120 s` TTL) and live `TransferManifest` (`60 s` TTL) never enter multi-hour DTN spools.

---

### 7. Privacy-Safe Diagnostics, Telemetry, and Rollback

* Extend `AuditCategory` in [audit.rs](../crates/srx-kernel/src/audit.rs) with `ProximityDtn` and `SpanBucket` in [surfaces.rs](../crates/srx-proto/src/surfaces.rs) with `ProximityRadio = 7`.
* Expose `srx proximity status --json` and `srx diag top` with six local metrics:
  * `proximity_worker_rss_bytes`
  * `ble_transport_mode` (`disabled` | `gatt` | `l2cap_coc`)
  * `ble_negotiated_mtu_bytes`
  * `dtn_queue_depth_envelopes`
  * `dtn_evictions_total`
  * `ble_auth_rejects_total`
* Never log MAC addresses, raw beacon bytes, `K_disc`, or decrypted payloads (`telemetry.otlp.enabled = false`).
* Store settings under an isolated `[proximity]` TOML section so `srx config migrate --downgrade` rolls back safely to `v0.2.0`.

## Alternatives Considered

### Alternative A: Open Anonymous Crowd-Mesh (Multi-Hop Flooding Through Strangers)

* **Pros:** Higher reach during city-wide blackouts because unacquainted devices relay traffic.
* **Cons:** Exposes developer workstations holding source code and signing keys to unauthenticated OS Bluetooth stack CVEs, invites battery and `< 40 MB` RSS flooding DoS, and leaks physical RF triangulation and social-graph metadata.
* **Reason for Rejection:** Rejected by author: only pre-paired `Srx::Peer` devices and authorized `CarrierPeer` relays connect and store encrypted envelopes.

### Alternative B: Standard Bluetooth SIG Mesh Profile

* **Pros:** Uses an existing industry specification supported by low-power relay hardware.
* **Cons:** Unsegmented payloads cap at `11` bytes and segmented payloads at `380` bytes (`1–10 kbps`), and the shared `NetKey` model fits lighting networks poorly adapted to code diffs and per-peer E2EE envelopes.
* **Reason for Rejection:** Rejected by author: custom store-and-forward over BLE 5 GATT/L2CAP carries kilobyte-scale chunks with per-peer `X-Wing`/`SenderChain` encryption.

### Alternative C: Linear `EgressTier` Placement or Allowing BLE Inside `AirgapLocal`

* **Pros:** Keeps one flat `EgressTier` enum across policy rules and configs.
* **Cons:** Linear ordering (`AirgapLocal < ProximityMesh < LanVpnMesh < InternetRelay`) leaks Bluetooth permission into `LanVpnMesh` and `InternetRelay`. Allowing Bluetooth inside `AirgapLocal` violates `P-02` zero-egress invariants.
* **Reason for Rejection:** Rejected by author: `ProximityPosture` stays orthogonal to `IpEgress` and hard-blocked under `AirgapLocal` (`inv-13`).

### Alternative D: Dropping Windows BLE to Mandate L2CAP CoC (`<= 1 MiB`) Everywhere

* **Pros:** Simplifies throughput budgets and avoids chunked GATT overhead (`15–60 KiB/s`).
* **Cons:** Windows WinRT provides zero user-mode BLE L2CAP CoC API, leaving Windows developers offline during blackouts.
* **Reason for Rejection:** Rejected by author: chunked GATT (`<= 64 KiB` default / `<= 256 KiB` cap) serves as the universal five-OS baseline, with L2CAP CoC (`<= 1 MiB`) optional on macOS/iOS, Android, and Linux.

### Alternative E: Deferring `ProximityMesh` Entirely to `features/freeze.md` Section 12

* **Pros:** Avoids maintaining five OS BLE adapter shims and relies strictly on `LanVpnMesh` (`iroh` QUIC), USB drives, and OS share sheets.
* **Cons:** Leaves nearby paired developers with no wireless path during outages where Wi-Fi routers, hotspots, and USB-Ethernet are unavailable or blocked.
* **Reason for Rejection:** Rejected by author: retain `ProximityMesh` in a separate `v0.3.0+` ADR (`adr/0017-proximity.md`) as a feature-gated `srx-collab` `[[bin]]` with a concrete exit trigger.

### Alternative F: Linking `btleplug` or `bluer` for Cross-OS or Linux BLE

* **Pros:** Reuses existing Rust ecosystem crates instead of writing thin OS `RadioAdapter` shims.
* **Cons:** `btleplug` lacks Peripheral, GATT-server, and L2CAP CoC support. Both `btleplug` and `bluer` pull `libdbus-sys`, which links `libdbus-1` (`GPL-2.0+ OR AFL-2.1`, rejected by `deny.toml`).
* **Reason for Rejection:** Rejected after Goldfish audit: Linux uses pure-Rust `zbus` (`MIT`) over D-Bus to host `BlueZ` (`Interop`, never linked) plus optional kernel `AF_BLUETOOTH`.

### Alternative G: Global Static Sharbh BLE Service UUID

* **Pros:** Simplifies OS background scan filters on iOS and Android without key derivation.
* **Cons:** Any passive BLE sniffer immediately identifies nearby Sharbh users in censored environments.
* **Reason for Rejection:** Rejected after Goldfish audit: derive team-scoped epoch-rotating 128-bit UUIDs `(t-1, t, t+1)` from `K_disc` and default to `ForegroundManual`.

### Alternative H: Running `RFC 9420` MLS `Commit` Frames or Short-TTL Receipts Over DTN

* **Pros:** Avoids separating online group commits from offline carrier messages.
* **Cons:** Concurrent offline MLS commits fork group epochs permanently (`mls-rs` stays in `v0.4.0`). Live `ApprovalReceipt` (`120 s` TTL) and `TransferManifest` (`60 s` TTL) expire in multi-hour carrier queues.
* **Reason for Rejection:** Rejected after Goldfish audit: use `X-Wing`/`SenderChain` envelopes plus `RevocationFrontier`, and exclude short-TTL live receipts from DTN spools.

### Alternative I: Linking `CoreBluetooth` Into `srxd`/`srx-ui` or Changing `SRX_MOBILE_ABI_VERSION`

* **Pros:** Avoids a separate feature-gated `[[bin]]` and host mobile wrapper layer.
* **Cons:** Triggers interactive macOS TCC Bluetooth dialogs for every desktop user (including strict air-gap users) and breaks frozen `SRX_MOBILE_ABI_VERSION = 1` (`8` exported symbols).
* **Reason for Rejection:** Rejected after Goldfish audit: isolate OS radio shims inside the lazy `srx-collab` binary and bridge iOS/Android via existing `srx_mobile_send_frame` and `srx_mobile_poll_event`.

---

## Non-Functional Requirements

* **Security and Privacy:** Zero unauthenticated payload parsing (`8`-byte epoch HMAC gate, `<= 2` unauthenticated slots, `2 s` timeout). Initiator-first `Noise IK`/`X-Wing` handshake protects peer identities. Zero global Sharbh BLE UUIDs, zero MAC addresses or raw beacons in logs, zero trust elevation from proximity (`inv-13b`), and `telemetry.otlp.enabled = false`.
* **Performance and Resource Limits:** `0 MB` idle RSS when disabled (feature-gated lazy `[[bin]]`); carrier spool capped at `<= 64 MiB` total / `<= 8 MiB` per sender outside `.git/`; default DTN payload `<= 64 KiB` (`<= 256 KiB` GATT, `<= 1 MiB` L2CAP CoC); pauses non-critical transfers when `srx-voice` holds an active HFP lease (`VOC-01`).
* **Rollout, Exit Trigger, and Rollback:** Stage in `v0.3.0+` behind `--features proximity-ble` inside the frozen `44`-crate workspace cap. Re-open `adr/0017-proximity.md` if OS BLE shims exceed `2,500` lines of code, trigger recurring CVE churn, or fail `turmoil` partition convergence tests. `[proximity]` TOML config stays isolated so `srx config migrate --downgrade` reverts to `v0.2.0` without unknown-field errors.

---

### Additional Resources

* [Zero-RF Air-Gap Operation and Offline Transfer Bundles](./airgap.md) (`v0.2.0`, `adr/0016-airgap.md`)
* [Sharbh Marketplace](./marketplace.md) (`< 4 KiB` emergency revocation delta capsules)
* [ADR-0002: CRDT Engine](../adr/0002-crdt.md)
* [ADR-0010: Track A Post-Quantum Cryptography Trust Plane](../adr/0010-pqc.md)
* [P-02: Capability Confinement](../principles/confinement.md)
* [P-07: Microkernel Minimality](../principles/frugality.md)
* [P-08: Local-First Sovereignty](../principles/offline.md)

### Future Improvements

* **Optional `mls-rs 0.58.1` application frames (`v0.4.0`):** Layer optional `mls-rs` payload framing beneath offline envelopes while keeping `RFC 9420` MLS `Commit` frames forbidden over DTN.
* **Optical pairing and `< 4 KiB` `SyncFrontier` QR:** Pair offline teams and exchange tiny waterlines when BLE discovery is temporarily disabled.
* **Non-BLE proximity adapters:** Reuse `srx-dtn-core` unchanged behind `RadioAdapter` if future field deployments need Wi-Fi Aware or USB-Serial transports.

## Detailed Implementation Plan

All changes stay inside the frozen `44`-crate workspace cap, the `10`-spec catalog, and frozen `SRX_MOBILE_ABI_VERSION = 1`. `srx-collab` lands in `v0.3.0` per [collab.md](../specs/collab.md); do not create a 45th crate or new files under `specs/`.

### Target Files to Create or Modify

#### 1. `../Cargo.toml` and `../deny.toml` (Modify)
* **Type / Scope:** Optional Workspace Dependencies and License Bans.
* **Proposed Changes:** Keep `btleplug`, `bluer`, and `libdbus-sys` banned in `deny.toml`. Add optional target-scoped workspace dependencies (`zbus` `MIT` on Linux, `objc2-core-bluetooth` `MIT OR Apache-2.0 OR Zlib` on macOS, `windows` `MIT OR Apache-2.0` on Windows) strictly behind `srx-collab`'s `proximity-ble` feature gate after `cargo-deny` audits all transitive crates.

#### 2. `../crates/srx-proto/src/surfaces.rs`, `../crates/srx-proto/src/version.rs`, and `../crates/srx-proto/src/policy.rs` (Modify)
* **Type / Scope:** Shared Wire Types, Roles, and Capability Flags (`#![forbid(unsafe_code)]`).
* **Proposed Changes:**
  * In `surfaces.rs`, add `PeerRole::CarrierPeer = 6` (following `ClusterNode = 5`) and `SpanBucket::ProximityRadio = 7` (following `OfflineTransferIo = 6` from [airgap.md](./airgap.md)).
  * In `version.rs`, activate `CapFlags::PROXIMITY_V1 = 1 << 21` (reserved in [airgap.md](./airgap.md)) and reserve RPC kind constants for proximity enable, disable, status, enqueue, and tombstone sync.
  * In `policy.rs`, add `DtnOuterHeader` (`<= 128 B` signed header fields), `DeliveryTombstone`, `ProximityDiscoveryMode::{ForegroundManual = 0, TeamBackgroundDtn = 1}`, and `BleTransportMode::{Disabled = 0, Gatt = 1, L2capCoc = 2}`.

#### 3. `../crates/srx-policy/schema/srx.cedarschema` and `../crates/srx-policy/policies/baseline.cedar` (Modify)
* **Type / Scope:** Authorization Rules for Carrier Peers and Session Opt-In.
* **Proposed Changes:**
  * Add `proximitySessionActive: Bool` and `proximityProvenanceOnly: Bool` to `Srx::SecurityContext`.
  * Add immutable `forbid` rules ahead of `base-permit-safe-defaults`: `inv-6b-carrier-peer-relay-only`, `inv-13a-proximity-requires-session-optin`, and `inv-13b-proximity-no-trust-elevation` (paired with `inv-13-airgap-excludes-proximity` from [airgap.md](./airgap.md)).

#### 4. `../crates/srx-kernel/src/audit.rs` and `../crates/srx-kernel/src/config.rs` (Modify)
* **Type / Scope:** Audit Events, Session TTL Supervision, and `[proximity]` Config Section.
* **Proposed Changes:**
  * In `audit.rs`, add `AuditCategory::ProximityDtn`.
  * In `config.rs`, add isolated `[proximity]` settings (`discovery_mode`, `default_ttl_secs`, `carrier_relay`, `max_spool_mib`, `per_sender_quota_mib`, `max_hops`) defaulting to `Disabled` / `ForegroundManual` / `carrier_relay = false` / `4 h` TTL. Extend `srx config migrate --downgrade` to strip `[proximity]` when reverting to `v0.2.0`.

#### 5. `../crates/srx-collab/Cargo.toml` and `../crates/srx-collab/src/dtn/` (Create in `v0.3.0`)
* **Type / Scope:** Pure-Rust DTN Protocol Core (`#![forbid(unsafe_code)]`, `MIT`).
* **Proposed Changes:**
  * Define `[[bin]] name = "srx-proximity" required-features = ["proximity-ble"]` so default `srx-collab` builds carry zero OS BLE crates (`0 MB` idle RSS when disabled).
  * Create `dtn/mod.rs`, `dtn/uuid.rs` (`K_disc` `(t-1, t, t+1)` RFC 4122 v4 team UUID derivation), `dtn/handshake.rs` (`8`-byte epoch HMAC gate, `<= 2` unauthenticated slots, `2 s` timeout, initiator-first `Noise IK` / `X-Wing` handshake), `dtn/spool.rs` (`<= 64 MiB` total / `<= 8 MiB` per-sender spool outside `.git/`, priority eviction, `DeliveryTombstone`, `RevocationFrontier` priority), `dtn/chunk.rs` (`bao-tree` SACK resume, `<= 64 KiB` default / `<= 256 KiB` GATT / `<= 1 MiB` L2CAP CoC limits), and `dtn/crypto.rs` (`X-Wing` / per-peer `SenderChain`, `<= 256` skipped-key cache, `14`-day TTL, zero `RFC 9420` MLS commits).

#### 6. `../crates/srx-collab/src/bin/srx_proximity.rs` and `../crates/srx-collab/src/radio/` (Create in `v0.3.0`)
* **Type / Scope:** Isolated OS `RadioAdapter` Shims (`#![deny(unsafe_code)]` leaf, zero plaintext keys).
* **Proposed Changes:**
  * Define the `RadioAdapter` byte-frame trait over UDS/socketpair to `srx-dtn-core`.
  * Create `radio/linux.rs` (pure-Rust `zbus` client to host `BlueZ` D-Bus `Interop` plus optional kernel `AF_BLUETOOTH` `SOCK_SEQPACKET`, zero `libdbus-sys`), `radio/macos.rs` (`objc2-core-bluetooth` Peripheral/Central + L2CAP CoC), `radio/windows.rs` (`windows` WinRT GATT client/server only), and `radio/mock.rs` (`turmoil` deterministic partition/fault simulator).
  * Coordinate with `ResourceLeaseBroker` to pause background GATT transfers when `srx-voice` holds an active HFP lease (`VOC-01`).

#### 7. `../crates/srx-mobile/src/ffi.rs` (No ABI Change — Verify Only) and Host App Wrappers (Create in `v0.3.0`)
* **Type / Scope:** Mobile BLE Host Bridge (`SRX_MOBILE_ABI_VERSION = 1` frozen).
* **Proposed Changes:**
  * Leave all `8` exported C-ABI symbols (`srx_abi_version`, `srx_mobile_create`, `srx_mobile_destroy`, `srx_mobile_send_frame`, `srx_mobile_poll_event`, `srx_mobile_lifecycle`, `srx_mobile_last_error`, `srx_mobile_free_buf`) unchanged.
  * Route iOS (`CoreBluetooth`) and Android (`BluetoothGatt`) byte frames through host Swift/Kotlin wrappers using `srx_mobile_send_frame` and `srx_mobile_poll_event`. Render the `TeamBackgroundDtn` privacy disclosure sheet before registering background UUID filters.

#### 8. `../crates/srx/src/main.rs` and `../crates/srx/src/proximity.rs` (Modify / Create in `v0.3.0`)
* **Type / Scope:** CLI Surface (`srx proximity ...`).
* **Proposed Changes:** Add `srx proximity enable [--ttl 4h] [--carrier-relay]`, `srx proximity disable`, `srx proximity status [--json]`, and `srx proximity pair`. Print `srx bundle export --change <id>` when payloads exceed BLE caps. Display persistent radio status indicator while active.

#### 9. Tests (`../crates/srx-collab/tests/`, `../crates/srx-policy/tests/`, `../crates/srx-kernel/tests/`, `../crates/srx/tests/`) (Create / Modify in `v0.3.0`)
* **Type / Scope:** `turmoil` Partition, DoS, Policy, and End-to-End Suites.
* **Proposed Changes:**
  * `srx-collab` (`turmoil`): multi-hop `CarrierPeer` delivery (`max_hops = 4`), SACK chunk resume on drop, `DeliveryTombstone` cleanup, `64 MiB`/`8 MiB` priority eviction, `RevocationFrontier` priority, `SenderChain` out-of-order decryption (`<= 256` skipped keys), `8`-byte HMAC flood drop, `<= 2` unauthenticated slot cap, and `2 s` handshake timeout.
  * `srx-policy`: `inv-6b`, `inv-13`, `inv-13a`, and `inv-13b` (including wormhole rejection without biometrics).
  * `srx-kernel`: TTL expiry worker reap (`0 MB` idle RSS), `AirgapLocal` override kills worker, and `[proximity]` config downgrade test.
  * `srx`: end-to-end tests for `CUJ 1`–`CUJ 4` including `2 MiB` GATT fallback hint and privacy-safe `srx proximity status --json` (zero MACs, beacons, or secrets).

#### 10. Documentation, ADR, Specs, and Freeze Ledger (Create / Modify)
* **Type / Scope:** Normative Docs (zero new files under `../specs/`).
* **Proposed Changes:**
  * Create `../design/proximity.md` (registered in `../design/README.md`) and `../adr/0017-proximity.md` (registered in `../adr/README.md`).
  * Update `../specs/proto.md`, `../specs/sandbox.md`, `../specs/kernel.md`, `../specs/collab.md` (Section 3.2 `ProximityMode` isolation), `../specs/surfaces.md`, and `../specs/verify.md` (`deny.toml` `libdbus-sys` gate).
  * Append `FF-178` through `FF-181` (orthogonal BLE `ProximityMesh`, `CarrierPeer` relay, `K_disc` rotating UUIDs, SACK Bao DTN spool) and Section 12 refused items to `../features/freeze.md`.

---

### Verification Plan

* **Compilation, License, and Isolation Walls:**
  * `cargo tree -p srxd --no-default-features` and `cargo tree -p srx-ui --no-default-features` (confirm zero `zbus`, `objc2-core-bluetooth`, `windows` BLE, or `libdbus-sys`)
  * `cargo deny check` (confirm zero `libdbus-sys`, `btleplug`, `bluer`, or `openmls`)
  * Confirm `srx-mobile` exports the exact `8` symbols and `SRX_MOBILE_ABI_VERSION == 1`
* **Protocol, Policy, and Fault-Injection Tests:**
  * `cargo test -p srx-policy -p srx-kernel -p srx-proto -p srx`
  * `cargo test -p srx-collab --features proximity-ble` (`turmoil` partition, slot-DoS, wormhole, and spool-eviction tests)
* **Privacy and Resource Gates:**
  * Confirm zero global Sharbh BLE UUID literals, zero MAC addresses/beacons in JSONL spans or `srx proximity status --json`, `0 MB` idle RSS when disabled, and `<= 2,500` LOC across OS `RadioAdapter` shims (`adr/0017-proximity.md` exit trigger).
* **Docs and Repo Hygiene:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask research check`
  * Confirm `srx-docgen` still reports `44` planned crates and `10` normative specs.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | Local-first ownership motivates offline delay-tolerant sync across nearby peers without cloud relays. |
| [`rfc:9420`](https://www.rfc-editor.org/rfc/rfc9420) | `adopt` | [transport](../research/transport.md) | Messaging Layer Security informs authenticated group keying across proximity mesh epochs. |
| [`10.1016/j.jpdc.2017.08.003`](https://doi.org/10.1016/j.jpdc.2017.08.003) | `adopt` | [crdt](../research/crdt.md) | Delta-state CRDT replication bounds wire payload sizes over low-bandwidth BLE 5 links. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar policies govern explicit proximity opt-in, spool quotas, and zero-PII beacon limits. |

---

*Drafted with EGM*
