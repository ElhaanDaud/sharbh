# Sharbh Marketplace: Federated Signed Pack Registry and Catalog

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Date:** 2026-12-23
* **Status:** Proposed (Ready for /egm-review)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Dedicated Platforms](./platforms.md) | [Plugin Ecosystem](./plugins.md) | [Web Platform Design](./portal.md) | [Brand System](./brand.md) | [Swarm Architecture](./swarm.md) | [Feature Freeze](../features/freeze.md) | [Sandbox Specification](../specs/sandbox.md) | [Protocol Specification](../specs/proto.md) | [Kernel Specification](../specs/kernel.md) | [Compute Specification](../specs/compute.md) | [Verify Specification](../specs/verify.md) | [ADR-0007](../adr/0007-sandbox.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0015](../adr/0015-plugin.md)

---

## Overview

This document defines the Sharbh Marketplace protocol and catalog as **Layer 3** on top of **Layer 1** (`Sharbh Hub`, `hub.sharbh.dev`, [platforms.md](./platforms.md), [ADR-0014](../adr/0014-platforms.md)) and **Layer 2** (Unified Plugin Ecosystem, [plugins.md](./plugins.md), [ADR-0015](../adr/0015-plugin.md)).

It adds catalog federation, three named trust tiers, tiered SPDX 2.3 licensing, dual-witness cooldowns, airgap delta revocation capsules, MCP drift guards, non-bricking `forbid`-only Cedar overlay packs, and `0 B JS` static discovery across six pack kinds: Skills (`SKILL.md`), Declarative Themes, MCP Manifests, Agent Role Profiles, `forbid`-only Cedar Policy Packs, and `WASI 0.3` Plugins (`srx-wasm` and `srx-wit`).

Target users are solo developers on `AirgapLocal` workstations, enterprise security teams that operate private mirrors, and community or vendor pack publishers.

The design preserves the frozen `44`-crate runtime partition (`36 + 3 + 1 + 4 = 44`), preserves the six-origin matrix in [platforms.md](./platforms.md), reuses `ADR-0015`'s canonical `plugin.toml` and `plugins.lock` with zero parallel lockfile format, keeps `AirgapLocal` fail-closed defaults, and keeps `hub.sharbh.dev/marketplace/` at `0 B JS`, `0 B WASM`, and `connect-src 'none'`.

### Phased Rollout Summary

| Milestone | Scope | Runtime Crates | Deliverable |
| :--- | :--- | :--- | :--- |
| **`v0.1.0`** | Local marketplace contracts (`0A`–`0H`, `FF-167`) | `36` (`0` extra tables beyond `ADR-0015` `v5`) | Layer marketplace metadata onto `ADR-0015` `plugin.toml` and `plugins.lock` (`manifest_schema = 1`); add `CapFlags::MARKET_V1` (`1 << 19`) and RPC `0x0380..=0x039F`; add `PackTrustTier`, SPDX 2.3 `Permissive`-only default filter, `Bucket D` hygiene, MCP launcher ban and `pinned_tools_sha256` drift guard, non-bricking `forbid`-only Cedar overlays, and CycloneDX 1.6 SBOM plus SLSA/Sigstore check for `0G` `WASI 0.3` plugins (`sharbh:core@1.0.0`). |
| **`v0.2.0`** | Federated Hub Marketplace (`FF-168`) | `39` (`+3`) | Ship HTTP sparse-index and OCI/HTTPS `.srxpkg` pulls through `srx-sandbox::hub_download`; add `srx mirror export/import`, `< 4 KiB` emergency revocation delta capsules feeding `plugin_revocations`, rebuildable `srx-catalog.db` (FTS5) and `srx-advisory.db`, depth-1 `Collection` meta-packs, `theme` activation, vendor-hosted federated registries, and `0 B JS` `hub.sharbh.dev/marketplace/`. |
| **`v0.3.0`** | Web catalog parity (`FF-169`) | `40` (`+1`) | Add live catalog browse in `srx-web` / `app.sharbh.dev` over `srx-proto`. |
| **`v0.4.0`** | Full ecosystem completion | `44` (`+4`) | Complete Voice, Computer, Cluster, and Telemetry crates (`44` runtime crates unchanged). Cluster `wasmCloud` burst stays in `## Future Improvements`. |

### Ideal Final Result

* Each marketplace listing distributes an `ADR-0015` `Plugin` wrapped in an immutable, deterministic, dual-digested (`SHA-256` external and `BLAKE3` Merkle root), signed `.srxpkg` archive. Offline checks prove provenance, SPDX posture, cooldown, and capability limits from local receipts.
* Every HTTPS sparse-index and OCI/CAS fetch passes strictly through `srx-sandbox::hub_download` (`srx-proxy`). Zero `rustls` or HTTP dependencies enter `srxd`, `srx-kernel`, `srx-store`, `srx-policy`, `srx-mcp`, or `srx-vcs`.
* Installed packs cost `0` `Zone 0` tokens by default (`manual_only = true`) and hold `0` ambient privileges. Each pack activates inside capability-attenuated `Cedar` frames.
* `hub.sharbh.dev/marketplace/` remains a pure-HTML/CSS directory (`0 B JS`, `0 B WASM`, `connect-src 'none'`) inside `SharbhDev/sharbh-hub`, with a static link from `sharbh.dev`. Native surfaces (`srx`, `srx-tui`, `srx-ui`) run local offline search over the synced sparse index.
* Failures—stale mirrors, `SKILL.md` prompt injection, remote MCP drift, license mismatch, or faulty `forbid`-only Cedar rules—fail closed on the agent data plane. Operator recovery over `admin.sock` (`SO_PEERCRED`) stays accessible.

---

## Terminology

| Term | Definition |
| :--- | :--- |
| `PackKind` | Primary marketplace category mapped to `ADR-0015` `Plugin` contributions: `Skill`, `Theme`, `Mcp`, `Role`, `Policy`, and `Wasm`. Each `.srxpkg` holds one primary `PackKind`. |
| `PackTrustTier` | Three-tier trust classification: `Official`, `Auto-Checked Community`, and `Quarantined`. Replaces bare tier numbers and excludes the label `"Verified"` for automated checks. |
| `SrxPkg` | Deterministic, dual-digest (`SHA-256` and `BLAKE3` Merkle root), signed PAX/USTAR distribution archive (`.srxpkg`) stored in `0444` CAS and read directly from file descriptors. |
| `SparseIndex` | Static HTTP JSONL index (`index/<p1>/<p2>/<slug>`) backed by the `Sharbh Hub` `TUF` + `DSSE` Ed25519 snapshot chain (`root -> snapshot -> timestamp`). |
| `RevocationList` | Signed registry file (`revocations.jcs.json`) that records compromised signers, malware digests, security advisories, and yanked releases for one `registry_origin`, ingested into `ADR-0015` `plugin_revocations`. |
| `RevocationSnapshotStale` | Status badge raised in `AirgapLocal` past `max_freshness_ttl`. Already-pinned packs keep running; new installs fail closed until a fresh mirror arrives. |
| `SkillCapabilityFrame` | Tighten-only `Cedar` frame derived from signed `plugin.toml` capability declarations. Separates machine-checked authority from natural-language `SKILL.md` prose. |
| `Bucket D` | Deterministic verification gate (parser, schema, Unicode filter, secret matcher, or exit code `0`) that rejects LLM self-certification. |
| `Collection` | Optional `v0.2.0` depth-1 meta-pack that lists exact pinned pack digests and requires per-risk-class user approval. |
| `Tombstone` | Signed takedown record for license, DMCA, or compliance removal. Distinct from security `Revocation`. |

---

## Decision Summary

| Axis | Locked Decision |
| :--- | :--- |
| **Layering and Hub Reuse** | Layer 3 over `ADR-0014` (`Sharbh Hub` at `hub.sharbh.dev`) and `ADR-0015` ([plugins.md](./plugins.md)). Reuse `plugin.toml`, `.srx/plugins.toml`, `plugins.lock`, and `KERNEL_SCHEMA_VERSION = 5` non-rewindable tables (`plugins_installed`, `plugin_repo_approvals`, `plugin_revocations`, `plugin_health`, `plugin_taps`). |
| **Trust Tiers** | Three named tiers (`Official`, `Auto-Checked Community`, `Quarantined`). Tier 2 uses Sigstore/`DSSE` provenance, dual-witness cooldown, deterministic `Bucket D` hygiene, an explicit `"Not human-audited"` badge, and `TrustRank::RepoUnverified` (`1`). |
| **Transport and Isolation** | HTTP `SparseIndex` (JSONL) and OCI Distribution v1.1 / static HTTPS `.srxpkg` blobs routed 100% through `srx-sandbox::hub_download` (`srx-proxy --features proxy`). Zero client-side Git-wire sync. Zero new runtime crates. |
| **Cardinality and Themes** | One primary `PackKind` per `.srxpkg` (plus optional depth-1 `Collection` meta-packs in `v0.2.0`). Reserve `PackKind::Theme` in `v0.1.0` schema and activate `theme` packs in `v0.2.0` per [brand.md](./brand.md) CUJ 4. |
| **Licensing and SBOM** | Separate community index repository (`sharbh-marketplace-index`) outside `MIT` `sharbh`. `Official` packs follow Sharbh's permissive allowlist. Community index accepts SPDX 2.3 OSI expressions plus `CC0-1.0` and `CC-BY-4.0` (non-code). Client defaults to `Permissive`-only (`UserGlobal`/`OrgMdm` opt-in `osi-all`). Require CycloneDX 1.6 SBOM plus SLSA/Sigstore provenance for `Wasm` packs. Zero Sharbh billing or DRM custody. |
| **Airgap Revocation and Cooldown** | Extend `TUF` + `DSSE` `root -> snapshot -> timestamp` chain with non-rewindable `min_seen_epoch`, dual-witness cooldown clock (`72 h`), stale-horizon split (`14 d`, `RevocationSnapshotStale`), embedded Sigstore Bundle v0.3 proofs, and `< 4 KiB` emergency revocation delta capsules feeding `plugin_revocations`. |
| **Cedar and MCP Guards** | `forbid`-only community Cedar packs exclude `Srx::User`, isolate overlay diagnostics from baseline invariants, and preserve `admin.sock` recovery. Ban `npx`/`uvx`/`docker`/shell MCP launchers and enforce `pinned_tools_sha256` drift checks on remote HTTP MCP servers. |
| **Wire and Lockfile Formats** | TOML for `plugin.toml`, `.srx/plugins.toml`, `plugins.lock`, and `~/.config/srx/registries.toml` (zero YAML in kernel). RFC 8785 JCS JSON or JSONL for signed manifests, sparse index shards, and `revocations.jcs.json`. |

