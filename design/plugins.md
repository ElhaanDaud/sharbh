# Sharbh Plugin Ecosystem Design

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted Design Draft (`egm-draft` Finalized)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-23`
* **Scope:** Staged unified plugin ecosystem (`v0.1.0` through `v0.4.0`), `plugin.toml` + RFC 8785 `JCS` + `BLAKE3` Merkle lockfile, non-rewindable trust tables (`KERNEL_SCHEMA_VERSION = 5`), `O(1)` `Cedar` templates, `UiSlotTree`, `ADR-0014` `DSSE`/`TUF`/`Sharbh Hub` alignment, and modular `WASI 0.3` `srx-wit` worlds.
* **Cross-References:** [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md) | [ADR-0014: Dedicated Platforms and Signed Hub](../adr/0014-platforms.md) | [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md) | [Design Index](./README.md) | [Feature Freeze](../features/freeze.md)

---

## Overview

Sharbh needs one clean-room plugin ecosystem across all six surfaces (`CLI`, `TUI`, `Desktop GUI`, `Web`, `Mobile/Tablet`, and `TV`) from `v0.1.0` through `v0.4.0`.

This design puts nine contribution types (`Skill`, `Rule`, `Subagent`, `Hook`, `McpServer`, `UiSlot`, `Theme`, `Language`, and `WasmComponent`) inside one versioned unit called a `Plugin`. Each `Plugin` uses one `plugin.toml` manifest (`schema_version = 1`), one RFC 8785 `JCS` signing envelope, one regular-file `BLAKE3` Merkle lockfile, and one `Cedar` capability model.

Sharbh stages execution without a rewrite of manifests or trust rules:

* **`v0.1.0` (`0A`–`0F`, Minimal Kernel):** Zero new crates. `UserGlobal` local bundles and pinned Git commits, `SKILL.md`, `MCP`, passive rules, `UserGlobal`-only themes, `.scm` overlays with bounded `syntect` DFAs and operator-approved `SandboxTier 2` LSP profiles, and unified `srx-kit::UiSlotTree`. `srx-webview` lands at `0F` for out-of-process `ui://` panels (`FF-154`).
* **`v0.1.0` (`0G`, Local `WASI 0.3` Parity):** `srx-wasm` and `srx-wit` land for local signed `WASI 0.3` RSCode/Zed parity (`FF-154`, `FF-164` symlink-safe unpack), using reconciled `sharbh:core@1.0.0`, `wasmtime >= 48.0.12` LTS, handle-scoped `cas-stream`, 4-state `gate-decision`, and OS-keyring HMAC-verified sealed `.cwasm` FDs.
* **`v0.2.0` (Ecosystem and Repo Trust):** Repo-scoped `.srx/plugins.toml` with `TrustedRepoHead` approval, `DSSE`/`TUF`/`SSHSIG` static Git `Tap` indexes (reusing `Sharbh Hub` sparse-index from [ADR-0014](../adr/0014-platforms.md) as default official `Tap`), witness-anchored `72 h` age-gates (`FF-037`), `[plugins.mirrors]`, local CRL tombstones, and install-time foreign importers (`FF-075`/`FF-101`) with shell-hook lifting and quarantine.
* **`v0.3.0` (Web `ui://` and Read-Only TV):** Sandboxed iframe `MCP Apps` in `srx-web` (`FF-106`) and read-only TV projection (`FF-080`).
* **`v0.4.0` (Hub `WASI 0.3` and Fleet Scale):** `WASI 0.3` Hub plugin manifests ([ADR-0014](../adr/0014-platforms.md) Phase 4), OCI transport (`rustls` + `ring`), offline Sigstore/Rekor `TrustedRoot`, `iroh` CRL gossip, and `srx-cluster`/`wasmCloud` burst.

## The Problem

Sharbh splits extensibility across isolated mechanisms before `v0.1.0` ships:

1. **Format fragmentation:** `SKILL.md` bundles (`srx-mcp::skill`), `MCP` servers (`srx-mcp::manager`), passive themes (`FF-064`), and deferred `srx-wasm` ([ADR-0007](../adr/0007-sandbox.md)) each define separate metadata, verification, and lifecycle rules.
2. **Runtime and license constraints:** Rival ecosystems depend on Node/Bun JavaScript extension hosts, native `.dylib`/`.so` dynamic libraries, or mandatory SaaS marketplaces. Those choices violate Sharbh's `<50 MiB` `srxd` idle-RSS budget, `AirgapLocal` default, clean-room `MIT` boundary, and `Cedar` confinement rules.
3. **Supply-chain and clone-time exposure:** Unpinned packages, forgeable Git commit dates, raw YAML manifests, unverified AOT `.cwasm` caches, and auto-activated repo files create prompt-injection, TOCTOU, and revocation-rollback holes (`OWASP ASI04`).
4. **Live spec and codebase gaps:** `crates/srx-policy/src/engine.rs` hardcodes `signed = false` on `Srx::Plugin` resources, `CapFlags` already occupies bit `17` (`PQC_ENVELOPE_V2`), [specs/proto.md](../specs/proto.md) drifts from [ADR-0007](../adr/0007-sandbox.md) on `sharbh:core` version and `cas-stream` handle scoping, and [specs/kernel.md](../specs/kernel.md) does not exclude plugin trust state from `HolisticCheckpoint` rollback.

Without one staged contract now, `v0.1.0` will accumulate incompatible config schemas and `v0.4.0` `WASI 0.3` plugins will require a breaking migration.

## Goals

* **G-1 (Unified contract, zero rewrite):** Ship one `plugin.toml` manifest (`schema_version = 1`, `required_features`/`optional_features`) compiled to RFC 8785 `JCS` JSON for signing and IPC across `v0.1.0` through `v0.4.0`.
* **G-2 (Zero new Track A crates):** Reuse existing crates (`srx-mcp`, `srx-policy`, `srx-kernel`/`srx-store`, `srx-kit`, `srx-verify`, and `v0.4.0` `srx-wasm`/`srx-wit`) inside the frozen 44-crate cap.
* **G-3 (Zero ambient execution and fail-closed trust):** Enforce zero auto-activation on clone, committed-`HEAD`-only `.srx/plugins.toml` reads, non-rewindable SQLite trust/approval/CRL tables excluded from `HolisticCheckpoint`, and constant `O(1)` statically verified `Cedar` template policies.
* **G-4 (Decentralized airgap-ready supply chain):** Operate with zero mandatory SaaS registry across offline local bundles, pinned Git commits, optional TUF-signed static Git taps, `[plugins.mirrors]`, witness-anchored `72 h` age-gates, and OCI (`v0.4.0`).
* **G-5 (Native six-surface UI without WebView bloat):** Unify `srx-kit::TuiFallbackNode`, `FF-077`, and plugin UI slots into one canonical `UiSlotTree` IR for all six surfaces, staging `ui://` HTML strictly as optional enhancement in `v0.2.0`/`v0.3.0`.
* **G-6 (Strict resource and token bounds):** Keep idle plugins at `0 MB` RAM (`ResourceLeaseBroker` Eviction Rank 0), default plugin `SKILL.md` stubs to `manual_only: true` (`Zone 0 <= 8` stubs, `<= 600` tokens), quarantine per `(plugin_id, bundle_digest)`, and preserve `srx --safe-mode` recovery.
* **G-7 (Safe foreign migration):** Transpile foreign declarative assets at install time (`v0.2.0`) under `Transpile != Endorse` taint clamping, shell-hook lifting, and `SandboxTier 1`/`Tier 2` quarantine for opaque scripts.
* **G-8 (Complete strategic and ADR compliance):** Include all five mandatory Sharbh analytical frameworks (`SWOT`, `STRIDE`, `Competitive Positioning and TCO`, `JTBD/Personas/Switching Costs`, and `FMEA`) and align with [ADR-0015](../adr/0015-plugin.md) and [ADR-0014](../adr/0014-platforms.md).

