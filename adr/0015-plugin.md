# ADR-0015: Unified Plugin Ecosystem and Supply-Chain Boundary

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-23`
* **Amends:** [ADR-0007](./0007-sandbox.md), [ADR-0014](./0014-platforms.md)
* **Scope:** Staged unified `Plugin` ecosystem (`v0.1.0` through `v0.4.0`), `plugin.toml` + RFC 8785 `JCS` + `BLAKE3` Merkle lockfile, 44-crate reuse, non-rewindable SQLite trust tables (`KERNEL_SCHEMA_VERSION = 5`), `O(1)` `Cedar` templates, unified `UiSlotTree`, and `ADR-0014` `DSSE`/`TUF`/`Sharbh Hub` alignment.

## Context

Sharbh splits extensibility across separate primitives (`SKILL.md`, `MCP` manifests, passive themes, and `srx-wasm`/`srx-wit`). Rival ecosystems rely on Node/Bun JavaScript extension hosts, native Rust or C `.dylib`/`.so` dynamic libraries, or mandatory SaaS marketplaces. Those models violate Sharbh's `<50 MiB` `srxd` idle-RSS budget, `AirgapLocal` default, clean-room `MIT` license boundary, and `Cedar` confinement invariants.

Live checks on `origin/main` also expose four gaps:

1. `crates/srx-store/src/ddl.rs` is at `KERNEL_SCHEMA_VERSION = 4` (`57` tables) with zero plugin trust tables excluded from `HolisticCheckpoint`.
2. `crates/srx-policy/src/engine.rs` overloads `peer_verified` on `Srx::Plugin` principals (lines `332`–`343`) and hardcodes `signed = false` on `Srx::Plugin` resources (line `386`).
3. `crates/srx-proto/src/version.rs` already allocates `CapFlags::PQC_ENVELOPE_V2 = 1 << 17`.
4. [specs/proto.md](../specs/proto.md) drifts from [ADR-0007](./0007-sandbox.md) on `sharbh:core` version (`0.3.0` vs. `1.0.0`) and unscoped `cas-stream` digest reads.

[ADR-0014](./0014-platforms.md) already locks **DSSE v1 PAE with Ed25519** and a **`TUF`-aligned delegated hierarchy** inside shared `srx-policy`/`srx-proto`, plus the static `< 2 MiB` `Sharbh Hub` (`SharbhDev/sharbh-hub`, Git sparse-index). This ADR reuses that trust contract for plugins rather than inventing a parallel index format.

## Decision

Sharbh adopts one staged, pure-Rust, decentralized plugin ecosystem across `v0.1.0` through `v0.4.0` inside the frozen `36 + 3 + 1 + 4 = 44`-crate Track A cap:

1. **Manifest, canonical signing, and lockfile (`plugin.toml`, `plugins.lock`):** Use `plugin.toml` (`schema_version = 1`, `required_features`, `optional_features`) and `.srx/plugins.toml` (`v0.2.0`) with zero YAML parser dependencies (`FF-002`, `FF-126`). Compile normalized manifests to RFC 8785 `JCS` JSON before SHA-256 hashing, `DSSE`/`SSHSIG` signing, `Cedar` evaluation, or IPC to `srxd`. Pin regular-file-only `BLAKE3` Merkle tree roots in `plugins.lock` (reject symlinks, hardlinks, `.gitmodules`, LFS, `.gitattributes`, special files, case collisions, and OCI foreign URLs; block tar symlink escapes per `FF-164`), plus transpiler 3-tuples `(upstream_source_digest, transpiler_rule_version, resolved_capabilities_jcs_sha256)` for imports and portable `.wasm` digests only (never `.cwasm`).
2. **Staged milestones and zero 45th crate:** Reuse `srx-mcp` (`skill.rs` + `manager.rs`), `srx-policy`, `srx-kernel`/`srx-store`, `srx-kit`, `srx-verify`, `srx-webview`, and `srx-wasm`/`srx-wit`.
   * **`v0.1.0` (`0A`–`0F`):** Lean declarative kernel (`UserGlobal` bundles, `SKILL.md`, `MCP`, `UserGlobal` themes, `.scm` overlays plus bounded `syntect`/operator-approved `SandboxTier 2` LSP configs, unified `UiSlotTree`). `srx-webview` lands at `0F` for out-of-process `ui://` panels (`FF-154`).
   * **`v0.1.0` (`0G`):** `srx-wasm` and `srx-wit` land for local signed `WASI 0.3` RSCode/Zed parity (`FF-154`, `FF-164`) using `sharbh:core@1.0.0`, `wasmtime >= 48.0.12` LTS, handle-scoped `cas-stream`, 4-state `gate-decision`, and OS-keyring HMAC-verified sealed `.cwasm` FDs.
   * **`v0.2.0`:** Repo-scoped `.srx/plugins.toml` + `TrustedRepoHead` approval, `DSSE`/`TUF`/`SSHSIG` static Git `Tap` (reusing `Sharbh Hub` sparse-index from [ADR-0014](./0014-platforms.md) as default official `Tap`), witness-anchored `72 h` age-gates (`FF-037`), `[plugins.mirrors]`, CRL tombstones, and clean-room foreign importers (`FF-075`/`FF-101`) with shell-hook lifting and quarantine.
   * **`v0.3.0`:** `srx-web` sandboxed iframe `ui://` (`FF-106`) and read-only `TV` projection (`FF-080`).
   * **`v0.4.0`:** `WASI 0.3` Hub plugin manifests ([ADR-0014](./0014-platforms.md) Phase 4), OCI artifact transport (`rustls` + `ring`), offline Sigstore/Rekor `TrustedRoot`, `iroh` CRL gossip, and `srx-cluster`/`wasmCloud` burst.