---

## The Problem

`ADR-0014` defines the signed Hub wire format and `ADR-0015` defines the local `Plugin` unit, yet five marketplace gaps remain open:

1. **No federated discovery or catalog coordinates:** Users need globally qualified `<registry_alias>/<namespace>/<slug>@<version>+<sha256>` coordinates, private org/vendor registries, and offline search without building a hosted SaaS store.
2. **Supply-chain and prompt-injection exposure:** Natural-language `SKILL.md` files cannot be certified safe by static text lint alone. Unpinned MCP manifests can invoke `npx`, `uvx`, `docker`, or shell launchers at runtime, or point at remote HTTP MCP servers that mutate `tools/list` after install.
3. **Airgap revocation and cooldown blind spots:** `AirgapLocal` workstations cannot contact live revocation APIs or trust forgeable local clocks and Git dates. Without dual-witness cooldowns, stale-horizon splits, and `< 4 KiB` delta capsules, teams cannot quarantine compromised packs offline.
4. **Static web discovery vs. full offline search:** Static Sharbh origins forbid JavaScript and WebAssembly (`0 B JS`, `0 B WASM`, `connect-src 'none'`). Unpaginated catalogs breach page byte caps, and client-side search boxes fail without JavaScript.
5. **License and policy-pack hazards:** OSI-approved licenses include `GPL` and `AGPL`, which conflict with Sharbh's permissive clean-room allowlist in `deny.toml`. Non-code skills and themes use `CC0-1.0` or `CC-BY-4.0`, which are not OSI licenses. Faulty `forbid`-only Cedar rules can also trigger fail-closed workspace denial under [sandbox.md](../specs/sandbox.md) §3.2.1.

---

## Goals

### Measurable Targets and Hard CI Gates

| Metric | Milestone | Target | Hard CI Gate |
| :--- | :---: | :--- | :--- |
| Runtime crate count | All | `44` unchanged (`36 + 3 + 1 + 4`) | Zero new runtime crates in workspace `Cargo.toml` |
| Origin count | All | `6` unchanged ([platforms.md](./platforms.md)) | Static catalog lives at `hub.sharbh.dev/marketplace/` |
| HTTP/TLS/YAML isolation | All | `0` edges in core crates | `cargo tree` forbids HTTP, TLS, and YAML in `srxd`, `srx-kernel`, `srx-store`, `srx-policy`, `srx-mcp`, and `srx-vcs` |
| `Zone 0` startup token cost | `v0.1.0`+ | `0` tokens on pack install | Marketplace skills default to `manual_only = true`; inline pinned stubs `<= 8` (`FF-134`) |
| Static catalog payload | `v0.2.0`+ | `0 B JS`, `0 B WASM`, `<= 120 KB` gzip/page | `<= 100` rows per paginated shard; `connect-src 'none'`; zero `<input type="search">` |
| Emergency revocation capsule | `v0.2.0`+ | `< 4 KiB` signed delta | Offline import verifies signature and advances `min_seen_epoch` without network access |
| `AirgapLocal` verification | `v0.1.0`+ | `100%` offline receipt check | Zero outbound sockets under `AirgapLocal`; new installs fail closed when stale |
| Bundle size limits | `v0.1.0`+ | Declarative `<= 2–4 MiB` | `Wasm`: `.wasm` `<= 16 MiB`; total bundle `<= 32 MiB` |
| Extra SQLite tables (`v0.1.0`) | `v0.1.0` | `0` beyond `ADR-0015` `v5` | Reuse `ADR-0015` 5 tables, `cas_pins`, and frozen `srx-audit.db` (`7` tables) |

### Functional Goals

* Extend `ADR-0015`'s `plugin.toml` and `plugins.lock` (`manifest_schema = 1`) with federated catalog coordinates, `PackTrustTier`, SPDX metadata, `registry_origin`, `pinned_tools_sha256`, and optional `SigstorePin` fields.
* Support offline-first workflows: local `file://` `.srxpkg` install, `.srx/allowed_signers` `SSHSIG` and `DSSE` Ed25519 verification, `srx pack dev ./path`, `srx mirror export/import`, and `< 4 KiB` revocation delta capsules.
* Enforce globally qualified `<registry_alias>/<namespace>/<slug>@<version>+<sha256>` coordinates with zero cross-registry fallback and `UserGlobal`/`OrgMdm`-only registry registration.
* Isolate capability authority (`SkillCapabilityFrame`), enforce non-bricking `forbid`-only Cedar overlays, block launcher-based MCP manifests, and detect remote HTTP MCP tool drift via `pinned_tools_sha256`.
* Expose `hub.sharbh.dev/marketplace/` as a pure-CSS static directory and provide local FTS5 search (`srx pack search`) across `srx`, `srx-tui`, and `srx-ui`.
* Keep `Official` packs on Sharbh's permissive allowlist, host community metadata in `sharbh-marketplace-index`, and default client installs to `Permissive`-only with `UserGlobal`/`OrgMdm` opt-in for `osi-all`.

---

## Non-Goals

* Adding a seventh web origin or duplicating `Sharbh Hub` at `sharbh.dev/marketplace/`.
* Introducing a parallel `pack.toml` or `.srx/packs.lock` that duplicates `ADR-0015`'s `plugin.toml` and `plugins.lock`.
* Sharbh payment processing, billing, subscriptions, creator payouts, or DRM custody. Paid or proprietary packs use vendor-hosted federated registries only.
* Client-side Git-wire transport (`gix` HTTP features) or third-party OCI/Sigstore crates that pull banned `aws-lc-rs`, `openssl-sys`, or `native-tls`.
* Arbitrary install scripts, post-install hooks, or unpinned package runners (`npx`, `uvx`, `pipx`, `bunx`, `pnpx`, `cargo`, `go run`, `docker`, `sh`, `bash`, `cmd`, `powershell`).
* Automatic pack installation or sync on repository clone. Committed `.srx/plugins.toml` and `plugins.lock` at `TrustedRepoHead` stay advisory until explicit operator approval.
* LLM-as-judge semantic certification or `"Verified"` / `"human-audited"` badges for automated community checks.
* JavaScript, WebAssembly, daemon probing, or non-functional search inputs on `hub.sharbh.dev/marketplace/`.
* Composite multi-kind `.srxpkg` archives, `v0.1.0` custom theme activation, or transitive SAT dependency solvers (`Collection` meta-packs stay depth `<= 1` in `v0.2.0`).

---

## Open Questions

All open questions resolve cleanly against `origin/main` (`047e21cd`):

* **Question 1 (`sharbh:core` WIT version):** Locked at `sharbh:core@1.0.0` by [ADR-0007](../adr/0007-sandbox.md) Addendum and [ADR-0015](../adr/0015-plugin.md). No downgrade to `0.3.0`.
* **Question 2 (Default cooldown and airgap freshness windows):** Set `release_age_cooldown_hours = 72` (matching `ADR-0015` `72 h` age-gates and `FF-037`) and `max_freshness_ttl_days = 14` for `AirgapLocal` mirror snapshots. Both values accept tighten-only overrides in `UserGlobal` or `OrgMdm`.
* **Question 3 (Optional local `cvc5` satisfiability check in `srx pack check`):** Run fast in-process `srx-policy` AST, schema, and smoke checks by default in `srx pack check`. Add opt-in `--verify-cvc5` to invoke `srx-verify` `cvc5` when present locally. Registry CI runs `cvc5` unconditionally for community policy packs.

---

## Critical User Journeys (CUJs)

### CUJ 1: Solo Developer Installs a Signed Skill Pack Locally (`v0.1.0`)

* **Given**: A developer works on an `AirgapLocal` machine with `.srx/allowed_signers` configured and a signed `.srxpkg` (`PackKind::Skill`) on local disk.
* **When**: The developer runs `srx pack add file://./lint-helper.srxpkg` and approves the `InstallPlugin` prompt.
* **Then**: `srx-sys` validates the deterministic PAX/USTAR archive. `srx-verify` and `srx-policy::hub` verify the `DSSE`/`SSHSIG` signature, SPDX posture, and offline revocation list. `srx-mcp` stages, verifies dual digests, and swaps atomically into `0444` CAS. `plugins.lock` and `plugins_installed` record the pinned entry. The skill defaults to `manual_only = true` (`0` `Zone 0` tokens) and activates inside a tighten-only `SkillCapabilityFrame`.

### CUJ 2: Developer Discovers and Installs an Auto-Checked Community Remote MCP Pack (`v0.2.0`)

* **Given**: A developer finds a community remote HTTP MCP pack on `hub.sharbh.dev/marketplace/mcp/` (or via local `srx pack search`) and copies its version-pinned `srx pack add` command.
* **When**: The developer approves installation, and later the remote MCP server alters a tool description in `tools/list`.
* **Then**: `srx-sandbox::hub_download` fetches the sparse index shard and `.srxpkg` blob (stripping auth on cross-origin redirects). `srx-verify` checks provenance, dual-witness cooldown, and `Bucket D` hygiene. The UI displays `"Auto-Checked Community — Not human-audited"`, namespaces tools as `<registry>/<ns>/<pack>:<tool>`, and pins `pinned_tools_sha256`. When the remote server changes `tools/list`, Sharbh fails closed with `ToolSchemaDriftBlocked` until human diff re-approval.

### CUJ 3: Air-Gapped Operator Syncs Private Mirror and Applies an Emergency Revocation Capsule (`v0.2.0`)

* **Given**: An `AirgapLocal` workstation has a mirror snapshot older than `max_freshness_ttl`. A critical malware advisory revokes a previously installed pack.
* **When**: The operator attempts a new install, then imports a `< 4 KiB` signed revocation-only delta capsule followed by a refreshed mirror bundle via `srx mirror import`.
* **Then**: Before refresh, already-pinned packs run with the `RevocationSnapshotStale` badge, and new installs fail closed. Importing the delta capsule advances `min_seen_epoch`, writes to `plugin_revocations`, matches `registry_origin`, and kills/quarantines the `CriticalMalware` pack within `<= 1 s` (`INV-SURF-08`) without moving a full mirror.

### CUJ 4: Developer Recovers from a Faulty `forbid`-Only Cedar Policy Pack (`v0.1.0` / `v0.2.0`)