## Non-Goals

* **NG-1:** No mandatory central SaaS registry or hosted marketplace.
* **NG-2:** No native Rust `.dylib`/`.so` dynamic plugins.
* **NG-3:** No Node/Bun JavaScript extension host or VS Code `exthost` runtime bridge.
* **NG-4:** No 45th Track A crate (`srx-plugin`) and no separate `specs/plugin.md` specification.
* **NG-5:** No YAML parser dependency inside `srxd` or `srx-kernel`.
* **NG-6:** No `ALTER TABLE` or new tables inside frozen `srx-audit.db` (`7` tables, `14` triggers).
* **NG-7:** No compiled Tree-sitter grammar binaries or in-process `wasmtime` inside `srx-editor` (`FF-042`).
* **NG-8:** No repo-scoped activation of `theme`, `font`, or `icon` contributions (`INV-SURF-02`).

## Resolved Anchors

All 12 brainstorm decisions and three codebase checks are locked:

* **Anchor 1 (`KERNEL_SCHEMA_VERSION = 5`):** `crates/srx-store/src/ddl.rs` on `origin/main` is at `KERNEL_SCHEMA_VERSION = 4` (`57` tables). The five non-rewindable plugin `STRICT` tables land in `KERNEL_SCHEMA_VERSION = 5` (`v4 -> v5` forward-only migration, `62` tables).
* **Anchor 2 (`specs/compute.md` `srx-mcp` section):** [specs/compute.md](../specs/compute.md) owns `srx-mcp` responsibilities in Section `1.1` and a new Section `2.7` directly after `2.6`.
* **Anchor 3 (`features/freeze.md` starting ID):** Live max ID in [features/freeze.md](../features/freeze.md) on `origin/main` is `FF-166` (including `FF-142`, `FF-154`, and `FF-164`). New plugin freeze rows start at `FF-167` (`FF-167`–`FF-172`).

## Critical User Journeys (CUJs)

### CUJ 1: Offline Local Plugin Install (`v0.1.0`)

* **Given:** A developer runs `srx` in `AirgapLocal` mode with a local `plugin.toml` directory bundle that holds one `SKILL.md`, one `UserGlobal` theme, and one `.scm` highlight overlay.
* **When:** The developer runs `srx plugin install ./my-bundle`.
* **Then:** `srx-mcp` normalizes `plugin.toml` to RFC 8785 `JCS` JSON, computes the regular-file `BLAKE3` Merkle digest (rejects symlinks, hardlinks, and case collisions), verifies WCAG `>= 4.5:1` contrast without changes to `SafetyCapsuleLock`, stages in `0700` temp storage, commits to CAS, records the `UserGlobal` install in `srx-kernel.db` with `manual_only: true`, and emits a `FULL`-sync `audit_events` row.

### CUJ 2: Cloned Repository Plugin Approval Across Surfaces (`v0.2.0`)

* **Given:** A developer clones a repository that commits `.srx/plugins.toml` and `.srx/plugins.lock` with one `MCP` server, one `UiSlotTree` diagnostic chip, and one repo theme entry.
* **When:** The developer opens the repository and invokes the `MCP` tool on `CLI` (non-TTY), `Desktop GUI`, `Mobile`, or `TV`.
* **Then:** `srxd` reads `.srx/plugins.toml` strictly from committed `HEAD`, rejects repo theme activation (`INV-SURF-02`, offers `"Install to UserGlobal?"` preview), keeps the plugin `Dormant` until demand, and blocks execution with a five-bucket capability diff. Non-TTY `CLI` exits fast with `srx plugin approve <id> --digest <sha256>`. `GUI` shows a non-focus-stealing banner (`Alt+A`). `Mobile` shows `PluginApprovalCard` with OS `BiometricAssertion`. `TV` shows a read-only chip plus companion QR step-up. After approval, `srxd` writes a durable non-rewindable grant in `plugin_repo_approvals`.

### CUJ 3: Foreign Agent Bundle Import with Hook Lifting (`v0.2.0`)

* **Given:** A developer owns a Claude, Cursor, Antigravity, or Codex plugin folder with `SKILL.md`, an `MCP` manifest that uses `npx -y` and `${API_TOKEN}`, and two shell `PreToolUse` hooks (one path-denial guard and one opaque script).
* **When:** The developer runs `srx plugin import --from claude ./foreign-dir --dry-run`, then confirms import.
* **Then:** Sharbh prints a four-bucket Compatibility Report (`Imported Native`, `Adapted`, `Quarantined`, `Unsupported`), clamps imported text to `TrustRank::UntrustedExternal` (`Transpile != Endorse`), strips Bidi and ANSI escapes, rejects `npx -y` and `${API_TOKEN}` until pinned to a local binary and keyring `SecretSlot`, lifts the path-denial guard into a `Cedar` `forbid` rule, quarantines the opaque script behind `SandboxTier 1` (strict `AirgapLocal` on macOS/Windows) or `SandboxTier 2` plus human approval, and writes the transpiler 3-tuple into `plugins.lock`.

### CUJ 4: Emergency CRL Revocation and `HolisticCheckpoint` Safety (`v0.2.0` / `v0.4.0`)

* **Given:** An active plugin appears later in a TUF-signed `Tap` CRL tombstone (or the operator revokes it locally), and the developer restores a workspace with `HolisticCheckpoint`.
* **When:** `srxd` refreshes the `Tap` index or receives `<4 KiB` `iroh` CRL gossip (`v0.4.0`), and then runs a `HolisticCheckpoint` restore.
* **Then:** `srxd` bypasses the `5 s` `Draining` state, kills the plugin worker or `MCP` process, traps active `WASI 0.3` calls, unmounts UI slots, and unlinks local `.cwasm` within `<= 1 s` (`INV-SURF-08`). When `HolisticCheckpoint` restores the workspace, `plugin_revocations`, `plugin_repo_approvals`, and `plugin_taps` stay untouched so the revoked digest stays un-activatable.

### CUJ 5: `WASI 0.3` Verifier Plugin Execution and Crash Isolation (`v0.4.0`)