3. **Non-rewindable trust state (`KERNEL_SCHEMA_VERSION = 5`):** Add five `STRICT` tables in `srx-kernel.db` (`plugins_installed`, `plugin_repo_approvals`, `plugin_revocations`, `plugin_health`, `plugin_taps`) via forward-only `v4 -> v5` migration (`57 + 5 = 62` tables). Exclude all five from `HolisticCheckpoint` snapshots so workspace restores cannot un-revoke compromised plugins. Keep `srx-audit.db` frozen at `7` tables and `14` triggers with immediate `FULL`-sync receipts.
4. **Fail-closed repo trust, `Cedar`, and `INV-SURF-02`:** Read `.srx/plugins.toml` strictly from committed `HEAD` (`PlainFolder` and unhashed `path:` banned), keep repo plugins `Dormant` until lazy demand, allow monotonic subset renewal (`new_caps` subset of `approved_caps`) only for signed updates with `ActionRisk <= LocalReversible`, and forbid `theme`/`font`/`icon` activation from `TrustedRepoHead` (`SafetyCapsuleLock` immutable). Fix `crates/srx-policy/src/engine.rs:332-343` and `386`, expand `Srx::Plugin`, add `pluginCrlFresh: Bool` and `ApproveRepoPlugin`/`RunPluginHook`/`MountPluginSlot`, and evaluate `O(1)` static `Cedar` templates.
5. **Alignment with `ADR-0014` (`Sharbh Hub` and `DSSE`/`TUF`):** Reuse `ADR-0014`'s single `DSSE v1 PAE` (`Ed25519`) + `TUF`-aligned delegated hierarchy (offline `M-of-N` Root, per-class Targets, Snapshot/Timestamp, Revocation Epoch) inside shared `srx-policy`/`srx-proto` and static `< 2 MiB` `Sharbh Hub` (`SharbhDev/sharbh-hub`) as the default official `Tap`. Allow custom private/`AirgapLocal` `Tap`s, `[plugins.mirrors]`, and `SSHSIG`/`Ed25519` without Rekor metadata leakage.
6. **Cross-surface UI, wire flags, and resource bounds:** Extend `srx-kit::TuiFallbackNode` and `FF-077` into `srx_proto::UiSlotTree` (`CapFlags::PLUGIN_V1 = 1 << 18`, `rpc_kind` `0x0F00..=0x0FFF`, `PushEventKind::Plugin = 4`). Clamp foreign imports to `TrustRank::UntrustedExternal` (`Transpile != Endorse`), lift safe shell guards to `Cedar`/`ast-grep`/argv, and confine opaque scripts under `SandboxTier 1` microVM (strict `AirgapLocal` on macOS/Windows) or fail-closed override. Default plugin `SKILL.md` stubs to `manual_only: true` (`Zone 0 <= 8` / `<= 600` tokens), enforce `0 MB` idle lazy-start at `ResourceLeaseBroker` Eviction Rank 0, quarantine per `(plugin_id, bundle_digest)` (`5` faults in `60 s`), bypass `5 s` drain for `<= 1 s` CRL revocation kills (`INV-SURF-08`), and ship `srx --safe-mode`/`--no-plugins`.

## Consequences

### Positive