* **Given**: A developer installs a community `forbid`-only Cedar policy pack that encounters a runtime diagnostic error or blocks an agent workflow.
* **When**: The agent attempts a gated action and the operator runs `srx pack disable <slug>` or `srx policy safe-mode`.
* **Then**: Overlay evaluation runs isolated from baseline invariants. Sharbh quarantines only the offending pack and shows a 3-line `BlockExplainCard` naming `pack::<registry>::<ns>::<slug>::<rule_id>`. Recovery commands execute over `admin.sock` (`SO_PEERCRED`) against baseline Cedar plus `OrgMdm` only, bypassing marketplace overlays.

### CUJ 5: Enterprise Team Installs a Paid Vendor Pack Under Permissive-Only Defaults (`v0.2.0`)

* **Given**: An organization registers a private vendor-hosted federated registry in `OrgMdm` (`~/.config/srx/registries.toml`) with client credentials stored in the OS keychain. The default license filter is `Permissive`-only.
* **When**: A developer tries to install a `GPL-3.0-only` community pack, then installs a licensed commercial vendor pack from the org registry.
* **Then**: Sharbh blocks the copyleft community pack by default until an operator opts in to `osi-all` via `UserGlobal` or `OrgMdm`. For the vendor pack, `srx-sandbox::hub_download` authenticates using the OS-keychain token, strips credentials on cross-origin blob redirects, and verifies the signed snapshot chain without any Sharbh billing or DRM service.

### CUJ 6: Developer Installs a Signed `WASI 0.3` Plugin with CycloneDX 1.6 SBOM (`v0.1.0` `0G`)

* **Given**: Sharbh `v0.1.0` Checkpoint `0G` ships `srx-wasm` and `srx-wit` (`FF-154`, `FF-164`, `sharbh:core@1.0.0`), and the developer installs a `PackKind::Wasm` plugin (`<= 16 MiB` `.wasm`, `<= 32 MiB` bundle).
* **When**: The developer runs `srx pack add` and approves the capability imports and `SigstorePin`.
* **Then**: `srx-verify` checks the embedded Sigstore Bundle v0.3 proof, SLSA provenance, CycloneDX 1.6 SBOM, and SPDX expression. `srx-wasm` compiles a sealed OS-keyring HMAC-verified `.cwasm` inside a disposable `SandboxTier 2` child, executes from an immutable `0444` CAS FD with `fuel`, `5 s` epoch, and `64 MiB` memory limits, and routes every host import through 4-state `AgentPolicyGate`.

---

## Technical Plan (Architecture)

### 1. System Topology and Trust-Boundary Data Flow

All network access stops at `srx-sandbox` (`srx-proxy` via `hub_download.rs`). Downstream crates receive immutable staged files or file descriptors. The static catalog (`hub.sharbh.dev/marketplace/` inside `SharbhDev/sharbh-hub`) builds offline from verified metadata and sends zero requests back to Sharbh daemons.

```mermaid
flowchart LR
    Online["Hub Sparse Index, OCI v1.1, R2 and GHCR"] -->|"HTTPS only"| Proxy["srx-sandbox (hub_download.rs / srx-proxy)"]
    Airgap["AirgapLocal Mirror or file:// .srxpkg"] --> Stage["Staged Immutable File or FD"]
    Proxy -->|"auth stripped on redirect"| Stage
    Stage --> Verify["srx-verify + srx-policy::hub (TUF, DSSE, Sigstore, Cooldown, SPDX, SBOM)"]
    Verify --> Policy["srx-policy (InstallPlugin, forbid-only AST, SkillCapabilityFrame)"]
    Policy --> Install["srx-mcp + srx-sys + srx-store (0444 CAS, plugins.lock, KERNEL v5 tables)"]
    Install --> Agent["srx-agent (Zone 0, manual_only = true)"]
    Install --> Surfaces["srx, srx-tui, srx-ui, srx-mobile, srx-collab, v0.3.0 srx-web"]
    Install --> Wasm["v0.1.0 0G srx-wasm and srx-wit (sharbh:core@1.0.0, HMAC .cwasm)"]
    IndexRepo["sharbh-marketplace-index (Separate Repo)"] --> Site["srx-site / SharbhDev/sharbh-hub (0 B JS Build)"]
    Site --> WebCat["hub.sharbh.dev/marketplace/ (Pure HTML and CSS)"]
```

### 2. Zero-New-Crate Component Ownership (`44` Runtime Crates + `srx-site`)

Every marketplace duty maps into an existing crate without adding a `45th` runtime crate or a seventh origin.

| Crate | Existing Module Anchors | Marketplace Responsibility | Wall Preserved |
| :--- | :--- | :--- | :--- |
| `srx-proto` | [version.rs](../crates/srx-proto/src/version.rs), [policy.rs](../crates/srx-proto/src/policy.rs), [hub.rs](../crates/srx-proto/src/hub.rs) | Extend `hub.rs` with `mcp/` and `roles/` target roles; add `PackKind`, `PackTrustTier`, `SparseIndexEntry`, `RevocationList`, `CapFlags::MARKET_V1` (`1 << 19`), RPC `0x0380..=0x039F`. | `no_std + alloc`; zero HTTP, TLS, SQLite, or YAML. |
| `srx-sys` | [tar.rs](../crates/srx-sys/src/tar.rs) | Reuse landed `FF-010` PAX safe extraction (`TarExtractReport`, `MAX_TAR_EXTRACT_ENTRIES`, `MAX_PAX_PATH_BYTES`); add `.srxpkg` caps, Windows reserved names, and case-insensitive collision rejection. | Zero HTTP, TLS, or GUI. |
| `srx-sandbox` (`srx-proxy`) | [types.rs](../crates/srx-sandbox/src/types.rs), [ssrf.rs](../crates/srx-sandbox/src/ssrf.rs), [hub_download.rs](../crates/srx-sandbox/src/hub_download.rs) | Reuse `hub_download.rs` (`tokio-rustls`, dial-time DNS IP pinning, cross-origin `Authorization` stripping, chunk-verified streaming) for sparse-index and OCI v1.1 pulls; add explicit `allow_unauthenticated_blob_redirect` on `PinnedAllowRule`. | Isolated `--bins --features proxy`; zero `rustls` in `srxd`. |
| `srx-verify` | [dsse.rs](../crates/srx-verify/src/dsse.rs), [sbom.rs](../crates/srx-verify/src/sbom.rs) | `SSHSIG` (`ssh-key`), offline Sigstore Bundle v0.3 (`dsse.rs`, `ring`, `ed25519-dalek`), SPDX 2.3 check (`sbom.rs`), snapshot/revocation/cooldown checks, CycloneDX 1.6 SBOM, optional `cvc5`. | Lazy out-of-process worker (`< 40 MB`); zero `srxd` link. |
| `srx-policy` | [engine.rs](../crates/srx-policy/src/engine.rs), [hub.rs](../crates/srx-policy/src/hub.rs) | Extend `hub.rs` (`TUF` + `DSSE` Ed25519) with `mcp/`/`roles/`, cooldown, and `Tombstone`; fix `Srx::Plugin` (`peer_verified` overload and hardcoded `signed = false`) and `reload_bundle` stub (line `654`); run `forbid`-only AST gate and isolated overlay eval. | Zero HTTP, TLS, or filesystem I/O. |
| `srx-mcp` | [skill.rs](../crates/srx-mcp/src/skill.rs) | Generalize `FF-036` staging, CAS swap, and rollback to `.srxpkg` wrapping `ADR-0015` `plugin.toml`; add `manual_only: bool`, `Bucket D` hygiene lint, MCP launcher ban, and `pinned_tools_sha256` drift guard. | Zero direct HTTP or TLS. |
| `srx-store` and `srx-kernel` | [ddl.rs](../crates/srx-store/src/ddl.rs), [kernel_db.rs](../crates/srx-store/src/kernel_db.rs), [audit_db.rs](../crates/srx-store/src/audit_db.rs) | Reuse `ADR-0015` `KERNEL_SCHEMA_VERSION = 5` non-rewindable tables (`plugins_installed`, `plugin_repo_approvals`, `plugin_revocations`, `plugin_health`, `plugin_taps`), `cas_pins`, and `srx-audit.db`; persist `min_seen_epoch`; add `srx-catalog.db` and `srx-advisory.db` in `v0.2.0`. | Zero HTTP, TLS, or YAML; `srx-audit.db` stays frozen (`7` tables). |
| `srx-agent` | [prompt.rs](../crates/srx-agent/src/prompt.rs) | Enforce `Zone 0` cap (`manual_only = true` default, `<= 8` pinned stubs, frozen per `SessionId`), `RoleProfile` subset limits, and shared `FF-037` cooldown clock. | Zero direct HTTP or DB bypass. |
| `srx`, `srx-tui`, `srx-kit`, `srx-ui`, `srx-mobile`, `srx-collab` | Surface crates (incl. [security.rs](../crates/srx-mobile/src/security.rs), [plan.rs](../crates/srx-collab/src/plan.rs)) | CLI verbs, `ApprovalCard`, `BlockExplainCard`, `srx pack slots`, `srx doctor --json`; `v0.1.0` integrates with `srx-collab` (`0H`) and `srx-mobile` (`0E`) biometric approval; `v0.3.0` adds `srx-web` browse. | IPC to `srxd` only; zero direct HTTP. |
| `srx-site` (standalone) | [ingest.rs](../crates/srx-site/src/ingest.rs), [routes.rs](../crates/srx-site/src/routes.rs) | Generate `0 B JS`, `0 B WASM`, `connect-src 'none'` sharded pages for `hub.sharbh.dev/marketplace/` from `sharbh-marketplace-index` metadata (static link from `sharbh.dev`). | Outside `44` runtime crates; decoupled CI deploy. |
| `srx-wasm` and `srx-wit` (`v0.1.0` `0G`) | [runtime.rs](../crates/srx-wasm/src/runtime.rs), [module.rs](../crates/srx-wasm/src/module.rs) | Execute `sharbh:core@1.0.0` `WASI 0.3` components from OS-keyring HMAC-verified sealed `.cwasm` FDs (`FF-154`, `FF-164`, `ADR-0015`). | `v0.1.0` `0G`; zero ambient host access. |

#### Verified Wire and Enum Bindings

Inspection of `origin/main` (`047e21cd`) locks three non-colliding bindings:

* **Capability flag:** Allocate `CapFlags::MARKET_V1 = 1 << 19` in [version.rs](../crates/srx-proto/src/version.rs). Bit `17` is `PQC_ENVELOPE_V2` and bit `18` is `ADR-0015` `PLUGIN_V1`.
* **RPC range:** Allocate `0x0380..=0x039F` for marketplace catalog, search, mirror, and registry RPCs (complementing `ADR-0015` plugin lifecycle RPCs `0x0F00..=0x0FFF`).
* **`TrustRank` mapping:** Preserve existing `#[repr(u8)]` discriminants in [policy.rs](../crates/srx-proto/src/policy.rs). Map `Official` to `TrustRank::VerifiedArtifact` (`3`), `Auto-Checked Community` to `TrustRank::RepoUnverified` (`1`), and `Quarantined` to `TrustRank::UntrustedExternal` (`0`). Keep `TrustRank::OperatorSigned` (`4`) reserved for direct human operator instructions.

### 3. Canonical Coordinates, `.srxpkg` Archive, and `ADR-0015` Metadata Layer

#### Canonical Pack Coordinates

Every catalog listing and federated install uses one globally qualified coordinate:

```text
<registry_alias>/<namespace>/<slug>@<version>+<sha256>
```

Sharbh performs zero cross-registry fallback. Only `UserGlobal` (`~/.config/srx/registries.toml`) and `OrgMdm` can define or alter registry aliases. Repository files cannot add registries.

#### Deterministic `.srxpkg` Archive Format

[tar.rs](../crates/srx-sys/src/tar.rs) already ships `FF-010` PAX safe extraction (`TarExtractReport`, `MAX_TAR_EXTRACT_ENTRIES`, `MAX_TAR_EXTRACT_BYTES`, `MAX_PAX_PATH_BYTES`). Layer `.srxpkg` profile checks on top:

* **Path and entry guards:** Reject symlinks, hardlinks, device nodes, FIFOs, absolute paths, `..` segments, Windows reserved names (`con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`), case-insensitive path collisions, undeclared files, file-count bombs, and byte bombs. Cap PAX relative paths at `256` bytes inside `.srxpkg`.
* **Compression and cardinality:** Compress with `flate2` (`rust_backend`) or pure-Rust zstd. Store strictly one primary `PackKind` per archive. Cap declarative packs at `2–4 MiB`, `.wasm` payloads at `16 MiB`, and full `Wasm` bundles at `32 MiB`.

#### Extended `ADR-0015` `plugin.toml` and `plugins.lock` Fields

Marketplace listings do not define a competing manifest or lockfile. They extend `ADR-0015`'s `plugin.toml` (`manifest_schema = 1`, compiled to RFC 8785 `JCS` JSON before signing) and `plugins.lock` (`manifest_jcs_sha256`, `bundle_merkle_blake3`, `wasm_portable_blake3`) with optional catalog fields:

```json
{
  "manifest_schema": 1,
  "kind": "skill | theme | mcp | role | policy | wasm",
  "coordinate": "<registry_alias>/<namespace>/<slug>@1.2.3+<sha256>",
  "spdx": "MIT OR Apache-2.0",
  "registry_origin": "https://hub.sharbh.dev",
  "trust_tier": "Official | AutoCheckedCommunity | Quarantined",
  "manual_only": true,
  "capabilities": {
    "max_tools": [],
    "max_action_risk": "LocalStateWrite",
    "allowed_path_globs": [],
    "egress": false
  },
  "mcp": { "archetype": "cas_bundle | host_interop | remote_http", "pinned_tools_sha256": "<sha256-hex>" },
  "policy": { "cedar_schema_version": 1 },
  "wasm": { "wit_world": "sharbh:core@1.0.0", "sbom_sha256": "<sha256-hex>" },
  "sigstore_pin": { "oidc_issuer": "", "subject": "", "repo_uri": "", "expected_sha256": "" }
}
```

Runtime crates never parse YAML (`FF-002`, `FF-126`). Unknown `optional_features` emit an upgrade diagnostic; unknown `required_features` fail closed. Clients refuse to mutate any `plugins.lock` with a newer incompatible schema.

### 4. Federated Transport, `TUF` + `DSSE` Snapshot Chain, and Airgap Revocation

#### Sole HTTPS Gateway (`srx-sandbox::hub_download`)

Do not pull default `oci-client` or `sigstore` crates; both pull `aws-lc-rs`, `openssl-sys`, or `native-tls`, which `deny.toml` bans. Reuse [hub_download.rs](../crates/srx-sandbox/src/hub_download.rs) (`tokio-rustls` with `ring`, dial-time DNS IP pinning, `<= 5` redirect hops, cross-origin `Authorization` stripping, and chunk-verified streaming) for HTTP sparse-index shards and OCI Distribution v1.1 / static `.srxpkg` pulls.

Add one explicit field to `PinnedAllowRule` in [types.rs](../crates/srx-sandbox/src/types.rs):

```rust
#[serde(default)]
pub allow_unauthenticated_blob_redirect: bool, // default: false
```

On cross-origin `302` or `307` redirects from GHCR or Cloudflare R2, `srx-proxy` strips `Authorization`, `Cookie`, and secret headers, re-checks HTTPS and IPv4/IPv6 SSRF pinning, enforces byte caps, and verifies `expected_sha256` before handoff.

#### Extended `Sharbh Hub` `TUF` + `DSSE` Chain

Reuse the landed `TUF` + `DSSE` v1 PAE Ed25519 hierarchy in [hub.rs](../crates/srx-proto/src/hub.rs) and [hub.rs](../crates/srx-policy/src/hub.rs):

1. **Root (offline M-of-N threshold):** Delegates separate signing keys to each target role.
2. **Targets (per-class delegation):** Keep `weights/`, `skills/`, `policies-cedar/`, `themes/`, `evals-smoke/`, and `plugins-wasi/`, and add `mcp/` and `roles/`.
3. **Snapshot and Timestamp:** Commit monotonic `epoch: u64`, shard digest maps, `revocations_sha256`, and short online TTL (`24h`–`72h`).

`srx-store` persists non-rewindable `min_seen_epoch` per `registry_id` inside `plugin_taps` (`KERNEL_SCHEMA_VERSION = 5`, excluded from `HolisticCheckpoint`) to block freeze and rollback attacks.

#### Dual-Witness Cooldown, Stale Horizon, and Micro-CRL Capsules

* **Dual-witness cooldown:** Compute `effective_publish_ns = max(rekor_or_tsa_ns, signed_index_first_seen_ns)`. Compute `effective_now_ns = min(local_clock_ns, signed_snapshot_ns + 15 min)` online, or `signed_mirror_snapshot_ns` in `AirgapLocal`. Require `effective_now_ns - effective_publish_ns >= release_age_cooldown_hours` (`72 h` default).
* **Stale-horizon split:** Past `max_freshness_ttl_days` (`14 d` default), already-pinned packs stay runnable with a `RevocationSnapshotStale` badge. New installs fail closed until a fresh signed mirror imports.
* **Offline proofs and capsules:** Embed Sigstore Bundle v0.3 proofs (Fulcio chain, Rekor inclusion proof, checkpoint) in `.srxpkg` and mirror bundles alongside pinned TUF `trusted_root.json`. Support `< 4 KiB` signed revocation-only delta capsules for USB, text, or QR import that write directly into `plugin_revocations`.
* **Scoped revocation classes:** Match revocations strictly where `revocation.registry_origin == entry.registry_origin`. Quarantine `CriticalMalware` and `BySignerKey` immediately (`<= 1 s` kill bypassing the `5 s` drain, `INV-SURF-08`). Soft-disable `SecurityVulnerability` with time-bounded break-glass. Warn on `Yanked`. Record compliance takedowns as `Tombstone`. Never auto-disable active `forbid`-only Cedar packs except on `CriticalDoS`.

### 5. Verification, Policy Enforcement, Capability Attenuation, and MCP Guards

#### `srx-verify` Pipeline

* **Signatures:** Add `ssh-key` (`default-features = false, features = ["sshsig", "ed25519"]`, `MIT OR Apache-2.0`) for `PROTOCOL.sshsig` and `.srx/allowed_signers`. Reuse [dsse.rs](../crates/srx-verify/src/dsse.rs) plus `ring` and `ed25519-dalek` for offline Sigstore Bundle v0.3 checks.
* **SPDX and license filter:** Reuse `srx-verify::sbom::audit_spdx_expression` in [sbom.rs](../crates/srx-verify/src/sbom.rs) to evaluate SPDX 2.3 boolean expressions by worst-case class (`Permissive`, `WeakCopyleft`, `StrongCopyleft`). `Official` packs must pass Sharbh's permissive allowlist. The community index accepts OSI licenses plus `CC0-1.0` and `CC-BY-4.0` for non-code declarative packs. Clients default to `Permissive`-only until `UserGlobal` or `OrgMdm` opts in to `osi-all`.
* **Executable `Wasm` checks (`v0.1.0` `0G`):** Require CycloneDX 1.6 SBOM plus SLSA/Sigstore provenance for `PackKind::Wasm`.

#### `srx-policy` Fixes and Non-Bricking `forbid`-Only Overlays

In [engine.rs](../crates/srx-policy/src/engine.rs):

* Add `plugin_signed: bool` and `pack_trust_tier: Option<PackTrustTier>` to `PolicyContext`.
* Fix `Srx::Plugin` principal `signed` (`peer_verified` overload) and resource `signed` (hardcoded `false`).
* Replace the no-op `reload_bundle` stub (line `654`) with an atomic verified bundle swap.

Enforce four rules for community `forbid`-only Cedar overlays (separate from `ADR-0015` `O(1)` baseline plugin capability templates):

1. **Static AST and complexity gate:** Require `Effect::Forbid`, explicit `cedar_schema_version`, zero templates, zero arithmetic (`+`, `-`, `*`), mandatory `has` checks for optional attributes, and bounded plain-text `@reason("...")`. Cap each pack at `<= 64` policies, `<= 64 KiB`, and `<= 4` wildcards per `like`, with `<= 256` total overlay policies. Reject rules matching `Srx::User` or unconditional wildcards.
2. **Control-plane bypass:** Route `srx pack disable`, `srx pack remove`, `srx policy safe-mode`, and `srx doctor` over `admin.sock` (`SO_PEERCRED`). Evaluate them against baseline Cedar plus `OrgMdm` only, bypassing marketplace overlays.
3. **Diagnostic isolation:** Evaluate each marketplace pack overlay separately from baseline invariants. A runtime diagnostic error quarantines only that pack and emits a 3-line `BlockExplainCard` naming `pack::<registry>::<ns>::<slug>::<rule_id>` and `srx pack disable <slug>`.
4. **Soak and formal checks:** Support `PolicyMode::Observe` soak before `Enforce`. Run baseline smoke satisfiability checks by default and optional `--verify-cvc5` via `srx-verify`.