* **Given:** Two signed portable `.wasm` plugins target `sharbh:core@1.0.0` `verifier-plugin` inside `srx-wasm` (`wasmtime >= 48.0.12` LTS). One plugin loops infinitely and crashes five times in `60 s`.
* **When:** `srx-verify` invokes both plugins over `srx-proto` IPC.
* **Then:** `srx-wasm` compiles each portable `.wasm` once inside a disposable `SandboxTier 2` child, verifies an OS-keyring HMAC-SHA256 over the sealed `.cwasm` FD before `unsafe` deserialization, scopes `cas-stream` to opaque invocation handles (`16 MiB` `put-blob` cap), mediates every side effect through 4-state `policy-gate.evaluate`, traps the runaway plugin on fuel or `5 s` epoch timeout, quarantines only `(bad_plugin_id, bundle_digest)`, and keeps the healthy sibling plugin active.

### CUJ 6: Safe-Mode Incident Recovery (`v0.1.0`)

* **Given:** A broken user-installed `MCP` plugin or hook blocks normal startup or uses excessive RAM.
* **When:** The operator runs `srx --safe-mode` (or `srx --no-plugins`) followed by `srx doctor --json` and `srx plugin explain <id>`.
* **Then:** `srx` boots with zero third-party plugins active (`ConfigLayer::Cli`), reports CAS and lockfile integrity, CRL freshness age, quarantine records, `Zone 0` token use, and `Cedar` policy IDs without a terminal deadlock.

---

## Technical Plan (Architecture)

### 1. System Topology and Crate Ownership (Zero 45th Crate)

Sharbh keeps the frozen 44-crate Track A cap and assigns each plugin duty to an existing crate:

```mermaid
flowchart TD
    Edge["srx CLI / TUI / GUI / Web / Mobile / TV"] -->|"srx-proto (PLUGIN_V1 bit 18, rpc 0x0F00..0x0FFF)"| Daemon["srxd / srx-kernel (Zero YAML, Zero HTTP/TLS)"]
    Daemon --> Store["srx-store (KERNEL_SCHEMA_VERSION = 5, non-rewindable)"]
    Daemon --> Audit["srx-audit.db (frozen 7 tables, FULL-sync receipts)"]
    Daemon --> Policy["srx-policy (O(1) Cedar templates, Srx::Plugin)"]
    Daemon --> Mcp["srx-mcp (skill.rs + manager.rs: manifest, JCS, lockfile, import)"]
    Mcp -->|"SandboxTier 2 fetch"| Proxy["srx-proxy (Git, Tap, OCI v0.4.0, mirror rewrite)"]
    Mcp --> Verify["srx-verify (BLAKE3 Merkle, SSHSIG, TUF, age-gate, Sigstore)"]
    Daemon --> Kit["srx-kit (UiSlotTree IR across 6 surfaces)"]
    Kit --> WebView["srx-webview (0F ui://) / srx-web (v0.3.0 iframe)"]
    Daemon -->|"0G local / v0.4.0 Hub worker"| Wasm["srx-wasm (wasmtime 48.0.12+ LTS, MAC .cwasm)"]
    Wasm --> Wit["srx-wit (sharbh:core@1.0.0: 5 WASI 0.3 worlds)"]
    Wasm --> Policy
```

### 2. Manifest, Canonical Signing, and Lockfile (`plugin.toml`, `plugins.lock`)

* **Format:** Use `plugin.toml` for package manifests, `.srx/plugins.toml` for repo declarations (`v0.2.0`), and `plugins.lock` for resolved pins. Zero YAML parser dependencies enter the workspace (`FF-002`, `FF-126`).
* **Forward compatibility:** Each manifest declares `manifest_schema = 1`, `required_features`, and `optional_features`. Clients fail closed on unknown `required_features` and print an upgrade diagnostic on unknown `optional_features` (no opaque `serde(deny_unknown_fields)` failure on `v0.4.0` `[wasm]` stanzas).
* **Canonical signing:** `srx-mcp` normalizes `plugin.toml` into RFC 8785 `JCS` JSON before SHA-256 hashing, cryptographic signing, `Cedar` evaluation, or IPC to `srxd`.
* **Contribution and runtime separation:** Each manifest separates Contribution Points (`skill`, `rule`, `subagent`, `hook`, `mcp_server`, `ui_slot`, `theme`, `language`, `wasm_component`) from Runtime Bindings (`Declarative`, `McpStdio`, `LspProcess`, `SandboxedArgv`, `UiApp`, reserved `WasiComponent`).
* **Canonical lockfile fields:** `plugins.lock` pins:
  1. `manifest_jcs_sha256` — `SHA-256(RFC 8785 JCS(normalized_manifest))`.
  2. `bundle_merkle_blake3` — regular-file-only `BLAKE3` Merkle tree root (rejects symlinks, hardlinks, `.gitmodules`, LFS pointers, `.gitattributes` filters, special files, APFS/NTFS case collisions, and OCI foreign-layer URLs).
  3. `wasm_portable_blake3` (`v0.4.0`) — portable `.wasm` digest only (never machine-local `.cwasm`).
  4. `transpiler_tuple` (`v0.2.0`, foreign imports only) — `(upstream_source_digest, transpiler_rule_version, resolved_capabilities_jcs_sha256)`.
  5. `witness_first_seen_ns` (`v0.2.0`) — third-party cryptographic witness timestamp.
  6. `spdx_license` and `origin_ecosystem` — mandatory metadata checked against `OrgMdm` SPDX allowlists.

### 3. Decentralized Distribution, TUF Taps, Age-Gates, and CRLs

* **`v0.1.0`:** `UserGlobal` installs from local offline directories/archives or pinned Git commit OIDs with `BLAKE3` Merkle pin. Zero OCI, zero taps, zero Sigstore/TUF, zero CRL.
* **`v0.2.0` (`FF-037`):**
  * Reuse [ADR-0014](../adr/0014-platforms.md)'s single `DSSE v1 PAE` (`Ed25519`) + `TUF`-aligned delegated hierarchy (offline `M-of-N` Root, per-class Targets, Snapshot/Timestamp, Revocation Epoch) inside shared `srx-policy`/`srx-proto`, with static `< 2 MiB` `Sharbh Hub` (`SharbhDev/sharbh-hub`, Git sparse-index) as the default official `Tap`.
  * Allow custom private/`AirgapLocal` `Tap`s and default signing for private and `AirgapLocal` plugins to `SSHSIG`/`Ed25519` (`ed25519-dalek` already exists in `Cargo.toml`), which avoids Rekor metadata leakage.
  * Witness-anchored age-gate: compute package age from `min(rekor_integrated_time, signed_tap_first_seen_ns, local_audit_first_seen_ns)` (never forgeable Git commit dates) with a `72 h` default soak window and audited `--bypass-age-gate --reason "..."`.
  * `[plugins.mirrors]` (`UserGlobal`/`OrgMdm` only) rewrites upstream Git/OCI URLs to internal airgap mirrors without changes to repo `.srx/plugins.toml` files, keeping exact digest checks.
  * Key rotation uses TUF `root.vN -> root.vN+1`, SSH overlap windows (`valid_from..valid_until`), and explicit human-approved identity-transition receipts.
  * Stale CRL state propagates into `Cedar` as `context.pluginCrlFresh = false`, tightening privileged plugins to `require_approval` without blocking zero-capability offline plugins.