* Eliminates format fragmentation between `v0.1.0` declarative bundles, `0G` local `WASI 0.3` plugins, and `v0.4.0` Hub `WASI 0.3` manifests.
* Reuses `ADR-0014` `DSSE`/`TUF`/`Sharbh Hub` trust infrastructure with zero duplicate index format.
* Preserves the frozen 44-crate cap, zero-YAML runtime wall, zero-SaaS `AirgapLocal` posture, and frozen `srx-audit.db` schema.
* Prevents revocation resurrection under `HolisticCheckpoint`, theme spoofing under `INV-SURF-02`, and same-UID `.cwasm` cache poisoning.
* Renders plugin UIs natively on all six surfaces without WebView memory overhead.

### Trade-offs and Mitigations

* No hosted marketplace discovery ships in `v0.1.0`. Mitigate with static `Sharbh Hub` Git sparse-index (`ADR-0014`) and custom `Tap` indexes (`v0.2.0`).
* Strict `AirgapLocal` opaque shell hooks on macOS/Windows require `SandboxTier 1` microVM or audited override because `SandboxTier 2` cannot isolate Mach/XPC alone. Mitigate with install-time hook lifting to `Cedar`, `ast-grep`, or argv templates.
* `0G` local `WASI 0.3` plugins add `wasmtime` compile cost early. Mitigate by pinning `wasmtime >= 48.0.12` LTS and compiling `.wasm -> .cwasm` inside a disposable `SandboxTier 2` child.

## First-Party Library and Fork Path

Sharbh extends existing first-party modules (`srx-mcp::skill`, `srx-mcp::manager`, `srx-kit::mcp_host`, `srx-policy`, `srx-store`, `srx-verify`) and isolates optional fetch/crypto crates (`oci-client`, `sigstore`) behind `default-features = false` with `rustls` and `ring` inside disposable workers. Zero HTTP/TLS crates enter `srxd`, `srx-kernel`, `srx-store`, or `srx-vcs`.

## Future Enhancements

* Author pure-Rust `srx-ptc` if `wasmtime` fails startup or CVE exit triggers ([ADR-0007](./0007-sandbox.md)).
* Resume paused `WASI 0.3` hooks deterministically from `toBytes` snapshots after human approvals.
* Burst `async-distributable` `srx-wit` components onto `srx-cluster` `wasmCloud` nodes.
* Add `M-of-N` TUF threshold quorum signing for enterprise `OrgMdm` taps (aligning with `ADR-0014` Root).

## Alternatives Rejected

* **45th `srx-plugin` crate:** Breaks the frozen 44-crate cap and duplicates `srx-mcp::skill`.
* **Parallel Tap/TUF format separate from `ADR-0014`:** Duplicates `DSSE v1 PAE` + `TUF` verification and `Sharbh Hub` sparse-index tooling.
* **Edge-parsed `plugin.yaml` / `.srx/plugins.yaml`:** Adds a YAML parser dependency and diverges from `FF-002`, `FF-126`, and `.srx/*.toml`.
* **Mandatory hosted SaaS registry:** Conflicts with `AirgapLocal` default and solo-maintainer operating cost.
* **Native Rust `cdylib` or Node/Bun JS `exthost`:** Breaks ABI/crash isolation, idle-RSS budgets, and `Cedar` confinement.
* **Dynamic per-plugin generated `Cedar` policies:** Breaks `cvc5`/`cedar-policy-symcc` SMT proof scaling.
* **Pinning `.cwasm` in shared lockfiles or Git commit dates for age-gates:** Unsafe cross-arch native code execution and forgeable timestamps.

## Exit Trigger

Revisit this ADR if `wasmtime` LTS misses CVE or startup budgets (triggering `srx-ptc` per [ADR-0007](./0007-sandbox.md)), or if `KERNEL_SCHEMA_VERSION = 5` collides with another `v0.2.0` schema migration.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable `O(1)` template authorization for `Srx::Plugin` and `TrustedRepoHead` boundaries. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority motivates `Transpile != Endorse`, `DSSE` manifests, and non-rewindable approval receipts. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0007: PTC and Extension Boundary](./0007-sandbox.md)
* [ADR-0014: Dedicated Platforms, Signed Hub, and Aggregator Interop](./0014-platforms.md)
* [Sharbh Plugin Ecosystem Design](../design/plugins.md)
* [Normative Protocol Spec](../specs/proto.md)
* [Normative Kernel Spec](../specs/kernel.md)
* [Normative Sandbox Spec](../specs/sandbox.md)
* [Feature Freeze Ledger](../features/freeze.md)