#### `srx-mcp::skill`, `srx-agent`, and MCP Drift Guards

* **`Zone 0` token protection (`FF-134`):** Default all marketplace skills to `manual_only = true` (`0` `Zone 0` tokens on install) in [skill.rs](../crates/srx-mcp/src/skill.rs). Cap explicit inline pinned stubs at `<= 8` (`srx pack slots`), freeze `Zone 0` per `SessionId`, and expose all installed packs through frozen `skill_search` and `mcp_search` meta-tools over local FTS5 (`< 2 ms`).
* **`SkillCapabilityFrame` and `Bucket D` lint:** Push a tighten-only Cedar frame from signed `plugin.toml` capabilities and clamp `TrustRank` per tier. Reject Bidi, Trojan-Source, tag Unicode (`U+202A..202E`, `U+2066..2069`, `U+E0000..E007F`), zero-width chars, raw HTML, hidden comments, external image beacons, `SecretMatcher` hits, unknown frontmatter keys, and `Invariant 3c` paths.
* **MCP launcher ban and drift block:** Reject `Official` and `Auto-Checked Community` MCP manifests calling `npx`, `uvx`, `pipx`, `bunx`, `pnpx`, `cargo`, `go run`, `docker`, `sh`, `bash`, `cmd`, or `powershell`. Allow only CAS-bundled artifacts, approved host interop binaries inside `srx-sandbox`, or remote HTTP MCP servers with mandatory `pinned_tools_sha256` (JCS hash of `tools/list`). Drift fails closed with `ToolSchemaDriftBlocked`. Namespace tools as `<registry>/<ns>/<pack>:<tool>`, treat `readOnlyHint` as advisory, and require itemized `ApprovalReceipt` entries for egress hosts and secret slots.
* **Role subsets:** Community `AgentRole` profiles accept non-security metadata and tool-subset narrowing only. They cannot raise `AutonomyMode`, `SandboxTier`, `EgressTier`, `[aliases]`, or `[presets]` (`FF-136`).

### 6. Storage, Surfaces, `hub.sharbh.dev/marketplace/`, and `WASI 0.3` Runtime

* **Storage split:** `v0.1.0` adds zero SQLite tables beyond `ADR-0015`'s `KERNEL_SCHEMA_VERSION = 5` tables, reusing `cas_pins` and frozen `srx-audit.db`. `v0.2.0` adds rebuildable `srx-catalog.db` (FTS5) and `srx-advisory.db` outside `srx-kernel.db` and `srx-audit.db`, cleaned by `run_orphan_gc`.
* **Surface commands:** Ship `srx pack {init,check,build,sign,add,search,inspect,approve,slots,status,verify,rollback,disable,dev}`, `srx mirror {export,import}`, `srx registry {add,login}`, `ApprovalCard`, `BlockExplainCard`, and `srx doctor --json`. `v0.1.0` integrates with `srx-collab` (`0H`) and `srx-mobile` (`0E`) biometric approval. `v0.3.0` adds live browse in `srx-web` / `app.sharbh.dev`.
* **Static web catalog (`srx-site` / `SharbhDev/sharbh-hub`, `v0.2.0`):** Emit sharded pages at `hub.sharbh.dev/marketplace/{skills,themes,mcp,roles,policies,plugins}/` (`<= 100` rows per page, `<= 120 KB` gzip), latest-version detail pages only, pure-CSS `:has(:checked)` facet pills, and one compact `/marketplace/all/` index for `Cmd+F`. Link statically from `sharbh.dev`. Render zero `<input type="search">` boxes; show copyable version-pinned `srx pack add` commands and `srx pack search <query>` pointers. Run builds on a coalesced schedule decoupled from release deploys. Host official `.srxpkg` blobs on Cloudflare R2 (`$0` egress) mirrored to GHCR. Trigger static HTML migration from Cloudflare Pages to R2 above `5,000` packs.
* **`v0.1.0` `0G` `WASI 0.3` runtime (`srx-wasm` and `srx-wit`):** Follow [ADR-0015](../adr/0015-plugin.md): `sharbh:core@1.0.0`, `wasmtime >= 48.0.12` LTS, disposable `SandboxTier 2` compilation to OS-keyring HMAC-verified sealed `.cwasm` FDs, `fuel` (`10M`), `5 s` epoch interruption, `64 MiB` `StoreLimits`, and 4-state `AgentPolicyGate`.

---

## Alternatives Considered

### Alternative A: Hosted Central Registry Service (`registry.sharbh.dev`)

* **Pros:** Central accounts, live web search, download counters, and instant revocation endpoints.
* **Cons:** Requires permanent backend servers, databases, moderation staff, and abuse-triage queues before `v0.1.0`. Conflicts with `AirgapLocal` and `0 B JS` static-site limits.
* **Reason for Rejection:** Rejected by author: adds backend, account, moderation, and abuse-triage cost before `v0.1.0` and conflicts with `AirgapLocal` and `0 B JS` commitments.

### Alternative B: Peer-to-Peer Decentralized Catalog over `iroh` / Git COBs

* **Pros:** Removes central hosting and uses existing Sharbh `iroh` networking concepts.
* **Cons:** Complicates enterprise mirror imports, static `hub.sharbh.dev` indexing, and single-authority revocation snapshots.
* **Reason for Rejection:** Rejected by author: lacks simple enterprise HTTP mirror operations, static indexing, and clear revocation snapshot authority.

### Alternative C: Dedicated 45th Runtime Crate (`srx-market` or `srx-registry`)

* **Pros:** Places registry sync, verification, and installation inside one crate boundary.
* **Cons:** Breaks the frozen `36 + 3 + 1 + 4 = 44` crate partition and duplicates existing isolation walls across `srx-proxy`, `srx-verify`, `srx-policy`, and `srx-mcp`.
* **Reason for Rejection:** Rejected by author: breaks the frozen `44`-crate partition when existing crates already provide clean isolation boundaries.

### Alternative D: Client-Side Git-Wire Sync Alongside HTTP Sparse Index and OCI

* **Pros:** Lets clients clone Git index repositories directly over HTTPS or SSH.
* **Cons:** Duplicates transport stacks for mostly `5–50 KiB` text packs and breaks `srx-vcs`'s zero-HTTP/TLS compile-time wall (`gix default-features = false`).
* **Reason for Rejection:** Rejected by author: duplicates transport stacks and violates `srx-vcs`'s zero-HTTP/TLS wall. Git remains upstream authoring only.

### Alternative E: Composite Multi-Kind `.srxpkg` Archives

* **Pros:** Bundles a skill, MCP manifest, and theme into one download.
* **Cons:** Widens blast radius (a theme or skill can hide an MCP server), complicates size caps, and breaks clean per-kind Cedar revocation.
* **Reason for Rejection:** Rejected by author: widens blast radius and breaks clean per-kind size caps and revocation rules. Use depth-1 `Collection` meta-packs in `v0.2.0` instead.

### Alternative F: Activate Declarative `theme` Packs in `v0.1.0`

* **Pros:** Makes all declarative pack kinds runnable at `v0.1.0` GA.
* **Cons:** Contradicts [brand.md](./brand.md) CUJ 4 (which defers custom themes to `v0.2.0`) and requires a temporary theme loader.
* **Reason for Rejection:** Rejected by author: contradicts [brand.md](./brand.md) CUJ 4. Reserve `PackKind::Theme` in `v0.1.0` schema and activate themes in `v0.2.0`.

### Alternative G: Allow Cedar Policy Packs to Bundle Proposed `permit` Templates

* **Pros:** Lets publishers share starter permission presets for new tools.
* **Cons:** Breaks Sharbh's tighten-only `ConfigLayer` rule and risks weakening baseline Invariants 1–9b.
* **Reason for Rejection:** Rejected by author: violates Sharbh's tighten-only security boundary.

### Alternative H: Full Marketplace UI Inside `v0.1.0` GA

* **Pros:** Ships browse, sync, and mirrors at first GA.
* **Cons:** Delays `v0.1.0` Checkpoints `0C`–`0H` with catalog, mirror, and static-site work.
* **Reason for Rejection:** Rejected by author: delays core ADE GA ahead of runnable runtimes.

### Alternative I: Defer Entire Marketplace Schema to `v0.4.0`

* **Pros:** Defers all marketplace contracts to the final minor wave.
* **Cons:** Leaves `FF-036`, `FF-037`, `FF-134`, `FF-154`, and `FF-164` without a shared catalog contract.
* **Reason for Rejection:** Rejected by author: leaves landed `v0.1.0` features without a unified contract and forces breaking migrations later.

### Alternative J: Label Tier 2 `"Automated-Verified Community"` or Use LLM-as-Judge Gates

* **Pros:** Offers a familiar marketplace badge and tries to catch semantic prompt injection automatically.
* **Cons:** Static prompt-injection checks are bypassable, LLM judges are non-deterministic, and `"Verified"` contradicts [specs/sandbox.md](../specs/sandbox.md) §1.4.
* **Reason for Rejection:** Rejected by author: inflates trust and relies on non-deterministic checks. Rename Tier 2 to `Auto-Checked Community` with deterministic `Bucket D` hygiene and an explicit `"Not human-audited"` badge.

### Alternative K: Collapse to Two Trust Tiers (`Official` vs. `External`) in `v0.1.0`–`v0.2.0`

* **Pros:** Avoids operating a community CI check pipeline in early releases.
* **Cons:** Removes a structured provenance-checked community tier with cooldown, hygiene gates, and capability attenuation.
* **Reason for Rejection:** Rejected by author: gives up a structured provenance-checked community tier.

### Alternative L: First-Party Sharbh Billing, Creator Payouts, or Offline DRM

* **Pros:** Supports commercial plugins inside the official catalog UI.
* **Cons:** Requires payment processing, tax handling, refunds, and DRM checks that conflict with `AirgapLocal` zero-phone-home operation.
* **Reason for Rejection:** Rejected by author: adds payments and legal operations scope and conflicts with `AirgapLocal`. Paid packs use vendor-hosted federated registries only.

### Alternative M: Restrict Community Index Strictly to Sharbh's Permissive Allowlist