* **`v0.4.0`:** `WASI 0.3` Hub plugin manifests ([ADR-0014](../adr/0014-platforms.md) Phase 4), OCI artifact transport (`oci-client` with `default-features = false`, `rustls`, `ring` strictly inside isolated fetch workers), offline Sigstore/Rekor `TrustedRoot` plus `SigstorePin`, and opportunistic `<4 KiB` `iroh` CRL gossip.

### 4. Non-Rewindable SQLite Schema (`KERNEL_SCHEMA_VERSION = 5`)

Add five `STRICT` tables in `crates/srx-store/src/ddl.rs` via forward-only `v4 -> v5` migration (`57 + 5 = 62` tables). Exclude all five tables from `HolisticCheckpoint` snapshots ([specs/kernel.md](../specs/kernel.md)) so workspace rollbacks cannot un-revoke compromised plugins:

* `plugins_installed` — `(plugin_id, bundle_cas_digest, scope_layer, state, trust_rank, spdx_license, manifest_jcs_sha256, installed_ns, updated_ns, transpiler_rule_version, upstream_source_digest)` plus `cas_pins` reference keeping active blobs safe from `run_orphan_gc`.
* `plugin_repo_approvals` — `(repo_root_hash, plugin_id, bundle_cas_digest, capability_set_jcs_sha256, approval_kind, signer_pin, approved_at_ns, approved_surface)`. Committed-`HEAD`-only (`PlainFolder` and unhashed `path:` banned).
* `plugin_revocations` — `(plugin_id_or_digest, scope, epoch, reason_code, source_tap_id, revoked_at_ns, expires_ns)`.
* `plugin_health` — `(plugin_id, bundle_cas_digest, crash_count_60s, last_fault_ns, backoff_until_ns, quarantined_until_ns)`.
* `plugin_taps` — `(tap_id, root_version, snapshot_version, timestamp_version, crl_epoch, last_verified_ns, crl_expires_ns, trust_root_sha256)`.

Audit receipts (`install`, `transpile`, `repo_approve`, `capability_widen_denied`, `upgrade`, `rollback`, `quarantine`, `revoke`/`crl_hit`, `bypass_age_gate`, `uninstall`) write with immediate `FULL` sync into existing `srx-audit.db` tables (`audit_events`, `attestations`, `tombstones`). Zero `ALTER TABLE` on `srx-audit.db`.

### 5. Lifecycle FSM and Conflict Precedence Lattice

```mermaid
flowchart LR
    Staged["Staged (0700 temp)"] -->|"JCS + BLAKE3 + SPDX + scan"| Verified["Verified"]
    Staged -->|"GC orphan"| Purged["Purged"]
    Verified -->|"Repo/Cap/Trust gate"| Pending["PendingApproval"]
    Pending -->|"Human receipt"| Active["Active"]
    Pending -->|"Deny or timeout"| Disabled["Disabled"]
    Verified -->|"UserGlobal allow"| Active
    Active -->|"Upgrade/disable (5 s max)"| Draining["Draining"]
    Draining -->|"Clean drain"| Disabled
    Active -->|"5 faults in 60 s"| Quarantined["Quarantined"]
    Quarantined -->|"Operator unquarantine"| Active
    Active -->|"CRL/kill (max 1 s)"| Revoked["Revoked"]
    Draining -->|"Immediate kill"| Revoked
    Quarantined -->|"Immediate kill"| Revoked
    Disabled -->|"Re-enable (CRL check)"| Active
    Disabled -->|"Remove"| Uninstalling["Uninstalling"]
    Revoked -->|"Remove + unlink .cwasm"| Uninstalling
    Uninstalling -->|"Release cas_pins"| Purged
```

* **Conflict precedence:** Namespaced `<ns>/<name>` (`srx/*` reserved `BuiltIn`). Order: `BuiltIn < UserGlobal < TrustedRepoHead < Cli < OrgMdm` (security tighten-only). Built-in commands and safety chords (`Esc`, `Alt+A`, `Shift+Esc`) cannot be shadowed.
* **Hook execution:** Runs `OrgMdm -> BuiltIn -> UserGlobal -> TrustedRepoHead`, deny-wins, `SRX_HOOK_DEPTH=0` (zero re-entrancy). First-party `.agents/hooks.yaml` stays separate and visible in `srx plugin hooks --list`.
* **Repo approval renewal rule:** Keep repo plugins `Dormant` until lazy first invocation. Allow monotonic subset renewal (`new_caps` subset of `approved_caps`) only for signed updates with `ActionRisk <= LocalReversible`; privileged plugins re-prompt on every digest change.

### 6. `Cedar` Policy Model (`srx-policy`) and Fix to `engine.rs`

* **Fix live bug:** Replace overloaded `peer_verified` on `Srx::Plugin` principals (`crates/srx-policy/src/engine.rs:332-343`) and hardcoded `signed = false` on `Srx::Plugin` resources (`crates/srx-policy/src/engine.rs:386`) with verified attributes from `plugins_installed`.
* **Expand `Srx::Plugin` schema** in `crates/srx-policy/schema/srx.cedarschema`: add `pluginId: String`, `revoked: Bool`, `quarantined: Bool`, `trustOrigin: String`, `repoId: String`, and `grantedCaps: Set<String>`. Add `pluginCrlFresh: Bool` to `SecurityContext`. Add actions `ApproveRepoPlugin`, `RunPluginHook`, and `MountPluginSlot`. Add root `plugin.toml` to `is_protected_path`.
* **`O(1)` statically verified templates:** Evaluate constant `Cedar` templates against the entity store (zero per-plugin generated policy files, preserving `cvc5`/`cedar-policy-symcc` proof scaling).
* **Baseline `forbid` invariants:** Universal deny when `revoked || quarantined`; forbid `Agent`, `Worker`, `Plugin`, and `TvKiosk` from `ApproveRepoPlugin`, `InstallPlugin`, and `InjectSecret`; forbid `theme`/`font`/`icon` activation from `TrustedRepoHead` (`INV-SURF-02`); tighten privileged plugins to `require_approval` when `!context.pluginCrlFresh`; propagate `TrustRank` taint on all plugin outputs.

### 7. Wire Protocol (`srx-proto`) and Modular `WASI 0.3` `srx-wit` (`v0.4.0`)

