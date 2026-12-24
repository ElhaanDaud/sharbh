# Sharbh Identity and Multi-Surface Zero-Knowledge Sync

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.1`
* **Status:** Draft
* **Date:** `2026-12-24`
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.2.0`–`v0.4.0` (proposed `adr/0024-identity.md`; amends [ADR-0002](../adr/0002-crdt.md), [ADR-0010](../adr/0010-pqc.md), and [ADR-0014](../adr/0014-platforms.md))
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Core Principles](../principles/README.md) | [Dedicated Platforms](./platforms.md) | [Business Model](./business.md) | [Settings Matrix](./settings.md) | [Compute Mesh](./mesh.md) | [Collaboration Spec](../specs/collab.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Protocol Spec](../specs/proto.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [ADR-0022](../adr/0022-mesh.md)

---

## Overview

Developers use Sharbh across Desktop, Mobile, Tablet, and TV surfaces, and they need one verifiable identity to sync preferences and workspace state across those devices. At the same time, Sharbh requires `AirgapLocal` zero-account startup (`P-08`), zero entitlement gates (`ADR-0020`), and zero pre-GA hosted SaaS operations ([business.md](./business.md)).

This design defines **Sharbh Identity (`srx-id`)** through an **80/20 peer-to-peer (P2P)-first architecture** for `v0.2.0`–`v0.4.0`. Every user starts with a local, self-certifying cryptographic root identity (`SrxId`) backed by `Ed25519` and `ADR-0010` post-quantum cryptography (`X-Wing` and `id-MLDSA65-Ed25519-SHA512`). That root adopts the host's existing `NodeID` as a signed subkey with zero server dependency.

Cross-device sync runs over existing `srx-collab` (`CrdtStore`, `iroh`, Merkle `iroh-blobs`) and self-hosted `srx-relay` (`BlindMailbox`, blind-TLS TCP/443). Synced state splits across five cryptographically isolated zero-knowledge vaults (**Appearance & Wallboard**, **Workspace**, **Security Policy**, **Secrets**, and **History & Memory**) with strict Personal vs. Enterprise multi-profile isolation under `OrgMdm`. Human-readable identity discovery uses decentralized `did:key`, `did:web` (`/.well-known/srx-id/`), and GitHub/Sigstore attestations. Enterprise IdP federation uses a stateless external OIDC/JWKS claim verifier (`Interop` per [openauth](../dossiers/openauth/README.md)) mapped into `Cedar` principals. A dedicated `SharbhDev/id` repository, custom OIDC Provider, and hosted `id.sharbh.dev` stay deferred behind a post-GA ADR trigger.

---

## The Problem

Six concrete architectural, security, and operational barriers block cross-surface identity and preference sync today:

1. **No cross-device identity or preference sync exists across surfaces:**
   Today `srx-collab` pairs devices directly to one host `srxd` via `PeerIdentity` and `PairingTicket`, and `ui-state.v1.json` stays machine-local. Developers who switch laptops, open a tablet, or mount an office TV wallboard cannot carry themes, layouts, workspace bookmarks, or verified identity across machines without manual dotfile copying.
2. **A central hosted IAM breaks `P-08`, `ADR-0019`, and solo-maintainer economics:**
   Building a 5th sibling repository (`SharbhDev/id`) with a custom OIDC Provider, central `@handle` registry, and hosted `id.sharbh.dev` breaks `ADR-0019`'s `4`-submodule allowlist (`crates/srx-xtask/src/validate.rs`) and collides with the Six-Origin matrix ([platforms.md](./platforms.md)). Syncing active CRDT deltas every `10 s` for `10,000` free users across `3` devices generates `~864M` writes/month (`~$3,888/mo` in R2 Class A ops alone—`9x` the `<$5k/yr` Phase-1 infra budget in [business.md](./business.md)), before DDoS, free encrypted-dropbox abuse, handle squatting, GDPR controller liability, and 24/7 auth uptime SLAs.
3. **License and C-library bans disqualify standard Rust IAM crates:**
   [deny.toml](../deny.toml) excludes `webauthn-rs*` (`MPL-2.0`), `samael/xmlsec` (C `openssl`, `xmlsec1`, `libxml2`), `reqwest`, and `aws-lc-rs`. Native SAML 2.0 XML-DSig parsing also introduces severe XML Signature Wrapping and XXE vulnerability risk inside a solo-maintained codebase.
4. **Mutable handles and static vault keys fail under compromise:**
   Keying `Cedar`, `Sharbh Hub` manifests, `srx-audit.db`, or `SSHSIG` COBs on mutable `@handle` strings lets a compromised directory server swap keys silently (`ADR-0014` collision). Using one static subkey across devices breaks post-compromise security (PCS) after device revocation (`INV-SURF-08`), and OS-cloud-synced Passkeys (iCloud or Google) break zero-knowledge custody while failing on headless Linux/SSH hosts.
5. **Naive CRDT sync breaks `Cedar` confinement, `srx-kernel.db` FKs, and `P-03` consent:**
   Merging `UserGlobal` `Cedar` policies or `trusted_repos` through `loro` can synthesize unsafe rules or drop `forbid` clauses. Semantic tighten-only equivalence on arbitrary `Cedar` policies requires `cedar-policy-symcc` plus external `cvc5`, which is banned from `srxd`/`srx-policy` (`ADR-0007`) and absent on mobile. Replicating `srx-kernel.db` SQLite tables row-by-row breaks `PRAGMA foreign_keys = ON`, exceeds `< 40 MiB` `srx-collab` idle RSS, resurrects `HolisticCheckpoint` reverts (`CLB-01`), and enables cross-device stored prompt injection if synced `memory_facts` keep elevated `TrustRank`.
6. **Workspace walls, schema freezes, and terminology collisions constrain client placement:**
   Root [Cargo.toml](../Cargo.toml) is frozen at `44` crates. `srxd`, `srx-kernel`, `srx-store`, and `srx-proto` ban HTTP, TLS, `iroh`, and `argon2` (`K-INV-15`). `crates/srx-mobile` freezes `SRX_MOBILE_ABI_VERSION = 1` (`11` closed `MobileRequest` variants). `crates/srx-policy/schema/srx.cedarschema` defines bare `entity User;` with zero `Org`/`Team` parents, and `inv-6-tv-kiosk-wallboard-only` blocks TV peers from every action except `ReadWallboard`. Existing CLI commands (`srx auth`) and `Tier 0–3` labels already belong to LLM provider pools and sandbox/verify tiers (`P-15`).

---

## Goals

### Phase 0 (`v0.1.0` — Baseline Preservation)

* Add zero runtime bloat, zero new crates, and zero breaking changes to `SRX_MOBILE_ABI_VERSION = 1`, `srx-audit.db` (`7` tables, `14` triggers), `ADR-0019` (`4` submodules), or the Six-Origin matrix ([platforms.md](./platforms.md)).

### Phase 1A (`v0.2.0` — Local `SrxId`, Recovery Kit, Static Discovery, and Desktop Snapshot Sync)

* **Self-certifying root identity:** Generate an immutable `SrxId` (`BLAKE3` commitment over genesis `Ed25519` + `ADR-0010` PQC root keys) in `AirgapLocal` with zero accounts. Adopt the host's existing `NodeID` via mutual cross-signature so paired `srx-pty`, `paired_devices`, and Git COBs stay intact, with reversible `srx id unlink`.
* **Asymmetric offline Recovery Kit:** Publish an asymmetric PQC public key (`PK_rec`) inside the signed `IdLog` and keep `SK_rec` offline on paper or metal with `< 32 B` `SRX-RK1-` armor registered in `LinearSecretMatcher` (`K-INV-12`). Re-wrap rotated epoch keys to surviving devices plus static `PK_rec` so the printed Recovery Kit survives unlimited device revocations.
* **Decentralized discovery:** Publish verifiable identity documents via `did:key`, `did:web` (`/.well-known/srx-id/`), and GitHub/Sigstore `(issuer, subject)` attestations with client-side TOFU pinning.
* **Five cryptographically disjoint zero-knowledge vaults (desktop pairwise snapshot sync over `srx-relay`):**
  * **Appearance & Wallboard** (default on when paired): non-executable UI preferences (theme, font, layout, keymap preset) plus `TvSanitizedView` status feeds; zero `[aliases]`.
  * **Workspace** (default on when paired): pinned repo bookmarks, untrusted-origin prompt templates, and advisory skill/plugin catalog bookmarks (each device still enforces local `TUF`/`DSSE` and `ADR-0015` `PluginApprovalCard`).
  * **Security Policy** (opt-in): signed whole-document Proposal Log (`UserGlobal` `Cedar` rules, `trusted_repos`, `[aliases]`, `llm.providers.*` endpoints); auto-apply only a closed syntactic monotonic subset with an anti-lockout cushion; stage every relaxation pending explicit local `P-03` `ApprovalReceipt`, clamped by `OrgMdm`.
  * **Secrets** (strictly opt-in): static BYOK API key values only (zero rotating OAuth refresh tokens); unwrap just-in-time inside isolated `srx-proxy` with `ZeroizeOnDrop`; never enter `srxd` or `srx-collab` RAM.
  * **History & Memory** (strictly opt-in): `StreamingSecretScrubber`-scrubbed (`K-INV-12`) session metadata and memory summaries with inbound `memory_facts` demoted to `TrustRank::UntrustedExternal`.
* **Per-profile isolation and non-rewindable storage:** Store identity, vault epochs, and revocations in a dedicated per-profile SQLite DB (`$XDG_DATA_HOME/srx/profiles/<profile_id>/srx-identity.db`, `0600`) insulated from `HolisticCheckpoint` reverts. Run one isolated `srxd` + `srx-proxy` + OS keyring namespace (`srx:<profile_id>:*`) per profile (`0 MiB` idle when dormant) with machine-wide `OrgMdm` clamping (`allow_personal_profile = false` default on managed hosts).
* **Non-colliding namespaces and CLI:** Reserve `srx id <...>` CLI namespace, `design/identity.md`, `adr/0024-identity.md`, `CapFlags::IDENTITY_V1 = 1 << 26`, `EXT_TAG_IDENTITY_CTX = 0x0006`, `SpanBucket::IdentitySync = 9`, `rpc_kind` `0x0D70..=0x0D8F`, `Cedar` `inv-16a..inv-16e`, `FF-217..=FF-222`, and `AuditCategory::IdentityEvent`.

### Phase 1B (`v0.3.0` — Incremental `CrdtStore`, Merkle Blobs, and Mobile/Tablet/TV Sync)

* Replicate **Appearance & Wallboard** and **Workspace** incrementally via `srx-collab`'s `CrdtStore` trait (`LocalCrdtStore` / `loro`) within the `< 40 MiB` idle RSS cap and `CLB-10` anti-bomb ceilings.
* Replicate **History & Memory** immutable `sessions`, `session_nodes`, and `payload_cas` as content-addressed Merkle chunks over `iroh-blobs` with lazy fetch and topological FK materialization.
* Ship coordinated `SRX_MOBILE_ABI_VERSION = 2` (aligned with `ADR-0018`) for Mobile, Tablet, and read-only QR/code-paired TV sync, separating **TV Kiosk Enrollment** (6-char code + QR, Org/Team Wallboard vs. Personal Kiosk) from **Action Step-Up QR** (`INV-SURF-10`).

### Phase 1C (`v0.4.0` — PQC Epoch Wrapping, Blind Mailboxes, and Stateless OIDC Claim Verifier)

* Upgrade epoch DEK distribution to `mls-rs` + `X-Wing` hybrid PQC wrapping (`srx-pqc-sys`) with `min_envelope_version = 2` (`TOFU` downgrade lock) and blind offline mailboxes plus padded cold encrypted shallow snapshots for `> 14 d` dormant catch-up.
* Add a stateless external OIDC/JWKS claim verifier (`~300 LOC`, pure-Rust `hyper 1.x` + `rustls` + `ring` + `ed25519-dalek`, `RFC 8628` Device Flow for SSH `srx-tui`) in `srx-cluster` and post-GA `SharbhDev/gateway`, mapping verified `(iss, sub, groups)` claims into depth `<= 2` `Cedar` principals (`Srx::User in [Srx::Team, Srx::Org]`, `Srx::Team in [Srx::Org]`).

### Post-GA Deferral Trigger (Dedicated ADR Required)

* Evaluate a standalone `Apache-2.0` `SharbhDev/id` repository and hosted `id.sharbh.dev` (7th isolated origin, `ADR-0019` `5`-submodule amendment) only after GA adoption, a dedicated P&L brief, SRE staffing, GDPR controller readiness, hard free-tier byte/rate caps, lowercase ASCII handles, and permanent handle tombstoning pass formal ADR review.

---

## Non-Goals

* **No 5th sibling repository (`SharbhDev/id`), custom OIDC Provider ("Sign in with Sharbh"), central `@handle` registry, or hosted `id.sharbh.dev`** during `v0.2.0`–`v0.4.0`.
* **No native SAML 2.0 XML-DSig parser** in v1 (legacy SAML-only enterprises front Sharbh with an external OIDC bridge as `Interop`).
* **No `webauthn-rs` (`MPL-2.0`), `openssl-sys`, `aws-lc-rs`, or `reqwest`** linkage anywhere in Sharbh or sibling repositories.
* **No classic long-lived Personal Access Tokens (PATs)** or third-party OAuth App marketplace.
* **No syncing rotating OAuth refresh tokens** inside the Secrets Vault (each device completes its own OAuth grant to avoid Refresh Reuse Detection lockouts).
* **No CRDT merging of `UserGlobal` `Cedar` policies or `trusted_repos`**, and no in-sync `cvc5` SMT calls inside `srxd` or `srx-policy`.
* **No row-level `loro` replication of `srx-kernel.db` SQLite tables**.
* **No cloud-synced OS Passkeys (iCloud or Google) as sole vault KEKs**, and no mandatory Shamir quorum UX for individual developers.
* **No 45th crate** inside root [Cargo.toml](../Cargo.toml), no HTTP/TLS/`iroh`/`argon2` inside `srxd` (`K-INV-15`), and no breaking changes to `SRX_MOBILE_ABI_VERSION = 1` in Phase 1A (`v0.2.0`).

---

## Glossary of Key Terms

* **`SrxId`:** Immutable self-certifying principal identifier derived as a `BLAKE3` commitment over genesis root keys (`srx:id:<blake3>`).
* **`IdLog`:** User-signed, append-only, hash-chained key-continuity and device-attestation log binding `SrxId` to device keys, `PK_rec`, and optional `did:web` petnames.
* **`PK_rec` / `SK_rec`:** Asymmetric post-quantum-hybrid (`X-Wing`) Recovery Kit keypair. `PK_rec` stays public in `IdLog` so surviving devices re-wrap rotated vault epochs without reprinting the offline `SK_rec` kit.
* **Vault Names (Replacing Colliding `Tier 0–3` Labels):**
  * **Appearance & Wallboard:** Non-executable visual/ergonomic preferences plus `TvSanitizedView` status feeds (TV-readable).
  * **Workspace:** Pinned repo bookmarks, untrusted-origin prompt templates, and advisory skill/plugin catalog lists.
  * **Security Policy:** Signed whole-document Proposal Log for `UserGlobal` `Cedar` rules, `trusted_repos`, `[aliases]`, and `llm.providers.*` endpoints.
  * **Secrets:** Strictly opt-in zero-knowledge vault holding static BYOK API key values only, unwrapped just-in-time inside `srx-proxy`.
  * **History & Memory:** Strictly opt-in `StreamingSecretScrubber`-scrubbed session chunks (`iroh-blobs`) and `TrustRank`-demoted `memory_facts`.
* **Syntactic Tighten-Only Subset:** Closed set of Security Policy mutations safe to auto-apply without `cvc5`: additive pure `forbid` rules, additive `@advice("require_approval")` annotations, `trusted_repos` removals, and scalar `AutonomyMode`/`SandboxTier`/`EgressTier` tightenings protected by an anti-lockout cushion.
* **`ConfigLayer::OrgSynced`:** Profile-scoped precedence tier for BYOD Enterprise profiles sitting above `TrustedRepoHead` and strictly below host-wide `OrgMdm`, inert in Personal profiles.
* **Causal Revocation Frontier (`CLB-03`):** Hash-chained logical revocation point enforced without trusting peer wall clocks.

---

## Open Questions

Two bounded coordination items remain open before implementation:

* **Question 1 — `SRX_MOBILE_ABI_VERSION = 2` coordination with `ADR-0018`:** Should Phase 1B (`v0.3.0`) bundle mobile identity vault RPCs and `ADR-0018` mobile proximity RPCs into one coordinated `SRX_MOBILE_ABI_VERSION = 2` release, or keep Phase 1B mobile identity strictly inside additive `ext_bytes` TLV envelopes on ABI v1?
* **Question 2 — Optional Shamir quorum crate selection for Enterprise admins:** Between `vsss-rs` and `sharks` (both `MIT OR Apache-2.0`), which passes constant-time GF(256) audit (zero table-lookup cache timing) and `ZeroizeOnDrop` verification for optional advanced/Enterprise recovery splits?

---

## Critical User Journeys (CUJs)

### CUJ 1: Zero-Account Start, Opt-In `SrxId`, and Offline Recovery Kit

* **Given:** A developer runs Sharbh locally in `AirgapLocal` with existing `NodeID`, live `srx-pty` sessions, `paired_devices`, and Git COBs.
* **When:** The developer runs `srx id init` to create a local `SrxId`, cross-signs the existing `NodeID`, and exports a printable Recovery Kit (`SRX-RK1-` armor).
* **Then:**
  * Existing `NodeID`, `profile_hash`, live `srx-pty` shims, paired devices, and Git COB signatures continue to work with zero re-pairing.
  * Sharbh stays in `AirgapLocal` with zero outbound network calls and zero account registration.
  * Running `srx id unlink` detaches back to plain local mode with zero loss of `srx-kernel.db`, `srx-audit.db`, or Git state.

### CUJ 2: Multi-Surface Pairing and Read-Only TV Wallboard Enrollment

* **Given:** A user owns a Desktop workstation, a Mobile phone, a Tablet, and a shared office TV running `srx-ui --kiosk-tv` (or `srx-web?mode=tv`).
* **When:** The user pairs the phone and tablet through the unified "Add Device" flow, then links the TV by scanning the TV's 6-character code + QR (or running `srx id link-tv ABCD-1234` from CLI) under an explicit **Org/Team Wallboard** or **Personal Kiosk** scope.
* **Then:**
  * Desktop, Mobile, and Tablet sync **Appearance & Wallboard** and **Workspace** vaults automatically, and sync opt-in **Secrets** / **History & Memory** only on hardware/biometric-trusted devices.
  * The TV receives a read-only display key scoped strictly to **Appearance & Wallboard** (`TvSanitizedView` status feeds and display theme only; zero `[aliases]`, zero Secrets, zero Security Policy, zero History).
  * TV enrollment UI stays visually distinct from **Action Step-Up QR** cards (`INV-SURF-10`) and shows a visible owner badge with one-tap remote revoke.

### CUJ 3: Second-Laptop Pending Security Policy Relaxation and `OrgMdm` Clamp

* **Given:** A user adds two `trusted_repos`, one custom LLM `base_url`, and one new pure `forbid` rule on Laptop A, then opens Laptop B (which has an active `OrgMdm` policy).
* **When:** Laptop B receives the signed **Security Policy** proposal log over `iroh` / `srx-relay`.
* **Then:**
  * The additive pure `forbid` rule auto-applies immediately (within the syntactic tighten-only subset and anti-lockout cushion).
  * The two `trusted_repos` additions and custom `base_url` stage silently with zero startup modal storm, showing one calm status badge (`"3 security changes from Laptop-A awaiting review"`).
  * Opening `srx id policy review` (or hitting a matching blocked action inline) shows plain-English diffs (`Source Device`, `Timestamp`, `What Relaxes`, `OrgMdm` clamp status) and requires an explicit local `P-03` `ApprovalReceipt`, with explicit `[Apply on this device]` vs. `[Revoke everywhere]` actions.
  * `srx config show --defaults` displays exact provenance (`user-synced`, `user-synced (pending approval)`, `device-local`, `org-mdm (clamped)`).

### CUJ 4: Lost-Phone Atomic Revocation, PCS Epoch Rotation, and Key Rotation Checklist

* **Given:** A user loses a Mobile phone that held active `iroh` pairing and opt-in **Secrets** vault access (`epoch = 4`).
* **When:** The user triggers one-click revoke or runs `srx id device revoke <device-id>` on Desktop.
* **Then:**
  * Online `srxd` daemons drop the phone's `iroh` streams within `<= 1 s` (`INV-SURF-08`) and record an immutable revocation entry in `srx-identity.db` plus `AuditCategory::IdentityEvent` in `srx-audit.db`.
  * Affected vaults rotate to `epoch = 5`, re-wrapping fresh DEKs strictly to surviving devices plus static `PK_rec` (the user does not need to reprint the offline Recovery Kit), and publish a fresh encrypted shallow snapshot.
  * Sharbh immediately displays a **Provider Key Rotation Checklist** listing every static BYOK API key readable at `epoch <= 4` so the user rotates upstream provider keys without a false sense of security.

### CUJ 5: Personal vs. Enterprise Multi-Profile Isolation and External OIDC Federation

* **Given:** An engineer works on personal OSS repositories and corporate repositories on one BYOD laptop, and the enterprise operates Okta/Entra OIDC plus `OrgMdm`.
* **When:** The engineer opens a corporate repository mapped to the Enterprise profile via directory auto-binding (`UserGlobal`/`OrgMdm`) and authenticates to `srx-cluster` or `Sharbh Gateway` using corporate OIDC (`RFC 8628` Device Flow over SSH `srx-tui` or loopback PKCE on desktop).
* **Then:**
  * Personal and Enterprise profiles run in separate `srxd` + `srx-proxy` processes, separate `srx-identity.db` files, and separate OS keyring namespaces (`srx:<profile_id>:*`), with mandatory text + icon Profile Pills (`INV-SURF-13`).
  * Verified OIDC `(iss, sub, groups)` claims map into depth `<= 2` `Cedar` principals (`Srx::User in [Srx::Team, Srx::Org]`) pinned strictly to the `OrgMdm`-authorized issuer; personal profiles cannot open `OrgMdm`-protected corporate repo roots.
  * On corporate offboarding, revoking SSO locks and offers one-click local purge of Enterprise vaults without touching Personal vaults or keys.

---

## Technical Plan (Architecture)

### 1. System Topology and Crate Ownership (Zero 45th Crate, `K-INV-15` Preserved)

All client identity and vault logic lives inside the existing frozen `44`-crate workspace. `srxd`, `srx-kernel`, `srx-store`, and `srx-proto` keep zero HTTP, TLS, `iroh`, `argon2`, or WebAuthn crates.

```mermaid
flowchart LR
    Surfaces["Desktop / TUI / CLI / Web / Mobile / TV"] -->|"srx-proto RPC (0x0D70..=0x0D8F)"| Daemon["srxd (Per-Profile Process, under 50 MiB)"]
    Daemon --> IdDb["srx-identity.db (0600, Non-Rewindable)"]
    Daemon --> Policy["srx-policy (Cedar Depth max 2 + Syntactic Diff)"]
    Daemon --> Audit["srx-audit.db (Frozen v1 + IdentityEvent)"]
    Daemon -->|"IPC + JIT Handle"| Proxy["srx-proxy (External OIDC/JWKS + Secret Unwrap + Argon2id Helper)"]
    Daemon -->|"IPC (Zero Secrets)"| Collab["srx-collab (CrdtStore + Single iroh::Endpoint + Merkle Blobs)"]
    Collab --> Relay["srx-relay (BlindMailbox + Blind-TLS TCP/443)"]
    Proxy --> Discovery["did:key / did:web /.well-known/srx-id/"]
    Proxy --> IdP["External IdPs (OIDC/JWKS Only, No SAML XML)"]
```

| Existing Crate | Responsibility in `srx-id` | Wall / Constraint Preserved |
| :--- | :--- | :--- |
| `srx-proto` | `#![no_std]` DTOs (`SrxId`, `IdLogEntry`, `DeviceCert`, `VaultId`, `VaultEpochHeader`, `PolicyProposal`, `OidcClaimsDto`), `CapFlags::IDENTITY_V1`, `EXT_TAG_IDENTITY_CTX`, `SpanBucket::IdentitySync`, `rpc_kind` `0x0D70..=0x0D8F`, RFC 8785 JCS golden vectors | Zero HTTP/TLS/`iroh`/`std` |
| `srx-pqc-sys` | Excluded `-fno-lto` archive (`ADR-0010`) providing `X-Wing` and `id-MLDSA65-Ed25519-SHA512` cold-path primitives | Non-LTO external static archive |
| `srx-policy` | `srx.cedarschema` (`Org`, `Team`, `User`, `SyncVault`), `build_entities` parent hydration, `inv-16a..inv-16e`, `inv-6` TV read exemption, syntactic tighten-only policy diff, `SRX-RK1-`/`SRX-SH1-` armor in `LinearSecretMatcher` | Zero `cvc5`, zero `OPA`, zero HTTP |
| `srx-kernel` + `srx-store` + `srxd` | Per-profile `srx-identity.db` lifecycle, `ConfigLayer::OrgSynced`, `IdentitySyncConfig` (`toml_to_jcs`), `AuditCategory::IdentityEvent`, `PendingApproval` staging, `InboxEvent`, `DaemonStatus::pending_identity_approvals`, profile-scoped UDS (`sun_path <= 104 B`) | Zero HTTP/TLS/`iroh`/`argon2`; `srxd` `< 50 MiB` RSS; `srx-audit.db` stays `v1` |
| `srx-sandbox` (`--features proxy` + `kdf.rs` + `broker.rs`) | Outbound HTTPS for `did:web` and external OIDC/JWKS (`hyper 1.x` + `rustls` + `ring` + SSRF DNS pinning), `RFC 8628` Device Flow, disposable `Argon2id` KDF (`<= 128 MiB` peak, zeroized on exit), JIT static BYOK secret unwrap (`ZeroizeOnDrop`), OS keyring namespacing (`srx:<profile_id>:*`) | Zero `reqwest`, zero `openssl-sys`, zero `aws-lc-rs` |
| `srx-collab` + `srx-relay` | `CrdtStore` incremental sync for Appearance & Workspace (`CLB-10` caps), scrubbed Merkle `iroh-blobs` for History & Memory, signed snapshot sync for Security Policy and Secrets, `BlindMailbox`, single host `iroh::Endpoint` (`ADR-0016`) | `#![forbid(unsafe_code)]`; `< 40 MiB` idle RSS; zero plaintext Secrets in `LocalCrdtStore` |
| `srx-cluster` + `SharbhDev/gateway` | Stateless external OIDC/JWKS claim verifier (`~300 LOC`, `v0.4.0` / post-GA) mapping `(iss, sub, groups)` into verified `Cedar` principals | Zero custom OIDC Provider; zero SAML XML |
| `srx`, `srx-kit`, `srx-ui`, `srx-tui`, `srx-web`, `srx-mobile` | `srx id` CLI, `srx doctor --identity`, batched approval drawer, Text+Icon Profile Pills (`INV-SURF-13`), TV Kiosk Enrollment (`6`-char code + QR), `SRX_MOBILE_ABI_VERSION = 1` preserved in Phase 1A (`v2` in Phase 1B) | Zero Tier 2 keys in `srx-web` JS/WASM memory (`INV-SURF-06`) |

### 2. Cryptographic Identity, `IdLog`, and Recovery Kit Design

* **Self-Certifying Root (`SrxId`):**
  * Genesis generates a `256`-bit root seed expanded via `SHAKE256` / `HKDF-SHA3` into classical `Ed25519` and cold-path `ADR-0010` PQC keys (`id-MLDSA65-Ed25519-SHA512` public key `1,984 B`, signature `3,405 B`).
  * `SrxId = BLAKE3("srx:id:v1" || genesis_ed25519_pk || genesis_mldsa65_pk)`. All `Cedar` principals (`Srx::User::"srx:id:<hex>"`), `srx-audit.db` actors, and COB verifiers bind strictly to `SrxId`—never to mutable `@handle` strings.
* **Existing `NodeID` Adoption (Non-Breaking Migration):**
  * `srx id init` keeps the host's existing Ed25519 `NodeID` and `profile_hash` unchanged.
  * It emits a mutual cross-signature (`RootKey` signs `DeviceCert { sr_id, node_id, profile_id, surface_kind, vault_mask, supported_vault_fmts, issued_seq }` and `NodeID` signs `BindIntent`), preserving live `srx-pty` `ReconnectSecret`, `paired_devices`, and `refs/sharbh/peers/<node_id>/cob`.
  * `srx id unlink` removes the binding and reverts cleanly to standalone local mode without deleting `srx-kernel.db`, `srx-audit.db`, or Git state.
* **Append-Only Signed `IdLog`:**
  * Hash-chained entries: `Genesis`, `DeviceAdd`, `DeviceRevoke`, `RecoveryKeySet`, `PetnameBind`, `OrgAttestationRef`.
  * Every entry carries `(prev_entry_hash, seq, causal_frontier, signer_pk, sig)`. Clients validate monotonic chain integrity independent of peer wall clocks (`CLB-03`) and fail closed (`KeyEquivocationDetected`) on conflicting forks without valid prior-key signatures.
* **Cold-Path PQC vs. Hot-Path Compact Crypto:**
  * Cold path (`IdLog`, Recovery Kit, Vault Epoch DEK wraps): `id-MLDSA65-Ed25519-SHA512` + `X-Wing` (`srx-pqc-sys`; Phase 1A uses `X25519` interim wrap if `srx-pqc-sys` lacks encap/decap/AEAD symbols, upgrading to `X-Wing` with `min_envelope_version = 2` in Phase 1C).
  * Hot path (QR `PairingTicket`, `EncryptedPushBox <= 2,600 B`, per-op `SSHSIG`): `48 B` `BLAKE3` XOF commitments and delegated `Ed25519` / `P-256` keys.
* **Asymmetric Recovery Kit (`PK_rec` / `SK_rec`):**
  * Offline `SK_rec` stays formatted with `< 32 B` `SRX-RK1-` ASCII armor (and optional Enterprise/advanced Shamir shares with `SRX-SH1-` armor carrying `(version, root_key_id, generation, threshold_m, share_index, commitment_sha256)`).
  * Both armor prefixes register in `srx-policy::LinearSecretMatcher` (`K-INV-12`) and `paths.rs` so secrets cannot leak into prompts, Git commits, or diagnostics.
  * When a device is revoked, surviving devices rotate affected vault DEKs to `vault_epoch + 1` and re-wrap to surviving devices **plus static `PK_rec`**. The offline Recovery Kit survives unlimited device additions and revocations without reprinting.
  * **Explicit Identity vs. Vault Recovery separation:** Losing all devices and `SK_rec` permanently forfeits old E2EE vault contents; if the user linked a `did:web` or GitHub attestation, they can publish a fresh genesis `SrxId` with explicit peer equivocation warnings.

### 3. Five Cryptographically Disjoint Vaults and Sync Engines

Each vault uses an independent random `256`-bit DEK rotated on a monotonic `vault_epoch: u64` (`ChaCha20-Poly1305` / `AES-256-GCM` AEAD with associated data binding `(profile_id, vault_id, vault_epoch, vault_fmt_ver)`). Devices only receive DEK wraps for vaults permitted by their `DeviceCert.vault_mask` and `SurfaceKind`.

| Vault ID | User-Facing Name | Sync Engine | Default State | Allowed Surfaces | Decrypt Location | Special Guardrails |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | **Appearance & Wallboard** | `CrdtStore` (`srx:vault:display:v1`) | On (when paired) | Desktop, Mobile, Tablet, **TV** | Surface UI | `TvSanitizedView` filter only; zero `[aliases]`; respects `StyleConfig::org_mdm_locked*` |
| `1` | **Workspace** | `CrdtStore` (`srx:vault:workspace:v1`) | On (when paired) | Desktop, Mobile, Tablet | Surface UI | Advisory catalog bookmarks only; local `TUF`/`DSSE` + `PluginApprovalCard` still required |
| `2` | **Security Policy** | Signed Whole-Document Snapshot Log (NO CRDT merge) | Opt-in | Desktop, Mobile, Tablet | `srx-policy` materializer | Syntactic tighten-only auto-apply + anti-lockout cushion; relaxations stage for `P-03` `ApprovalReceipt`; clamped by `OrgMdm` / `OrgSynced` |
| `3` | **Secrets** | Signed AEAD Per-Secret Padded Envelopes (NO CRDT merge) | Strictly opt-in | Hardware/biometric Desktop, Mobile, Tablet only (never TV) | **`srx-proxy` JIT only** (`ZeroizeOnDrop`) | Static BYOK API keys only; zero rotating OAuth refresh tokens; zero `base_url` (lives in Security Policy); revocation emits Provider Key Rotation Checklist |
| `4` | **History & Memory** | Content-Addressed Merkle Chunks (`iroh-blobs`) + Topological FK Materializer | Strictly opt-in | Hardware/biometric Desktop, Mobile, Tablet only (never TV) | `srx-store` / `srx-index` | Pre-sync `StreamingSecretScrubber` (`K-INV-12`); `memory_facts` demoted to `TrustRank::UntrustedExternal`; `HolisticCheckpoint` emits compensating tombstones (`CLB-01`) |

* **Closed Syntactic Tighten-Only Subset (Security Policy Vault):**
  * **Auto-apply (zero `cvc5` on sync hot path):** (a) newly added pure `forbid` policies (never edits or deletions of existing `forbid`s), (b) newly added `@advice("require_approval")` on unchanged `permit`s, (c) removals from `trusted_repos` or `pinnedAllowlist`, (d) scalar tightenings on `AutonomyMode`, `SandboxTier`, or `EgressTier`.
  * **Anti-lockout cushion:** Auto-applied synced rules can never deny `Srx::User` local inspection, `srx id policy revert`, or `srx config show --defaults`.
  * **Staged for local human `ApprovalReceipt` (`P-03`):** Every `permit` addition/edit, every `forbid` deletion/edit, every `@advice` removal, every `trusted_repos` addition, every `[aliases]` addition/edit (`K-INV-13`), and every `llm.providers.*` / `base_url` / `hub.*` / `mcp.endpoints` / `collab.relay_urls` change.
* **Offline Catch-Up (`> 14 d`):**
  * Pair live `iroh` deltas and `14 d` `srx-relay` `BlindMailbox` messages with periodic power-of-2-padded encrypted shallow snapshots (`CrdtStore::export_shallow_snapshot`) written to user-configured dumb storage (self-hosted `srx-relay`, private Git repo, S3/R2, or WebDAV). A waking peer validates the `IdLog` hash chain, unwraps its current `vault_epoch` DEK, loads the latest snapshot, and reconciles local unpushed deltas cleanly.
* **Version Skew (`N-1` / `N-4`):**
  * Advertise `supported_vault_fmts` in every `DeviceCert`. Vault format upgrades require fleet readiness or explicit operator opt-in listing excluded legacy devices. Push notifications stay strictly `<= 2,600 B` containing only opaque pointers `(box_id, vault_id, vault_epoch)` so `srx-mobile-nse` (`<= 12 MiB` RAM) never loads full certs or diffs.

### 4. Decentralized Discovery and Stateless External OIDC/JWKS Verifier

* **`did:key` and `did:web` Discovery:**
  * `did:key` derives directly from the genesis public key with zero network lookups.
  * `did:web` resolves `https://<domain>/.well-known/srx-id/<handle>.json` (through `srx-proxy` with SSRF IP pinning, `<= 5` redirects, and `AirgapLocal` block), returning the signed `IdLog` head, `SrxId`, `Ed25519` key, and optional `id-MLDSA65-Ed25519-SHA512` key.
  * Clients pin `handle -> SrxId` (TOFU) and fail closed with an explicit mismatch warning if a domain serves a different `SrxId` without a signed rotation chain.
  * GitHub/Sigstore attestations bind `(issuer, subject)` to `SrxId` as secondary discovery evidence—never as key-rotation or vault-decryption authority.
* **Stateless External OIDC/JWKS Verifier (`v0.4.0` `srx-cluster` & Post-GA `SharbhDev/gateway`):**
  * Pure-Rust `~300 LOC` verifier over `hyper 1.x` + `rustls` + `ring` + `ed25519-dalek`.
  * Supports Authorization Code + PKCE loopback (desktop) and `RFC 8628` Device Authorization Grant (headless SSH `srx-tui`).
  * Dual-key JWKS rotation cache (`publish >= 24 h` pre-sign, retain `>= max_token_ttl`, pinned offline-cacheable fallback).
  * Maps verified `(iss, sub, groups)` JWT claims strictly from `OrgMdm`-pinned issuers into depth `<= 2` `Cedar` entities (`Srx::User in [Srx::Team, Srx::Org]`, `Srx::Team in [Srx::Org]`), avoiding nested-team SMT timeouts in `cvc5`.
  * Offline grace TTL defaults to `24 h` fail-closed on privileged org actions while preserving solo `AirgapLocal` coding (`P-08`).

### 5. Multi-Profile Isolation, `Cedar` Invariants, and Non-Rewindable Storage

* **Physical Process & Storage Separation:**
  * Each profile owns `$XDG_DATA_HOME/srx/profiles/<profile_id>/srx-identity.db` (`0600`, `O_NOFOLLOW`), its own `srxd` + `srx-proxy` pair (dormant profiles exit to `0 MiB` RSS), its own UDS directory (`sun_path <= 104 B`, `FF-013`), its own `ui-state.v1.json`, `srx-index.db`, and OS keyring namespace (`srx:<profile_id>:*`).
  * Only immutable SHA-256-verified `WeightCasStore` blobs (`0400`) share across profiles, coordinated by a small cross-profile VRAM/RAM lease counter.
  * Directory-to-profile auto-binding lives strictly in `UserGlobal`/`OrgMdm` (never repo `.srx/config.toml`). Every surface renders a text + icon Profile Pill (`INV-SURF-13`).
* **`ConfigLayer` Integration:**
  * `BuiltIn (0) < UserGlobal (1) < TrustedRepoHead (2) < Cli (3) < OrgSynced (3.5, Enterprise-profile-only) < OrgMdm (4, host-wide)`.
  * Repository `.srx/config.toml` rejects any `[id.*]` or `[sync.*]` keys with `KernelError::ConfigWeakenDenied`.
  * On corporate-managed hosts, `OrgMdm` defaults to `id.allow_personal_profile = false` (or enforces `enterprise_repo_roots` / `enterprise_git_remotes` partitioning when BYOD Personal profiles are allowed).
  * Enterprise SSO offboarding triggers a local lock + one-click purge of the Enterprise profile directory and keyring namespace with zero effect on Personal profiles.
* **Non-Rewindable `srx-identity.db` Tables (`0600`):**
  * `identity_root` (`srx_id`, `genesis_ed25519_pk`, `genesis_mldsa65_pk`, `pk_rec`, `min_envelope_version`, `created_ns`)
  * `id_log_entries` (`seq PRIMARY KEY`, `entry_hash`, `prev_entry_hash`, `kind`, `payload_jcs`, `sig`, append-only `BEFORE UPDATE/DELETE` `ABORT` triggers)
  * `device_certs` (`node_id PRIMARY KEY`, `srx_id`, `surface_kind`, `vault_mask`, `supported_vault_fmts`, `revoked_at_seq`)
  * `vault_epochs` (`vault_id PRIMARY KEY`, `current_epoch`, `envelope_version`, `dek_wrap_blob`, `last_head_hash`, `updated_ns`)
  * `pending_policy_proposals` (`proposal_id PRIMARY KEY`, `source_node_id`, `vault_epoch`, `summary_text`, `payload_jcs`, `org_mdm_clamped`, `status`)
  * `consumed_identity_receipts` (`receipt_id PRIMARY KEY`, `action_digest`, `consumed_ns`, append-only `ABORT` triggers)
  * `secret_rotation_ledger` (`secret_slot PRIMARY KEY`, `max_exposed_epoch`, `rotation_recommended`, `revoked_device_label`)
  * `srx-audit.db` remains frozen at `user_version = 1` (`7` tables, `14` triggers), appending only `AuditCategory::IdentityEvent`.
* **`Cedar` Extensions (`crates/srx-policy`):**
  * Schema adds `entity Org;`, `entity Team in [Org];`, `entity SyncVault = { vaultId: String, vaultKind: String };`, optional parents `entity User in [Team, Org];`, and actions `SyncVaultRead`, `SyncVaultWrite`, `ApplyPolicyDelta`, `BindIdentity`.
  * `CedarPolicyEngine::build_entities` hydrates `Org`/`Team` parent UIDs strictly from verified signed attestations or `OrgMdm`.
  * `inv-6-tv-kiosk-wallboard-only` adds read-only `SyncVaultRead` strictly when `resource.vaultKind == "AppearanceWallboard"` (hard-denying Workspace, Security Policy, Secrets, and History on `TvKiosk`).
  * New invariants `inv-16a..inv-16e`:
    * `inv-16a`: Forbid `SyncVaultRead`/`SyncVaultWrite` for `Secrets` or `HistoryMemory` without `hardwareBiometricVerified` and non-`TvKiosk` surface.
    * `inv-16b`: Forbid `ApplyPolicyDelta` relaxations without explicit local `humanApproved` (`ApprovalReceipt`).
    * `inv-16c`: Forbid any `SyncVault*` network call when `context.axes.egressTier == "AirgapLocal"`.
    * `inv-16d`: Forbid untrusted repository origins from invoking `BindIdentity` or modifying `[id.*]`/`[sync.*]`.
    * `inv-16e`: Require `OrgMdm`-pinned issuer match for `Srx::Org`/`Srx::Team` membership claims.

### 6. Observability, 3 AM Debuggability, and Wire Reservations

* **Non-Colliding Reservations (Clear of [morph.md](./morph.md), [mesh.md](./mesh.md), and [benchmarks.md](./benchmarks.md)):**
  * `CapFlags::IDENTITY_V1 = 1 << 26`
  * `EXT_TAG_IDENTITY_CTX = 0x0006`
  * `SpanBucket::IdentitySync = 9`
  * `rpc_kind` `0x0D70..=0x0D8F` (`CMD_ID_INIT`, `CMD_ID_STATUS`, `CMD_ID_UNLINK`, `CMD_ID_DEVICE_LIST`, `CMD_ID_DEVICE_REVOKE`, `CMD_ID_LINK_TV`, `CMD_ID_VAULT_ENABLE`, `CMD_ID_VAULT_SYNC`, `CMD_ID_POLICY_REVIEW`, `CMD_ID_POLICY_DECIDE`, `CMD_ID_RECOVERY_EXPORT`, `CMD_ID_ROTATION_CHECKLIST`, `CMD_ID_PROFILE_SWITCH`, `CMD_ID_PROFILE_PURGE`, `CMD_ID_OIDC_LOGIN`)
  * `AuditCategory::IdentityEvent`
  * `FF-217..=FF-222` in [features/freeze.md](../features/freeze.md)
* **Zero-Secret Telemetry & Diagnostics:**
  * `AdeSpanEvent` (`SpanBucket::IdentitySync`) emits only `vault_id`, `profile_hash_prefix` (`8` hex), `key_epoch`, `envelope_version`, `sync_transport` (`iroh` | `relay443` | `mailbox` | `airgap_queued`), and typed `failure_code` (`AeadTagMismatch`, `EpochRollbackRejected`, `DowngradeRejected`, `OrgMdmBlocked`, `PendingHumanApproval`, `KeyEquivocationDetected`, `CrlStale`, `TokenExpired`)—zero keys, emails, handles, or prompts.
  * `DaemonStatus` exposes `pending_identity_approvals: u32`, `identity_sync_state`, and `active_profile_hash`.
  * `srx doctor --identity` (`--json` / `--sarif`) and `srx id sync --explain` report root-key custody, `min_envelope_version`, `OrgMdm` clamps, and exact syntactic reasons why each Security Policy proposal auto-applied or staged.
  * All `srx id` errors follow a 3-part ASD-STE100 format (`<= 25` words per sentence): `[What failed] + [Why] + [Exact next command or action]`.

---

## Alternatives Considered

### Alternative A: Standalone `SharbhDev/id`, Custom OIDC Provider, and Hosted `id.sharbh.dev` in `v0.2.0`–`v0.4.0`

* **Pros:** Delivers a single GitHub-like `@handle` namespace, native "Sign in with Sharbh" across future web surfaces, and a first-party hosted identity service.
* **Cons:** Breaks `ADR-0019`'s `4`-submodule allowlist and the Six-Origin matrix ([platforms.md](./platforms.md)); duplicates `dossiers/openauth` (`Interop` stateless OIDC verifier); adds five high-liability IAM systems to a solo-maintained `0.0.1` codebase; drives `~$3,888/mo` in R2 Class A write ops at `10,000` free users (`9x` the `<$5k/yr` Phase-1 infra budget in [business.md](./business.md)), plus handle-squatting moderation, GDPR controller liability, and 24/7 auth uptime SLAs.
* **Reason for Rejection:** Deferred by author: adopted the 80/20 P2P-first path (`srx-collab`/`srx-relay`, `did:key`/`did:web`, stateless external OIDC/JWKS verifier) for `v0.2.0`–`v0.4.0`, reserving `SharbhDev/id` and hosted `id.sharbh.dev` for a post-GA ADR trigger with P&L, SRE, GDPR, and quota gates.

### Alternative B: Hosted-First Mandatory IAM Before `v0.1.0` GA

* **Pros:** Simplifies onboarding UX to a single cloud login flow familiar from hosted SaaS IDEs.
* **Cons:** Breaks `P-08` (`AirgapLocal` zero-account startup), breaks `design/business.md` zero-Year-1-SaaS boundaries, and blocks air-gapped enterprise pilots.
* **Reason for Rejection:** Rejected by author: violates `P-08` and pre-GA zero-SaaS rules.

### Alternative C: Enterprise-Only IAM Inside Private `SharbhDev/sharbh-enterprise`

* **Pros:** Limits IAM support burden strictly to paying regulated enterprises with dedicated procurement contracts.
* **Cons:** Excludes individual open-source developers who need opt-in cross-surface preference sync and verifiable identity across Desktop, Mobile, Tablet, and TV.
* **Reason for Rejection:** Rejected by author: individual developers must retain opt-in multi-surface identity and sync inside the `Apache-2.0` core.

### Alternative D: Flat Single-Key or Two-Vault E2EE Profile

* **Pros:** Simpler key-derivation code and fewer DEK rotation envelopes during device revocation.
* **Cons:** Exposes Secrets and Security Policy data to shared office TVs or lower-trust companion surfaces, and forces disruptive re-enrollment whenever a TV kiosk is retired.
* **Reason for Rejection:** Rejected by author: five cryptographically disjoint vaults keep TV kiosks strictly incapable of decrypting Workspace, Security Policy, Secrets, or History data.

### Alternative E: Auto-Applying All Signed `UserGlobal` Policy Deltas

* **Pros:** Eliminates pending approval review prompts on secondary laptops.
* **Cons:** Allows one compromised device to silently weaken sandboxes, disable egress guards, add `trusted_repos`, or redirect `llm.providers.*.base_url` across every paired workstation (`P-02` and `P-03` violation).
* **Reason for Rejection:** Rejected by author: only the closed syntactic tighten-only subset auto-applies (with an anti-lockout cushion); every relaxation stages pending an explicit local `P-03` `ApprovalReceipt`.

### Alternative F: Server-Escrowed Vault Key Recovery

* **Pros:** Allows instant vault decryption after OIDC or email login even when all devices and offline Recovery Kits are lost.
* **Cons:** Eliminates zero-knowledge confidentiality and turns Sharbh into a high-value credential custody target subject to breach and subpoena exposure.
* **Reason for Rejection:** Rejected by author: vault recovery uses an offline asymmetric `PK_rec` / `SK_rec` Recovery Kit (with optional Enterprise Shamir quorum splits) that keeps server custody at zero.

### Alternative G: Native SAML 2.0 XML-DSig, `webauthn-rs`, Classic PATs, and OAuth App Marketplace in v1

* **Pros:** Matches legacy enterprise SAML checklists and classic GitHub token workflows out of the box.
* **Cons:** `webauthn-rs*` is `MPL-2.0` (banned by `deny.toml`); `samael/xmlsec` binds C `openssl`/`xmlsec1`/`libxml2` (banned by `deny.toml` and `P-01`); hand-rolled XML-DSig/C14N invites XSW/XXE CVEs; classic long-lived PATs increase credential leak blast radius.
* **Reason for Rejection:** Rejected by author and cold-context Goldfish review: v1 uses pure-Rust OIDC/JWKS (`hyper 1.x` + `rustls` + `ring` + `ed25519-dalek`) with short-lived scoped tokens only. Legacy SAML-only enterprises front Sharbh with their existing OIDC bridge (`Interop`).

### Alternative H: In-Sync `cvc5` SMT Subsumption Checks for Arbitrary `Cedar` Policies

* **Pros:** Decides semantic tighten-only equivalence across arbitrary `Cedar` `permit`/`forbid` rewrites.
* **Cons:** `cvc5` is banned from `srxd` and `srx-policy` (`ADR-0007`), absent on mobile/tablet/web and minimal solo laptops, and exceeds `srxd`'s `< 50 MiB` idle RSS budget.
* **Reason for Rejection:** Rejected during Goldfish review (`egm-design`, `egm-implementation-readiness`, `egm-zoom-out`): replaced by the closed syntactic tighten-only subset plus local `ApprovalReceipt`; `cedar-policy-symcc` + `cvc5` stays in offline/CI `VerifyLane::Lane1`.

### Alternative I: Monolithic `loro` CRDT Replication Over `srx-kernel.db` SQLite Tables

* **Pros:** Reuses one CRDT store for every synced vault and session table.
* **Cons:** Breaks `PRAGMA foreign_keys = ON` on out-of-order rows, violates `srx-collab`'s `< 40 MiB` idle RSS cap, triggers tombstone bloat on multi-month histories, and resurrects reverted `HolisticCheckpoint` rows (`CLB-01`).
* **Reason for Rejection:** Rejected during Goldfish review (`egm-implementation-readiness`, `egm-design`): **History & Memory** syncs as scrubbed content-addressed Merkle chunks (`iroh-blobs`) with topological FK materialization, and **Security Policy** / **Secrets** use signed whole-document snapshots and padded per-secret envelopes.

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Zero bearer secrets or plaintext Recovery Kits in `srxd` RAM, `srx-collab` RAM, `srx-audit.db`, logs, or telemetry (`K-INV-12`).
  * Metadata visibility disclosure: `srx-relay` blind mailboxes hide vault plaintext but still observe IP addresses, timing, and bucketed ciphertext sizes; mitigate with power-of-2 bucket padding (`4 KiB` / `64 KiB`) and keep vault IDs and device labels inside authenticated ciphertext.
  * Strict zero-egress guarantee under `EgressTier::AirgapLocal` (`inv-16c`), verified by `srx doctor --airgap`.
  * Disallow `openssl-sys`, `aws-lc-rs`, `reqwest`, `webauthn-rs*`, and `samael/xmlsec` across all feature flags (`cargo deny check --all-features`).
* **Performance and Resource Budgets:**
  * `srxd`: `< 50 MiB` idle RSS per active profile; `0 MiB` idle RSS for dormant profiles.
  * `srx-collab`: `< 40 MiB` idle RSS; `CLB-10` caps enforced (`512 KiB` frame, `16:1` expansion ratio, `10,000` ops, `<= 256` docs).
  * `srx-sandbox` (`kdf.rs`): `Argon2id` capped at `<= 128 MiB` peak inside disposable zeroized helper (`max_concurrent_kdf = 2`).
  * `srx-mobile-nse`: `<= 12 MiB` RAM cap; `EncryptedPushBox <= 2,600 B` (opaque pointers only).
  * Revocation stream drop: `<= 1 s` on all online `srxd` daemons (`INV-SURF-08`).
* **Rollout, Skew, and Rollback:**
  * Keep `SRX_MOBILE_ABI_VERSION = 1` unchanged in Phase 1A (`v0.2.0`); coordinate `v2` in Phase 1B (`v0.3.0`).
  * Advertise `supported_vault_fmts` in every `DeviceCert` to prevent unilateral desktop upgrades from locking out `N-4` mobile/tablet/TV clients.
  * `srx id unlink` detaches any host back to standalone `AirgapLocal` mode with zero loss of `srx-kernel.db`, `srx-audit.db`, or Git state.
  * `srx-audit.db` remains permanently frozen at `user_version = 1` (`7` tables, `14` triggers).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces depth `<= 2` Org/Team RBAC, `inv-6` TV isolation, and `inv-16a..inv-16e`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Capability isolation keeps static BYOK credentials inside `srx-proxy` and out of `srxd` and `srx-collab`. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | Local-first software principles anchor zero-account `SrxId` ownership and offline-first sync. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | `Eg-walker` grounds incremental `CrdtStore` replication for Appearance & Wallboard and Workspace vaults. |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `adopt` | [transport](../research/transport.md) | `MLS` guides Phase 1C (`v0.4.0`) epoch-rotated DEK distribution with forward secrecy and PCS. |

---

## Additional Resources

* [ADR-0002: CRDT Engine](../adr/0002-crdt.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [ADR-0010: Track A PQC Trust Plane](../adr/0010-pqc.md)
* [ADR-0014: Dedicated Platforms, Signed Hub, and Aggregator Interop](../adr/0014-platforms.md)
* [ADR-0017: Zero-RF Air-Gap Operation](../adr/0017-airgap.md)
* [ADR-0018: Orthogonal BLE 5 Proximity Mesh](../adr/0018-proximity.md)
* [ADR-0019: Sole Apache-2.0 Licensing and Sovereignty](../adr/0019-licensing.md)
* [ADR-0020: Commercial Boundary and Zero-Entitlement Open Core](../adr/0020-commercial.md)
* [ADR-0022: P2P Compute and Inference Mesh](../adr/0022-mesh.md)
* [OpenAuth Dossier](../dossiers/openauth/README.md) (`Interop` IAM verdict)
* [Radicle Dossier](../dossiers/radicle/README.md) (`did:key` precedent)
* [Age Dossier](../dossiers/age/README.md) (`BSD-3-Clause` key export precedent)

---

## Future Improvements

* **Post-GA `SharbhDev/id` and Hosted `id.sharbh.dev`:** Trigger a dedicated ADR only after GA demand, P&L sign-off, SRE staffing, GDPR controller readiness, hard free-tier quotas (Appearance `<= 256 KiB`, Workspace `<= 2 MiB`, Secrets `<= 512 KiB`, Policy/History metadata `<= 10 MiB`, `<= 1 sync/min`, `7–14 d` mailbox TTL), lowercase ASCII handles, and permanent handle tombstoning are approved.
* **Enterprise Shamir Quorum Recovery:** Gate behind constant-time GF(256) audit of `vsss-rs` or `sharks` (`MIT OR Apache-2.0`) plus `ZeroizeOnDrop` verification (Open Question 2).
* **Cross-Profile Read-Only Base Preference Inheritance:** Opt-in one-way copy of non-sensitive editor/CVD accessibility settings from Personal into Enterprise profiles, clamped by `OrgMdm`.
* **Key Transparency Witness Gossip:** Add lightweight multi-witness Merkle consistency checks for `did:web` petnames when community adoption warrants equivocation gossip.

---

## Detailed Implementation Plan

### Workstream 0: Supply-Chain Hygiene and Feature Gates (Phase 1A Pre-Flight)

#### 1. `../deny.toml` (`Modify`)

* **Type / Scope:** Supply-chain policy configuration
* **Proposed Changes:** Add explicit bans for `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto` (`MPL-2.0`), and `samael` (`openssl`/`xmlsec1`/`libxml2`). Add feature-scoped CI checks confirming zero `reqwest`, `openssl-sys`, or `aws-lc-rs` under any new identity or OIDC feature flag.
* **Why:** Prevents accidental `P-01` license or C-library regressions across Sharbh and sibling repositories.

### Workstream 1: Protocol DTOs, `Cedar` Schema, and Secret Armor (Phase 1A, `v0.2.0`)

#### 2. `../crates/srx-proto/src/version.rs`, `../crates/srx-proto/src/surfaces.rs`, `../crates/srx-proto/src/lib.rs`, and `../crates/srx-proto/src/identity.rs` (`Modify` / `Create`)

* **Type / Scope:** `#![no_std]` wire contracts and namespace reservations
* **Proposed Changes:** Reserve `CapFlags::IDENTITY_V1 = 1 << 26`, `EXT_TAG_IDENTITY_CTX = 0x0006`, `SpanBucket::IdentitySync = 9`, and `rpc_kind` `0x0D70..=0x0D8F` (`CMD_ID_INIT`, `CMD_ID_STATUS`, `CMD_ID_UNLINK`, `CMD_ID_DEVICE_LIST`, `CMD_ID_DEVICE_REVOKE`, `CMD_ID_LINK_TV`, `CMD_ID_VAULT_ENABLE`, `CMD_ID_VAULT_SYNC`, `CMD_ID_POLICY_REVIEW`, `CMD_ID_POLICY_DECIDE`, `CMD_ID_RECOVERY_EXPORT`, `CMD_ID_ROTATION_CHECKLIST`, `CMD_ID_PROFILE_SWITCH`, `CMD_ID_PROFILE_PURGE`, `CMD_ID_OIDC_LOGIN`). Create `identity.rs` with `#[serde(deny_unknown_fields)]` DTOs: `SrxId`, `IdLogEntry`, `IdLogKind`, `DeviceCert`, `BindIntent`, `VaultKind` (`AppearanceWallboard`, `Workspace`, `SecurityPolicy`, `Secrets`, `HistoryMemory`), `VaultEpochHeader`, `PolicyProposal`, `PolicyDecision`, `IdentitySyncFailureCode`, `OidcClaimsDto`, and RFC 8785 JCS golden vectors. Re-export `identity` from `lib.rs`.
* **Why:** Keeps one zero-`std` DTO contract shared across desktop, mobile, relay, and future `srx-cluster`/Gateway verifiers without colliding with [morph.md](./morph.md) (`bit 23`) or [mesh.md](./mesh.md) (`bits 24–25`, `0x0005`, `SpanBucket 8`, `0x0B00..=0x0B0F`).

#### 3. `../crates/srx-policy/schema/srx.cedarschema`, `../crates/srx-policy/policies/baseline.cedar`, `../crates/srx-policy/src/engine.rs`, `../crates/srx-policy/src/secrets.rs`, `../crates/srx-policy/src/paths.rs`, and `../crates/srx-policy/src/identity.rs` (`Modify` / `Create`)

* **Type / Scope:** Authorization schema, policy invariants, syntactic policy diff, and secret scrubbing
* **Proposed Changes:** Add `entity Org;`, `entity Team in [Org];`, `entity SyncVault = { vaultId: String, vaultKind: String };`, optional parents `entity User in [Team, Org];`, and actions `SyncVaultRead`, `SyncVaultWrite`, `ApplyPolicyDelta`, `BindIdentity`. Update `CedarPolicyEngine::build_entities` (`engine.rs`) to populate `Org`/`Team` parent UIDs strictly from verified signed attestations or `OrgMdm`. Exempt read-only `SyncVaultRead` for `vaultKind == "AppearanceWallboard"` inside `inv-6-tv-kiosk-wallboard-only`, and add `inv-16a..inv-16e`. Create `identity.rs` implementing the closed syntactic tighten-only classifier (plus anti-lockout cushion check). Register `SRX-RK1-` and `SRX-SH1-` (`< 32 B`) armor prefixes in `secrets.rs` and protect `*.srxkey` / `srx-recovery-kit.*` paths in `paths.rs`.
* **Why:** Enables depth `<= 2` RBAC without nested-team SMT timeouts, enforces read-only TV isolation, avoids in-sync `cvc5` calls, and prevents Recovery Kit leakage (`K-INV-12`).

### Workstream 2: Non-Rewindable Per-Profile Storage, Config Lattice, and Audit (Phase 1A, `v0.2.0`)

#### 4. `../crates/srx-kernel/src/audit.rs`, `../crates/srx-kernel/src/config.rs`, `../crates/srx-kernel/src/mdm.rs`, and `../crates/srx-store/src/audit_db.rs` (`Modify`)

* **Type / Scope:** Config precedence, `OrgMdm` clamps, and audit category mapping
* **Proposed Changes:** Add `AuditCategory::IdentityEvent` in `audit.rs` and corresponding match arms in `audit_db.rs` (keeping `srx-audit.db` frozen at `user_version = 1`, `7` tables, `14` triggers). Add `ConfigLayer::OrgSynced` (active strictly inside Enterprise profiles below `OrgMdm`), `IdentitySyncConfig` (`resolve_identity_sync`), and `id.*`/`sync.*` flattening in `toml_to_jcs` (`config.rs`). Reject `[id.*]`/`[sync.*]` keys inside `TrustedRepoHead` with `KernelError::ConfigWeakenDenied`. Extend `mdm.rs` with `id.allow_personal_profile`, `id.required_issuer_url`, `id.allowed_oidc_issuers`, `id.enterprise_repo_roots`, and `id.enterprise_git_remotes`.
* **Why:** Prevents untrusted repos from redirecting identity endpoints and clamps Enterprise BYOD data boundaries host-wide.

#### 5. `../crates/srx-store/src/identity_db.rs` and `../crates/srx-store/src/lib.rs` (`Create` / `Modify`)

* **Type / Scope:** Non-rewindable per-profile SQLite WAL store (`$XDG_DATA_HOME/srx/profiles/<profile_id>/srx-identity.db`, `0600`, `O_NOFOLLOW`)
* **Proposed Changes:** Implement `IdentityStore` managing seven `STRICT` tables: `identity_root`, `id_log_entries` (append-only `BEFORE UPDATE/DELETE` `ABORT` triggers), `device_certs`, `vault_epochs`, `pending_policy_proposals`, `consumed_identity_receipts` (append-only `ABORT` triggers), and `secret_rotation_ledger`. Re-export from `lib.rs`. Leave `srx-kernel.db` schema untouched unless a later milestone needs profile pointer columns.
* **Why:** Isolates Personal vs. Enterprise identity physically and prevents `HolisticCheckpoint` reverts from rolling back revocations or `min_envelope_version` floors.

### Workstream 3: `srx-proxy`, KDF Helper, `srx-collab`, `srx-relay`, and `srxd` Wiring (Phase 1A–1C)

#### 6. `../crates/srx-sandbox/src/broker.rs`, `../crates/srx-sandbox/src/kdf.rs`, and `../crates/srx-sandbox/src/proxy_server.rs` (`Modify`)

* **Type / Scope:** Isolated key materialization, `Argon2id` recovery derivation, `did:web` fetch, and JIT Secrets unwrap
* **Proposed Changes:** Namespace OS keyring entries by `srx:<profile_id>:<slot>` (`broker.rs`). Keep `Argon2id` (`<= 128 MiB` peak, `max_concurrent_kdf = 2`, zeroized on exit) exclusively inside `kdf.rs` for Recovery Kit encryption/unlock. Add `did:web` (`/.well-known/srx-id/<handle>.json`) HTTPS fetch with SSRF IP pinning and `<= 5` redirects plus JIT static BYOK secret unwrap (`ZeroizeOnDrop`) inside `proxy_server.rs` (`--features proxy`), banning rotating OAuth refresh tokens from Secrets Vault export.
* **Why:** Keeps `srxd` and `srx-collab` completely free of plaintext Secrets, HTTP/TLS crates, and `64 MiB+` KDF spikes (`K-INV-15`).

#### 7. `../crates/srx-collab/src/crdt.rs`, `../crates/srx-collab/src/mesh.rs`, `../crates/srx-collab/src/iroh.rs`, `../crates/srx-collab/src/store.rs`, and `../crates/srx-relay/src/push.rs` (`Modify`)

* **Type / Scope:** Vault replication engines and blind mailbox snapshots
* **Proposed Changes:**
  * Phase 1A (`v0.2.0`): Desktop pairwise encrypted snapshot sync for all five vaults over existing `srx-relay` (`BlindMailbox`, power-of-2 bucket padding `4 KiB` / `64 KiB`, `MAX_PUSH_BOX_BYTES = 2,600 B` opaque pointers only in `push.rs`).
  * Phase 1B (`v0.3.0`): Replicate `srx:vault:display:v1` (**Appearance & Wallboard**) and `srx:vault:workspace:v1` (**Workspace**) through `CrdtStore` (`LocalCrdtStore` / `loro`, `CLB-10` caps); replicate **History & Memory** immutable chunks via Merkle `iroh-blobs` (`iroh.rs`) with pre-sync `StreamingSecretScrubber` and topological FK materialization plus compensating tombstones on `HolisticCheckpoint` reverts (`CLB-01`).
  * Phase 1C (`v0.4.0`): Upgrade epoch DEK wrapping to `mls-rs` + `X-Wing` (`srx-pqc-sys`) with `min_envelope_version = 2` (`TOFU` downgrade lock) and cold encrypted shallow snapshot pointers in `IdLog` for `> 14 d` catch-up.
* **Why:** Reuses existing `CrdtStore`, single host `iroh::Endpoint`, and `BlindMailbox` while staying within `< 40 MiB` idle RSS and preventing FK or tombstone corruption.

#### 8. `../crates/srxd/src/main.rs`, `../crates/srxd/src/server.rs`, and `../crates/srxd/src/lib.rs` (`Modify`)

* **Type / Scope:** Per-profile daemon lifecycle, RPC handlers, revocation drop, and status telemetry
* **Proposed Changes:** Route `rpc_kind` `0x0D70..=0x0D8F` inside `server.rs` using `IdentityStore`, `srx-policy::identity`, and IPC calls to `srx-proxy`/`srx-collab`. Enforce `<= 1 s` `iroh` stream drop on device revocation (`INV-SURF-08`), emit `InboxEvent` on staged Security Policy relaxations or `OrgMdm` clamps, populate `DaemonStatus::pending_identity_approvals`, `identity_sync_state`, and `active_profile_hash`, and emit scrubbed `AdeSpanEvent` (`SpanBucket::IdentitySync = 9`). Keep dormant profile daemons exited (`0 MiB` idle RSS).
* **Why:** Keeps supervision and `P-03` consent gating inside `srxd` with zero HTTP/TLS/`iroh`/`argon2` linkage.

### Workstream 4: Stateless External OIDC/JWKS Verifier (Phase 1C, `v0.4.0` / Post-GA Gateway)

#### 9. `../crates/srx-cluster/src/oidc.rs`, `../crates/srx-cluster/src/lib.rs`, and `../crates/srx-remote/src/oauth.rs` (`Create` / `Modify`)

* **Type / Scope:** Pure-Rust stateless external OIDC/JWKS claim verifier (`Interop`, `~300 LOC`)
* **Proposed Changes:** Implement JWKS fetch and dual-key rotation cache (`publish >= 24 h` pre-sign, retain `>= max_token_ttl`, pinned offline fallback) over `hyper 1.x` + `rustls` + `ring` + `ed25519-dalek` strictly from `OrgMdm`-pinned issuers. Map verified `(iss, sub, groups)` claims into depth `<= 2` `Cedar` principals (`Srx::User in [Srx::Team, Srx::Org]`), enforcing a `24 h` fail-closed offline grace TTL on privileged org actions. Extend `srx-remote/src/oauth.rs` with `RFC 8628` Device Authorization Grant for headless SSH `srx-tui`. Mirror the same DTO verification contract inside post-GA `SharbhDev/gateway`.
* **Why:** Satisfies enterprise Okta/Entra/Keycloak/GitHub federation (`dossiers/openauth/README.md`) with zero custom IdP server and zero SAML XML surface.

### Workstream 5: CLI, Surfaces, Mobile ABI Coordination, Docs, ADR, and Specs

#### 10. `../crates/srx/src/main.rs`, `../crates/srx/src/id.rs`, and `../crates/srx/src/diag.rs` (`Modify` / `Create`)

* **Type / Scope:** CLI command surface and diagnostics
* **Proposed Changes:** Add `srx id <init|status|unlink|devices|device revoke|link-tv|vault|policy review|sync --explain|recovery export|profile|login>` (distinct from `srx auth` LLM provider pools) with 3-part ASD-STE100 error messages (`<= 25` words per sentence). Extend `srx config show --defaults` provenance labels (`user-synced`, `user-synced (pending approval)`, `device-local`, `org-mdm (clamped)`). Add `srx doctor --identity` (`--json` / `--sarif`) in `diag.rs`.
* **Why:** Eliminates CLI terminology collisions (`P-15`), keeps SSH workflows self-contained, and gives operators non-secret 3 AM triage visibility.

#### 11. `../crates/srx-kit/src/tv.rs`, `../crates/srx-kit/src/types.rs`, `../crates/srx-mobile/src/types.rs`, and `../crates/srx-mobile/src/ffi.rs` (`Modify`)

* **Type / Scope:** Cross-surface view models and Mobile ABI versioning
* **Proposed Changes:** Add Text+Icon Profile Pill view models (`INV-SURF-13`), calm batched policy-review drawer view models (zero startup modal storms), Provider Key Rotation Checklist models, and **TV Kiosk Enrollment** view models (`6`-char code + QR, Org/Team Wallboard vs. Personal Kiosk, distinct from **Action Step-Up QR**) inside `srx-kit`. Keep `SRX_MOBILE_ABI_VERSION = 1` unchanged in Phase 1A (`v0.2.0`). Coordinate `SRX_MOBILE_ABI_VERSION = 2` (or additive `ext_bytes` TLV, Open Question 1) in Phase 1B (`v0.3.0`) for Mobile/Tablet/TV vault sync.
* **Why:** Keeps `srx-ui` and Track B `Prangri` decoupled over `StranglerSeam` and prevents premature mobile ABI breaks.

#### 12. Named Integration Test Suites (`Create`)

* `../crates/srx-policy/tests/identity_cedar.rs`: Tests `Org`/`Team`/`User` depth `<= 2`, `inv-6` TV `AppearanceWallboard`-only exemption, `inv-16a..inv-16e`, syntactic tighten-only classifier, anti-lockout cushion, and `SRX-RK1-`/`SRX-SH1-` scrubbing.
* `../crates/srx-store/tests/identity_db.rs`: Tests `srx-identity.db` `0600` creation, append-only `ABORT` triggers, `HolisticCheckpoint` non-rewindability, and Personal vs. Enterprise directory isolation.
* `../crates/srx-sandbox/tests/identity_proxy_kdf.rs`: Tests keyring namespacing, disposable `Argon2id` zeroization/RSS cap, `did:web` SSRF pinning, and rejection of rotating OAuth refresh tokens.
* `../crates/srx-collab/tests/identity_vault_sync.rs`: Tests 5-vault key separation (TV cannot decrypt vaults `1..=4`), epoch rotation on revocation keeping static `PK_rec` valid, `CLB-10` caps, Merkle FK materialization, `TrustRank::UntrustedExternal` demotion, and `> 14 d` shallow-snapshot catch-up.
* `../crates/srx-cluster/tests/oidc_verifier.rs`: Tests dual-key JWKS rotation, `OrgMdm`-pinned issuer rejection, depth `<= 2` `Cedar` mapping, `24 h` offline grace fail-closed, and `RFC 8628` flow.
* `../crates/srx/tests/identity_cli.rs`: Tests `CUJ 1`–`CUJ 5` end-to-end, `NodeID` cross-signature preservation, `srx id unlink` rollback, `srx config show --defaults` provenance, and `srx doctor --identity`.

#### 13. Docs, ADR, Specs, and Freeze Ledger (`Create` / `Modify`)

* `./identity.md` (`Create`) and `./README.md` (`Modify`): Publish finalized design and index entry.
* `../adr/0024-identity.md` (`Create`) and `../adr/README.md` (`Modify`): Record `ADR-0002`, `ADR-0010`, and `ADR-0014` amendments, 80/20 P2P-first decision, post-GA `SharbhDev/id` trigger, and exit triggers.
* `../specs/proto.md`, `../specs/kernel.md`, `../specs/sandbox.md`, `../specs/collab.md`, `../specs/surfaces.md`, `../specs/compute.md`, and `../specs/README.md` (`Modify`): Sync normative DTOs, opcodes, `srx-identity.db`, `ConfigLayer::OrgSynced`, `Cedar` invariants, and `~/.config/srx/identity.toml` config-map entry.
* `../features/freeze.md` and `../features/ledger.yaml` (`Modify`): Append `FF-217..=FF-222`.

---

### Verification Plan

* **Crate walls and license checks:**
  * `cargo deny check --all-features` (verify zero `webauthn-rs*`, `samael`, `openssl-sys`, `aws-lc-rs`, or `reqwest`)
  * `cargo tree -p srxd --no-default-features` and `cargo tree -p srxd --all-features` (confirm zero `hyper`, `reqwest`, `rustls`, `iroh`, `argon2`)
  * `cargo tree -p srx-ui` (confirm zero `iroh`, `argon2`, or plaintext Secrets decrypt code)
  * `cargo tree -p srx-proto` (confirm `#![no_std]` cleanliness)
* **Unit and integration tests:**
  * `cargo test -p srx-policy --test identity_cedar`
  * `cargo test -p srx-store --test identity_db`
  * `cargo test -p srx-sandbox --features proxy --test identity_proxy_kdf`
  * `cargo test -p srx-collab --features blob-iroh --test identity_vault_sync`
  * `cargo test -p srx-cluster --test oidc_verifier`
  * `cargo test -p srx --test identity_cli`
* **Docs, tracker, and workspace checks:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask design check --strict`
  * `cargo xtask research check`
  * `cargo xtask track check`
  * `cargo xtask validate`

*Drafted with EGM*