* **Pros:** Guarantees every listed pack matches `deny.toml` core rules.
* **Cons:** Excludes valid OSI copyleft packs and `CC-BY-4.0` non-code skills and themes from community discovery.
* **Reason for Rejection:** Rejected by author: excludes valid OSI copyleft and `CC-BY-4.0` non-code community packs.

### Alternative N: Default-Allow Copyleft Installs in the Client

* **Pros:** Installs any OSI-listed pack without an opt-in step.
* **Cons:** Exposes permissive-only teams to unexpected `GPL` or `AGPL` terms, especially inside compiled `.wasm` packs.
* **Reason for Rejection:** Rejected by author: creates surprise copyleft exposure. Default the client filter to `Permissive`-only with `UserGlobal`/`OrgMdm` opt-in for `osi-all`.

### Alternative O: Plain Ed25519 `index.json` Without Snapshot/Timestamp Chain

* **Pros:** Cuts signing logic to one detached signature check.
* **Cons:** Fails to block freeze, rollback, and mix-and-match index attacks.
* **Reason for Rejection:** Rejected by author: fails to defeat freeze, rollback, and mix-and-match attacks.

### Alternative P: YAML Manifests and Lockfiles in Runtime Crates

* **Pros:** Matches human-authored repository data ledgers (`AGENTS.md` §3).
* **Cons:** Violates the zero-YAML kernel wall (`FF-002`, `FF-126`) and breaks canonical RFC 8785 digest signing.
* **Reason for Rejection:** Rejected by author: violates `FF-002`/`FF-126` and canonical hashing rules. Use TOML and RFC 8785 JCS JSON or JSONL.

### Alternative Q: Separate Seventh Origin or `sharbh.dev/marketplace/` Duplicating `Sharbh Hub`

* **Pros:** Gives marketplace docs a standalone URL under `sharbh.dev`.
* **Cons:** Violates the six-origin matrix in [platforms.md](./platforms.md) and duplicates landed Phase 2 `srx-proto::hub`, `srx-policy::hub`, and `srx-sandbox::hub_download`.
* **Reason for Rejection:** Rejected by author: violates the six-origin matrix in [platforms.md](./platforms.md) and duplicates `Sharbh Hub` primitives. Host at `hub.sharbh.dev/marketplace/` inside `SharbhDev/sharbh-hub`.

### Alternative R: Parallel `pack.toml` and `.srx/packs.lock` Duplicating `ADR-0015`

* **Pros:** Keeps marketplace metadata decoupled from plugin runtime files.
* **Cons:** Creates manifest and lockfile fragmentation across `ADR-0015` plugins and marketplace listings.
* **Reason for Rejection:** Rejected by author: creates manifest and lockfile fragmentation. Extend `ADR-0015`'s canonical `plugin.toml`, `plugins.lock`, and `KERNEL_SCHEMA_VERSION = 5` tables instead.

---

## Non-Functional Requirements

### Security and Privacy

* **Zero covert egress:** Under `AirgapLocal`, `srx-proxy` emits zero outbound sockets. Revocation checks read local signed snapshots and imported capsules only.
* **Credential containment:** Vendor registry tokens live strictly in OS keychain or DPAPI via `srx-proxy --broker`. Cross-origin `302`/`307` redirects strip `Authorization`, `Cookie`, and secret headers.
* **Immutable execution:** Verified packs extract once into `0444` CAS storage and run from file descriptors. Zero install scripts execute during install or removal.
* **Protected workspace state:** `.srx/plugins.toml` and `plugins.lock` stay protected under `Cedar` `Invariant 3c`. Tainted agents cannot edit lockfiles or add registries.
* **Unbrickable recovery:** Recovery commands (`srx pack disable`, `srx pack remove`, `srx policy safe-mode`, `srx doctor`) run over `admin.sock` (`SO_PEERCRED`) and bypass marketplace overlays.
* **Supply-chain gates:** `Bucket D` rejects Bidi/Trojan-Source/tag Unicode, raw HTML, external beacons, and `SecretMatcher` hits. `Wasm` packs require a CycloneDX 1.6 SBOM and SLSA/Sigstore provenance.

### Performance, Storage, and Token Budgets

| Budget Item | Target Limit | Notes |
| :--- | :--- | :--- |
| `Zone 0` startup tokens on install | `0` tokens | Marketplace skills default to `manual_only = true`; pinned stubs `<= 8` (`FF-134`). |
| Local FTS5 search (`srx-catalog.db`) | `< 2 ms` | Runs offline over synced sparse index shards (`v0.2.0`). |
| `srx-proxy` RSS overhead | `<= 8–15 MiB` | Reuses `hub_download.rs` for sparse-index and OCI v1.1 pulls. |
| Lazy `srx-verify` worker RSS | `< 40 MB` | Spawns on demand; `0 MB` idle. |
| Static catalog page size (`hub.sharbh.dev`) | `<= 120 KB` gzip | `<= 100` rows per page; `0 B JS`; `0 B WASM`. |
| Emergency revocation delta capsule | `< 4 KiB` | Signed delta for USB, text, or QR import. |
| Declarative `.srxpkg` archive size | `<= 2–4 MiB` | Caps enforced before extraction (`tar.rs` + `.srxpkg` guards). |
| `Wasm` / bundle size (`v0.1.0` `0G`) | `<= 16 MiB` / `<= 32 MiB` | Hosted on Cloudflare R2 (`$0` egress) mirrored to GHCR. |
| Extra SQLite tables (`v0.1.0`) | `0` beyond `ADR-0015` `v5` | Reuses `ADR-0015` tables, `cas_pins`, and frozen `srx-audit.db`. |

### Rollout, Compatibility, and Rollback

* **Feature negotiation:** Gate daemon RPCs (`0x0380..=0x039F`) behind `CapFlags::MARKET_V1 = 1 << 19` (alongside `ADR-0015` `PLUGIN_V1 = 1 << 18`).
* **Schema forward compatibility:** `plugin.toml` and `plugins.lock` keep `manifest_schema = 1` with `required_features` and `optional_features`.
* **Crash atomicity and rollback:** `SkillInstaller` verifies dual digests before atomic pointer swap and supports `InstallFaultPoint` tests. Operators revert packs with `srx pack rollback <slug>`.
* **Monotonic epochs:** `min_seen_epoch` and `plugin_revocations` never rewind during `HolisticCheckpoint` restores.
* **Policy soak:** Community `forbid`-only Cedar packs support `PolicyMode::Observe` before `Enforce`.

---

## SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Clean Layer 3 composition over `ADR-0014` `Sharbh Hub` and `ADR-0015` `Plugin` contracts; zero duplicate lockfiles; zero new runtime crates (`44` preserved); six-origin matrix preserved; `AirgapLocal` native with `< 4 KiB` delta capsules; `0` default `Zone 0` tokens; `$0` egress R2 plus GHCR blob hosting. |
| **Weaknesses** | No browser-side fuzzy search on `0 B JS` `hub.sharbh.dev/marketplace/`; manual mirror refresh cadence in `AirgapLocal`; extra `srx-proxy` IPC hop on online pulls; `v0.1.0` defers custom theme activation to `v0.2.0`. |
| **Opportunities** | Unified signed catalog across model weights, skills, MCP manifests, policies, themes, and `v0.1.0` `WASI 0.3` plugins; clean path for enterprise private catalogs and paid vendor registries; audit-ready SPDX and SBOM posture. |
| **Threats** | Compromised community signing keys; subtle prose prompt injection in `SKILL.md`; Cloudflare Pages `20,000`-file cap past `~4,000–5,000` packs; remote MCP server schema drift or abuse triage load. |

---

## STRIDE Threat Model

| Category | Threat Example | Mitigation Control |
| :--- | :--- | :--- |
| **Spoofing** | Forged index or pack impersonates Sharbh `Official`. | Pinned `TUF` + `DSSE` Ed25519 chain and `.srx/allowed_signers`; offline Sigstore Bundle v0.3; strict `<registry>/<ns>/<slug>` coordinates with zero fallback. |
| **Tampering** | Modified `.srxpkg` archive, rollback snapshot, or altered remote MCP `tools/list`. | Dual digests (`SHA-256` + `BLAKE3` Merkle root) in `0444` CAS; non-rewindable `min_seen_epoch` and `plugin_revocations`; `pinned_tools_sha256` (`ToolSchemaDriftBlocked`); `Invariant 3c` on `plugins.lock`. |
| **Repudiation** | Unattributed pack install or revoked signer action. | Every install, approval, and revocation logs to frozen append-only `srx-audit.db::attestations` and `audit_events` with `ApprovalReceipt` and key ID. |
| **Information Disclosure** | Auth token leak on CDN redirect; secret embedded in `SKILL.md`. | `hub_download.rs` + `allow_unauthenticated_blob_redirect` strip headers on cross-origin `302`/`307`; `SecretMatcher` in `Bucket D`; OS-keychain token custody in `srx-proxy --broker`. |
| **Denial of Service** | Tar bomb, broken `forbid` Cedar rule, or `Zone 0` token flood. | `FF-010` PAX bounds + `.srxpkg` caps; isolated overlay evaluation plus `admin.sock` bypass; `<= 64` rules/pack and `<= 256` total; `manual_only = true` default (`<= 8` pinned stubs). |
| **Elevation of Privilege** | `SKILL.md` claims higher `TrustRank`; MCP runs `npx`/`sh -c`; `forbid` pack targets `Srx::User`. | `SkillCapabilityFrame` clamps `TrustRank`; hard launcher ban; AST gate rejects `Srx::User`, templates, arithmetic, and wildcards; `AgentRole` stays subset-only. |

---

## Competitive Positioning and TCO