* **Live flag allocation:** Set `CapFlags::PLUGIN_V1 = 1 << 18` in `crates/srx-proto/src/version.rs` (preserves live `PQC_ENVELOPE_V2 = 1 << 17`). Reserve `rpc_kind` `0x0F00..=0x0FFF`. Reuse `PushEventKind::Plugin = 4`.
* **Unify `UiSlotTree` IR:** Extend `srx-kit::TuiFallbackNode` and `FF-077` into `srx_proto::UiSlotTree` (commands, status chips, tables, key-value inspectors, diagnostics; additive `Tree`/`Form` in `v0.2.0`; semantic `srx-icons` IDs only — zero custom SVG, fonts, or JS). Stage `ui://` `MCP Apps` as optional enhancement (`v0.2.0` `srx-webview`, `v0.3.0` `srx-web`).
* **Six-surface approval UX:** Five plain-English capability buckets (`Files`, `Network/Egress`, `Commands/Hooks`, `Tools/MCP`, `UI Surfaces`) plus a `Publisher/Age` badge (deltas only; raw `Cedar` under `Inspect Policy`). Non-TTY `CLI` fails fast with `srx plugin approve <id> --digest <sha256>`. `TUI`/`GUI` uses a non-focus-stealing banner (`Alt+A`, `80x24`/`NO_COLOR`/`--ascii-icons` safe). `Mobile` uses `PluginApprovalCard` plus OS `BiometricAssertion`. `TV` shows a read-only chip plus companion QR step-up. `Voice` requires keyboard, touch, or biometric confirmation (`Cedar` Invariant 4).
* **Reconciled `sharbh:core@1.0.0` WIT (`v0.4.0`, `wasmtime >= 48.0.12` LTS):**
  * Replace unscoped `cas-stream.read-span(digest, ...)` with opaque invocation-scoped `cas-handle` grants (`16 MiB` `put-blob` cap, `<= 4` open handles).
  * Align `gate-decision` to 4-state `PolicyVerdict` (`allow`, `require-approval`, `require-declassification`, `deny`).
  * Export five modular worlds: `verifier-plugin`, `tool-plugin`, `hook-plugin`, `ui-slot-plugin` (off-thread `UiSlotTree` patches `<= 64 KiB`), and optional async `syntax-plugin` (never in-process inside `srx-editor`).
  * Compile portable `.wasm -> .cwasm` inside a disposable `SandboxTier 2` child (`0` net, `<= 16 MiB` in, `<= 64 MiB` out, `<= 512 MiB` RAM, `30 s` cap). Key local cache by `(wasm_blake3, PlatformTag, cpu_flags_hash, wasmtime_exact_ver, engine_cfg_hash)` and verify an OS-keyring HMAC-SHA256 over the sealed immutable opened FD (`O_NOFOLLOW` or `memfd` `F_SEAL_WRITE`) before `unsafe` `Component::deserialize_file`.
  * Pair `fuel` (`10M`) with `epoch_interruption` (`5 s` wall timeout), `StoreLimits` (`64 MiB` RAM), and `<= 8` concurrent async host calls.

### 8. Foreign Importers, Hook Lifting, and Resource Budgets (`v0.2.0`)

* **Clean-room importers (`FF-075`/`FF-101`):** `srx plugin import --from <claude|cursor|antigravity|codex> --dry-run` emits a four-bucket Compatibility Report (`Imported Native`, `Adapted`, `Quarantined`, `Unsupported`). Two-phase flow: zero-exec fetch, then offline `#![forbid(unsafe_code)]` field extraction (zero copied rival schemas or prompts), Bidi/zero-width/ANSI strip (`INV-SURF-24`), and `K-INV-12` `SecretMatcher`. Clamp imported assets to `TrustRank::UntrustedExternal` or `RepoUnverified` (`Transpile != Endorse`). Reject `npx`/`uvx`/`bunx`/`sh -c`/`${ENV}` unless pinned to local/CAS binaries and `srx-proxy` keyring `SecretSlot` entries.
* **Shell-hook lifting:** Translate simple path and command guards into zero-overhead `Cedar` `forbid` rules, `VerifyLane::Lane0` `ast-grep-core` checks, or argv-only `srx-jail` templates. Quarantine opaque shell scripts: require `SandboxTier 1` microVM (or explicit audited fail-closed override) under strict `AirgapLocal` on macOS/Windows (`can_enforce_airgap_alone == false`); `SandboxTier 2` plus human approval elsewhere.
* **Token, RAM, disk, and SRE limits:** Default plugin `SKILL.md` stubs to `manual_only: true` (`Zone 0 <= 8` / `<= 600` tokens). Lazy-start (`0 MB` idle) at `ResourceLeaseBroker` Eviction Rank 0. Worker caps: `128 MiB` stdio `MCP`, `<= 100 MiB`/plugin, `<= 1 GiB` total cache. Quarantine per `(plugin_id, bundle_digest)` (`5` faults/`60 s`, backoff `200 ms -> 30 s`). Propagate `EXT_TAG_TRACE_CTX` (`0x0001`) into `AdeSpanEvent` (`SpanBucket::LocalTool`) with `plugin.id`, `plugin.digest_prefix`, `plugin.phase`, `plugin.outcome`, `plugin.fuel_used`, and `plugin.peak_rss_bytes`. Provide `srx --safe-mode`/`--no-plugins`, `srx doctor --json`, and `srx plugin explain <id> [--json]`.

---

## Strategic Frameworks

### SWOT Analysis

| Quadrant | Assessment |
| :--- | :--- |
| **Strengths** | Zero new crates (44-crate cap intact); single `plugin.toml` + `JCS` + `BLAKE3` contract from `v0.1.0` to `v0.4.0`; non-rewindable trust tables; `O(1)` `Cedar` templates; zero-WebView native `UiSlotTree` across six surfaces; clean-room `MIT` core. |
| **Weaknesses** | No `v0.1.0` marketplace search UX or hosted discovery; no compiled Tree-sitter parsers or `ui://` WebView in `v0.1.0`; macOS/Windows `SandboxTier 2` requires `Tier 1` microVM or override for strict `AirgapLocal` opaque hooks; `wasmtime` adds compile time in `v0.4.0`. |
| **Opportunities** | Attracts developers leaving bloated Electron/Node plugin hosts and unpinned `MCP`/`SKILL.md` setups (`OWASP ASI04`); enables airgapped enterprise adoption via TUF-signed Git taps and `[plugins.mirrors]`; bridges rival agent bundles via `srx plugin import`. |
| **Threats** | Supply-chain typosquatting and compromised upstream keys; zero-day Cranelift/JIT bugs in `wasmtime`; approval fatigue if capability diffs grow noisy; ecosystem drift if rival agent formats change rapidly. |

### STRIDE Threat Model

