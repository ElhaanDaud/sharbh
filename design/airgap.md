# Zero-RF Air-Gap Operation and Offline Transfer Bundles for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Ready for /egm-review)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Target Release:** `v0.2.0` (`adr/0016-airgap.md`; paired with `v0.3.0+` `design/proximity.md` / `adr/0017-proximity.md`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Marketplace](./marketplace.md) | [Blobs](./blobs.md) | [Sovereignty](./sovereignty.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0015](../adr/0015-plugin.md) | [P-02](../principles/confinement.md) | [P-08](../principles/offline.md) | [P-13](../principles/inference.md)

---

## Overview

Sharbh defaults to `EgressTier::AirgapLocal` across its daemon, sandbox, collaboration, and local inference specifications. Developers in physically isolated enclaves, regulated labs, or long-duration disconnected environments still lack two core capabilities:

1. A strict verifier that proves zero-IP and zero-RF isolation before work starts (`srx doctor --airgap`).
2. A signed, incremental **offline transfer bundle** workflow to move repositories, `loro` CRDT and Git COB plans, offline encrypted mailboxes, verified model weights, and vendored Rust crates across removable media without ad-hoc scripts.

This design keeps `AirgapLocal` strictly zero-IP and zero-RF. It introduces a decoupled policy boundary (`AirgapStrict` locks `(IpEgress::None, ProximityPosture::Disabled)`), fixes the live Linux air-gap probe defect, defines a single streaming Manifest-Over-Bao-BLAKE3 Chunk DAG format (`.srx-depot/` directory plus `< 4 KiB` `SyncFrontier` waterline and optional `<= 3.5 GiB` `SRXB\x01` volumes), adds fail-closed pre-pack secret scanning with single-use `AirgapExportReceipt` enforcement, and routes every import through single-pass `0700` quarantine with three-lane promotion. All changes stay within the frozen `44`-crate workspace cap.

---

## The Problem

Five verified defects prevent strict air-gap operation and reliable offline data exchange in Sharbh today:

1. **False-positive Linux air-gap probe and non-failing Tier-2 `srx doctor`:**
   In [probe.rs](../crates/srx-sandbox-sys/src/probe.rs), line 94 sets `can_enforce_airgap_alone = true` when `landlock_abi >= 4` or `bwrap` exists in `PATH`. Landlock V4 filters only TCP, so UDP, ICMP, raw sockets, and abstract Unix sockets stay open. A `PATH` check misses Ubuntu 24.04 AppArmor `apparmor_restrict_unprivileged_userns = 1` denials. On Tier-2 macOS (`Seatbelt`) and Windows (`AppContainer`), `can_enforce_airgap_alone` is always `false`, yet `srx doctor` exits `0` with SARIF `"note"` and checks zero host network interfaces or radios.
2. **No structured offline exchange or revocation propagation:**
   `AirgapLocal` queues outbound mutations (`Degraded-Queued`) and expects later online reconnection. Teams have no signed, incremental format to exchange Git bundles, `loro`/COB snapshots, offline encrypted mailboxes, pinned model weights, Cargo vendor caches, or key revocations (`RevocationFrontier`).
3. **In-memory archive and ONNX limits break real offline assets:**
   `DeterministicTarArchive` ([tar.rs](../crates/srx-sys/src/tar.rs)) buffers every file in an in-memory `BTreeMap<String, Vec<u8>>` and limits paths to `100` bytes. That fails on `cargo vendor` trees and multi-GB model weights. `OnnxRuntimeGuard` ([srx-onnx/src/lib.rs](../crates/srx-onnx/src/lib.rs)) caps artifacts at `256 MiB` in RAM, which rejects `Parakeet INT8` (~600 MB). FAT32 removable media reject single files of `4 GiB` or larger. Two-pass verify-then-extract against USB media exposes hosts to BadUSB TOCTOU attacks.