| Capability | Sharbh Marketplace (`Sharbh Hub`) | VS Code Marketplace | OpenCode / ClawHub Skills | Homebrew Taps | Official MCP Registry |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Central backend TCO** | Low (static Hub + R2 `$0` egress + GHCR) | High (hosted API, CDN, DB) | Medium (hosted web dir) | Low (GitHub-hosted) | Medium (hosted API) |
| **`AirgapLocal` mirror + `< 4 KiB` delta CRL** | Native | Limited (manual `.vsix`) | None | Partial (local mirror) | None |
| **Runtime capability confinement** | `Cedar` + `SkillCapabilityFrame` + `v0.1.0` `WASI 0.3` | Process trust (`exthost`) | None (prose/shell) | Unsandboxed OS install | Caller-defined |
| **MCP launcher ban + `tools/list` drift pin** | Native | Partial | None | None | None |
| **Client license default filter** | `Permissive`-only (opt-in `osi-all`) | None | None | None | None |
| **Static web catalog JS footprint** | `0 B JS`, `0 B WASM` | Heavy SPA | JS SPA | Static/GitHub | JS SPA |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Job-to-be-Done | Key Friction Addressed | Switching Cost |
| :--- | :--- | :--- | :--- |
| **Solo Airgap Developer** | Add signed local skills, MCP configs, and `Wasm` plugins without internet access. | Zero covert phone-home; `file://` `.srxpkg` and `< 4 KiB` delta CRLs. | Low: one `plugin.toml` wraps existing `SKILL.md` or MCP JSON. |
| **OSS Pack Publisher** | Distribute a signed pack once across desktop, TUI, and `hub.sharbh.dev`. | Deterministic `srx pack build`/`sign`; no proprietary store lock-in. | Low: standard `DSSE`/`SSHSIG`/Sigstore and SPDX 2.3 metadata. |
| **Enterprise SecOps** | Enforce permissive licenses, cooldowns, and private mirrors across teams. | `OrgMdm` registry allowlist, `Permissive`-only default, non-bricking `forbid` overlays. | Medium: initial mirror sync pipeline and `.srx/allowed_signers` setup. |
| **Commercial Vendor** | Ship paid extensions without giving Sharbh billing or DRM custody. | Vendor-hosted federated registry with OS-keychain auth over the same protocol. | Medium: host static sparse index plus authenticated OCI/HTTPS blob endpoint. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Risk (S/O/D) | Mitigation | Recovery Command |
| :--- | :--- | :---: | :--- | :--- |
| **Stale `AirgapLocal` mirror (`> 14 d`)** | New installs blocked; pinned packs keep running. | Med / Med / Low | Stale-horizon split with `RevocationSnapshotStale` badge. | `srx mirror import <bundle>` |
| **Compromised community signer key** | Malicious update published in index. | High / Low / Low | `72 h` dual-witness cooldown + `BySignerKey` revocation + `< 4 KiB` delta capsule. | `srx mirror import <capsule>` / `srx pack status` |
| **Remote HTTP MCP tool rug-pull** | Server changes tool schema or description post-install. | High / Med / Low | `pinned_tools_sha256` drift check fails closed (`ToolSchemaDriftBlocked`). | `srx pack inspect` + `srx pack approve` |
| **Faulty `forbid`-only Cedar overlay** | Runtime eval error or over-broad agent block. | High / Med / Low | Isolated per-pack eval + `Srx::User` ban + `admin.sock` bypass + `BlockExplainCard`. | `srx pack disable <slug>` / `srx policy safe-mode` |
| **Cloudflare Pages `20,000`-file cap (`> 5,000` packs)** | Static `hub.sharbh.dev/marketplace/` deploy fails. | Med / Low / Low | Latest-only detail pages + sharded `<= 100`-row pagination + R2 exit trigger. | Migrate static HTML output to Cloudflare R2 |
| **`Zone 0` inline stub saturation (`> 8` skills)** | Startup prompt budget exceeded; cache thrash. | Low / Med / Low | Default `manual_only = true` (`0` tokens) + FTS5 `skill_search` meta-tool. | `srx pack slots` |
| **Non-code pack uses `CC0-1.0`/`CC-BY-4.0`** | Publisher rejected by strict OSI check. | Low / Med / Low | Explicit community index allowance for `CC0-1.0` and `CC-BY-4.0` on non-code kinds. | Validate with `srx pack check` |
| **Future `plugins.lock` opened by older `srx`** | Older client overwrites unknown fields. | Med / Low / Low | Fail closed on unknown `required_features`; refuse to mutate incompatible schema. | Upgrade `srx` or inspect read-only |

---

## Additional Resources