| Threat | Attack Scenario | Mitigation | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo theme mimics `Cedar` approval sheet; forged Git commit date bypasses `72 h` age-gate; `TV`/`Voice` approves plugin. | `INV-SURF-02` forbids repo themes; immutable `SafetyCapsuleLock`; witness-only age clock; `Cedar` forbids `TV`/`Voice` approval. | Compromised hardware biometric enclave or operator key. |
| **Tampering** | Symlink/LFS/case-collision Git archive; YAML alias bomb; same-UID `.cwasm` cache poison; `HolisticCheckpoint` un-revokes CRL entry. | Regular-file `BLAKE3` Merkle root; zero YAML in `srxd`; OS-keyring HMAC-verified sealed `.cwasm` FD; non-rewindable SQLite tables. | Kernel exploit breaking OS FD seals or same-UID keyring. |
| **Repudiation** | Operator or agent approves, bypasses age-gate, or installs plugin without evidence. | Immediate `FULL`-sync `srx-audit.db` rows (`audit_events`, `attestations`, `tombstones`) with `prev_row_hash` chain. | Local operator deletes entire data directory without backup. |
| **Information Disclosure** | Unscoped `cas-stream.read-span(digest)` reads workspace secrets; Rekor leaks private repo names; `npx`/`${ENV}` leaks host secrets. | Invocation-scoped `cas-handle` grants; `SSHSIG` default for private/`AirgapLocal`; `srx-proxy` keyring `SecretSlot` mapping + `K-INV-12` scrub. | Authorized `MCP` plugin exfiltrates data within approved capability. |
| **Denial of Service** | Crashing plugin blocks sibling plugins; async host-call loop starves `wasmtime`; 20 plugins inject `58K` tokens; broken hook bricks startup. | Per-`(plugin_id, digest)` quarantine (`5`/`60 s`); `epoch_interruption` + `<= 8` host calls + `10M` fuel; `manual_only: true` default; `srx --safe-mode`. | Local disk pressure near `1 GiB` cache cap until GC. |
| **Elevation of Privilege** | Imported foreign prompt gains `OperatorSigned` rank; dynamic `Cedar` rules bypass baseline; opaque shell hook escapes Seatbelt. | `Transpile != Endorse` (`UntrustedExternal`); `O(1)` static `Cedar` templates + universal revoke `forbid`; `Tier 1` microVM or fail-closed override in strict `AirgapLocal`. | Zero-day guest escape inside `wasmtime` LTS or `nvx`. |

### Competitive Positioning and TCO

| Platform | Runtime and Host | Idle RAM Overhead | Supply-Chain and Policy Model | Airgap / Zero-SaaS | Annual Operator TCO (Small Team) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **VS Code / Open VSX** | Node.js `exthost` + Electron | High (`250–1,600+ MiB` per window) | Marketplace trust prompt; unsandboxed JS host | Requires private mirror server | High RAM + manual VSIX mirroring |
| **Zed** | `wasmtime` extensions + Tree-sitter | Low (`WASM` lazy) | Limited extension capabilities; no `Cedar`/CRL | Partial (GitHub registry default) | Low runtime, narrow agent surface |
| **Claude/Cursor/OpenCode** | Node/Bun + stdio `MCP` + `SKILL.md` | Medium (`150–600 MiB` per server) | Mostly unpinned `npx`/`uvx`, flat shell hooks | Weak (relies on npm/PyPI) | High CVE/audit review cost |
| **Sharbh (`v0.1.0`–`v0.4.0`)** | Zero Node, zero `.dylib`; declarative to `WASI 0.3` AOT | `0 MB` idle (Eviction Rank 0) | `BLAKE3` Merkle, TUF/CRL, witness age-gate, `O(1)` `Cedar` | Native (`AirgapLocal` default, static Git `Tap`) | Zero SaaS registry cost; Git-backed mirrors |

### Jobs-to-be-Done (JTBD), Personas, and Switching Costs

| Persona | Core JTBD | Key Feature | Switching Cost Mitigation |
| :--- | :--- | :--- | :--- |
| **Solo Rust/Systems Dev** | Install reusable skills, `.scm` queries, and `MCP` tools with low RAM and zero Node bloat. | `v0.1.0` `plugin.toml` + `srx plugin init/dev/validate` | Single-file TOML manifest; zero build step for declarative bundles. |
| **Team Tech Lead** | Share pinned repo tools and hooks across contributors without auto-run clone risks. | `v0.2.0` `.srx/plugins.toml` + `plugins.lock` + lazy approval | Subset renewal avoids rebase prompt storms; one-time approval per capability envelope. |
| **Airgap / Security Engineer** | Mirror approved plugins internally, enforce SPDX allowlists, and revoke compromised digests fast. | `v0.2.0` static Git `Tap` + `[plugins.mirrors]` + CRL + `srx-audit.db` | Zero external SaaS infra to host; plain Git mirror + `SSHSIG` keys. |
| **Migrating Claude/Cursor User** | Reuse existing `SKILL.md`, `MCP`, and rule packs without manual rewrites. | `v0.2.0` `srx plugin import --dry-run` + Compatibility Report | Guided hook lifting plus interactive `SecretSlot` pinning. |

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation and Recovery |
| :--- | :--- | :--- | :--- | :--- |
| Revoked plugin restored by `HolisticCheckpoint` | Critical | Medium | Integration test + `srx doctor` | Exclude all 5 plugin tables from snapshot/restore; re-check CRL on every activation/rollback. |
| Stale mirror replays pre-CRL `Tap` | High | Medium | Monotonic `version: u64` check | Reject rollback; set `context.pluginCrlFresh = false` to tighten privileged plugins. |
| Unverified `.cwasm` corrupted or poisoned | Critical | Low | OS-keyring HMAC-SHA256 mismatch | Refuse `unsafe` load; delete `.cwasm`; recompile from pinned portable `.wasm` in `Tier 2` child. |
| `npx`/`uvx` script tries outbound fetch in `AirgapLocal` | High | High | Import validator + `srx-proxy` | Block at import time; require pinned binary + `SecretSlot` mapping or offline `.srxpkg`. |
| Plugin `SKILL.md` overflows `Zone 0` token budget | Medium | High | `PromptAssembler` counter + `srx doctor` | Default `manual_only: true`; cap inline stubs at `<= 8` / `<= 600` tokens. |
| Broken user hook blocks CLI/TUI startup | High | Medium | Timeout/crash counter | `srx --safe-mode` / `srx --no-plugins` bypass + per-`(plugin_id, digest)` quarantine. |
| Foreign transpiler upgrade drifts lockfile hash | Medium | High | 3-tuple mismatch check | Pin `(upstream_source_digest, transpiler_rule_version, resolved_capabilities_jcs_sha256)`; explicit `srx plugin reimport`. |

---

## Alternatives Considered

### Alternative A: Agent-Bundle-Only Scope (No Programmatic ADE Extension Host)

* **Pros:** Smaller surface area; faster initial delivery for `SKILL.md` and `MCP` packs.
* **Cons:** Leaves future editor, verifier, and UI extension points outside the bundle manifest.
* **Reason for Rejection:** Rejected by author: Sharbh needs one manifest and capability model from `v0.1.0` through `v0.4.0`.

### Alternative B: Pull `WASI 0.3` WIT Extension Platform Ahead of `v0.4.0`

* **Pros:** Delivers programmatic polyglot plugins earlier.
* **Cons:** Freezes WIT contracts before core `v0.1.0` ADE surfaces exist; pulls `wasmtime` compile cost and Cranelift CVE load into `0.0.x` pre-ADE work.
* **Reason for Rejection:** Rejected by author: conflicts with [ADR-0007](../adr/0007-sandbox.md) and stalls Checkpoint `0C`/`0D`.

### Alternative C: Hosted First-Party Marketplace as Mandatory Central Registry

* **Pros:** Central search, automated scanning, and single-URL discovery.
* **Cons:** Conflicts with `AirgapLocal` default, creates high-value typosquatting targets, and adds moderation and uptime cost.
* **Reason for Rejection:** Rejected by author: decentralized Git, OCI, offline bundles, and optional TUF-signed static Git taps preserve zero-SaaS operation.

