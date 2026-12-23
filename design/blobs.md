# Content-Verified Blob and Torrent Distribution for Sharbh (`srx-blob`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

---

## Overview

Sharbh distributes multi-GiB developer artifacts — team datasets, build caches, media assets, and local LLM weights (`WeightCasStore`) — without Git LFS quotas or cloud egress bills. This design defines a content-verified peer-to-peer distribution subsystem (`BlobSwarm`) inside `crates/srx-collab` for release `v0.3.0`.

Sharbh splits artifact distribution across two transports behind one `BlobSwarm` trait. Private team swarms transfer bytes over authenticated `iroh-blobs` (`BLAKE3` verified streams over QUIC) with on-demand `Wake-on-Want` virtual CAS seeding. External and public BitTorrent interoperability wraps `librqbit` (`v9.1.x`, `Apache-2.0`, `rust-tls` on `ring`) paired with a first-party pure-Rust `BEP 52` manifest parser and incremental `SHA-256` Merkle verifier.

All network peer parsing and multi-GiB staging run inside a lazy, feature-gated `[[bin]]` (`srx-blob`) under `crates/srx-collab`. This design preserves the frozen `44`-crate workspace cap and keeps `rustls`, `iroh`, and `librqbit` out of `srxd`. Git stores only `<= 4 KiB` canonical YAML pointer manifests (`.srx/blobs/<name>.yaml`) that declare verifiable content roots and never hold network policy authority.

## The Problem

Six defects block content-verified torrent distribution in Sharbh today:

1. **False `BEP 52` and `<2048`-byte assumptions in the prior spec:** [specs/collab.md](../specs/collab.md) assumes `librqbit 9.1.0` ships native `BEP 52` peer-wire support and caps `.srx/blobs/<name>.torrent` files in Git at `<2048` bytes. In reality, `librqbit 9.1.0` fixes hybrid `.pad/` compatibility on its v1 path while native `BEP 52` remains upstream work (`ikatson/rqbit#546`). Hybrid v1+v2 torrents store `SHA-1` `pieces` inside `info` and exceed `2048` bytes for multi-GiB files. Also, `BEP 9` (`ut_metadata`) carries only `info` and cannot fetch out-of-`info` `BEP 52` `piece layers`.
2. **Default-permit `Cedar` policy and untrusted-repo bypass:** [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `permit(principal, action, resource);` and [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) defines zero blob actions. New blob actions silently fail open unless wired into every `forbid` invariant. Optional `SSHSIG` signatures also allow a cloned untrusted repository (`TrustRank::RepoUnverified`) to commit attacker pointers under `.srx/blobs/` for tracker exfiltration or disk exhaustion.
3. **OS sandbox gaps, raw-socket SSRF, and CAS write exposure:** macOS Seatbelt ([sbpl.rs](../crates/srx-sandbox-sys/src/sbpl.rs)) omits `network-bind` and `network-inbound` when network access is on. Linux Landlock ([process.rs](../crates/srx-sandbox-sys/src/process.rs)) filters TCP only and does not block UDP (`uTP`, QUIC, `BEP 5` DHT, or `BEP 14` multicast). Windows lacks confinement and Job Object tree kill. `librqbit` opens direct TCP/UDP sockets and runs its own HTTP/UDP tracker client, bypassing HTTP-only `srx-proxy` and [ssrf.rs](../crates/srx-sandbox/src/ssrf.rs). Giving a networked worker write access to final CAS or `WeightCasStore` exposes `0400` weights and `sidecar.json` to corruption.
4. **Supply-chain `deny.toml` and `#![no_std]` constraints:** [deny.toml](../deny.toml) bans `openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`, and `MPL-2.0` (`option-ext`, old `webpki-roots`). `librqbit`'s `rust-tls` pulls `reqwest/rustls` and requires a live `cargo deny` check to confirm zero banned transitive crates. In addition, `srx-proto` is `#![no_std]` and [features/freeze.md](../features/freeze.md) (`FF-002`, `FF-126`) forbids YAML parsers in `srx-kernel`.
5. **`16 GiB` page-cache pressure, lease promotion bug, and `WeightCasStore` mismatch:** `KernelStore::promote_aged_batch` ([kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) promotes any active `Batch` lease older than `30 s` to `Foreground`, so multi-GiB transfers stop yielding during `cargo check`. Multi-GiB random piece writes fill `3–6 GiB` of OS unified-memory page cache while worker `VmRSS` stays low, which triggers `CRITICAL_AVAILABLE_BYTES` (`1536 MiB`, [broker.rs](../crates/srx-kernel/src/broker.rs)) and evicts resident local LLMs. Also, `WeightCasStore` ([cas.rs](../crates/srx-llm/src/cas.rs)) accepts only single-file `.gguf` weights keyed by flat linear `SHA-256`, not `BEP 52` Merkle roots or `BLAKE3`.
6. **Namespace collisions and spec contradictions:** [design/swarm.md](./swarm.md), `CapFlags::SWARM_V1`, and `rpc_kind::SWARM_*` ([version.rs](../crates/srx-proto/src/version.rs)) already belong to multi-agent swarms. [specs/collab.md](../specs/collab.md) allows `BEP 14` LAN multicast under `LanVpnMesh`, which contradicts [features/collaboration.md](../features/collaboration.md), [dossiers/rqbit-mtorrent/README.md](../dossiers/rqbit-mtorrent/README.md), and `BEP 27`.

## Goals

* **Canonical Git pointers with multi-hash equivalence:** Commit only `<= 4 KiB` YAML pointer manifests (`.srx/blobs/<name>.yaml`, `schema_version: 1`) with aggregate root digests (`btmh` `SHA-256`, `iroh` `BLAKE3`, optional v1 `btih`, optional flat `file_sha256`, and `torrent_meta_blake3`). Verify every declared digest in one streaming pass and reject any mismatch with `PointerEquivocation`.
* **Incremental verification and honest `BEP 52` boundaries:** Inject a custom `librqbit` `TorrentStorage` adapter that verifies `16 KiB` `SHA-256` Merkle blocks and `BLAKE3` hashes as pieces complete (`CLB-04`). Store companion `.torrent` blobs in CAS/`iroh-blobs` for offline metadata access and reconstruct `.torrent` files deterministically from CAS. Reject pure-v2 external peer-only manifests upfront (`V2WirePeersUnsupported`) when neither `iroh-blobs` nor an allowlisted `BEP 19` WebSeed is available.
* **Fail-closed authorization and zero-leak egress:** Add `FetchBlob` and `SeedBlob` actions to [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) and wire both into every `baseline.cedar` `forbid` invariant. Restrict AI agent auto-fetch to pointers that are committed at `HEAD` and either `SSHSIG`-verified against trusted keys or backed by a human `ApprovalReceipt` bound to the pointer `ContentDigest`. Strip repo-declared trackers and WebSeeds unless allowlisted in `UserGlobal`/`OrgMdm` config or confirmed by a human. Hard-disable `BEP 5` DHT, `BEP 11` PEX, `BEP 14` LSD, UPnP, and `BEP 19` WebSeeds on all `private=1` swarms (`AirgapLocal` and `LanVpnMesh`).
* **Confined staging, atomic CAS promotion, and SSRF defense:** Confine `srx-blob` writes strictly to flat numeric slots on the CAS mount (`<cas_root>/.staging/<nonce>/<file_idx>.part`) so untrusted paths never reach `open()` or `mkdir()`. Delegate final verification, `chmod 0400`, and atomic `rename()` to `srxd` (and `srx-llm` via `CMD_LLM_MODEL_IMPORT` for single-file GGUFs). Enforce a post-DNS tier-symmetric IP-class dialer firewall across peer and tracker connections.
* **`16 GiB` laptop stability and `0 MiB` idle RSS:** Keep `srx-blob` at `0 MiB` idle RSS via lazy spawn and `Wake-on-Want` virtual CAS seeding over `0400` CAS FDs. Bypass OS page cache (`F_NOCACHE` / `POSIX_FADV_DONTNEED`) with a broker-tracked `16–32 MiB` ring buffer. Fix `promote_aged_batch` with a non-promoting yieldable I/O lease (`Eviction Rank 0`, `2 s` `soft_unload`, `<= 5 s` forced reap) targeting `0` OOM/Jetsam kills during active builds. Pre-check piece 0 (`1 MiB`) of GGUF downloads to reject unfit models early.
* **Crate conservation, supply-chain hygiene, and observability:** Preserve the `44`-crate cap (`srx-blob` `[[bin]]` inside `crates/srx-collab`, zero `rustls`/`iroh`/`librqbit` in `srxd`). Gate `ADR-0016` on a live pre-ADR `librqbit` `deny.toml` and dialer-hook audit. Ship single-word CLI commands (`srx blob import|export|fetch|seed|status|stop|explain`), `EXT_TAG_TRACE_CTX` trace propagation, `?passkey=` redaction, and privacy-invariant audit counters in `srx-audit.db` (`ext_jcs`).

## Non-Goals

* **No consumer BitTorrent GUI client:** Sharbh does not build a general-purpose desktop or web torrent manager (such as Transmission or qBittorrent).
* **No clean-room BitTorrent wire engine in `v0.3.0`:** Sharbh does not write a full BitTorrent peer-wire, DHT, uTP, and choking state machine from scratch in `v0.3.0`. A clean-room engine stays an explicit `ADR-0016` exit trigger only.
* **No raw multi-KiB `.torrent` files or binary weights in Git:** `.git/objects` never stores binary weights, datasets, or multi-KiB piece arrays.
* **No autonomous agent fetches of arbitrary magnets or trackers:** AI agents never dial unverified `magnet:` URIs or untrusted repository trackers.
* **No 45th runtime crate and no `librqbit` in `srxd` or `v0.1.0` `srx-relay`:** `srx-blob` ships as a feature-gated `[[bin]]` inside `crates/srx-collab` (`v0.3.0`).
* **No silent background seeding of public swarms on laptops:** Public transfers default to leech-then-stop (bounded in-flight tit-for-tat `ratio <= 1.0`, immediate exit at `100%`) unless the user passes `--seed`.

## Open Questions

* **Q1 (Mandatory Pre-ADR `librqbit 9.1.x` Feasibility Gate):** Upstream docs confirm `StorageFactory`, `TorrentStorage::on_piece_completed`, `SessionOptions::dht = None`, `disable_local_service_discovery`, `blocklist`/`allowlist`, `ConnectionOptions::proxy_url`, and `SessionOptions::peer_filter`. Before locking `adr/0016-blobs.md`, a live Cargo dry-run must verify: (a) `librqbit` with `default-features = false` and `rust-tls` pulls zero banned crates (`openssl-sys`, `aws-lc-rs`, `aws-lc-sys`, `option-ext`, `axum`, `igd-next`) under [deny.toml](../deny.toml); (b) crate `LICENSE` text confirms `Apache-2.0` despite GitHub API `NOASSERTION`; and (c) tracker HTTP/UDP and peer sockets honor Sharbh's post-DNS IP-class firewall (via `peer_filter` + `blocklist` + proxy/custom client). If this gate fails, Sharbh triggers the fallback in `ADR-0016` (vendored fork or default-off `--features bittorrent`).
* **Q2 (Pure-Rust YAML Subset Parser Selection):** [Cargo.toml](../Cargo.toml) has no YAML parser and `serde_yaml` is archived. Before implementation, verify which minimal pure-Rust YAML crate (or clean-room flat YAML subset parser inside `crates/srx-collab`) passes `deny.toml` (`MIT`/`Apache-2.0`, zero `unsafe`) while rejecting YAML anchors, aliases, merge keys, and duplicate keys.

## Critical User Journeys (CUJs)

### CUJ 1: Private Team Dataset Swarm over `LanVpnMesh` (`Wake-on-Want`)

* **Given:** Alice and Bob share a private repository under `EgressTier::LanVpnMesh`. Alice ran `srx blob import ./dataset/ --private`, committed `.srx/blobs/eval-corpus.yaml` (`<= 4 KiB`, `SSHSIG`-signed), and holds the blobs in her local CAS while her `srx-blob` worker is stopped (`0 MiB` RSS).
* **When:** Bob pulls Git, checks out the commit, and runs `srx blob fetch eval-corpus` (or an agent fetches the `SSHSIG`-verified `HEAD` pointer).
* **Then:**
  * Bob's `srxd` parses `.srx/blobs/eval-corpus.yaml`, verifies `SSHSIG` against trusted team keys, confirms `Cedar` `FetchBlob` approval, and discovers Alice's peer digest via the room-scoped Bloom filter on `srx-collab`.
  * Bob's `srxd` sends an authenticated `BlobWant` RPC over `iroh`. Alice's `srxd` verifies `Cedar` `SeedBlob` and lease capacity, spawns `srx-blob --seed-oneshot`, streams read-only chunks directly from Alice's `0400` CAS FDs via `iroh-blobs`, and exits back to `0 MiB` RSS once done.
  * Bob's sandboxed `srx-blob` writes flat staging slots with `F_NOCACHE`, verifies `BLAKE3` and `BEP 52` `SHA-256` roots in one streaming pass, and hands off to `srxd` for `chmod 0400` and atomic `rename()`.
  * Bob materializes the workspace directory via `srx-vcs` CoW reflinks (`1x` SSD footprint). `srx-audit.db` records `dht_packets_sent = 0`, `pex_peers_exchanged = 0`, and `lsd_packets_sent = 0`.

### CUJ 2: Public LLM Weight Pull into `WeightCasStore` (`InternetRelay`)

* **Given:** A developer runs on a `16 GiB` laptop under `EgressTier::InternetRelay` and obtains a public hybrid `.torrent` or `magnet:` URI for a `3B Q4` `.gguf` weight.
* **When:** The developer runs `srx blob fetch <magnet-or-torrent> --to-model` and approves the `HumanConfirmProof` size and tracker disclosure.
* **Then:**
  * `srxd` checks `BlobFetchBytesCap` and disk headroom (`size + 4 GiB`), acquires a non-promoting yieldable I/O lease, and spawns `srx-blob` confined to `<cas_root>/.staging/<nonce>/`.
  * `srx-blob` prioritizes piece 0 (`1 MiB`) to validate the GGUF magic header and conservative `16 GiB` memory fit (`file_size * 1.25 + kv`) before downloading the remaining gigabytes.
  * The custom `TorrentStorage` adapter verifies each piece against both `BEP 52` `16 KiB` `SHA-256` Merkle nodes and flat linear `SHA-256` in one pass, dropping any Byzantine peer immediately (`CLB-04`).
  * At `100%`, `srx-blob` stops immediately (zero post-completion seeding; in-flight tit-for-tat upload capped at `ratio <= 1.0`). `srxd` validates final digests and invokes `CMD_LLM_MODEL_IMPORT` (same-mount atomic move) into `WeightCasStore` with `0400` permissions and `sidecar.json`.

### CUJ 3: Multi-GiB Transfer Coexisting with `cargo check` and Local LLM on `16 GiB` Hardware

* **Given:** A `3B Q4` model is resident on a `16 GiB` laptop and `srx-blob` is fetching a `6 GiB` dataset at `Nominal` pressure for `45 s`.
* **When:** The developer starts `cargo check` in a terminal pane (`OSC 133` build start) and free unified memory drops through `Elevated` to `Critical` (`1536 MiB`).
* **Then:**
  * Because the blob lease sets `no_promote = true`, `promote_aged_batch` never upgrades it to `Foreground` after `30 s`.
  * `F_NOCACHE` / `POSIX_FADV_DONTNEED` prevents `srx-blob` from polluting unified-memory page cache.
  * At `Elevated` pressure, `srxd` throttles `srx-blob` I/O priority (`IOPOL_THROTTLE` / `IOPRIO_CLASS_IDLE`) and caps peer concurrency.
  * At `Critical` pressure, `srxd` evicts `Eviction Rank 0` (`srx-blob`) first. `srx-blob` flushes fast-resume metadata under `$XDG_CACHE_HOME/srx/swarm/` and exits within `2 s`, preserving both `cargo check` and the resident LLM with `0` Jetsam/OOM kills.

### CUJ 4: Untrusted Cloned Repository and AI Agent Prompt-Injection Defense

* **Given:** A developer clones an untrusted public repository (`TrustRank::RepoUnverified`) that contains a committed `.srx/blobs/exfil.yaml` pointing to `https://attacker.example/announce?token=leak` and a `100 GiB` payload.
* **When:** An AI agent attempts to call `FetchBlob` on `.srx/blobs/exfil.yaml` or an arbitrary `magnet:` URI from a tool output, or the operator switches to `EgressTier::AirgapLocal`.
* **Then:**
  * `baseline.cedar` denies any arbitrary `magnet:` URI from `Srx::Agent` unconditionally.
  * For `.srx/blobs/exfil.yaml`, `srxd` rejects auto-fetch because the pointer lacks a valid `SSHSIG` from `UserGlobal`/`OrgMdm`/`paired_devices` and lacks a human `ApprovalReceipt` bound to its `ContentDigest`.
  * Even if a human inspects and approves the content root, `srxd` strips untrusted repo tracker and WebSeed URLs unless explicitly allowlisted or confirmed, blocks `100 GiB` against `BlobFetchBytesCap`, and drops any peer or tracker redirect resolving to `127.0.0.1`, `169.254.169.254`, or RFC 1918 ranges under `InternetRelay`.
  * Under `EgressTier::AirgapLocal`, `inv-5a-airgap-forbid-egress` blocks `srx-blob` spawn with zero outbound packets emitted.

### CUJ 5: Offline `.torrent` Interoperability and Pure-v2 Fail-Closed Handling

* **Given:** A team exports a Sharbh artifact to seed on a standard CI/NAS BitTorrent box, or a user imports a third-party pure-v2 (`btmh`-only, zero `btih`) `.torrent` file with no `iroh` peers or allowlisted WebSeeds.
* **When:** The user runs `srx blob export eval-corpus --out ./eval.torrent` or `srx blob fetch ./pure-v2.torrent`.
* **Then:**
  * `srx blob export` loads the companion `.torrent` blob (`torrent_meta_blake3`) from CAS (or reconstructs it deterministically from verified CAS files) and writes a standard `BEP 52` / hybrid `.torrent` with `private=1` intact.
  * `srx blob fetch ./pure-v2.torrent` validates the `BEP 52` bencode structure offline, detects no `btih`, no `iroh` peers, and no allowlisted WebSeeds, and fails closed immediately with `V2WirePeersUnsupported` and actionable recovery guidance instead of stalling on v1 peers.

## Technical Plan (Architecture)

### 1. Component Topology and Process Isolation

Sharbh preserves the frozen `44`-crate workspace cap (`30 + 4 + 2 + 8 = 44`) by adding a feature-gated binary target `srx-blob` (`[[bin]] name = "srx-blob"`, `required-features = ["blob-swarm"]`) inside `crates/srx-collab` (`v0.3.0`). This mirrors `srx-proxy` / `srx-jail` inside `crates/srx-sandbox` and `srx-llm-local` inside `crates/srx-llm`.

* `srxd` stays free of `rustls`, `iroh`, and `librqbit` (`cargo tree -p srxd --no-default-features`).
* `srx-collab` keeps live `loro` CRDT rooms and `webrtc-rs` A/V isolated from untrusted BitTorrent peer parsing and multi-GiB disk writes.
* `srxd` supervises `srx-blob` lazily over inherited framed `stdin`/`stdout` pipes (`encode_worker_frame`), gated by `Cedar`, `ResourceLeaseBroker`, `BlobQuotaLedger`, and `srx-sandbox`. When idle, `srx-blob` does not run (`0 MiB` RSS).

```mermaid
flowchart TD
    Cli["srx CLI / TUI / GUI (srx blob ... / srx model import)"] -->|"UDS IPC 0x0A10..0x0A1A + EXT_TAG_TRACE_CTX"| Srxd["srxd Kernel (Zero rustls / iroh / librqbit)"]
    Srxd --> Policy["Cedar PolicyGate (FetchBlob / SeedBlob)"]
    Srxd --> Broker["ResourceLeaseBroker (no_promote, Eviction Rank 0)"]
    Srxd --> Store["srx-kernel.db (user_version 3) + srx-audit.db (ext_jcs)"]
    Srxd -->|"Spawn + JailPlan + Framed stdin/stdout"| Worker["srx-blob [[bin]] inside srx-sandbox (0 MiB Idle)"]
    Worker --> Trait["Async BlobSwarm Trait"]
    Trait --> Iroh["iroh-blobs (Private Authenticated QUIC + Wake-on-Want)"]
    Trait --> Rqbit["librqbit 9.1.x (rust-tls ring, External BitTorrent Interop)"]
    Rqbit --> Firewall["Post-DNS Tier-Symmetric IP-Class Firewall (peer_filter + blocklist)"]
    Trait --> Storage["SharbhTorrentStorage (Single-Pass 16 KiB SHA-256 Merkle + BLAKE3)"]
    Storage -->|"F_NOCACHE Write Only"| Stage["Same-Mount Flat Staging (.staging/nonce/idx.part)"]
    Stage -->|"Zero-Network Final Verify + chmod 0400 + rename"| Promote["srxd Atomic CAS Promotion"]
    Promote --> GenCas["General CAS ($XDG_DATA_HOME/srx/blobs/)"]
    Promote -->|"CMD_LLM_MODEL_IMPORT (Same-FS Move)"| WeightCas["WeightCasStore (Single-File GGUF + sidecar.json)"]
    GenCas -->|"srx-vcs CoW Reflink"| Workspace["Workspace Checkout (1x SSD Footprint)"]
```

### 2. Canonical Git Pointer Manifest (`.srx/blobs/<name>.yaml`)

Git never stores multi-KiB `.torrent` files or binary payloads. Repositories commit only diffable, `<= 4 KiB` (`4096` bytes max) YAML pointer manifests under `.srx/blobs/<name>.yaml`:

```yaml
schema_version: 1
name: eval-corpus
private: true
total_bytes: 4294967296
piece_length: 1048576
file_count: 12
artifact_kind: dataset # dataset | model_gguf | cache | archive
digests:
  btmh_sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
  iroh_blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
  btih_sha1: "da39a3ee5e6b4b0d3255bfef95601890afd80709" # optional hybrid v1 interop
  file_sha256: null # required when artifact_kind == model_gguf (single-file WeightCasStore key)
torrent_meta_blake3: "6b86b273ff34fce19d6b804eff5a3f5747ada4eaa22f1d49c01e52ddb7875b4b"
hints: # advisory only; stripped unless UserGlobal/OrgMdm allowlisted or human-confirmed
  trackers: []
  webseeds: []
sshsig: "-----BEGIN SSH SIGNATURE-----\n...\n-----END SSH SIGNATURE-----"
```

Key manifest invariants:

* **No policy authority in Git:** Pointer files omit `EgressTier` and seeding policy. `private: true` can only tighten privacy; `private: false` never unlocks public DHT or trackers under `AirgapLocal` or `LanVpnMesh`.
* **Strict `#![no_std]` boundary:** `srx-proto` defines `BlobPointerManifest` (`#[serde(deny_unknown_fields)]`) with zero YAML crate. `srx-kernel` keeps zero YAML parser (`FF-002`, `FF-126`). A minimal pure-Rust YAML subset parser inside `srx-collab` and `srx` CLI rejects anchors (`&`), aliases (`*`), merge keys (`<<`), multi-document streams, duplicate keys, unknown fields, unknown `schema_version > 1`, and files `> 4096` bytes.
* **Canonical `SSHSIG` payload:** Before verifying or creating `sshsig`, Sharbh serializes the parsed manifest (excluding `sshsig` and advisory `hints`) into RFC 8785 JCS canonical JSON bytes so YAML whitespace changes never break signatures and advisory tracker edits never bypass signing.
* **Offline metadata resolution:** Full `.torrent` files and `BEP 52` `piece layers` live in a companion CAS blob addressed by `torrent_meta_blake3`, fetchable over `iroh-blobs` (fixing the `BEP 9` piece-layer gap and cold-start deadlock). `srx blob export` reads this companion blob or reconstructs a deterministic `BEP 52` / hybrid `.torrent` from verified local CAS files.

### 3. Transport Routing, Custom `TorrentStorage`, and Atomic Promotion

The async `BlobSwarm` trait hides both transports behind one interface:

```rust
#[async_trait]
pub trait BlobSwarm: Send + Sync {
    async fn inspect_source(&self, input: &BlobSource) -> Result<BlobPointerManifest, BlobError>;
    async fn fetch_to_staging(&self, req: &BlobFetchRequest) -> Result<StagedBlobReport, BlobError>;
    async fn seed_virtual_cas(&self, req: &BlobSeedRequest) -> Result<SeedSessionStats, BlobError>;
    async fn soft_unload(&self, deadline_ms: u64) -> Result<(), BlobError>;
}
```

#### Transport Selection and Pure-v2 Boundary
* **Private team swarms (`private == true`):** Route over authenticated `iroh-blobs` (`BLAKE3` verified streaming over QUIC, Ed25519 NodeID auth, `srx-relay` blind-TLS TCP/443 fallback only under `LanVpnMesh` / `InternetRelay`). `librqbit` stays disabled unless the user configures an operator-allowlisted private tracker on `LanVpnMesh`.
* **Public or external BitTorrent interop (`private == false`, `InternetRelay` only):** Route through `librqbit` (`default-features = false`, `rust-tls` on `ring`).
* **Pure-v2 (`btmh`-only, `btih_sha1 == None`) Day-1 rule:** If neither `iroh-blobs` peers nor an allowlisted `BEP 19` WebSeed exists, `srx-blob` fails closed upfront with `BlobError::V2WirePeersUnsupported` instead of hanging on v1 peers. When an operator-allowlisted `BEP 19` WebSeed exists, `srx-blob` fetches `16 KiB`-aligned byte ranges through `srx-proxy` and verifies every block against the `BEP 52` `SHA-256` Merkle tree.

#### Single-Pass `SharbhTorrentStorage` and Two-Stage Commit
1. **Flat opaque staging:** `SharbhStorageFactory` instantiates `SharbhTorrentStorage` backed strictly by `<cas_root>/.staging/<nonce>/<file_idx>.part` on the same filesystem mount as CAS. Untrusted relative file paths from `.torrent` metadata are validated in memory (canonical UTF-8, zero `..`, zero absolute paths, zero Windows reserved names or trailing dots/spaces, zero NTFS ADS `:`, APFS/NTFS case-insensitive and Unicode NFC/NFD collision checks, `BEP 47` symlink and exec-bit stripping) and never passed to `open()` or `mkdir()` inside `srx-blob`.
2. **Incremental multi-hash verification:** `TorrentStorage::on_piece_completed` streams each completed piece through one pass that updates `BEP 52` `16 KiB` `SHA-256` Merkle nodes, `BLAKE3` roots, and (for single-file GGUFs) flat linear `SHA-256`. Any block mismatch drops the piece immediately and bans the peer (`CLB-04`). At completion, every digest declared in `.srx/blobs/<name>.yaml` must match; any disagreement aborts with `BlobError::PointerEquivocation`.
3. **Zero-network atomic promotion:** `srx-blob` has zero write permission on committed CAS or `WeightCasStore`. After staging completes, `srx-blob` emits `CMD_BLOB_WORKER_PROGRESS(Staged)` over `stdout` pipes and exits (unless `--seed` is active). `srxd` checks staged digests in a zero-network context, applies `chmod 0400`, and atomically moves blobs via same-mount `rename()`:
   * Multi-file datasets, caches, and archives move into `$XDG_DATA_HOME/srx/blobs/<algo>/<digest_hex>` with a lightweight `(manifest_root, file_idx) -> cas_digest` index.
   * Single-file `.gguf` weights (`artifact_kind == model_gguf`) hand off via `srxd` -> `CMD_LLM_MODEL_IMPORT` (extended with a same-mount atomic-move mode so `WeightCasStore` does zero redundant byte copies and keeps zero Cargo edge to `srx-collab`).
4. **Virtual CAS seeding and `1x` CoW checkout:** Seeding mounts a read-only virtual `TorrentStorage` projection that maps byte offsets directly onto `0400` CAS FDs and synthesizes `.pad/` zero bytes in memory. Workspace materialization uses `srx-vcs` CoW reflinks (`clonefile` on APFS, `FICLONE` on Btrfs/XFS, `FSCTL_DUPLICATE_EXTENTS_TO_FILE` on ReFS).

### 4. Security, `Cedar` Policy, OS Sandbox, and IP-Class Firewall

#### Egress Tier Discovery Matrix

| `EgressTier` | `srx-blob` Spawn | `iroh-blobs` | `BEP 5` DHT / `BEP 11` PEX | `BEP 14` LSD | UPnP / `BEP 19` WebSeeds | Allowed Peer/Tracker IPs |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `AirgapLocal` | Denied (zero worker) | Loopback only (none external) | Hard-disabled | Hard-disabled | Hard-disabled | None (fail closed) |
| `LanVpnMesh` | Allowed (`private=1` only) | Authenticated room peers | Hard-disabled | Hard-disabled | Hard-disabled | RFC1918, ULA (`fc00::/7`), CGNAT (`100.64.0.0/10`), user-global VPN CIDRs |
| `InternetRelay` | Allowed | Authenticated room peers | Public only (`private=false` + human/Cedar opt-in) | Hard-disabled on `private=1` | UPnP off; WebSeeds only if allowlisted | Public unicast only (hard-drop loopback, link-local `169.254.0.0/16`/`fe80::/10`, RFC1918, ULA, multicast) |

#### `Cedar` Schema and Baseline Invariants
* Extend [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) with `FetchBlob` and `SeedBlob` actions and five `SecurityContext` booleans: `blobPointerCommittedAtHead`, `blobPointerSshsigVerified`, `blobPointerApprovedDigest`, `blobIsPublic`, and `blobTrackersAllowlisted`.
* Wire `FetchBlob` and `SeedBlob` into every `baseline.cedar` `forbid` invariant (`inv-3`, `inv-4`, `inv-5a-airgap-forbid-egress`, `inv-5`, `inv-8`, `inv-9`, `inv-9b`) so nothing slips through `@id("base-permit-safe-defaults")`.
* Add dedicated invariants:
  * `inv-10a-blob-agent-trust`: Forbid `Srx::Agent` from `FetchBlob` unless `context.blobPointerCommittedAtHead && (context.blobPointerSshsigVerified || context.blobPointerApprovedDigest)`. Forbid `Srx::Agent` from arbitrary `magnet:` URIs and from `SeedBlob` unconditionally.
  * `inv-10b-blob-public-gate`: Forbid `FetchBlob` or `SeedBlob` when `context.blobIsPublic` under `AirgapLocal` or `LanVpnMesh`, or under `InternetRelay` without `context.humanApproved || context.pinnedAllowlistMatch`.
  * `inv-10c-blob-protected-pointer`: Extend `inv-3c-protected-path-write` so agents cannot write `.srx/blobs/**` without explicit human approval regardless of taint state.

#### OS Sandbox and Post-DNS IP-Class Firewall
* Extend `JailPlan` ([process.rs](../crates/srx-sandbox-sys/src/process.rs)) with `writable_dirs: Vec<String>`, `allow_network_bind: bool`, `allow_network_inbound: bool`, and `allow_udp: bool`.
  * **macOS Seatbelt** ([sbpl.rs](../crates/srx-sandbox-sys/src/sbpl.rs)): Grant write access strictly to `<cas_root>/.staging/<nonce>/` and `$XDG_CACHE_HOME/srx/swarm/`; grant read-only access strictly to pinned CAS subpaths; emit `(allow network-bind)` and `(allow network-inbound)` only when `allow_network_bind` / `allow_network_inbound` are set.
  * **Linux Landlock + `seccomp`** ([process.rs](../crates/srx-sandbox-sys/src/process.rs)): Restrict filesystem writes to staging/cache dirs; apply a `seccomp` socket filter for UDP blocking under restricted profiles, and record `EgressEnforcement::BestEffort` in audit telemetry whenever kernel filtering lacks full UDP parity.
  * **Windows:** Attach every `srx-blob` child to a `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` Job Object so forced reap kills the whole process tree; record `EgressEnforcement::BestEffort` until AppContainer network filtering lands.
* **Post-DNS IP-Class Firewall:** Enforce tier-symmetric IP filtering inside `srx-blob` at three points: `SessionOptions::peer_filter`, `SessionOptions::blocklist`/`allowlist`, and a Sharbh loopback proxy (`ConnectionOptions::proxy_url`) or custom tracker dialer that resolves DNS once, blocks forbidden IP classes (including HTTP 302 redirects to `127.0.0.1` or `169.254.169.254`), and increments `ssrf_tracker_blocks`.

#### Parser and Metadata Ceilings
* Bencode parser caps (zero `unsafe`, `#![forbid(unsafe_code)]`): `ut_metadata <= 16 MiB`, nesting depth `<= 32`, `file_count <= 10_000`, `piece_length` power-of-2 in `16 KiB..=64 MiB`, `.srx/blobs/*.yaml <= 4 KiB`.

### 5. `16 GiB` Memory Stability, `Wake-on-Want`, and Operational Defaults

```mermaid
flowchart LR
    Build["OSC 133 Build Start / Pressure Sample"] --> Broker["srxd ResourceLeaseBroker"]
    Broker -->|"Elevated: keep no_promote=true"| Throttle["Throttle srx-blob I/O (IOPOL_THROTTLE / IOPRIO_CLASS_IDLE)"]
    Broker -->|"Critical (1536 MiB): Evict Rank 0 First"| SoftUnload["CMD_BLOB_WORKER_SOFT_UNLOAD (2 s Grace)"]
    SoftUnload --> Checkpoint["Flush Disposable Fast-Resume to $XDG_CACHE_HOME/srx/swarm/"]
    Checkpoint --> Exit["srx-blob Exits (0 MiB RSS, max 5 s Forced Reap Cap)"]
```

* **Page-cache bypass:** Open staging and seeding FDs with `F_NOCACHE` (macOS) or `POSIX_FADV_DONTNEED` after each piece write/read (Linux), backed by a single broker-tracked `16–32 MiB` piece ring buffer so multi-GiB transfers never bloat unified-memory file cache.
* **Non-promoting yieldable lease:** Add `no_promote: bool`, `eviction_rank: u8`, and `disk_staging_bytes: u64` to `ResourceRequest` ([broker.rs](../crates/srx-kernel/src/broker.rs)) and `resource_grants` (`user_version = 3`). `KernelStore::promote_aged_batch` ([kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) skips grants with `no_promote == true`. `srx-blob` requests `priority = Batch`, `no_promote = true`, `eviction_rank = 0`, `cpu_rss_bytes = 96 MiB`, `gpu_vram_bytes = 0`.
* **GGUF Piece-0 pre-check:** When `artifact_kind == model_gguf` (or `--to-model`), `srx-blob` sets highest priority on piece 0 (`1 MiB`), verifies the `GGUF` magic header and conservative `16 GiB` fit (`total_bytes * 1.25 + kv_estimate`) before fetching remaining pieces, and aborts early on mismatch.
* **`Wake-on-Want` private seeding:** Each `srx-collab` peer advertises a room-scoped `< 4 KiB` Bloom filter of pinned CAS digests over its existing `iroh` control stream. On authenticated `BlobWant(digest)` RPC (rate-limited to `4 req/min/peer`), the peer's `srxd` checks `Cedar` `SeedBlob` and lease headroom, spawns `srx-blob --seed-oneshot <digest>`, streams chunks from `0400` CAS FDs, and exits on transfer completion or `5 min` idle timeout. `srx blob import --private` warns if persistent team `anchor_count == 0`.
* **Concurrency and crash recovery:** `srxd` deduplicates concurrent fetches by canonical root digest, tracks in-flight disk reservations (`total_bytes + 4 GiB` free-space floor), runs startup orphan-staging GC under `<cas_root>/.staging/`, refuses CAS GC on any file held by an active `WeightCasStore` `mmap` lease, aborts active workers immediately when `EgressTier` tightens, and applies 5-in-60-s crash quarantine keyed by `WORKER_ID_BLOB_SWARM_BYTES`.

#### Concrete Default Operational Caps (Tighten-Only via `[collab.blob]` in `.srx/config.toml`)

| Parameter | Default | Scope / Behavior |
| :--- | :--- | :--- |
| `max_fetch_bytes` (`BlobFetchBytesCap`) | `16 GiB` | Hard ceiling per fetch before spawn; override requires `UserGlobal` config or `HumanConfirmProof` |
| `cas_quota_bytes` | `50 GiB` | Total CAS + staging quota; requires `>= 4 GiB` free disk headroom |
| `ring_buffer_bytes` | `24 MiB` (`16–32 MiB`) | Broker-tracked piece assembly buffer with `F_NOCACHE` / `POSIX_FADV_DONTNEED` |
| `max_concurrent_swarms` | `2` | Caps parallel fetches/seeds per host |
| `max_peers_per_swarm` | `64` (`128` max FDs) | Bounds TCP/UDP socket fan-out and file descriptors |
| `public_inflight_upload_ratio` | `1.0` | In-flight tit-for-tat cap during public leech; exits immediately at `100%` unless `--seed` |
| `private_seed_idle_timeout_s` | `300 s` (`5 min`) | Reaps `Wake-on-Want` / `LanVpnMesh` seeder back to `0 MiB` idle RSS |
| `soft_unload_grace_ms` | `2000 ms` (`<= 5000 ms` hard reap) | Aligned to `ADR-0011`; flushes disposable fast-resume before exit |

### 6. Protocol Opcodes, CLI Surface, and Observability

* **Capability & opcodes** ([version.rs](../crates/srx-proto/src/version.rs)):
  * `CapFlags::BLOB_SWARM_V1 = 1 << 18`.
  * `0x0A10..=0x0A1A` inside `COLLAB_START` (`0x0A01..=0x0A1F`): `CMD_BLOB_IMPORT (0x0A10)`, `CMD_BLOB_EXPORT (0x0A11)`, `CMD_BLOB_FETCH (0x0A12)`, `CMD_BLOB_SEED (0x0A13)`, `CMD_BLOB_STATUS (0x0A14)`, `CMD_BLOB_STOP (0x0A15)`, `CMD_BLOB_EXPLAIN (0x0A16)`, `CMD_BLOB_WORKER_FETCH (0x0A17)`, `CMD_BLOB_WORKER_SEED (0x0A18)`, `CMD_BLOB_WORKER_PROGRESS (0x0A19)`, `CMD_BLOB_WORKER_SOFT_UNLOAD (0x0A1A)`.
  * Full `.torrent` import/export streams via staged temp paths rather than `INLINE_PAYLOAD_CAP` (`64 KiB`).
* **Single-word CLI commands:** `srx blob import <path>`, `srx blob export <name> --out <file>`, `srx blob fetch <target> [--to-model]`, `srx blob seed <name>`, `srx blob status [--json]`, `srx blob stop <id>`, and `srx blob explain <name-or-uri>`.
* **Telemetry & audit:** Every RPC propagates `EXT_TAG_TRACE_CTX` (`0x0001`) across `srx -> srxd -> srx-blob -> CAS`. Every transfer appends an audit record to frozen 7-table `srx-audit.db` (`ext_jcs`) containing `dht_packets_sent`, `pex_peers_exchanged`, `lsd_packets_sent`, `ssrf_tracker_blocks`, `byzantine_pieces_dropped`, `egress_enforcement_mode`, and redacted tracker hostnames (`LinearSecretMatcher` strips `?passkey=` and bearer query tokens).

## Alternatives Considered

### Alternative 1: Full General-Purpose BitTorrent Client Across All Surfaces
* **Pros:** Covers general consumer downloads with native CLI, TUI, Desktop GUI, and Web torrent management.
* **Cons:** Expands `srx-ui` and `srx-web` with consumer download-manager chrome, exposes a broader untrusted network parser surface, and diverts engineering work away from ADE artifact workflows.
* **Reason for Rejection:** Rejected by author: expands scope into a consumer download manager outside Sharbh's developer-artifact and model-weight mission.

### Alternative 2: Clean-Room First-Party Pure-Rust BitTorrent Wire Engine (`Supersede`) in `v0.3.0`
* **Pros:** Total control over `#![forbid(unsafe_code)]`, native `BEP 52` peer-wire messages (`21`–`23`), socket-level IP-class filtering, and zero third-party `Apache-2.0` BitTorrent crate dependency.
* **Cons:** Requires implementing and DoS-hardening a full peer-wire, uTP, choking, endgame, tracker, and DHT state machine (`10k–25k` LOC) before `v0.3.0` ships.
* **Reason for Rejection:** Rejected by author: high implementation and security-maintenance cost for `v0.3.0`; retained strictly as an `ADR-0016` exit trigger if `librqbit` fails the pre-ADR `deny.toml` / dialer-hook gate or `BEP 52` timelines.

### Alternative 3: Immediate Vendored Fork of `librqbit` (`Apache-2.0`)
* **Pros:** Allows stripping unused HTTP/Tauri code and adding native `BEP 52` wire handling directly under `vendor/`.
* **Cons:** Creates immediate upstream merge debt before confirming whether published `librqbit 9.1.x` (`default-features = false`, `rust-tls`) already satisfies `deny.toml` and Sharbh's trait seams.
* **Reason for Rejection:** Rejected by author: unnecessary maintenance burden before testing upstream `librqbit` against `deny.toml` and `StorageFactory`/`peer_filter` hooks; retained as an `ADR-0016` fallback if the pre-ADR gate fails.

### Alternative 4: `iroh-blobs` + Verified HTTPS Default; Defer `librqbit` Behind Default-Off `--features bittorrent`
* **Pros:** Cuts default network parser and raw-socket attack surface by ~85%, avoids `librqbit` supply-chain risk in default builds, and covers most private team and HTTPS weight downloads.
* **Cons:** Removes out-of-the-box `.torrent`, `magnet:`, and legacy CI/NAS BitTorrent seedbox interoperability from default `v0.3.0` binaries.
* **Reason for Rejection:** Rejected by author: defers native `.torrent`/`magnet:` and standard CI/NAS BitTorrent seedbox interoperability; retained as the automatic fallback if the mandatory pre-ADR `librqbit` `deny.toml` and dialer-hook gate fails.

### Alternative 5: External `Interop` BitTorrent Client Edge
* **Pros:** Zero `librqbit` linkage or license audit surface inside Sharbh binaries; matches Sharbh's `Interop` pattern for `git` and `cvc5`.
* **Cons:** Forces users to install and configure third-party torrent clients that do not honor Sharbh's `EgressTier`, `Cedar`, post-DNS IP-class firewall, `F_NOCACHE`, or `ResourceLeaseBroker` contracts.
* **Reason for Rejection:** Rejected by author: relies on external user-installed BitTorrent clients without Sharbh's `EgressTier`, `Cedar`, or SSRF controls.

### Alternative 6: Switch Git Pointer Manifests from `.yaml` to `.toml`
* **Pros:** Zero new workspace crate (reuses `toml 0.8`), avoids YAML parser pitfalls (anchors, aliases, merge keys), and matches `.srx/config.toml`.
* **Cons:** Diverges from Sharbh's repository ledger preference for YAML over TOML/JSON ([AGENTS.md](../AGENTS.md) §3).
* **Reason for Rejection:** Rejected by author: Sharbh prefers YAML for repository data ledgers and human-readable manifests; mitigated by isolating a strict allowlisted pure-Rust YAML subset parser outside `#![no_std]` `srx-proto` and `srx-kernel` and signing RFC 8785 JCS bytes.

### Alternative 7: Raw `.torrent` Files (`<= 256 KiB`), Strict `<2 KiB` Single-Archive `.torrent`, or Magnet-Only Files in Git
* **Pros:** Raw `.torrent` and `.magnet` files open directly in external BitTorrent clients without CLI export.
* **Cons:** Raw hybrid or multi-file `.torrent` files bloat Git and omit `iroh` BLAKE3 and provenance fields; strict `<2 KiB` `.torrent` files break hybrid v1+v2 and multi-file datasets; `.magnet` files lack offline file lists and sizes.
* **Reason for Rejection:** Rejected by author: raw `.torrent` bloats Git and lacks `iroh`/provenance metadata; `<2 KiB` breaks hybrid v1+v2 and multi-file datasets; magnets lose offline metadata.

### Alternative 8: Host Torrent Worker in `v0.1.0` `srx-relay`, Add a 45th `srx-swarm` Crate, or Run In-Process Inside `srx-collab`
* **Pros:** Earlier `v0.1.0` model torrenting (via `srx-relay`), or simpler process topology (in-process inside `srx-collab`).
* **Cons:** Bloats the `<25 MiB` `v0.1.0` `srx-relay` binary with BitTorrent and CAS staging logic, breaks the frozen `44`-crate partition, or couples untrusted peer wire parsing to live `loro` CRDT and `webrtc-rs` A/V sessions.
* **Reason for Rejection:** Rejected by author: bloats `srx-relay`, breaks the `44`-crate partition, or couples untrusted peer parsing to live CRDT/A-V rooms.

### Alternative 9: Default Public Laptop Seeding or Permissive Autonomous Agent Magnet Fetches
* **Pros:** Maximizes public swarm reciprocity and lets AI agents pull external datasets without human steps.
* **Cons:** Drains laptop battery and upload bandwidth, triggers corporate IDS alerts, and opens prompt-injection tracker/DHT exfiltration channels.
* **Reason for Rejection:** Rejected by author: drains battery/bandwidth, triggers corporate IDS alerts, and opens prompt-injection tracker exfiltration.

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Zero `openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`, `option-ext`, or `MPL-2.0` transitive crates (`cargo deny check` gate).
  * Zero `BEP 5` DHT, `BEP 11` PEX, `BEP 14` LSD, UPnP, or `BEP 19` WebSeed packets on any `private=1` swarm (`AirgapLocal` and `LanVpnMesh`), verified in integration tests and logged in `srx-audit.db` (`ext_jcs`).
  * Every `FetchBlob` and `SeedBlob` action passes `Cedar` evaluation with zero default-permit escape under `AirgapLocal`, `Plan`, `Explore`, or untrusted cloned repositories.
  * Tracker query strings (`?passkey=`, bearer tokens) pass through `LinearSecretMatcher` redaction before reaching logs, CLI status output, or `srx-audit.db`.
* **Performance and `16 GiB` Resource Budgets:**
  * `srx-blob` idle RSS equals `0 MiB` (process absent when no transfer or `Wake-on-Want` seed runs).
  * Active `srx-blob` stays `<= 96 MiB` `VmRSS` with `16–32 MiB` explicit piece buffer and OS page-cache bypass (`F_NOCACHE` / `POSIX_FADV_DONTNEED`).
  * `soft_unload` checkpoints fast-resume and exits within `2 s` (`<= 5 s` hard reap cap), maintaining `0` OOM/Jetsam kills and `< 10 MiB/s` sustained swap-in during concurrent `cargo check` and resident `3B–4B Q4` local LLM operation.
  * Single-pass `SHA-256` Merkle + `BLAKE3` piece verification saturates gigabit LAN (`>= 100 MiB/s` on modern x86_64/ARM64 with SIMD) with zero full-file re-reads on `CMD_LLM_MODEL_IMPORT`.
* **Rollout, Compatibility, and Rollback:**
  * `srx-blob` compiles behind the `blob-swarm` feature gate inside `crates/srx-collab` (`v0.3.0`).
  * Pointer manifests enforce `schema_version: 1` (fail closed on unknown `schema_version > 1`).
  * CAS storage (`$XDG_DATA_HOME/srx/blobs/`) stays 100% engine-agnostic; `librqbit` fast-resume state under `$XDG_CACHE_HOME/srx/swarm/` is disposable and safe to delete on rollback or engine swap.
  * `srx-kernel.db` migrates cleanly from `user_version = 2` to `user_version = 3` (`no_promote`, `eviction_rank`, `disk_staging_bytes` on `resource_grants`; `blob_pins` with `hash_algo`).
  * **Rollback and ADR Exit Trigger:** If the mandatory pre-ADR `librqbit 9.1.x` gate fails `deny.toml` or lacks dialer/tracker IP-class enforcement, or if a critical CVE hits `librqbit`, disable the BitTorrent wire backend via `--no-default-features` / `[collab.blob] bittorrent_enabled = false` while keeping `iroh-blobs` private team swarms and verified CAS import/export active.

### Additional Resources

* [Sharbh Workspace Rules](../AGENTS.md)
* [Normative Collaboration Specification](../specs/collab.md)
* [Collaboration Feature Specification](../features/collaboration.md)
* [Local-First Hybrid LLM Inference Design](./inference.md) and [ADR-0011](../adr/0011-inference.md)
* [Sharbh Release Roadmap](./roadmap.md)
* [`rqbit` and `mtorrent` Dossier](../dossiers/rqbit-mtorrent/README.md)
* [BitTorrent Enhancement Proposals: BEP 5 (DHT), BEP 9 (ut_metadata), BEP 11 (PEX), BEP 14 (LSD), BEP 19 (WebSeed), BEP 27 (Private Torrents), BEP 47 (Padding/Attributes), BEP 52 (BitTorrent v2)](https://www.bittorrent.org/beps/bep_0052.html)

### Future Improvements

* **Native `BEP 52` peer-wire messages (`21`–`23`):** Enable pure-v2 external peer transfers once `ikatson/rqbit#546` lands or via a clean-room `BEP 52` peer-wire engine if upstream lags past `v0.4.0`.
* **Windows AppContainer network filtering:** Upgrade Windows `srx-blob` from `EgressEnforcement::BestEffort` (Job Object + in-process IP-class firewall) to kernel-level WFP / AppContainer egress rules.
* **Dedicated team seed anchor mode (`srx-blob --anchor`):** Provide an optional headless NAS/CI container profile for persistent `LanVpnMesh` pinning when developer laptops sleep.
* **Multi-file safetensors model indexing:** Extend `WeightCasStore` beyond single-file `.gguf` weights so multi-shard safetensors bundles promoted into general CAS bind directly to Phase 2 local inference engines.

## Detailed Implementation Plan

### Phase 0: Mandatory Pre-ADR Dependency and Hook Gate

Before locking `adr/0016-blobs.md` or wiring `librqbit` into `Cargo.toml`, run a throwaway Cargo check outside the main workspace verifying:

1. `librqbit` `9.1.x` with `default-features = false, features = ["rust-tls"]` resolves with zero banned transitive crates under [deny.toml](../deny.toml) (`openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`, `option-ext`, `axum`, `igd-next`, `webpki-roots < 0.26.11`).
2. Crate `LICENSE` files verify `Apache-2.0` despite GitHub API `NOASSERTION`, and `cargo deny check licenses bans advisories` exits `0`.
3. `StorageFactory`, `TorrentStorage::on_piece_completed`, `SessionOptions::dht = None`, `disable_local_service_discovery`, `blocklist`/`allowlist`, `SessionOptions::peer_filter`, and `ConnectionOptions::proxy_url` enforce post-DNS IP-class filtering for both peer and tracker connections.
4. Select the pure-Rust allowlisted YAML subset parser (or clean-room flat subset parser inside `crates/srx-collab`) passing `deny.toml` (`MIT`/`Apache-2.0`, zero `unsafe`).

If item 1, 2, or 3 fails, execute the `ADR-0016` fallback (vendored fork under `vendor/` or default-off `--features bittorrent` with `iroh-blobs` as the sole default transport).

### Target Files to Create/Modify

#### Protocol and Configuration (`srx-proto`, `srx-kernel`, `Cargo.toml`, `deny.toml`)

1. **[../crates/srx-proto/src/version.rs](../crates/srx-proto/src/version.rs)** (`Modify`)
   * **Type / Scope:** Wire protocol capability flags and RPC opcode table (`#![no_std]`).
   * **Proposed Changes:** Add `CapFlags::BLOB_SWARM_V1 = 1 << 18`, opcodes `CMD_BLOB_IMPORT (0x0A10)` through `CMD_BLOB_WORKER_SOFT_UNLOAD (0x0A1A)`, and `WORKER_ID_BLOB_SWARM_BYTES` so blob RPCs do not collide with `CapFlags::SWARM_V1` or `SWARM_*`.
2. **`../crates/srx-proto/src/blob.rs`** (`Create`) and **[../crates/srx-proto/src/lib.rs](../crates/srx-proto/src/lib.rs)** (`Modify`)
   * **Type / Scope:** `#![no_std]` postcard and serde DTOs (zero YAML crate).
   * **Proposed Changes:** Define `BlobPointerManifest`, `BlobDigests`, `BlobArtifactKind`, `BlobHints`, `BlobFetchRequest`, `BlobSeedRequest`, `StagedBlobReport`, `BlobStatusSnapshot`, `BlobExplainReport`, `BlobAuditCounters`, `EgressEnforcement`, and `BlobError` (including `PointerEquivocation`, `V2WirePeersUnsupported`, `PrivateFlagMissing`, `PointerTooLarge`, `PathAliasCollision`, `QuotaExceeded`, `SsrfBlocked`) with `#[serde(deny_unknown_fields)]`.
3. **[../crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs)** (`Modify`)
   * **Type / Scope:** Host `ResourceLeaseBroker` lease contract.
   * **Proposed Changes:** Extend `ResourceRequest` and `ResourceGrant` with `no_promote: bool`, `eviction_rank: u8`, and `disk_staging_bytes: u64`. Update pressure eviction ordering so `eviction_rank == 0` (`srx-blob`) yields before resident local LLMs at `Critical` pressure (`1536 MiB`).
4. **[../crates/srx-kernel/src/config.rs](../crates/srx-kernel/src/config.rs)** (`Modify`)
   * **Type / Scope:** Tighten-only configuration schema.
   * **Proposed Changes:** Add optional `[collab.blob]` fields to `PartialConfig` (`max_fetch_bytes`, `cas_quota_bytes`, `ring_buffer_bytes`, `max_concurrent_swarms`, `max_peers_per_swarm`, `public_inflight_upload_ratio`, `private_seed_idle_timeout_s`, `soft_unload_grace_ms`, `bittorrent_enabled`, and `UserGlobal`/`OrgMdm`-only `allowed_trackers`, `allowed_webseeds`, `vpn_cidrs`). Reject repo-local attempts to widen allowlists or raise caps.
5. **[../Cargo.toml](../Cargo.toml)** and **[../deny.toml](../deny.toml)** (`Modify`)
   * **Type / Scope:** Workspace membership (`v0.3.0`) and license/ban hygiene.
   * **Proposed Changes:** Register `crates/srx-collab` inside the frozen `44`-crate partition when `v0.3.0` opens, add pinned `iroh-blobs` and `librqbit` (`default-features = false`, `rust-tls`) workspace dependencies, and record verified `Apache-2.0` license clarity and `NOTICE` entries if required by `cargo deny`.

#### Authorization, Sandbox, and Storage (`srx-policy`, `srx-sandbox-sys`, `srx-store`, `srx-llm`)

6. **[../crates/srx-policy/schema/srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema)** (`Modify`)
   * **Type / Scope:** `Cedar` authorization schema.
   * **Proposed Changes:** Add `FetchBlob` and `SeedBlob` to the action union and add five `SecurityContext` booleans: `blobPointerCommittedAtHead`, `blobPointerSshsigVerified`, `blobPointerApprovedDigest`, `blobIsPublic`, and `blobTrackersAllowlisted`.
7. **[../crates/srx-policy/policies/baseline.cedar](../crates/srx-policy/policies/baseline.cedar)** (`Modify`)
   * **Type / Scope:** Fail-closed baseline policy invariants.
   * **Proposed Changes:** Wire `FetchBlob` and `SeedBlob` into `inv-3`, `inv-4`, `inv-5a-airgap-forbid-egress`, `inv-5`, `inv-8`, `inv-9`, and `inv-9b`. Add `inv-10a-blob-agent-trust`, `inv-10b-blob-public-gate`, and `inv-10c-blob-protected-pointer` (blocking untrusted agent writes to `.srx/blobs/**` regardless of taint state).
8. **[../crates/srx-policy/src/engine.rs](../crates/srx-policy/src/engine.rs)**, **[../crates/srx-policy/src/paths.rs](../crates/srx-policy/src/paths.rs)**, and **[../crates/srx-policy/src/secrets.rs](../crates/srx-policy/src/secrets.rs)** (`Modify`)
   * **Type / Scope:** Policy context builder, protected path matcher, and secret redactor.
   * **Proposed Changes:** Populate the five blob `SecurityContext` fields in `PolicyContext`, classify `.srx/blobs/**` as protected paths, and add tracker query-string (`?passkey=`, `?auth=`, `?token=`) redaction patterns to `LinearSecretMatcher`.
9. **[../crates/srx-sandbox-sys/src/process.rs](../crates/srx-sandbox-sys/src/process.rs)** and **[../crates/srx-sandbox-sys/src/sbpl.rs](../crates/srx-sandbox-sys/src/sbpl.rs)** (`Modify`)
   * **Type / Scope:** OS process confinement and I/O priority helpers.
   * **Proposed Changes:** Add `writable_dirs`, `allow_network_bind`, `allow_network_inbound`, and `allow_udp` to `JailPlan`. Update Seatbelt (`sbpl.rs`) to emit staging/cache-only write rules and explicit bind/inbound clauses. Add Linux `seccomp` UDP filtering and `POSIX_FADV_DONTNEED` / `IOPRIO_CLASS_IDLE` helpers, macOS `F_NOCACHE` / `IOPOL_THROTTLE` helpers, and Windows `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` Job Object assignment. Report `EgressEnforcement::Kernel` versus `BestEffort`.
10. **[../crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs)**, **[../crates/srx-store/src/kernel_db.rs](../crates/srx-store/src/kernel_db.rs)**, and **[../crates/srx-store/src/audit_db.rs](../crates/srx-store/src/audit_db.rs)** (`Modify`)
    * **Type / Scope:** SQLite schema migration (`user_version = 3`), lease broker fix, and audit persistence.
    * **Proposed Changes:** Migrate `srx-kernel.db` to `user_version = 3` adding `no_promote`, `eviction_rank`, and `disk_staging_bytes` columns on `resource_grants` and creating `blob_pins` (keyed by `(hash_algo, digest)` plus `manifest_root`, `file_idx`, `size_bytes`, `pinned_ns`, `active_lease_count`). Update `KernelStore::promote_aged_batch` to skip rows where `no_promote = 1`. Persist `BlobAuditCounters` in frozen 7-table `srx-audit.db` (`ext_jcs`).
11. **[../crates/srx-llm/src/cas.rs](../crates/srx-llm/src/cas.rs)** (`Modify`)
    * **Type / Scope:** `WeightCasStore` single-file `.gguf` ingest.
    * **Proposed Changes:** Add a same-mount atomic-move ingest path (`import_preverified_staged_model`) invoked by `srxd` via `CMD_LLM_MODEL_IMPORT` so verified staged `.gguf` files move into `WeightCasStore` (`chmod 0400`, `sidecar.json`) with zero double-read byte copies and zero Cargo dependency on `srx-collab`. Respect active `mmap` lease counters during GC.

#### Supervision, Worker Binary, and CLI (`srxd`, `srx-collab` / `srx-blob`, `srx`)

12. **[../crates/srxd/src/sup.rs](../crates/srxd/src/sup.rs)**, **[../crates/srxd/src/server.rs](../crates/srxd/src/server.rs)**, and **[../crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)** (`Modify`)
    * **Type / Scope:** Daemon RPC router, worker supervisor, quota ledger, and atomic CAS promoter (zero `rustls`/`iroh`/`librqbit`).
    * **Proposed Changes:** Handle `CMD_BLOB_*` (`0x0A10..=0x0A1A`) with `EXT_TAG_TRACE_CTX` propagation; enforce `Cedar`, `BlobFetchBytesCap`, concurrent-fetch deduplication, disk headroom reservation (`total_bytes + 4 GiB`), startup orphan-staging GC, runtime `EgressTier`-tightening aborts, and 5-in-60-s crash quarantine (`WORKER_ID_BLOB_SWARM_BYTES`). Spawn `srx-blob` inside `JailPlan` over framed `stdin`/`stdout` pipes, throttle/evict on `OSC 133` / `Elevated` / `Critical` pressure (`2 s` grace, `<= 5 s` reap), perform zero-network final digest verification + `chmod 0400` + atomic `rename()` into general CAS or `CMD_LLM_MODEL_IMPORT`, and write redacted audit entries.
13. **`../crates/srx-collab/Cargo.toml`** (`Create`)
    * **Type / Scope:** `v0.3.0` collaboration crate manifest with feature-gated `srx-blob` binary.
    * **Proposed Changes:** Declare `[[bin]] name = "srx-blob"`, `path = "src/bin/srx_blob.rs"`, `required-features = ["blob-swarm"]`, isolating `librqbit` (`default-features = false`, `rust-tls`) and `iroh-blobs` behind `blob-swarm` so `srx-collab` library and CRDT/A-V code stay decoupled.
14. **`../crates/srx-collab/src/blob/mod.rs`**, **`manifest.rs`**, **`bep52.rs`**, **`storage.rs`**, **`firewall.rs`**, **`iroh_swarm.rs`**, **`rqbit_swarm.rs`**, **`wake.rs`**, and **`../crates/srx-collab/src/bin/srx_blob.rs`** (`Create`)
    * **Type / Scope:** Pure-Rust `#![forbid(unsafe_code)]` `BlobSwarm` implementation and sandboxed worker binary.
    * **Proposed Changes:**
      * `manifest.rs`: Strict `<= 4 KiB` YAML subset parser/serializer, RFC 8785 JCS canonicalization, `SSHSIG` verification (`ssh-key 0.6.7`), and `schema_version` checks.
      * `bep52.rs`: Bounded bencode parser (`ut_metadata <= 16 MiB`, depth `<= 32`, `file_count <= 10_000`, `16 KiB..=64 MiB` power-of-2 piece length), `16 KiB` `SHA-256` Merkle tree builder/verifier, deterministic `.torrent` reconstruction, and 3-OS path aliasing validator (APFS/NTFS case + NFC/NFD, trailing dots/spaces, NTFS ADS `:`, `BEP 47` strip).
      * `storage.rs`: `SharbhStorageFactory` and `SharbhTorrentStorage` mapping flat staging slots (`<cas_root>/.staging/<nonce>/<file_idx>.part`) with `F_NOCACHE`/`POSIX_FADV_DONTNEED`, `24 MiB` ring buffer, GGUF piece-0 pre-check, single-pass multi-hash verification (`on_piece_completed`), and read-only virtual `0400` CAS FD projection (synthesizing `.pad/` zeroes) for seeding.
      * `firewall.rs`: Post-DNS tier-symmetric IP-class filter (`AirgapLocal`, `LanVpnMesh`, `InternetRelay`) wired into `peer_filter`, `blocklist`/`allowlist`, and loopback tracker/WebSeed proxy with redirect re-validation and `ssrf_tracker_blocks` accounting.
      * `iroh_swarm.rs` & `wake.rs`: Authenticated `iroh-blobs` transfer adapter, room-scoped `< 4 KiB` CAS Bloom filter, and rate-limited (`4 req/min/peer`) `Wake-on-Want` `BlobWant` handler.
      * `rqbit_swarm.rs`: `librqbit` session adapter hard-disabling `dht`, `disable_local_service_discovery`, PEX, UPnP, and WebSeeds per tier; enforcing `V2WirePeersUnsupported` upfront on pure-v2 peer-only manifests and leech-then-stop (`ratio <= 1.0`) on public swarms.
      * `bin/srx_blob.rs`: Framed `stdin`/`stdout` worker main loop handling `CMD_BLOB_WORKER_FETCH`, `CMD_BLOB_WORKER_SEED` (`--seed-oneshot`), progress/audit reporting, and `2 s` `CMD_BLOB_WORKER_SOFT_UNLOAD` fast-resume checkpointing under `$XDG_CACHE_HOME/srx/swarm/`.
15. **[../crates/srx/src/main.rs](../crates/srx/src/main.rs)** and **[../crates/srx/src/report.rs](../crates/srx/src/report.rs)** (`Modify`)
    * **Type / Scope:** Single-word CLI subcommands and JSON/human output renderers.
    * **Proposed Changes:** Add `srx blob import|export|fetch|seed|status|stop|explain` (with `--private`, `--to-model`, `--seed`, `--out`, `--json`) talking to `srxd` over `CMD_BLOB_*` (`0x0A10..=0x0A16`), plus `HumanConfirmProof` size/tracker prompts and `anchor_count == 0` warnings.

#### Documentation, ADR, Specifications, and Glossary Reconciliation

16. **[./blobs.md](./blobs.md)** (`Create`) and **[./README.md](./README.md)** (`Modify`)
    * **Type / Scope:** Finalized design document and design index entry.
    * **Proposed Changes:** Publish this design to `design/blobs.md` (avoiding collision with `design/swarm.md`) and register it in `design/README.md`.
17. **`../adr/0016-blobs.md`** (`Create`) and **[../adr/README.md](../adr/README.md)** (`Modify`)
    * **Type / Scope:** Architecture Decision Record locking Option A split-transport, pre-ADR `librqbit` gate, fork/defer exit triggers, and `srx-blob` binary isolation.
    * **Proposed Changes:** Write `ADR-0016` following [ADR-0011](../adr/0011-inference.md) structure and sync `adr/README.md`.
18. **[../specs/collab.md](../specs/collab.md)**, **[../specs/README.md](../specs/README.md)**, **[../features/collaboration.md](../features/collaboration.md)**, **[../features/freeze.md](../features/freeze.md)**, **[./roadmap.md](./roadmap.md)**, **[../dossiers/rqbit-mtorrent/README.md](../dossiers/rqbit-mtorrent/README.md)**, and **[../.srx/ste-glossary.toml](../.srx/ste-glossary.toml)** (`Modify`)
    * **Type / Scope:** Cross-spec reconciliation and STE-100 glossary sync.
    * **Proposed Changes:** Replace `<2048`-byte `.torrent` rules with `<= 4 KiB` `.srx/blobs/<name>.yaml`; drop stale `mtorrent` mentions; reconcile `BEP 14` hard-disabled on all `private=1` swarms; align `2 s` `soft_unload`; fix mis-cited `ADR-0005` -> `ADR-0016` in `rqbit-mtorrent` dossier; register `.srx/blobs/<name>.yaml` in `specs/README.md` §6; update `features/freeze.md` (`FF-105`, §11 binaries, §12 cut anti-features) and `design/roadmap.md` crate/`user_version` counts; add missing STE-100 Technical Names (`WeightCasStore`, `EgressTier`, `BEP 5`, `BEP 9`, `BEP 11`, `BEP 14`, `BEP 19`, `BEP 27`, `BEP 47`, `BEP 52`, `btmh`, `btih`, `DHT`, `PEX`, `LSD`, `WebSeed`, `ut_metadata`, `QUIC`, `BLAKE3`, `SHA-256`, `Wake-on-Want`) to `.srx/ste-glossary.toml`; standardize IEC `KiB`/`MiB`/`GiB`.

### Verification Plan

* **Phase 0 Dependency & Hygiene Gate:**
  * Run `cargo deny check licenses bans advisories` on the pre-ADR `librqbit` + `iroh-blobs` + YAML subset dependency graph.
  * Run `cargo tree -p srxd --no-default-features` and assert zero `rustls`, `iroh`, `librqbit`, `openssl-sys`, `aws-lc-rs`, or `option-ext` edges.
  * Run `cargo tree -p srx-proto` and assert `#![no_std]` with zero YAML crate.
* **Compilation and Static Analysis:**
  * Run `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` (confirming `#![forbid(unsafe_code)]`, zero `unwrap()`/`expect()`, and zero `await_holding_lock`).
  * Build `srx-blob` independently via `cargo build -p srx-collab --bin srx-blob --features blob-swarm`.
* **Unit and Property Tests (`cargo test`):**
  * `bep52` & `manifest`: `proptest` round-trips for `16 KiB` `SHA-256` Merkle trees, deterministic `.torrent` reconstruction, YAML subset rejection of anchors/aliases/merge keys/duplicate keys/`> 4 KiB`, RFC 8785 JCS `SSHSIG` stability, bencode depth/size bombs, and 3-OS path aliasing vectors (APFS NFC/NFD, NTFS reserved names, ADS `:`, `BEP 47` symlinks).
  * `srx-policy`: Exhaustive matrix tests verifying `FetchBlob`/`SeedBlob` deny under `AirgapLocal`, `Plan`, `Explore`, `TrustRank::RepoUnverified` without `SSHSIG`/`ApprovalReceipt`, arbitrary agent `magnet:`, and agent writes to `.srx/blobs/**`.
  * `srx-store` & `srx-kernel`: Verify `promote_aged_batch` never promotes `no_promote = true` grants past `30 s`, `Eviction Rank 0` evicts before LLM leases, and `user_version = 2 -> 3` migration is idempotent.
* **Integration, Security, and `16 GiB` Coexistence Gates:**
  * `COL-02`: Load private manifest missing `private: true` or `> 4 KiB` -> rejected; assert `dht_packets_sent == 0`, `pex_peers_exchanged == 0`, and `lsd_packets_sent == 0` under both `AirgapLocal` and `LanVpnMesh`.
  * `CLB-04`: Inject Byzantine piece over `librqbit` and mismatched `iroh` vs `btmh` digest -> verify immediate piece rejection on `on_piece_completed` and `PointerEquivocation` abort.
  * Pure-v2 fail-closed test: Feed `btmh`-only `.torrent` without `iroh` peers or allowlisted WebSeeds -> immediate `V2WirePeersUnsupported`.
  * SSRF test: Malicious local test tracker returning HTTP 302 to `127.0.0.1:8080` and `169.254.169.254` and peer list with RFC 1918 IPs under `InternetRelay` -> all blocked, `ssrf_tracker_blocks > 0`.
  * `Wake-on-Want` + `WeightCasStore` test: End-to-end two-peer `LanVpnMesh` transfer proving `0 MiB` idle RSS before/after, `0400` CAS permissions, same-mount atomic `CMD_LLM_MODEL_IMPORT` with zero full-file copy, and `?passkey=` redacted in `srx-audit.db`.
  * `16 GiB` build coexistence soak: Run multi-GiB staged write with `F_NOCACHE` alongside simulated `OSC 133` build + `Elevated`/`Critical` pressure -> assert `soft_unload` exits in `<= 2 s`, forced reap `<= 5 s`, `0` OOM/Jetsam kills, and `< 10 MiB/s` sustained swap-in.
* **Documentation and Workspace Checks:**
  * Run `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate`.

---

*Drafted with EGM*