4. **Secret-scanning blindness and policy gaps on export and import:**
   `LinearSecretMatcher` ([secrets.rs](../crates/srx-policy/src/secrets.rs)) and `StreamingSecretScrubber` ([scrub.rs](../crates/srx-sandbox/src/scrub.rs)) cannot inspect compressed delta Git packs, binary `loro` snapshots, `.crate` tarballs, binary weights, or encrypted ciphertext. Live [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `@id("base-permit-safe-defaults") permit (principal, action, resource);`, so new actions execute unless blocked by explicit `forbid` rules. `verify_declassification_receipt` ([engine.rs](../crates/srx-policy/src/engine.rs)) lacks single-use `receipt_id` replay tracking in `srx-audit.db`. `DeclassificationReceipt.signature` is fixed at `[u8; 64]`, which cannot hold `MLDSA65_SIG_BYTES` (`3,309` bytes) from [srx-pqc-sys/src/lib.rs](../crates/srx-pqc-sys/src/lib.rs).
5. **Unconfined untrusted import surfaces and rewindable provenance:**
   Importing untrusted Git bundles runs C `git index-pack`. Loading untrusted `ONNX` files exposes `external_data.location` `../../` path traversal. Running `cargo build --offline` on imported vendor crates executes arbitrary `build.rs` and proc-macro code. Sharbh lacks a `0700` quarantine directory and a non-rewindable import ledger (`HolisticCheckpoint` rollback would erase import history).

---

## Goals

* **Fail-closed `srx doctor --airgap`:**
  * Fix `probe.rs` line 94 with a live `CLONE_NEWNET` / `bwrap --unshare-net true` probe.
  * Inspect host network interfaces and radios with zero interactive macOS TCC popups: Linux `/sys/class/net`, `/proc/net/route`, and `/sys/class/rfkill`; macOS `getifaddrs` (including `awdl0` and `llw0`) and `IOKit` registry (`IOBluetoothHCIController`, `IO80211Interface`); Windows `GetAdaptersAddresses` and WinRT `Radio`.
  * Return deterministic exit codes (`0` pass, `10` OS confinement failure, `11` active non-loopback NIC or powered RF radio, `12` ambient Sharbh egress configured, `13` probe unknown) and SARIF `error` level.
  * Exit `10` on Tier-2 macOS and Windows under `--airgap`. Provide an explicit `--advisory` flag for non-gating diagnostics. Label host radio checks `HostRadioAdvisory` (point-in-time observation only).
* **Strict zero-RF policy boundary:**
  * Keep `EgressTier` discriminants (`0, 1, 2`) unchanged for wire compatibility.
  * Decouple `IpEgress::{None, LanVpnMesh, InternetRelay}` and `ProximityPosture::{Disabled, PairedTeamDtn, CarrierRelay}`. Lock `(IpEgress::None, ProximityPosture::Disabled)` under `AirgapStrict`.
  * Add immutable `Cedar` `forbid` invariants (`inv-11` through `inv-13`, following live `inv-10` and `inv-10a` in [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) and `inv-10b-blob-public-gate` in [blobs.md](./blobs.md)) blocking unapproved bundle export, import, promotion, and any `TrustedRepoHead` attempt to widen egress.
* **Streaming, FAT32-safe offline transfer bundles:**
  * Transfer Git bundles, `loro`/COB snapshots, versioned `X-Wing`/`SenderChain` offline mailboxes, verified weights (`SHA-256`, `O_NOFOLLOW`, SPDX allowlist), and vendored Cargo crates over one **Manifest-Over-Bao-BLAKE3 Chunk DAG**.
  * Support FAT32-safe `.srx-depot/` directories, `< 4 KiB` `X-Wing`-encrypted `SyncFrontier` waterlines, and optional `<= 3.5 GiB` `SRXB\x01` single-file volumes.
  * Run single-pass copy-and-verify from removable media into `0700` quarantine inside a disposable sandboxed process (`<= 16 MiB` streaming RAM, `<= 256 KiB` hash buffer).
* **Fail-closed export and `AirgapExportReceipt`:**
  * Run `LinearSecretMatcher` on reconstructed plaintext pre-compression and pre-encryption. Fail closed on any match with `path:offset` and rule class (zero raw secret bytes logged). Never rewrite Git objects.
  * Classify binary weights and encrypted ciphertext as `ScrubStatus::OpaqueUnscannable`. Block their export from `AirgapLocal` by default unless `OrgMdm` permits it and an operator signs a single-use `AirgapExportReceipt`.
  * Attach detached `ADR-0010` hybrid `id-MLDSA65-Ed25519-SHA512` manifest signatures through excluded `-fno-lto` `srx-pqc-sys`. Record consumed `receipt_id` values in `srx-audit.db` before output emission. Check export-receipt TTL only at export creation time.
* **Three-lane quarantine promotion and revocation freshness:**
  * Quarantine every import under `$XDG_DATA_HOME/srx/quarantine/<import_id>/` (`0700`, `TrustRank::UntrustedExternal`) and record it in non-rewindable `quarantine_imports` (`srx-kernel.db`).
  * Embed a signed, monotonically sequenced `RevocationFrontier` snapshot in every bundle manifest with an `OrgMdm` staleness threshold.
  * Support **Lane A** auto-promotion for assets matching pinned `SHA-256` model hashes or `Cargo.lock` checksums, **Lane B** read-only UI views for `loro`/review/mailbox data with `UntrustedExternal` agent taint pinned, and **Lane C** staging into `refs/sharbh/quarantine/*` for one batch `protectedPath` spotlight receipt.
* **Workspace and ABI preservation:**
  * Stay within the frozen `44`-crate workspace cap, the `10`-spec catalog, `#![forbid(unsafe_code)]` core crates, and frozen `SRX_MOBILE_ABI_VERSION = 1`.

---

## Non-Goals

* **Bluetooth `ProximityMesh` transport:** Owned separately by `v0.3.0+` `design/proximity.md` and `adr/0017-proximity.md`.
* **Optical animated QR bulk transfer:** Deferred optional extension (`< 4 KiB` `SyncFrontier` QR remains optional).
* **`RFC 9420` MLS group `Commit` messages over offline bundles:** `mls-rs` stays in `v0.4.0`. Offline bundles carry versioned `X-Wing`/`SenderChain` envelopes only.
* **Hardware TEMPEST shielding or continuous OS-kernel RF lockout:** `srx doctor --airgap` reports point-in-time `HostRadioAdvisory` status only.
* **New workspace crates or bundled third-party binaries:** No 45th crate, no bundled model weights, and no bundled `git` (`GPL-2.0`).
* **DPI-resistant IP circumvention:** Tor, Snowflake, and Meek for remote internet relays stay out of scope.

---

## Open Questions

None. All seven architectural decisions from `concepts_brief.md` were resolved before drafting. The `32`-byte `BLAKE3` leaf versus `48`-byte `BLAKE3` XOF manifest commitment split is locked inside Technical Plan Section 3.

---

## Critical User Journeys (CUJs)

### CUJ 1: Pre-Session Air-Gap Readiness Verification (`srx doctor --airgap`)

* **Given:** A developer prepares a workstation for isolated work under `EgressTier::AirgapLocal`. Case A is a Linux host with working `CLONE_NEWNET` and powered-off radios. Case B is a macOS Tier-2 (`Seatbelt`) or Windows (`AppContainer`) host. Case C is a Linux host with active Wi-Fi, Bluetooth, or `awdl0` on macOS.
* **When:** The developer runs `srx doctor --airgap` (or `srx doctor --airgap --advisory` on Case B).
* **Then:**
  * Case A passes live `CLONE_NEWNET` / `bwrap --unshare-net true` checks, finds zero active non-loopback NICs or powered radios, verifies zero ambient relay/updater egress, logs `AuditCategory::AirgapCheck`, and exits `0`.
  * Case B prints no interactive macOS TCC popup, marks `can_enforce_airgap_alone == false`, emits SARIF `error`, and exits `10`. With `--advisory`, it prints Tier-2 limits and `HostRadioAdvisory` details clearly without claiming strict air-gap compliance.
  * Case C detects the active interface or powered radio, writes an `AirgapCheck` audit event, and exits `11`.

### CUJ 2: Incremental Connected-to-Airgap Transfer (`.srx-depot/` + `SyncFrontier`)

* **Given:** An air-gapped workstation needs updated repository commits, `plan/` CRDT tasks, revocations, vendored Rust crates, and a pinned `Parakeet INT8` ONNX model (`~600 MB`) via a FAT32 USB drive.
* **When:** The air-gapped host exports a `< 4 KiB` `X-Wing`-encrypted `SyncFrontier` waterline. A connected staging host runs `srx depot sync` against the USB `.srx-depot/` directory. The developer moves the drive back and runs `srx bundle import`.
* **Then:**
  * `srx depot sync` emits only incremental Git, `loro`/COB, `RevocationFrontier`, Cargo vendor, and pinned model chunks in `<= 3.5 GiB` FAT32-safe slices under a signed Manifest-Over-Bao-BLAKE3 Chunk DAG.
  * `srx bundle import` copies and verifies every byte in a single pass (`<= 16 MiB` RAM) into `0700` quarantine, validates `ONNX` external-data paths (rejecting `.pt`/`.pkl`), checks `Cargo.lock` and `deny.toml`, and logs a non-rewindable `quarantine_imports` row.
  * **Lane A** auto-promotes exact pinned `SHA-256` weights and `Cargo.lock` crates. **Lane B** opens read-only `loro`/review views while pinning `UntrustedExternal` taint at agent execution. **Lane C** stages code/config into `refs/sharbh/quarantine/*` for one batch `protectedPath` spotlight receipt.

### CUJ 3: Fail-Closed Export from `AirgapLocal` (`AirgapExportReceipt`)

* **Given:** A developer on an air-gapped workstation runs `srx bundle export` to move local commits and an encrypted offline mailbox to removable media. Case A contains an accidental API token inside a Git blob. Case B has clean code commits only. Case C includes an `OpaqueUnscannable` encrypted mailbox.
* **When:** The developer invokes `srx bundle export`.
* **Then:**
  * Case A aborts before packing, prints `BundleScrubReport` (`rel_path`, `byte_offset`, `matched_prefix_id`, `token_sha256_prefix_8hex`, zero raw secret bytes), leaves Git objects unmodified, and writes an `AuditCategory::BundleTransfer` denial record.
  * Case B passes plaintext `SecretMatcher` scanning, consumes one single-use `receipt_id` in `srx-audit.db`, attaches a signed `AirgapExportReceipt` and detached `ADR-0010` hybrid `ML-DSA-65` manifest signature, and writes the bundle atomically via `.staging/<uuid>`.
  * Case C blocks export by default with an `OpaqueUnscannable` denial unless `OrgMdm` permits it and the operator supplies a fresh, single-use signed `AirgapExportReceipt`.

### CUJ 4: Stale Revocation and Tampered Media Defense

* **Given:** A developer inserts removable media carrying an offline transfer bundle. Case A is signed by a peer key revoked in a newer `RevocationFrontier`. Case B uses a malicious USB controller that serves valid bytes on a first read and altered bytes on a second read.
* **When:** The developer runs `srx bundle import`.
* **Then:**
  * Case A rejects the bundle before promotion because the manifest signature fails the monotonic `RevocationFrontier` check (or trips the configured `OrgMdm` staleness limit).
  * Case B reads each byte exactly once into `0700` quarantine while verifying the `BLAKE3` Bao Merkle tree and `SHA-256` digests in the same pass. Mismatched hashes discard the staged quarantine entry, emit an `AuditCategory::BundleTransfer` failure event, and keep production refs, CAS stores, and `HolisticCheckpoint` untouched.

## Technical Plan (Architecture)

### 1. System Dataflow

```mermaid
flowchart LR
    AirgapHost["Air-Gapped Host (srxd, AirgapStrict)"] -->|"1. Export SyncFrontier (under 4 KiB, X-Wing)"| Media["Removable Media (.srx-depot/ or max 3.5 GiB SRXB)"]
    StagingHost["Connected Staging Host (srx depot sync)"] -->|"2. Write Incremental Bao-BLAKE3 Slices"| Media
    Media -->|"3. Single-Pass O_NOFOLLOW Read (max 16 MiB RAM)"| Quarantine["Isolated 0700 Quarantine Worker"]
    Quarantine -->|"4. Verify Bao, SHA-256, ML-DSA-65, RevocationFrontier"| Lanes{"Three-Lane Promotion"}
    Lanes -->|"Lane A: Pinned SHA-256 or Cargo.lock"| CasStore["WeightCasStore / Offline Vendor Cache"]
    Lanes -->|"Lane B: UntrustedExternal Taint Pinned"| ReadOnlyUi["Read-Only loro, Review, Mailbox Views"]
    Lanes -->|"Lane C: Batch protectedPath Spotlight"| RepoRefs["refs/sharbh/quarantine/import_id"]
    AirgapHost -->|"5. Pre-Pack Plaintext SecretMatcher + AirgapExportReceipt"| Media
```

---

### 2. Decoupled Policy Posture and `Cedar` Invariants

Keep `EgressTier` discriminants (`AirgapLocal = 0`, `LanVpnMesh = 1`, `InternetRelay = 2`) unchanged in [crates/srx-proto/src/policy.rs](../crates/srx-proto/src/policy.rs) so wire encoding remains compatible with existing peers.

Add two orthogonal `#[repr(u8)]` enums using `serde_repr`:

* `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}`
* `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1, CarrierRelay = 2}` (runtime BLE transport belongs to `v0.3.0+` `design/proximity.md`)

The `AirgapStrict` preset locks `(IpEgress::None, ProximityPosture::Disabled)`.

**Wire and config skew safety:**
* Assign `CapFlags::AIRGAP_BUNDLE_V1 = 1 << 20` (and reserve `CapFlags::PROXIMITY_V1 = 1 << 21` for `v0.3.0+`) in [crates/srx-proto/src/version.rs](../crates/srx-proto/src/version.rs), preserving live `PQC_ENVELOPE_V2 = 1 << 17`, `ADR-0015` `PLUGIN_V1 = 1 << 18`, and [marketplace.md](./marketplace.md) `MARKET_V1 = 1 << 19`. Carry `ProximityPosture` inside `RpcEnvelope.ext_bytes` TLV rather than inserting positional `postcard` fields.
* Add `#[serde(default)]` to the new optional field on `SecurityAxes` and `PartialConfig` in [crates/srx-kernel/src/config.rs](../crates/srx-kernel/src/config.rs), plus an `ALTER TABLE sessions` SQLite migration.
* Update `ConfigResolver::apply_layer`: whenever any layer resolves `AirgapLocal` or `IpEgress::None`, clamp `proximity` to `Disabled`. Reject any `TrustedRepoHead` layer that attempts to enable `proximity` or widen bundle promotion rules.
* Extend `FORBIDDEN_ALIAS_FLAGS` in [crates/srx-kernel/src/config.rs](../crates/srx-kernel/src/config.rs) with `--proximity`, `--ble`, `--skip-scrub`, `--bundle-promote`, and `--allow-best-effort-airgap`.

**`srx.cedarschema` and `baseline.cedar` (`inv-11` through `inv-13`):**
Live [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `@id("base-permit-safe-defaults") permit (principal, action, resource);` and already defines `inv-10` and `inv-10a` (`ADR-0010`), while [blobs.md](./blobs.md) reserves `inv-10b-blob-public-gate`. Add `proximityMode: String` to `Srx::Axes`, add `scrubStatus: String`, `exportReceiptValid: Bool`, and `orgMdmAllowsOpaqueExport: Bool` to `Srx::SecurityContext`, and register actions `BundleExport`, `BundleImport`, `BundlePromote` (plus reserved `ProximitySync` and `ProximityRelayMule`). Add immutable `forbid` rules:

* `inv-11-bundle-export-scrub-and-receipt`: forbid `BundleExport` in `AirgapLocal` when `scrubStatus == "MatchedSecret"`, or when `actionConsumesTaintedInput` and `!exportReceiptValid`.
* `inv-11a-bundle-export-opaque-block`: forbid `BundleExport` in `AirgapLocal` when `scrubStatus == "OpaqueUnscannable"` unless `orgMdmAllowsOpaqueExport && exportReceiptValid`.
* `inv-12-bundle-import-quarantine-only`: forbid `BundlePromote` from `UntrustedExternal` unless the asset passed Lane A pinned digest verification or Lane C `humanApproved` spotlight receipt.
* `inv-13-airgap-excludes-proximity`: forbid `ProximitySync` and `ProximityRelayMule` whenever `context.axes.egressTier == "AirgapLocal"`.

---

### 3. Manifest-Over-Bao-BLAKE3 Chunk DAG and `.srx-depot/` Layout

One logical format serves both FAT32 removable media directories and single-file volumes:

* **Directory layout (`.srx-depot/`):** `manifest.toml`, `manifest.sig`, `frontier.enc`, `chunks/<slice>.bao`, and `chunks/<slice>.data` (each slice `<= 3.5 GiB` to stay below the FAT32 `4 GiB - 1` limit).
* **Single-file volume (`SRXB\x01`):** Optional `<= 3.5 GiB` framed container carrying the same manifest and Bao chunk stream.

**Hash and commitment split (`ADR-0010` alignment):**
* Streaming chunk verification uses `32`-byte `BLAKE3` leaf hashes (`bao-tree`, `16 KiB`–`64 KiB` leaves) inside a `<= 256 KiB` read buffer (`<= 16 MiB` total worker RSS).
* Manifest commitment wraps canonical manifest bytes plus the Merkle root with `48`-byte `pqc_commitment_blake3_xof("srx-bundle-manifest-v1", ...)` from [crates/srx-proto/src/auth.rs](../crates/srx-proto/src/auth.rs).
* Detached signature signs that `48`-byte commitment with `id-MLDSA65-Ed25519-SHA512` through the excluded non-LTO `srx-pqc-sys` archive (`G17.3`).
* Model weights and `.crate` files compute both `BLAKE3` and `SHA-256` inside the same single-pass read loop.

**Payload classes (separated to avoid copy amplification):**
* **Daily sync bundle:** Git bundle (`HardenedGitRunner`), `loro`/COB snapshots, versioned `X-Wing`/`SenderChain` offline mailboxes (zero `RFC 9420` MLS `Commit` messages), and signed monotonic `RevocationFrontier` aligned with [marketplace.md](./marketplace.md) `< 4 KiB` emergency revocation delta capsules (`min_seen_epoch`, `RevocationSnapshotStale`, and `srx mirror export/import`).
* **Immutable artifact pack:** Pinned model weights (`GGUF`, `ONNX`) and vendored Cargo crates (`Cargo.lock`, `deny.toml`).
* **Incremental waterline (`frontier.enc`):** After each import, the air-gapped host writes a `< 4 KiB` `X-Wing`-encrypted `SyncFrontier` containing Git tip OIDs, `loro` `VersionVector`, CAS prefixes, `Cargo.lock` digest, and pinned model IDs. A connected host runs `srx depot sync` against that file to emit incremental deltas only.

---

### 4. Fail-Closed `srx doctor --airgap` and Live Probe Fix

**Fix Linux false-positive ([crates/srx-sandbox-sys/src/probe.rs](../crates/srx-sandbox-sys/src/probe.rs), line 94):**
Replace `landlock_abi >= 4 || has_bwrap` with an active, non-destructive namespace test (`CLONE_NEWNET` probe or `bwrap --unshare-net true` returning exit `0`), alongside `has_kvm`. Report Landlock V4 separately as a TCP-only filter (`tcp_only_filter`) so UDP, ICMP, raw sockets, and abstract Unix sockets never count as strict air-gap isolation.

**Unprivileged host interface and radio probes (zero shell subprocesses, zero macOS TCC popups):**
Wrap OS probes behind an injectable trait for deterministic CI tests:

* **Linux:** read `/sys/class/net` (ignore `lo`, flag non-loopback `operstate == up`), `/proc/net/route`, and `/sys/class/rfkill` (soft and hard block state).
* **macOS:** call `getifaddrs` (include `awdl0` and `llw0`, exclude `lo0`) and inspect `IOKit` registry properties (`IOBluetoothHCIController`, `IO80211Interface`). Never invoke `CBCentralManager`.
* **Windows:** call `GetAdaptersAddresses` and `Windows.Devices.Radios.Radio`.

**Output groups and deterministic exit codes:**
`srx doctor --airgap` reports three sections: `OS Confinement`, `Host Radios (HostRadioAdvisory)`, and `Ambient Egress Config`. Failures emit SARIF `error` level:

| Exit Code | Meaning |
| :--- | :--- |
| `0` | Strict confinement passed, zero active non-loopback NIC or powered RF radio, zero ambient egress configured. |
| `10` | OS confinement failed (`can_enforce_airgap_alone == false`, including Tier-2 macOS `Seatbelt` and Windows `AppContainer`). |
| `11` | Active non-loopback network interface or powered RF radio detected (`HostRadioAdvisory`). |
| `12` | Ambient Sharbh relay, proxy, or updater egress configured. |
| `13` | Probe error or unknown state (fail closed). |

Passing `--advisory` prints full Tier-2 limits and radio observations for diagnostics without claiming strict air-gap compliance.

---

### 5. Pre-Pack `SecretMatcher`, `AirgapExportReceipt`, and Replay Ledger

Before compression or encryption, `srx bundle export` scans reconstructed plaintext using `LinearSecretMatcher`:
* Git blobs resolved via `gix`
* Decoded `loro` text and map values
* Unpacked `.crate` source files
* Manifest metadata

Classify each item as `ScrubStatus::{Clean, MatchedSecret, OpaqueUnscannable}` and cache `Clean` locally by `(content_blake3, ruleset_hash)`. On `MatchedSecret`, abort before packing, leave Git objects untouched, and emit `BundleScrubReport` (`rel_path`, `byte_offset`, `matched_prefix_id`, `token_sha256_prefix_8hex`, zero raw secret bytes).

Define a dedicated `AirgapExportReceipt` in `srx-proto` (separate from `[u8; 64]` `DeclassificationReceipt` and `120 s` `ApprovalReceipt`):
* `receipt_id: [u8; 16]`
* `manifest_commitment_xof48: [u8; 48]`
* `scrub_status: ScrubStatus`
* `opaque_override_authorized: bool`
* `created_ns: i64` and `export_ttl_ns: i64` (validated at export creation time only)
* `operator_sig_ed25519: [u8; 64]` (paired with detached `id-MLDSA65-Ed25519-SHA512` manifest signature)

Persist consumed receipts inside `srx-audit.db`:

```sql
CREATE TABLE consumed_export_receipts (
    receipt_id          BLOB PRIMARY KEY, -- 16 bytes
    manifest_commitment BLOB NOT NULL,    -- 48 bytes (BLAKE3 XOF)
    consumed_ns         INTEGER NOT NULL
);
```

Commit the row before writing final bundle output to `.staging/<uuid>`.

---

### 6. Single-Pass `0700` Quarantine, Asset Validation, and Three-Lane Promotion

`srx bundle import` spawns a disposable sandboxed worker outside `srxd` (`<= 16 MiB` streaming RAM). It opens media paths with `O_NOFOLLOW`, reads every byte **once** into `$XDG_DATA_HOME/srx/quarantine/<import_id>/` (`0700`), and verifies in that same pass:
1. `bao-tree` `BLAKE3` Merkle stream and dual `SHA-256` digests.
2. Detached `id-MLDSA65-Ed25519-SHA512` manifest signature (`srx-pqc-sys`).
3. Monotonic `RevocationFrontier` sequence and `OrgMdm` staleness limit.

Any mismatch deletes the quarantine directory and records an `AuditCategory::BundleTransfer` failure.

**Asset-specific validation inside quarantine:**
* **`ONNX` models:** parse protobuf inside quarantine, require normalized relative `external_data.location` inside the model directory (reject `..`, symlinks, and absolute paths), reject `.pt` and `.pkl`, stream `SHA-256` into `WeightCasStore` (add `spdx_license` to `WeightSidecar`), and update `OnnxRuntimeGuard` to stream instead of capping at `256 MiB` in RAM.
* **Vendored Cargo crates:** verify `Cargo.lock` checksums and `deny.toml` SPDX allowlist; Phase B `cargo build --offline` confines `build.rs` writes to `OUT_DIR`.
* **Git bundles:** run `HardenedGitRunner` (`GIT_CONFIG_NOSYSTEM=1`, empty `core.hooksPath`, `core.fsmonitor=false`, `--`) into an isolated bare repository inside quarantine.

**Non-rewindable import ledger (`srx-kernel.db`):**
Track imports in `quarantine_imports(import_id, manifest_commitment, source_label, lane, trust_rank, state, imported_ns, promoted_ns)`, extending the non-rewindable SQLite trust-table class introduced by [ADR-0015](../adr/0015-plugin.md) (`KERNEL_SCHEMA_VERSION = 5` to `6`). Exclude this table from `HolisticCheckpoint` rollback so provenance survives reverts.

**Three-lane promotion:**
* **Lane A (auto-promote):** exact `SHA-256` match against already-pinned model manifests or `Cargo.lock` checksums.
* **Lane B (read-only view):** `loro` CRDT, review comments, and decrypted `X-Wing`/`SenderChain` mailboxes render read-only in UI while pinning `TrustRank::UntrustedExternal` at agent execution boundaries.
* **Lane C (batch spotlight):** repository commits and `.srx/` configs stage into `refs/sharbh/quarantine/<import_id>` until one non-paginated `protectedPath` spotlight receipt executes `BundlePromote`.

---

### 7. Audit Observability, Atomic Staging, and Rollback Safety

* Extend `AuditCategory` in [crates/srx-kernel/src/audit.rs](../crates/srx-kernel/src/audit.rs) with `BundleTransfer` and `AirgapCheck` (reserve `ProximityDtn` for `v0.3.0+`).
* Extend `SpanBucket` in [crates/srx-proto/src/surfaces.rs](../crates/srx-proto/src/surfaces.rs) with `OfflineTransferIo`.
* Emit rotated local JSONL `AdeSpanEvent` logs (`telemetry.otlp.enabled = false`) for every export, import, promotion, denial, and mid-session NIC/radio drift event.
* Write exports and imports to `.staging/<uuid>`, call `fsync`, and atomically rename. Extend `CheckpointCoordinator::run_orphan_gc` to clean abandoned `.staging/` and incomplete quarantine directories after crashes or mid-transfer media removal.
* Keep quarantine and depot spools outside `.git/`. Provide `srx config migrate --downgrade` for safe config rollback.

## Alternatives Considered

### Alternative A: Allowing Bluetooth Inside `AirgapLocal` or Linear `EgressTier` Ordering

* **Pros:** Keeps a single flat `EgressTier` enum across existing `Cedar` policies and config structs.
* **Cons:** Linear ordering (`AirgapLocal < ProximityMesh < LanVpnMesh < InternetRelay`) leaks Bluetooth permission into `LanVpnMesh` and `InternetRelay`. Allowing Bluetooth inside `AirgapLocal` violates `P-02` zero-egress invariants.
* **Reason for Rejection:** Rejected by author: zero-RF `AirgapLocal` must stay isolated from radio transports, and normal online users must not receive implicit Bluetooth permissions.

### Alternative B: Plain Directory Plus Detached `srx-manifest.toml` Without Bao Chunk DAG

* **Pros:** Fewer format concepts and zero `bao-tree` dependency.
* **Cons:** Cannot resume or verify individual chunks when moving multi-GB weights over flaky media, and diverges from the chunked format needed by `v0.3.0+` `design/proximity.md`.
* **Reason for Rejection:** Rejected by author: the Manifest-Over-Bao-BLAKE3 Chunk DAG handles both FAT32-safe `.srx-depot/` directories (`<= 3.5 GiB` slices) and chunk-verified streams with one format.

### Alternative C: Deferring Offline Mailboxes Until `v0.4.0` (`mls-rs`)

* **Pros:** Avoids designing interim mailbox envelopes before `mls-rs 0.58.1` lands.
* **Cons:** Leaves air-gapped teams without encrypted asynchronous peer messages across `v0.2.0` and `v0.3.0`.
* **Reason for Rejection:** Rejected by author: `v0.2.0` offline bundles carry versioned `X-Wing` / per-peer `SenderChain` envelopes now, and `v0.4.0` adds optional `mls-rs` application frames later.

### Alternative D: Running `RFC 9420` MLS Group `Commit` Operations Over Offline Bundles

* **Pros:** Reuses one single group-messaging protocol for online and offline sync.
* **Cons:** Concurrent offline `Commit` operations fork group epochs permanently, `CLB-06` eviction drops delayed older-epoch packets, and `mls-rs` is deferred to `v0.4.0` (`openmls` is banned in [deny.toml](../deny.toml)).
* **Reason for Rejection:** Rejected after Goldfish review: offline transfers must forbid `MLS` `Commit` messages and propagate revocations through a signed `RevocationFrontier` CRDT instead.

### Alternative E: Allowing `OpaqueUnscannable` Exports With Disclosure Only

* **Pros:** Lets operators export encrypted mailboxes and binary weights out of `AirgapLocal` with fewer policy steps.
* **Cons:** `LinearSecretMatcher` cannot inspect ciphertext or binary weights, so unrestricted export creates an unmonitored exfiltration channel.
* **Reason for Rejection:** Rejected by author: `OpaqueUnscannable` exports stay blocked by default unless `OrgMdm` permits override and an operator signs a single-use `AirgapExportReceipt`.

### Alternative F: Manual Confirmation for Every Imported Asset (No Lane A Auto-Promotion)

* **Pros:** Forces a human click on every imported file, including pinned model weights and Cargo crates.
* **Cons:** Adds confirmation fatigue when syncing verified `Cargo.lock` dependencies and already-pinned `SHA-256` weights.
* **Reason for Rejection:** Rejected by author: three-lane promotion auto-promotes exact pinned `SHA-256` weights and `Cargo.lock` checksums (Lane A), keeps CRDT/review/mailbox data read-only with pinned `UntrustedExternal` agent taint (Lane B), and gates code/config behind one batch `protectedPath` spotlight receipt (Lane C).

### Alternative G: Exiting `0` With SARIF Warnings in `srx doctor --airgap` on Tier-2 macOS and Windows

* **Pros:** Gives green exit codes on developer laptops that lack `Tier1MicroVm` or Linux `CLONE_NEWNET`.
* **Cons:** Reports a non-strict host (`can_enforce_airgap_alone == false`) as air-gap compliant.
* **Reason for Rejection:** Rejected by author: `srx doctor --airgap` must exit `10` on Tier-2 macOS (`Seatbelt`) and Windows (`AppContainer`). Developers can pass explicit `--advisory` for non-gating diagnostics.

### Alternative H: Reusing In-Memory `DeterministicTarArchive` and `OnnxRuntimeGuard` RAM Caps

* **Pros:** Reuses existing functions in [crates/srx-sys/src/tar.rs](../crates/srx-sys/src/tar.rs) and [crates/srx-onnx/src/lib.rs](../crates/srx-onnx/src/lib.rs) without changing their internals.
* **Cons:** `DeterministicTarArchive` buffers all files in RAM with a `100`-byte path limit, failing on `cargo vendor` and multi-GB models. `OnnxRuntimeGuard` buffers up to `256 MiB` in RAM, breaking `Parakeet INT8` (~600 MB).
* **Reason for Rejection:** Rejected after Goldfish review: streaming single-pass copy-and-verify into `0700` quarantine (`<= 16 MiB` worker RSS) replaces in-memory buffering.

### Alternative I: One Combined ADR for Air-Gap Operation and BLE Proximity Mesh

* **Pros:** Places all offline documentation in a single ADR file.
* **Cons:** Mixes mandatory `v0.2.0` zero-RF security hardening with optional `v0.3.0+` RF-emitting BLE transport, coupling opposite threat postures and release exit triggers.
* **Reason for Rejection:** Rejected after Goldfish review: split into `adr/0016-airgap.md` (`v0.2.0`) and `adr/0017-proximity.md` (`v0.3.0+`).

*(Note: Alternatives rejected specifically for `ProximityMesh` — open anonymous crowd-mesh, standard Bluetooth SIG Mesh, `btleplug`/`bluer` GPL `libdbus-1` linkage, and dropping Windows BLE — are recorded in `concepts_brief.md` and belong in `v0.3.0+` `design/proximity.md`.)*

---

## Non-Functional Requirements

* **Security and Privacy:** Zero raw secret bytes appear in `BundleScrubReport`, audit rows, or terminal output. Every export requires pre-pack plaintext `SecretMatcher` scanning, single-use `consumed_export_receipts` tracking in `srx-audit.db`, and detached `ADR-0010` `id-MLDSA65-Ed25519-SHA512` signatures. Every import runs single-pass `O_NOFOLLOW` copy-and-verify into `0700` quarantine (`TrustRank::UntrustedExternal`) with zero `HolisticCheckpoint` rollback of `quarantine_imports`. `telemetry.otlp.enabled` stays `false`.
* **Performance and Memory:** Import and export workers stay outside `srxd` (`< 50 MiB` idle RSS), run with `<= 16 MiB` streaming RAM and `<= 256 KiB` hash buffers, and keep individual removable-media slices at `<= 3.5 GiB` for FAT32 compatibility. `srx doctor --airgap` triggers zero interactive OS permission dialogs and zero shell subprocesses.
* **Rollout and Rollback:** Ship behind `v0.2.0` (`adr/0016-airgap.md`) inside the frozen `44`-crate workspace cap and `10`-spec catalog. Carry `ProximityPosture` inside `RpcEnvelope.ext_bytes` TLV (`CapFlags::AIRGAP_BUNDLE_V1 = 1 << 20`, reserved `PROXIMITY_V1 = 1 << 21`) and `#[serde(default)]` fields so `v0.1.x` peers stay wire-compatible. Atomic `.staging/<uuid>` writes plus `CheckpointCoordinator::run_orphan_gc` recover from mid-transfer media removal or crashes; `srx config migrate --downgrade` rolls config files back without unknown-field errors.

---

### Additional Resources

* [ADR-0002: CRDT Engine](../adr/0002-crdt.md)
* [ADR-0010: Track A Post-Quantum Cryptography Trust Plane](../adr/0010-pqc.md)
* [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md)
* [ADR-0015: Unified Plugin Ecosystem and Supply-Chain Boundary](../adr/0015-plugin.md)
* [Sharbh Marketplace](./marketplace.md) (`srx mirror export/import` and `< 4 KiB` revocation delta capsules)
* [Content-Verified Blob Distribution](./blobs.md) (`srx-blob` and `inv-10b-blob-public-gate`)
* [Hostile-Takeover and Copyright-Claim Defense](./sovereignty.md)
* [P-02: Capability Confinement](../principles/confinement.md)
* [P-08: Local-First Sovereignty](../principles/offline.md)
* [P-13: Airgap-Capable Local Inference](../principles/inference.md)

### Future Improvements

* **Optical animated QR bulk transfer:** Add an optional QR encoder/decoder for USB-blocked facilities (`< 4 KiB` `SyncFrontier` QR remains optional in this design).
* **Mandatory `mls-rs` application frames (`v0.4.0`):** Layer optional `mls-rs 0.58.1` payload framing beneath the offline envelope format while keeping `MLS` `Commit` messages forbidden over offline transfers.
* **Continuous host radio drift watcher:** Extend point-in-time `HostRadioAdvisory` with optional background polling that alerts and halts sessions when a NIC or radio powers on mid-session.

## Detailed Implementation Plan

All changes stay inside the frozen `44`-crate workspace cap, the `10`-spec catalog, and `#![forbid(unsafe_code)]` core crates. Do not create a 45th crate or new files under `specs/`.

### Target Files to Create or Modify

#### 1. `../Cargo.toml` and `../deny.toml` (Modify)
* **Type / Scope:** Workspace Dependencies and License Gate.
* **Proposed Changes:** Add `bao-tree` (`MIT OR Apache-2.0`) and `ssh-key` (`Apache-2.0 OR MIT`) to `[workspace.dependencies]` after `cargo-deny` audits all transitive crates. Keep `openmls` banned and add explicit bans for `libdbus-sys` and `btleplug` / `bluer` to protect `v0.3.0+` builds as well.

#### 2. `../crates/srx-proto/src/policy.rs`, `../crates/srx-proto/src/version.rs`, and `../crates/srx-proto/src/surfaces.rs` (Modify)
* **Type / Scope:** Wire Protocol Types and Capability Flags (`#![forbid(unsafe_code)]`).
* **Proposed Changes:**
  * In `policy.rs`, keep `EgressTier` (`0, 1, 2`) unchanged. Add `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}`, `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1, CarrierRelay = 2}`, `ScrubStatus::{Clean = 0, MatchedSecret = 1, OpaqueUnscannable = 2}`, `QuarantineLane::{LaneA = 1, LaneB = 2, LaneC = 3}`, `AirgapExportReceipt`, `BundleScrubReport`, `BundleManifest`, `SyncFrontier`, and `RevocationFrontier`. Reconcile existing drift on `OfflineMutationKind` (match `specs/collab.md`) and `ByoExecutionTier` discriminants (against `crates/srx-sandbox/src/types.rs`).
  * In `version.rs`, add `CapFlags::AIRGAP_BUNDLE_V1 = 1 << 20` (and reserve `PROXIMITY_V1 = 1 << 21` for `v0.3.0+`) after `PQC_ENVELOPE_V2` (`1 << 17`), `PLUGIN_V1` (`1 << 18`), and `MARKET_V1` (`1 << 19`), and define an `ext_bytes` TLV tag for `ProximityPosture`. Reserve RPC kind constants for bundle export, import, promote, inspect, and discard.
  * In `surfaces.rs`, add `SpanBucket::OfflineTransferIo` and `PeerRole::CarrierPeer` (reserved for `v0.3.0+` `Cedar` `inv-6b` scoping).

#### 3. `../crates/srx-policy/schema/srx.cedarschema`, `../crates/srx-policy/policies/baseline.cedar`, and `../crates/srx-policy/src/engine.rs` (Modify)
* **Type / Scope:** Authorization Schema, Invariants, and Receipt Verification.
* **Proposed Changes:**
  * In `srx.cedarschema`, add `proximityMode: String` to `Srx::Axes`; add `scrubStatus: String`, `exportReceiptValid: Bool`, and `orgMdmAllowsOpaqueExport: Bool` to `Srx::SecurityContext`; add actions `BundleExport`, `BundleImport`, `BundlePromote`, `ProximitySync`, and `ProximityRelayMule`.
  * In `baseline.cedar`, add immutable `forbid` invariants `inv-11-bundle-export-scrub-and-receipt`, `inv-11a-bundle-export-opaque-block`, `inv-12-bundle-import-quarantine-only`, and `inv-13-airgap-excludes-proximity` ahead of `base-permit-safe-defaults`.
  * In `engine.rs`, add `verify_airgap_export_receipt` enforcing single-use `receipt_id` replay checks via an injected store trait, `export_ttl_ns` check at export creation time only, and `OpaqueUnscannable` rejection unless `orgMdmAllowsOpaqueExport` is true.

#### 4. `../crates/srx-store/src/ddl.rs`, `../crates/srx-store/src/audit_db.rs`, and `../crates/srx-store/src/kernel_db.rs` (Modify)
* **Type / Scope:** SQLite `STRICT` Storage Schemas and Replay Ledgers.
* **Proposed Changes:**
  * In `ddl.rs` and `audit_db.rs`, add `consumed_export_receipts(receipt_id BLOB PRIMARY KEY, manifest_commitment BLOB NOT NULL, consumed_ns INTEGER NOT NULL)` and record each consumed `receipt_id` before bundle emission.
  * In `ddl.rs` and `kernel_db.rs`, add non-rewindable `quarantine_imports(import_id, manifest_commitment, source_label, lane, trust_rank, state, imported_ns, promoted_ns)` excluded from `HolisticCheckpoint` rollback (extending `ADR-0015` `KERNEL_SCHEMA_VERSION = 5` to `6`), plus an `ALTER TABLE sessions` migration adding default `proximity_posture` (`0`).

#### 5. `../crates/srx-kernel/src/config.rs` and `../crates/srx-kernel/src/audit.rs` (Modify)
* **Type / Scope:** Tighten-Only Config Resolution, Orphan GC, and Audit Events.
* **Proposed Changes:**
  * In `config.rs`, add `#[serde(default)]` `proximity_posture` to `SecurityAxes` and `PartialConfig`. Update `ConfigResolver::apply_layer` so any layer setting `AirgapLocal` or `IpEgress::None` clamps `proximity_posture` to `Disabled` and rejects `TrustedRepoHead` attempts to enable `proximity_posture` or widen bundle promotion. Extend `FORBIDDEN_ALIAS_FLAGS` with `--proximity`, `--ble`, `--skip-scrub`, `--bundle-promote`, and `--allow-best-effort-airgap`. Add `migrate_config_downgrade` helper for `srx config migrate --downgrade`.
  * In `audit.rs`, add `AuditCategory::BundleTransfer` and `AuditCategory::AirgapCheck`. Hook abandoned `.staging/` and incomplete quarantine directory cleanup into `CheckpointCoordinator::run_orphan_gc`.

#### 6. `../crates/srx-sandbox-sys/src/probe.rs` and `../crates/srx-sandbox-sys/src/lib.rs` (Modify)
* **Type / Scope:** Host Sandbox Confinement and Unprivileged Radio Probes.
* **Proposed Changes:**
  * Fix `probe.rs` line 94: replace `landlock_abi >= 4 || has_bwrap` with an active `CLONE_NEWNET` / `bwrap --unshare-net true` probe alongside `has_kvm`, and expose `tcp_only_filter` separately for Landlock V4.
  * Add an injectable `HostRadioProbe` trait returning `HostRadioAdvisory` with zero shell subprocesses and zero macOS TCC dialogs: Linux `/sys/class/net`, `/proc/net/route`, and `/sys/class/rfkill`; macOS `getifaddrs` (including `awdl0`, `llw0`) and `IOKit` registry (`IOBluetoothHCIController`, `IO80211Interface`); Windows `GetAdaptersAddresses` and WinRT `Radio`.

#### 7. `../crates/srx-sys/src/tar.rs` and `../crates/srx-sys/src/depot.rs` (Modify / Create)
* **Type / Scope:** Streaming Manifest-Over-Bao-BLAKE3 Chunk DAG and Atomic `.srx-depot/` I/O.
* **Proposed Changes:**
  * Keep `DeterministicTarArchive` in `tar.rs` for small deterministic fixtures only; document its `100`-byte path and RAM limits.
  * Create `depot.rs` implementing streaming single-pass `O_NOFOLLOW` copy-and-verify (`<= 256 KiB` hash buffer, `<= 16 MiB` total worker RSS), `bao-tree` `32`-byte leaf verification, dual single-pass `SHA-256` hashing, `<= 3.5 GiB` FAT32-safe slice projection (`.srx-depot/` and optional `SRXB\x01`), `48`-byte `pqc_commitment_blake3_xof` manifest commitment, and atomic `.staging/<uuid>` + `fsync` + rename.

#### 8. `../crates/srx-llm/src/cas.rs` and `../crates/srx-onnx/src/lib.rs` (Modify)
* **Type / Scope:** Streaming Offline Model Import and Validation.
* **Proposed Changes:**
  * In `cas.rs`, extend `WeightSidecar` with `spdx_license: String` (defaulting legacy sidecars on read) and enforce SPDX allowlist verification during bundle promotion.
  * In `srx-onnx/src/lib.rs`, replace the `256 MiB` full-file RAM read with streaming `SHA-256` hashing so `Parakeet INT8` (~600 MB) validates inside `<= 16 MiB` worker RSS. Add an `ONNX` protobuf external-data validator inside quarantine that requires normalized relative paths inside the model directory and rejects `..`, symlinks, absolute paths, `.pt`, and `.pkl`.

#### 9. `../crates/srx-vcs/src/runner.rs` and `../crates/srx-vcs/src/lib.rs` (Modify)
* **Type / Scope:** Hardened Git Bundle Export and Quarantine Import.
* **Proposed Changes:**
  * Reuse `HardenedGitRunner` (`GIT_CONFIG_NOSYSTEM=1`, empty `core.hooksPath`, `core.fsmonitor=false`, `--`) to create and unbundle Git bundles into isolated `refs/sharbh/quarantine/<import_id>` bare repositories before Lane C spotlight promotion.
  * Expose a `gix` blob reader helper feeding pre-pack `LinearSecretMatcher` scanning without touching Git objects.

#### 10. `../crates/srx-pqc-sys/src/lib.rs` (Modify — Verify Interface Only)
* **Type / Scope:** Track A Detached Hybrid Manifest Signatures (`ADR-0010`, `-fno-lto`).
* **Proposed Changes:** Reuse existing `id-MLDSA65-Ed25519-SHA512` signing and verification C-ABI entrypoints (`G17.3`) for detached `manifest.sig` files over the `48`-byte manifest commitment; add no new LTO-linked `libcrux-ml-dsa` edge to workspace crates.

#### 11. `../crates/srx/src/main.rs` and `../crates/srx/src/airgap.rs` (Modify / Create)
* **Type / Scope:** CLI Surface (`srx doctor --airgap`, `srx bundle ...`, `srx depot sync`).
* **Proposed Changes:**
  * Add `srx doctor --airgap [--advisory] [--json]` implementing the three output groups (`OS Confinement`, `Host Radios (HostRadioAdvisory)`, `Ambient Egress Config`), deterministic exit codes (`0, 10, 11, 12, 13`), and SARIF `error` emission.
  * Create `airgap.rs` implementing `srx bundle export`, `srx bundle verify`, `srx bundle inspect`, `srx bundle promote`, `srx bundle discard`, `srx depot sync`, and `srx config migrate --downgrade`, spawning a disposable sandboxed worker outside `srxd` (`<= 16 MiB` RAM) and formatting `BundleScrubReport` with zero raw secret bytes.

#### 12. Tests (`../crates/srx/tests/`, `../crates/srx-policy/tests/`, `../crates/srx-sandbox-sys/tests/`, `../crates/srx-sys/tests/`, `../crates/srx-kernel/tests/`) (Create / Modify)
* **Type / Scope:** Unit, Integration, and Fault-Injection Test Suites.
* **Proposed Changes:**
  * `srx-sandbox-sys`: test `probe.rs` with mocked `CLONE_NEWNET` / Ubuntu AppArmor denial, Landlock V4 TCP-only non-compliance, macOS `awdl0`/`llw0`, and Windows `Radio` states.
  * `srx-policy`: test `inv-11`, `inv-11a`, `inv-12`, `inv-13` against `base-permit-safe-defaults`, including `OpaqueUnscannable` block and `OrgMdm` override.
  * `srx-sys`: test BadUSB two-pass byte flip (fails single-pass Bao check), `> 256 MiB` streaming RAM bound, `<= 3.5 GiB` slice boundary metadata, `100+` byte paths, and mid-transfer `.staging/<uuid>` orphan GC.
  * `srx-kernel`: test `AirgapLocal` clamp of `proximity_posture`, `TrustedRepoHead` widening rejection, non-rewindable `quarantine_imports` survival across `HolisticCheckpoint` rollback, and single-use `consumed_export_receipts` replay denial.
  * `srx`: end-to-end CLI tests for `CUJ 1` through `CUJ 4` (exit codes `0, 10, 11, 12, 13`, `--advisory`, pre-pack secret abort with zero leaked bytes, `RevocationFrontier` stale/revoked rejection, and Lanes A/B/C promotion).

#### 13. Documentation, ADRs, Specs, and Freeze Ledger (Create / Modify)
* **Type / Scope:** Normative Docs (zero new files under `../specs/`).
* **Proposed Changes:**
  * Create `../design/airgap.md` (finalized copy of this draft, registered in `../design/README.md`) and `../adr/0016-airgap.md` (registered in `../adr/README.md`).
  * Update `../specs/proto.md`, `../specs/sandbox.md`, `../specs/kernel.md`, `../specs/collab.md`, `../specs/agent.md`, `../specs/surfaces.md`, and `../specs/verify.md` with the matching contracts.
  * Append `FF-173` through `FF-177` (air-gap doctor, `.srx-depot/` Bao DAG, `AirgapExportReceipt`, three-lane quarantine, `RevocationFrontier` alignment with [marketplace.md](./marketplace.md)) and Section 12 refused items to `../features/freeze.md`.
  * Declare new Technical Names (`offline transfer bundle`, `AirgapExportReceipt`, `SyncFrontier`, `RevocationFrontier`, `HostRadioAdvisory`, `CarrierPeer`) in `../.srx/ste-glossary.toml` (mirrored in `../design/landscape.md` Section 20).

---

### Verification Plan

* **Compilation and Workspace Walls:**
  * `cargo check --workspace --all-targets`
  * `cargo tree -p srxd --no-default-features` (confirm zero `bao-tree`, `srx-llm`, `libdbus-sys`, or BLE crates enter `srxd`)
  * `cargo deny check` (verify `bao-tree`, `ssh-key`, zero `openmls`, zero `libdbus-sys`, zero `openssl-sys`)
* **Unit and Integration Tests:**
  * `cargo test -p srx-proto -p srx-policy -p srx-store -p srx-kernel -p srx-sandbox-sys -p srx-sys -p srx-onnx -p srx-llm -p srx-vcs -p srx`
  * Confirm `CUJ 1`–`CUJ 4` integration tests pass with synthetic `HostRadioProbe` and simulated BadUSB fault injection.
* **Memory and Security Gates:**
  * Verify streaming import/export worker stays `<= 16 MiB` RSS and `<= 256 KiB` hash buffer on a synthetic `> 512 MiB` asset.
  * Confirm zero raw secret canary matches appear in `BundleScrubReport`, `srx-audit.db`, JSONL spans, or stderr.
  * Confirm `srx doctor --airgap` triggers zero macOS TCC dialogs and exits `10` on Tier-2 macOS/Windows without `--advisory`.
* **Docs and Repo Hygiene:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask research check`
  * Verify `srx-docgen` still reports `44` planned crates and `10` normative specs.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults and least privilege anchor zero-RF `AirgapLocal` isolation. |
| [`10.1145/362375.362389`](https://doi.org/10.1145/362375.362389) | `threat` | [security](../research/security.md) | Lampson confinement analysis identifies covert transfer channels across offline media imports. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | End-to-end supply-chain verification grounds signed offline transfer bundles and attestations. |
| [`rfc:9162`](https://www.rfc-editor.org/rfc/rfc9162) | `adopt` | [security](../research/security.md) | Verifiable Merkle inclusion logs underpin tamper-evident offline audit bundle chains. |

---

*Drafted with EGM*