### Alternative D: Pure Decentralized URLs Only (Zero Catalog or Index)

* **Pros:** Zero index format or TUF metadata to maintain.
* **Cons:** Weak discovery, manual pinning, and no standard CRL revocation feed.
* **Reason for Rejection:** Rejected by author: optional static Git-backed `Tap` indexes add discovery and CRL distribution without central SaaS hosting.

### Alternative E: Native-Only Format or JS `exthost` Interop Bridge

* **Pros:** Native-only keeps code minimal; a JS `exthost` runs VS Code / Open VSX extensions directly.
* **Cons:** Native-only raises cold-start friction; a JS `exthost` pulls Node/Bun RAM overhead (`250+ MiB`) and JS CVE exposure.
* **Reason for Rejection:** Rejected by author: install-time clean-room declarative import (`srx plugin import`) bridges open assets without a JS runtime.

### Alternative F: `MCP Apps` (`ui://`) Only or Native Rust `cdylib` Plugins

* **Pros:** `ui://` supports arbitrary HTML/Canvas; native `.dylib`/`.so` gives in-process speed.
* **Cons:** `ui://` leaves `CLI`/`TUI` blind and requires WebView overhead; Rust `cdylib` has an unstable ABI, crashes `srxd`/`srx-ui` on panic, and bypasses `wasmtime` confinement.
* **Reason for Rejection:** Rejected by author: unified `UiSlotTree` renders natively on all six surfaces, and `WASI 0.3` isolates programmatic plugins.

### Alternative G: Tiered Auto-Load on Clone or User-Global Only

* **Pros:** Auto-loading data-only assets cuts onboarding clicks; user-global-only removes repo trust prompts.
* **Cons:** Auto-loading `SKILL.md` or themes opens indirect prompt injection and `INV-SURF-02` UI spoofing; user-global-only stops team sharing.
* **Reason for Rejection:** Rejected by author: zero auto-activation on clone with lazy `TrustedRepoHead` capability-diff approval balances sharing and safety.

### Alternative H: Edge-Parsed `plugin.yaml` / `.srx/plugins.yaml`

* **Pros:** Matches YAML syntax in `.agents/hooks.yaml` and external agent manifests.
* **Cons:** Adds a YAML parser dependency, introduces alias/merge-key ambiguity, and diverges from `FF-002`, `FF-126`, and existing `.srx/*.toml` files.
* **Reason for Rejection:** Rejected by author: `plugin.toml` and `.srx/plugins.toml` (compiled to RFC 8785 `JCS` JSON) keep zero YAML crates in the workspace.

### Alternative I: Pull `FF-037`, `FF-075`/`FF-101`, or Repo Approvals into `v0.1.0`

* **Pros:** Ships taps, foreign importers, and repo plugins in the first GA release.
* **Cons:** Expands `v0.1.0` critical path, breaks alignment with [features/freeze.md](../features/freeze.md), and slows core ADE readiness.
* **Reason for Rejection:** Rejected by author: keep `v0.1.0` to the lean kernel and stage ecosystem features in `v0.2.0`/`v0.4.0`.

### Alternative J: Goldfish-Rejected Implementation Choices

* **45th `srx-plugin` crate:** Rejected during Goldfish review — breaks the frozen 44-crate cap and duplicates `srx-mcp::skill`.
* **Separate declarative UI AST alongside `TuiFallbackNode`:** Rejected during Goldfish review — duplicates `srx-kit::TuiFallbackNode` and `FF-077`.
* **Dynamic per-plugin generated `Cedar` policy files:** Rejected during Goldfish review — prevents constant-time `cvc5`/`cedar-policy-symcc` SMT proofs.
* **Pinning AOT `.cwasm` in shared lockfiles:** Rejected during Goldfish review — breaks across CPU architectures and exposes same-UID `PROT_EXEC` cache poisoning.
* **Using Git commit dates for age-gating:** Rejected during Goldfish review — `author_date`/`committer_date` are attacker-forgeable.

---

## Non-Functional Requirements

* **Security and privacy:** Zero ambient OS access in `srx-wit`; `O_NOFOLLOW` / sealed FD loads; OS-keyring HMAC-SHA256 check on local `.cwasm`; `K-INV-12` secret scrub on traces and imports; `SSHSIG` default for private/`AirgapLocal`; `FULL`-sync `srx-audit.db` receipts; zero `ALTER TABLE` on `srx-audit.db`.
* **Performance and latency:** `0 MB` idle RSS for inactive plugins (`ResourceLeaseBroker` Eviction Rank 0); `<= 1 s` emergency CRL kill-switch (`INV-SURF-08`); `5 s` epoch-fenced normal drain; `<= 8` inline `Zone 0` skill stubs (`<= 600` tokens, `manual_only: true` default); `64 MiB` WASI RAM / `10M` fuel / `5 s` wall timeout / `<= 8` concurrent host calls; `128 MiB` stdio `MCP` cap; `<= 100 MiB`/plugin and `<= 1 GiB` total cache.
* **Rollout and rollback:** `manifest_schema = 1` with `required_features`/`optional_features`; forward-only `KERNEL_SCHEMA_VERSION = 5` migration; `rollback` re-checks CRLs; `srx --safe-mode` and `srx --no-plugins` bypass third-party plugins at boot.
* **Supply-chain and license compliance:** Strict Sharbh Cargo license allowlist (`deny.toml`), `default-features = false` + `rustls` + `ring` inside isolated fetch workers only, zero HTTP/TLS in `srxd`/`srx-kernel`/`srx-store`/`srx-vcs`, and mandatory `spdx_license` on imported bundles.

## Future Improvements

* **Automated `srx-ptc` fast bytecode path:** Add a pure-Rust typed `srx-ptc` interpreter bound to `srx-wit` if `wasmtime` startup misses CI budgets ([ADR-0007](../adr/0007-sandbox.md) exit trigger).
* **Deterministic `toBytes` resume:** Resume paused `WASI 0.3` hooks after human `Cedar` approvals and `srxd` restarts.
* **Cluster `wasmCloud` burst:** Run `async-distributable` `srx-wit` components on remote `srx-cluster` nodes without changes to WIT contracts.
* **Signed multi-party tap quorum:** Require `M-of-N` TUF threshold signatures for enterprise `OrgMdm` tap promotion.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

#### A. Design, ADR, and Feature Freeze Docs (`0.0.1`)

1. **`./plugins.md` (Create):** This design document with all five mandatory strategic frameworks.
2. **`./README.md` (Modify):** Register `plugins.md` in the Technical Design Documents table.
3. **`../adr/0015-plugin.md` (Create):** Record `ADR-0015: Unified Plugin Ecosystem and Supply-Chain Boundary`.
4. **`../adr/0007-sandbox.md` (Modify):** Add dated addendum reconciling `sharbh:core@1.0.0`, `wasmtime >= 48.0.12` LTS floor, 4-state `gate-decision`, handle-scoped `cas-stream`, HMAC-verified sealed `.cwasm` FDs, `0G` crate availability vs. `v0.4.0` Hub/cluster staging, and cross-link to `ADR-0015`.
5. **`../adr/README.md` (Modify):** Update accepted count to `15` via `cargo xtask docs sync` and register `ADR-0015`.
6. **`../features/freeze.md` (Modify, follow-up batch):** Append `FF-167` through `FF-172` and update cross-references in `FF-037`/`FF-075`/`FF-095`/`FF-101`/`FF-116`/`FF-142`/`FF-154`/`FF-164`.
7. **`./sharbh.md` and `./roadmap.md` (Modify, follow-up batch):** Clear stale `psychoscript` and "eight ADRs" references.