* [Master Architecture](./architecture.md)
* [Release Roadmap](./roadmap.md)
* [Dedicated Platforms (`Sharbh Hub` and `Gateway`)](./platforms.md)
* [Unified Plugin Ecosystem](./plugins.md)
* [Unified Web Platform Design](./portal.md)
* [Brand Design System](./brand.md)
* [Swarm Command Lifecycle](./swarm.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [ADR-0014: Dedicated Platforms](../adr/0014-platforms.md)
* [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md)
* [Feature Freeze](../features/freeze.md)
* [Normative Specs](../specs/README.md): [proto](../specs/proto.md), [kernel](../specs/kernel.md), [sandbox](../specs/sandbox.md), [compute](../specs/compute.md), [agent](../specs/agent.md), [surfaces](../specs/surfaces.md), and [verify](../specs/verify.md).

---

## Future Improvements

* **Signed community advisory feeds:** Add optional third-party vulnerability feeds mapped into `srx-advisory.db` after `v0.2.0` ships.
* **Cluster `wasmCloud` burst:** Deploy `async-distributable` `sharbh:core@1.0.0` plugins to optional cluster lattices after `v0.4.0`.
* **Cross-org transitive dependency resolution:** Re-evaluate depth-`> 1` `Collection` graphs only if real publisher demand justifies solver complexity.
* **Static HTML migration to Cloudflare R2:** Move `hub.sharbh.dev/marketplace/` HTML hosting from Cloudflare Pages to R2 when the catalog passes `5,000` packs.

---

## Detailed Implementation Plan

This unified file list covers every documentation, schema, runtime, test, and workflow change across Waves 0–3. Zero implementation code appears here; signatures and contracts live in `## Technical Plan (Architecture)`.

### Target Files to Create and Modify

#### Wave 0 (`v0.0.1` Canonical Docs, ADR, Freeze, Specs, and Glossary)

1. `[marketplace.md](./marketplace.md)` (Create) — Publish the finalized Sharbh Marketplace design document over `Sharbh Hub` and `ADR-0015`.
2. `[README.md](./README.md)` (Modify) — Register `marketplace.md` in the Technical Design Documents table.
3. `adr/0016-marketplace.md` (Create) — Record `# ADR-0016: Federated Signed Pack Marketplace over Sharbh Hub` locking zero-new-crate ownership, six-origin `hub.sharbh.dev` reuse, `ADR-0015` manifest/lockfile reuse, `srx-sandbox::hub_download` sole egress, three named trust tiers, non-bricking `forbid`-only overlays, and SPDX/licensing walls.
4. `[adr/README.md](../adr/README.md)` (Modify via `cargo xtask docs sync`) — Auto-sync the `ADR-0016` index row.
5. `[freeze.md](../features/freeze.md)` (Modify) — Append `FF-167` (`v0.1.0` local marketplace metadata on `ADR-0015` `plugin.toml`/`plugins.lock`, overlays, and `Wasm` SBOM gate), `FF-168` (`v0.2.0` federated `hub.sharbh.dev` sparse index, OCI pulls through `srx-sandbox::hub_download`, mirrors, `< 4 KiB` delta capsules, `srx-catalog.db`, and `0 B JS` `hub.sharbh.dev/marketplace/`), and `FF-169` (`v0.3.0` `srx-web` live catalog browse). Reconcile `FF-010`, `FF-036`, `FF-037`, `FF-064`, `FF-134`, `FF-154`, `FF-164`, and Section 12 refused anti-features.
6. `[platforms.md](./platforms.md)`, `[plugins.md](./plugins.md)`, and `[portal.md](./portal.md)` (Modify) — Document `hub.sharbh.dev/marketplace/` sharded static routes (`0 B JS`, `0 B WASM`, `<= 120 KB` gzip, latest-only detail pages), static cross-link from `sharbh.dev`, coalesced decoupled CI deploy, Cloudflare R2 plus GHCR blob hosting, and the `> 5,000`-pack R2 HTML exit trigger.
7. `[specs/README.md](../specs/README.md)` and `[proto.md](../specs/proto.md)`, `[kernel.md](../specs/kernel.md)`, `[sandbox.md](../specs/sandbox.md)`, `[compute.md](../specs/compute.md)`, `[agent.md](../specs/agent.md)`, `[surfaces.md](../specs/surfaces.md)`, `[verify.md](../specs/verify.md)` (Modify) — Document `CapFlags::MARKET_V1` (`1 << 19`), RPC `0x0380..=0x039F`, `~/.config/srx/registries.toml`, `allow_unauthenticated_blob_redirect`, `plugin_signed`, `forbid`-only overlays, `manual_only`, `pinned_tools_sha256`, and `SSHSIG`/Sigstore/SPDX/SBOM gates.
8. `[ste-glossary.toml](../.srx/ste-glossary.toml)` (Modify) — Register `PackKind`, `PackTrustTier`, `SrxPkg`, `SparseIndex`, `RevocationList`, `RevocationSnapshotStale`, `SkillCapabilityFrame`, `BlockExplainCard`, `ToolSchemaDriftBlocked`, and `PackLockDrift` as Technical Names.

#### Wave 1 (`v0.1.0` Local Marketplace Contracts + `0G` `Wasm` + `0H` Collab — `0` New Crates, `0` Extra Tables Beyond `ADR-0015` `v5`)

9. `[version.rs](../crates/srx-proto/src/version.rs)`, `[policy.rs](../crates/srx-proto/src/policy.rs)`, `[hub.rs](../crates/srx-proto/src/hub.rs)`, `crates/srx-proto/src/market.rs` (Create), `[lib.rs](../crates/srx-proto/src/lib.rs)` (Modify) — Extend `hub.rs` with `mcp/` and `roles/` target roles; add `CapFlags::MARKET_V1 = 1 << 19`, RPC constants `0x0380..=0x039F`, `PackKind`, `PackTrustTier` (`TrustRank` `{Official -> VerifiedArtifact(3), AutoCheckedCommunity -> RepoUnverified(1), Quarantined -> UntrustedExternal(0)}`), `SparseIndexEntry`, and `RevocationList`.
10. `[tar.rs](../crates/srx-sys/src/tar.rs)` and `[lib.rs](../crates/srx-sys/src/lib.rs)` (Modify) — Layer `.srxpkg` caps (declarative `<= 2–4 MiB`, `.wasm` `<= 16 MiB`, bundle `<= 32 MiB`, Windows reserved names, case-insensitive collision rejection, dual digests) onto landed `FF-010` PAX safe extraction.
11. `[Cargo.toml](../crates/srx-verify/Cargo.toml)`, `crates/srx-verify/src/market.rs` (Create), `[dsse.rs](../crates/srx-verify/src/dsse.rs)`, `[sbom.rs](../crates/srx-verify/src/sbom.rs)`, `[lib.rs](../crates/srx-verify/src/lib.rs)`, `crates/srx-verify/tests/market.rs` (Create) — Add `ssh-key` (`default-features = false, features = ["sshsig", "ed25519"]`). Implement `SSHSIG`/`.srx/allowed_signers`, offline Sigstore Bundle v0.3 verification, SPDX 2.3 worst-case classification (`Permissive`-only default plus `CC0-1.0`/`CC-BY-4.0` non-code allowlist), dual-witness cooldown (`72 h` default), offline revocation/snapshot checks, and CycloneDX 1.6 SBOM plus SLSA/Sigstore verification for `PackKind::Wasm`.
12. `[engine.rs](../crates/srx-policy/src/engine.rs)`, `[hub.rs](../crates/srx-policy/src/hub.rs)`, `crates/srx-policy/src/overlay.rs` (Create), `[lib.rs](../crates/srx-policy/src/lib.rs)`, `[tests/policy.rs](../crates/srx-policy/tests/policy.rs)` (Modify) — Extend `hub.rs` for `mcp/`/`roles/`, cooldown, and `Tombstone`; add `plugin_signed: bool` and `pack_trust_tier: Option<PackTrustTier>` to `PolicyContext`; fix `Srx::Plugin` (`peer_verified` overload and hardcoded `signed = false`) and `reload_bundle` stub (line `654`); implement non-bricking `forbid`-only AST/schema/complexity checks, per-pack diagnostic isolation, `SkillCapabilityFrame`, `BlockExplainCard`, and `PolicyMode::Observe` soak.
13. `[skill.rs](../crates/srx-mcp/src/skill.rs)`, `crates/srx-mcp/src/pack.rs` (Create), `[policy.rs](../crates/srx-mcp/src/policy.rs)`, `[lib.rs](../crates/srx-mcp/src/lib.rs)`, `[tests/skills.rs](../crates/srx-mcp/tests/skills.rs)` (Modify) — Generalize `FF-036` staging, CAS swap, and rollback to `.srxpkg` wrapping `ADR-0015` `plugin.toml`. Add `manual_only: bool` (`default = true`), `Bucket D` hygiene lint, hard ban on `npx`/`uvx`/`docker`/shell MCP launchers, `pinned_tools_sha256` drift blocking (`ToolSchemaDriftBlocked`), and `<registry>/<ns>/<pack>:<tool>` namespacing.
14. `[kernel_db.rs](../crates/srx-store/src/kernel_db.rs)`, `[audit_db.rs](../crates/srx-store/src/audit_db.rs)`, `[config.rs](../crates/srx-kernel/src/config.rs)`, `[mdm.rs](../crates/srx-kernel/src/mdm.rs)` (Modify) — Reuse `ADR-0015` `KERNEL_SCHEMA_VERSION = 5` non-rewindable tables (`plugins_installed`, `plugin_repo_approvals`, `plugin_revocations`, `plugin_health`, `plugin_taps`), persist `min_seen_epoch`, write `srx-audit.db` receipts, and load `UserGlobal`/`OrgMdm` `~/.config/srx/registries.toml` plus license, cooldown, and TTL overrides.
15. `[prompt.rs](../crates/srx-agent/src/prompt.rs)` and `[types.rs](../crates/srx-agent/src/types.rs)` (Modify) — Enforce `!manual_only` filter (`0` `Zone 0` tokens on install, `<= 8` pinned stubs, frozen per `SessionId`) and tool-subset-only community `AgentRole` validation.
16. `[lib.rs](../crates/srxd/src/lib.rs)`, `[server.rs](../crates/srxd/src/server.rs)`, `[main.rs](../crates/srx/src/main.rs)`, `[client.rs](../crates/srx/src/client.rs)` (Modify) — Wire RPCs `0x0380..=0x039F`, enforce `admin.sock` (`SO_PEERCRED`) overlay bypass for recovery commands, and implement `srx pack {init,check,build,sign,add,inspect,approve,slots,status,verify,rollback,disable,dev}` (with opt-in `--verify-cvc5`) plus `srx doctor --json`.
17. `[runtime.rs](../crates/srx-wasm/src/runtime.rs)`, `crates/srx-collab/src/packs.rs` (Create), `[security.rs](../crates/srx-mobile/src/security.rs)` (Modify) — Bind `PackKind::Wasm` catalog checks to `ADR-0015` `0G` (`sharbh:core@1.0.0`, HMAC-verified `.cwasm`), add shared `plugins.lock` validation in `srx-collab` (`0H`), and add biometric `InstallPlugin` approval in `srx-mobile` (`0E`).

#### Wave 2 (`v0.2.0` Federated Hub Marketplace, Mirrors, `theme` Packs, and `0 B JS` `hub.sharbh.dev/marketplace/`)

18. `[types.rs](../crates/srx-sandbox/src/types.rs)`, `[ssrf.rs](../crates/srx-sandbox/src/ssrf.rs)`, `[hub_download.rs](../crates/srx-sandbox/src/hub_download.rs)`, `[tests/proxy_receipt.rs](../crates/srx-sandbox/tests/proxy_receipt.rs)` (Modify) — Add `allow_unauthenticated_blob_redirect: bool` (`#[serde(default)]`) to `PinnedAllowRule`; extend `hub_download.rs` for sparse-index JSONL and OCI v1.1 pulls over existing `tokio-rustls` (`ring`).
19. `crates/srx-store/src/catalog_db.rs` (Create) — Add rebuildable `srx-catalog.db` (FTS5 `< 2 ms` offline search) and `srx-advisory.db` (revocations and tombstones) outside `srx-kernel.db` and `srx-audit.db`, integrated with `run_orphan_gc`.
20. `[main.rs](../crates/srx/src/main.rs)`, `[app.rs](../crates/srx-tui/src/app.rs)`, `[daemon.rs](../crates/srx-tui/src/daemon.rs)`, `[render.rs](../crates/srx-tui/src/render.rs)`, `[overlay.rs](../crates/srx-kit/src/overlay.rs)`, `[types.rs](../crates/srx-kit/src/types.rs)`, `[security.rs](../crates/srx-ui/src/security.rs)`, `[state.rs](../crates/srx-ui/src/state.rs)`, `[workspace.rs](../crates/srx-ui/src/workspace.rs)` (Modify) — Add `srx pack search`, `srx mirror {export,import}` (`< 4 KiB` delta capsules), `srx registry {add,login}`, depth-1 `Collection` approval UX, `ApprovalCard`, `BlockExplainCard`, and `v0.2.0` `PackKind::Theme` activation.
21. `[ingest.rs](../crates/srx-site/src/ingest.rs)`, `[routes.rs](../crates/srx-site/src/routes.rs)`, `[verify.rs](../crates/srx-site/src/verify.rs)`, `crates/srx-site/src/marketplace.rs` (Create), `[tests/integration.rs](../crates/srx-site/tests/integration.rs)`, `[website.yml](../.github/workflows/website.yml)` (Modify) — Render sharded `hub.sharbh.dev/marketplace/{skills,themes,mcp,roles,policies,plugins}/` (`<= 100` rows/page, `<= 120 KB` gzip, `0 B JS`, `0 B WASM`, zero `<input type="search">`), latest-only detail pages, `/marketplace/all/`, static cross-link from `sharbh.dev`, coalesced decoupled CI deploy, and the `> 5,000`-pack R2 HTML exit trigger.

#### Wave 3 (`v0.3.0` Web Catalog Parity)

22. `crates/srx-web/src/market.rs` (Create, `v0.3.0`) — Add live catalog browse in `srx-web` / `app.sharbh.dev` over `srx-proto`.

### Verification Plan

* **Docs, licensing, and crate walls:** Run `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask validate`, and `cargo deny check`. Run `cargo tree` checks confirming zero `rustls`, `hyper`, `reqwest`, `serde_yaml`, `aws-lc-rs`, or `openssl-sys` edges in `srxd`, `srx-kernel`, `srx-store`, `srx-policy`, `srx-mcp`, and `srx-vcs`. Assert runtime workspace crate count equals `44`.
* **Archive security (`srx-sys`):** Unit and fuzz tests on `FF-010` PAX extraction plus `.srxpkg` caps rejecting symlinks, hardlinks, `..`, Windows reserved names, case-insensitive collisions, and tar bombs.
* **Provenance, airgap, and SPDX (`srx-verify` and `srx-policy::hub`):** Verify `TUF` + `DSSE` Ed25519, `SSHSIG`, offline Sigstore Bundle v0.3, non-rewindable `min_seen_epoch`, `72 h` dual-witness cooldown, `14 d` `AirgapLocal` stale-horizon split (`RevocationSnapshotStale`), `< 4 KiB` delta capsules, SPDX 2.3 boolean expressions (`MIT AND GPL-3.0-only` blocked under `Permissive`-only default), `CC0-1.0`/`CC-BY-4.0` non-code acceptance, and CycloneDX 1.6 SBOM for `PackKind::Wasm`.
* **Policy and recovery (`srx-policy`):** Test `Srx::Plugin.signed` wiring, atomic `reload_bundle`, AST rejection of `permit`/templates/arithmetic/`Srx::User`/wildcards, per-pack diagnostic isolation, `admin.sock` `SO_PEERCRED` recovery bypass, and `SkillCapabilityFrame` clamping.
* **Install atomicity, `Zone 0`, and MCP guards (`srx-mcp` and `srx-agent`):** Run `InstallFaultPoint` crash-atomicity and rollback tests. Verify `manual_only = true` (`0` `Zone 0` tokens, `<= 8` pinned stubs), `Bucket D` Trojan-Source/HTML/beacon/secret rejection, MCP launcher ban, and `pinned_tools_sha256` drift blocking (`ToolSchemaDriftBlocked`).
* **Egress proxy (`srx-sandbox::hub_download`):** Verify `allow_unauthenticated_blob_redirect` strips auth headers on cross-origin `302`/`307`, blocks SSRF IPv4/IPv6 ranges, enforces byte caps, and emits zero outbound sockets under `AirgapLocal`.
* **Static web catalog (`srx-site`):** Verify bit-for-bit deterministic output, zero `.js` and `.wasm` files in `dist/`, `<= 120 KB` gzip per `/marketplace/*` page, zero `<input type="search">` elements, and golden-vector JSONL parity.
* **Formatting and static analysis:** Run `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.

---

*Drafted with EGM*