#### B. Single-Owner Normative Specifications (Zero `specs/plugin.md`, follow-up batch)

8. **`../specs/proto.md` (Modify):** Document bit `17`, allocate `CapFlags::PLUGIN_V1 = 1 << 18`, reserve `rpc_kind` `0x0F00..=0x0FFF`, reuse `PushEventKind::Plugin = 4`, unify `UiSlotTree` DTOs, upgrade to `sharbh:core@1.0.0`, add 4-state `gate-decision`, scope `cas-stream` to opaque handles, and define five `v0.4.0` WIT worlds.
9. **`../specs/kernel.md` (Modify):** Reconcile `KERNEL_SCHEMA_VERSION = 4` and define `5` (five non-rewindable `STRICT` tables, `57 + 5 = 62`), exclude all five from `HolisticCheckpoint`, document the 10-state FSM, unify Rank 0 eviction order, and list `FULL`-sync `srx-audit.db` events.
10. **`../specs/sandbox.md` (Modify):** Expand `Srx::Plugin` schema, `pluginCrlFresh`, new actions, root `plugin.toml` in `protectedPath`, `O(1)` templates, TUF/SSHSIG/Sigstore/CRL/witness age-gate rules, `Tier 1`/`Tier 2` hook quarantine, and HMAC-verified `.cwasm` loads.
11. **`../specs/compute.md` (Modify):** Add `srx-mcp` to Section `1.1` and insert Section `2.7` after `2.6` for `plugin.toml`, RFC 8785 `JCS`, `BLAKE3` Merkle lockfile, `srx-proxy` fetch isolation, `[plugins.mirrors]`, foreign transpilers, and shell-hook lifter.
12. **`../specs/agent.md` (Modify):** Lock `manual_only: true` default (`Zone 0 <= 8` / `<= 600` tokens), `Transpile != Endorse` `TrustRank` clamping, and plugin rule/subagent precedence.
13. **`../specs/surfaces.md` (Modify):** Unify `UiSlotTree` across six surfaces, enforce `INV-SURF-02` theme wall + `SafetyCapsuleLock`, document six-surface approval UX, stage `ui://` (`v0.2.0`/`v0.3.0`), and specify `srx plugin` / `srx --safe-mode` / `srx --no-plugins` / `srx doctor --json`.

#### C. Staged Runtime Crates (`v0.1.0` to `v0.4.0`, Zero 45th Crate)

14. **`../crates/srx-proto/src/version.rs` and `../crates/srx-proto/src/` (`v0.1.0`):** `CapFlags::PLUGIN_V1 = 1 << 18`, `0x0F00..=0x0FFF`, `UiSlotTree`, and plugin DTOs.
15. **`../crates/srx-policy/{schema/srx.cedarschema,src/engine.rs,src/paths.rs}` (`v0.1.0`):** Fix `engine.rs:332-343` and `386`, expand `Srx::Plugin`, add actions and `O(1)` templates, and protect root `plugin.toml`.
16. **`../crates/srx-store/src/ddl.rs` and `../crates/srx-kernel/src/` (`v0.1.0`/`v0.2.0`):** `KERNEL_SCHEMA_VERSION = 5` migration, `HolisticCheckpoint` exclusion list, 10-state FSM, Rank 0 eviction, and per-`(plugin_id, bundle_digest)` quarantine.
17. **`../crates/srx-mcp/src/{skill.rs,manager.rs,plugin.rs}` (`v0.1.0`/`v0.2.0`):** Reuse `SkillInstaller` CAS swap; add `plugin.toml` -> `JCS`, regular-file `BLAKE3` Merkle root, `plugins.lock`, `srx-proxy` fetch, transpilers, and hook lifter.
18. **`../crates/srx-kit/src/mcp_host.rs` and surface crates (`v0.1.0`–`v0.3.0`):** Extend `TuiFallbackNode` into `UiSlotTree`, enforce `INV-SURF-02`, add `srx plugin` CLI, `srx --safe-mode`, `srx --no-plugins`, `srx doctor --json`, `srx-webview` (`v0.2.0`), and `srx-web` iframe (`v0.3.0`).
19. **`../crates/srx-verify/src/` (`v0.2.0`/`v0.4.0`):** `SSHSIG`/`Ed25519`, TUF monotonic checker, witness `72 h` age-gate, CRL validator, and offline Sigstore/Rekor `TrustedRoot`.
20. **`../crates/srx-wit/` and `../crates/srx-wasm/` (`0G` local / `v0.4.0` Hub):** Five `sharbh:core@1.0.0` `WASI 0.3` worlds, `SandboxTier 2` `.wasm -> .cwasm` compiler, HMAC-SHA256 sealed FD loader, `fuel` + `epoch_interruption` + `StoreLimits`, and `v0.4.0` `iroh` CRL gossip.

### Verification Plan

* **Doc, track, and workspace gates:** `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask design audit`, `cargo xtask design check --require-frameworks`, `cargo xtask track check`, and `cargo xtask validate`.
* **Policy and formal verification (`v0.1.0`+):** `cvc5` `Lane1` proofs and unit tests covering fixed `engine.rs` `Srx::Plugin` attributes.
* **Storage, FSM, and security tests (`v0.1.0`/`v0.2.0`):** `HolisticCheckpoint` rollback preservation, fuzz/negative tests on symlinks/LFS/case-collisions/YAML, `<= 1 s` CRL kill test, per-`(plugin_id, digest)` quarantine, and `cargo deny check`.
* **Six-surface and `v0.4.0` WASI tests:** Non-TTY `CLI`, `80x24`/`NO_COLOR` `TUI`, `GUI` `Alt+A`, `Mobile` biometric card, `TV` chip + QR, `Voice` Invariant 4, `WASM-01` adversarial suite, and `srx --safe-mode` smoke test.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar policy evaluation enforces `Srx::Plugin` capability grants and `cvc5` `Lane1` proofs. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority bounds plugin permissions, digest quarantine, and revocation behavior. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | Sandbox escape benchmarks motivate strict WASI 0.3 isolation and adversarial `WASM-01` plugin gates. |

## Cross-References

* [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md)
* [ADR-0014: Dedicated Platforms, Signed Hub, and Aggregator Interop](../adr/0014-platforms.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md)
* [Normative Protocol Spec](../specs/proto.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Compute Spec](../specs/compute.md) | [Agent Spec](../specs/agent.md) | [Surfaces Spec](../specs/surfaces.md)
* [Feature Freeze Ledger](../features/freeze.md)
* [Sigstore Dossier](../dossiers/sigstore/README.md)
