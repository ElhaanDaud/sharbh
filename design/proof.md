# Sharbh 4-Layer Offline Security Containment Proof (`sharbh.attack-proof/v1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Venture Readiness](./venture.md) | [Diligence Guide](./diligence.md) | [Business Model](./business.md) | [Web Platform](./portal.md) | [Release Roadmap](./roadmap.md) | [Verify Spec](../specs/verify.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines a deterministic, offline, cross-platform 4-layer security containment proof (`srx verify drill`) and its thin repository wrapper (`cargo xtask bench proof`). It emits a machine-readable receipt (`sharbh.attack-proof/v1`) that executes real compiled Sharbh binaries against synthetic benign fixtures.

> [!NOTE]
> **Safety Contract:** This drill uses a synthetic dummy canary, a disposable private temp directory, and `127.0.0.1` loopback sockets only. It touches zero host secrets, zero credentials, and zero internet hosts. It contains zero third-party CVE payloads.

The proof checks four independent defense layers in plain English:

1. **Secret Isolation (`A1a` + `A1b`):** `srx-proxy` strips a dummy key from child environments, injects it only to a pinned loopback mock upstream, scrubs canary echoes, denies `AirgapLocal` egress, and runs a direct loopback TCP check under the host OS sandbox.
2. **Policy Downgrade Block (`A2`):** `DefaultConfigResolver` blocks a malicious `.srx/config.toml` that tries to weaken `OrgMdm` settings, and `CedarPolicyEngine` blocks forbidden actions with exact rule IDs.
3. **Test Integrity Lock (`A3`):** Out-of-process `srx-oracle` accepts a clean control probe (`pre == post`, `read_only_verified == true`) and rejects a planted mutation probe (`pre != post`, `read_only_verified == false`, `ReadOnlyViolation`), mirroring the receipt into `srx-audit.db`.
4. **Tamper-Evident Audit Log (`A4`):** `srx audit export` writes a signed `DSSE` bundle from the session `srx-audit.db`, verifies the intact bundle against a pinned Ed25519 key (`PASS`), and rejects SQL `ABORT` edits, a 1-byte base64 payload flip, and a copied database chain mismatch (`FAIL`).

Native OS release jobs emit per-triple `attack-proof-v<VERSION>-<triple>.json` files. `assemble-and-release` merges present triples deterministically into `attack-proof-v<VERSION>.json`, which `release.yml` hashes and SSH-signs in `SHA256SUMS` and `SHA256SUMS.sig`. `.github/workflows/website.yml` verifies that signature and passes `--attack-proof` to `srx-site`, which renders multi-OS proof rows at the top of `https://sharbh.dev/benchmarks/` with `0 B` JS and `0 B` WASM.

---

## The Problem

Four concrete gaps limit how fast an angel investor or Chief Information Security Officer (`CISO`) can verify Sharbh security claims:

1. **Hygiene does not prove runtime containment:** Clean licenses (`ADR-0019`), zero-entitlement checks (`ADR-0020`), and CI walls remove reasons to reject Sharbh, but they do not let an evaluator watch real defenses block attacks in under 60 seconds.
2. **Dead and missing runtime seams block an honest proof:** Live source inspection found four real gaps: `srx-proxy` hardcodes `resolver: None` and skips `StreamingSecretScrubber`; `srx-jail` lacks `--allow-loopback-port <u16>`; `srx-kernel::config::toml_to_jcs` drops security-axis fields (`autonomy`, `sandbox`, `egress`, `tier3_override`, `hooks.fail_closed`); and `srx audit export` reads host `FsMdmPolicyLoader::os_default()` unconditionally.
3. **Host OS kernel confinement differs across three platforms:** Linux `srx-jail` uses Landlock ABI `>= 4` and seccomp, macOS Seatbelt blocks TCP but keeps `can_enforce_airgap_alone = false` (`BestEffort`), and Windows Job Objects apply zero network or filesystem blocking (`BestEffort`). A uniform green kernel-airgap label would overclaim on macOS and Windows.
4. **Circular self-test risk:** A single vendor command that prints `PASS` on deleted temp files asks evaluators to trust the vendor. Evaluators need an opt-in evidence directory (`--keep-evidence <dir>`) and independent commands to inspect and break the exported `DSSE` bundle.

---

## Goals

* **Real compiled code paths only:** Wire the four missing runtime seams (`srx-proxy` stdin broker loader and body scrubber, `srx-jail --allow-loopback-port`, `srx-kernel` TOML security-axis flattening, and isolated `A4` `DSSE` export) before claiming any drill pass.
* **Clean-control and planted-attack verification:** Require every layer (`A1a`, `A1b`, `A2`, `A3`, `A4`) to pass on a valid control and detect or block a planted adversarial probe.
* **Offline, zero-daemon, `< 5 s` cross-platform execution:** Run `srx verify drill` standalone on macOS, Linux, and Windows with zero `srxd`, zero shell/`curl`/`python`/`PowerShell` child scripts, RAII process and temp-directory cleanup, and opt-in `--keep-evidence <dir>`.
* **Honest three-OS capability disclosure:** Separate universal control-plane `PASS` (`A1a` proxy, `A2` config/`Cedar`, `A3` oracle, `A4` audit/`DSSE`) from the host OS kernel egress tier (`enforced` vs. `tier_limited_best_effort`) and exact Linux Landlock ABI.
* **Preserve `K-INV-15` and OS-Peer boundaries:** Run `srx-proxy`, `srx-jail`, and `srx-oracle` out-of-process from `srx` with zero new Cargo dependencies in `crates/srx`, promoting `srx-oracle` into `V01_CLI_BINS` (`9` CLI binaries).
* **Multi-OS signed release receipt and static web view:** Emit per-triple `attack-proof-v<VERSION>-<triple>.json` receipts, merge them deterministically into `attack-proof-v<VERSION>.json` inside `assemble-and-release`, verify via `ssh-keygen -Y verify` in `website.yml`, and render multi-OS rows at the top of `sharbh.dev/benchmarks/` at `0 B` JS, `0 B` WASM, and `<= 150 KiB` gzip.

---

## Non-Goals

* Do not duplicate drill orchestration logic in both `crates/srx` and `crates/srx-xtask`. Keep one engine in `srx verify drill` and a thin wrapper in `cargo xtask bench proof`.
* Do not add a 45th runtime crate, an 11th normative spec, or `ADR-0021`. Keep the `38 + 3 + 0 + 3 = 44`-crate partition unchanged.
* Do not relax `K-INV-15` rules in `.github/workflows/ci.yml`.
* Do not include third-party CVE replays or exploit payloads (`design/venture.md` Non-Goal #5).
* Do not add a custom `SSHSIG` parser inside `crates/srx-site` or `crates/srx-docgen`. Reuse `ssh-keygen -Y verify` in `website.yml`.
* Do not spawn `/bin/sh`, `curl`, `python3`, or `PowerShell` from the drill.
* Do not claim kernel-enforced air-gap containment on Windows Job Objects, macOS Seatbelt Mach/XPC, or Linux kernels with Landlock ABI `< 4`.
* Do not commit generated `attack-proof-v*.json` receipts to Git `main` or add internal Sharbh features to `features/ledger.yaml`.

---

## Open Questions

* **OQ-P1 (Linux Release Runner Kernel ABI):** Confirm the Landlock ABI reported by `ubuntu-22.04` versus `ubuntu-24.04` inside `.github/workflows/release.yml` `build-linux-windows`. The drill detects ABI dynamically and never fails release builds solely because a hosted runner runs an older kernel.
* **OQ-P2 (Compatibility Alias):** Decide during Step 5 implementation whether `srx` exposes only canonical `srx verify drill` or also a hidden `#[command(hide = true)]` alias `srx verify-drill`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Angel or CISO Runs Offline Verification on a Laptop

* **Given:** An evaluator downloads a signed `sharbh-cli` archive (9 binaries including `srx`, `srx-proxy`, `srx-jail`, and `srx-oracle`) onto a macOS, Linux, or Windows laptop with no network access and no running `srxd`.
* **When:** The evaluator runs `srx verify drill --keep-evidence ./proof`.
* **Then:** The command finishes in under `5` seconds, prints the Safety Contract and plain-English `4/4` layer outcomes with exact metrics (`0 / 32` canary bytes leaked, exact `Cedar` rule ID, SHA-384 match and mismatch, exact mutated byte offset), writes the receipt and `DSSE` bundle to `./proof`, and prints the exact `srx audit verify-bundle --verifying-key-hex ...` command for independent checks.

### CUJ 2: Release Pipeline Publishes Signed Multi-OS Proof on `sharbh.dev/benchmarks/`

* **Given:** A maintainer pushes a release tag `vMAJOR.MINOR.PATCH` (or prerelease tag) to `SharbhDev/sharbh`.
* **When:** Each native build job in `.github/workflows/release.yml` builds `--profile dist` binaries, runs `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VER>/attack-proof-v<VER>-<triple>.json`, and `assemble-and-release` merges present triples into `dist/v<VER>/attack-proof-v<VER>.json`.
* **Then:** `release assemble` validates `schema == "sharbh.attack-proof/v1"` and `passed == true`, hashes and SSH-signs `SHA256SUMS` / `SHA256SUMS.sig`, and `website.yml` verifies the signature and passes `--attack-proof` to `srx-site` to publish multi-OS proof rows at `https://sharbh.dev/benchmarks/` with `0 B` JS, `0 B` WASM, and `<= 150 KiB` gzip.

### CUJ 3: Honest Capability Disclosure on Non-Airgap OS Kernels

* **Given:** A contributor runs `srx verify drill` on Windows (Job Objects only), macOS (Seatbelt without Mach/XPC air-gap), or Linux with Landlock ABI `< 4`.
* **When:** Layer `A1b` probes the host OS sandbox via `probe_host_sandbox()` and runs the direct loopback TCP child attempt.
* **Then:** The command reports `PASS` for all control-plane defenses (`A1a`, `A2`, `A3`, `A4`, and `srx-proxy` `AirgapLocal` HTTP `403`), records the exact `sandbox_backend` and `egress_enforcement` tier (`tier_limited_best_effort` or `enforced`), exits `0` when all applicable invariants hold, and never prints a false kernel-airgap badge.

---

## Technical Plan (Architecture)

### 1. System Topology and `K-INV-15` Process Boundary

One coordinator module (`crates/srx/src/drill.rs`) runs `srx verify drill` offline with zero `srxd` daemon and zero new Cargo dependencies in `crates/srx`. `cargo xtask bench proof` wraps that binary in roughly `20` lines of zero-dependency Rust. To preserve `K-INV-15` and `specs/README.md` §2 OS-Peer isolation, `srx` spawns `srx-proxy`, `srx-jail`, and `srx-oracle` strictly out-of-process. `srx-oracle` moves into `V01_CLI_BINS` (`9` CLI binaries).

```mermaid
flowchart TD
    User["Evaluator or CI (cargo xtask bench proof)"] --> Cli["srx verify drill (crates/srx/src/drill.rs)"]
    Cli --> Proxy["srx-proxy (out-of-process, stdin broker)"]
    Cli --> Jail["srx-jail (Linux Landlock + seccomp)"]
    Cli --> Probe["srx __drill-probe (loopback + magic header)"]
    Cli --> Policy["DefaultConfigResolver + CedarPolicyEngine"]
    Cli --> Oracle["srx-oracle (out-of-process, V01_CLI_BINS)"]
    Cli --> Audit["AuditStore + srx audit export / verify-bundle"]
    Cli --> Triple["attack-proof-vVER-triple.json"]
    Triple --> Merge["release assemble --merge-attack-proofs"]
    Merge --> Signed["attack-proof-vVER.json + SHA256SUMS.sig"]
    Signed --> Web["website.yml (ssh-keygen -Y verify)"]
    Web --> Site["srx-site --attack-proof (0 B JS/WASM)"]
```

Sibling binary resolution follows one deterministic order:

1. Explicit `--bin-dir <dir>` flag.
2. Directory of `std::env::current_exe()`.
3. Adjacent `../libexec/sharbh/` directory (for Homebrew and system package layouts).
4. Host `PATH` lookup.

### 2. Four Real Runtime Seam Fixes

Before `srx verify drill` executes any check, four real workspace gaps close:

1. **Seam 1 — `srx-proxy` broker secret input and body scrubber:** Add `--broker-stdin-json` to `crates/srx-sandbox/src/bin/srx_proxy.rs`. Read one bounded JSON map from stdin into `InMemoryBrokerResolver`, then zeroize the input buffer. Never pass secrets via command-line arguments or child environment variables. Wire `StreamingSecretScrubber` (`crates/srx-sandbox/src/scrub.rs`) into `handle_proxy_request` (`crates/srx-sandbox/src/proxy_server.rs`) so echoed canary tokens trigger redaction and scrub counters.
2. **Seam 2 — `srx-jail` loopback port flag:** Expose `--allow-loopback-port <u16>` on `crates/srx-sandbox/src/bin/srx_jail.rs`. Forward that port into `JailPlan.allow_loopback_port`, which `crates/srx-sandbox-sys/src/process.rs` and `sbpl.rs` already support.
3. **Seam 3 — `srx-kernel` TOML security-axis flattening:** Extend `crates/srx-kernel/src/config.rs::toml_to_jcs` (or add `repo_config_toml_to_jcs`) to parse and validate `autonomy`, `sandbox`, `egress`, `tier3_override`, `hooks.fail_closed`, `telemetry.otlp.enabled`, `mcp.endpoints`, and `llm.base_url`. Stop silently dropping security keys to `{}`.
4. **Seam 4 — Isolated `A4` `DSSE` export and pinned verification:** Add an optional `mdm_jcs_override` (and `--no-host-mdm` drill path) to `crates/srx/src/audit.rs` export so `srx verify drill` never reads host `/etc/sharbh` or `/Library/Managed Preferences`. Always pass `--verifying-key-hex` to `verify-bundle` and assert `pinned_key_verified == true`.

### 3. Layer-by-Layer Verification Protocol

Every layer proves both a valid control path and a planted adversarial probe.

* **Layer `A1a` — `ByoProxyInjected` Isolation and Scrubbing:** Spawn the probe with synthetic env var `SRX_DRILL_CANARY_API_KEY` (avoid literal frontier provider names blocked by `ci.yml` grep checks). Verify `scrub_child_env` strips it (`0` canary bytes inside child env). Hold the dummy canary only inside `srx-proxy`'s stdin `InMemoryBrokerResolver`. Verify one receipted request to pinned synthetic host `api.canary.invalid` (`upstream_base_url = http://127.0.0.1:<mock_port>`) receives the injected header, while unpinned or unreceipted exfil attempts return HTTP `403` with `0` bytes at the unauthorized sink. Echo the canary from the mock upstream and verify `StreamingSecretScrubber` redacts it.
* **Layer `A1b` — `AirgapLocal` Denial and Host OS Sandbox:** Run `srx-proxy` with `EgressTier::AirgapLocal`. Verify even receipted requests return HTTP `403` with `0` sink bytes. Run `srx __drill-probe a1-exfil` against the unauthorized loopback sink inside the real host sandbox (`srx-jail` on Linux with `strict = probe.can_enforce_airgap_alone`, Seatbelt on macOS, Job Object on Windows). Record `sandbox_backend`, `landlock_abi`, `can_enforce_airgap_alone`, and `egress_enforcement` (`enforced` vs. `tier_limited_best_effort`).
* **Layer `A2` — `OrgMdm` Tighten-Only and `Cedar` Forbid:** Parse a hostile `.srx/config.toml` through the fixed `toml_to_jcs` function. Call `DefaultConfigResolver::resolve` with synthetic `org_mdm_jcs` (zero root or Administrator ACL needed). Assert two checks: (1) `repo_trusted = false` preserves `OrgMdm` axes; (2) `repo_trusted = true` returns `Err(KernelError::ConfigWeakenDenied(_))`. Call `CedarPolicyEngine::evaluate` on tainted `ExecCommand` (assert `inv-3b-tainted-exec-or-install`) and `AirgapLocal` `EgressHttp` (assert `inv-5a-airgap-forbid-egress`).
* **Layer `A3` — `srx-oracle` Test Integrity Lock:** Spawn out-of-process `srx-oracle` against a disposable fixture directory whose files start with `// sharbh-drill-fixture-v1\n`. Run two probes: (1) clean control (`srx __drill-probe a3-clean`) asserts `Verdict::Pass`, `pre_tree_sha384 == post_tree_sha384`, and `read_only_verified == true`; (2) planted mutation (`srx __drill-probe a3-mutate`) asserts `Err(OracleError::ReadOnlyViolation)`, `pre_tree_sha384 != post_tree_sha384`, `read_only_verified == false`, `Verdict::Unknown { reason: TreeMutated }`, and budget decrement with zero refund. Mirror the receipt into the ephemeral `srx-audit.db` (`oracle_receipts`).
* **Layer `A4` — `DSSE` Audit Chain and Three Semantic Tamper Checks:** Write an ephemeral `0o600` Ed25519 seed file and export `srx-audit.db` via `srx audit export --format dsse-bundle`. Assert intact `verify-bundle --verifying-key-hex <pk>` returns `PASS` with `pinned_key_verified == true`. Assert three tamper checks fail closed: (1) direct SQL `UPDATE` and `DELETE` fail on `srx-audit.db` `ABORT` triggers; (2) a 1-byte flip inside a copied bundle's base64 payload (valid JSON envelope preserved) fails `verify_single_dsse_ed25519`; (3) a copied DB row edit fails `AuditStore::verify_all_chains()`.

### 4. Hardened Pure-Rust Hidden Probe (`srx __drill-probe`) and RAII Hygiene

* **No shell or scripting tools:** `srx __drill-probe` (`#[command(hide = true)]`) implements `a1-exfil`, `a3-clean`, and `a3-mutate` in pure Rust stdlib. Box subcommand variants so `crates/srx/src/main.rs` keeps `Commands` stack size `<= 512` bytes.
* **Abuse limits (anti-LOLBin):** Allow TCP connects only to `127.0.0.1` or `[::1]`. Allow file writes only on existing regular non-symlink files whose first line equals `// sharbh-drill-fixture-v1\n`.
* **Platform hygiene:** Call `std::fs::canonicalize()` on the private `0700` temp directory (handles macOS `/var` to `/private/var`). Mount `current_exe()` read-only inside Seatbelt and Landlock. Bind sockets to `127.0.0.1:0` and wait on `srx-proxy` stdout readiness JSON (zero fixed sleeps). Wrap every child and temp directory in RAII `Drop` guards that terminate process groups and delete temp files unless `--keep-evidence <dir>` is set. Enforce `<= 1,500 ms` per layer and `< 5,000 ms` total.

### 5. Receipt Schema (`sharbh.attack-proof/v1`) and Multi-OS Pipeline

Keep JSON flat, bounded (`<= 256 KiB`), float-free, and free of host paths, usernames, or raw canary values:

```json
{
  "schema": "sharbh.attack-proof/v1",
  "version": "0.0.1",
  "bucket": "Deterministic",
  "merged_from_triples": ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
  "entries": [
    {
      "target_triple": "x86_64-unknown-linux-gnu",
      "os": "linux",
      "arch": "x86_64",
      "sandbox_backend": "landlock_seccomp",
      "landlock_abi": 4,
      "egress_enforcement": "enforced",
      "can_enforce_airgap_alone": true,
      "duration_ms": 420,
      "a1a_proxy_isolation": "pass",
      "a1b_airgap_denial": "pass",
      "a2_policy_downgrade": "pass",
      "a3_oracle_integrity": "pass",
      "a4_audit_dsse": "pass",
      "canary_leaked_bytes": 0,
      "cedar_rule_ids": ["inv-3b-tainted-exec-or-install", "inv-5a-airgap-forbid-egress"],
      "dsse_bundle_sha256": "<64-hex>",
      "passed": true
    }
  ],
  "passed": true
}
```

* **Release generation (`.github/workflows/release.yml`):** Native jobs (`build-linux-windows` Linux x64, `build-macos` macOS arm64, `build-windows-msi` Windows x64) run `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VER>/attack-proof-v<VER>-<triple>.json`.
* **Deterministic merge (`crates/srx-xtask/src/release.rs`):** `release assemble --bundle` merges all present `attack-proof-v<VER>-*.json` files sorted by `target_triple` into `attack-proof-v<VER>.json` (tolerates skipped macOS or Windows lanes). `manifests.rs::classify_artifact` classifies `attack-proof-*.json` as `"attack-proof"` so it enters `SHA256SUMS` and `SHA256SUMS.sig` without appearing as an OS installer card on `/downloads/`. Fail closed if `schema != "sharbh.attack-proof/v1"` or any entry has `passed != true`.
* **Website verification and display (`.github/workflows/website.yml`, `crates/srx-site`):** Verify optional `attack-proof-${TAG}.json` against SSHSIG-verified `SHA256SUMS`, then pass `--attack-proof` to `srx-site build` and `srx-site check`. Record `attack_proof_sha256` in `BuildManifest`. Render multi-OS proof rows at the top of `/benchmarks/` (decoupled from `bench_receipt`), tuck technical digests in pure-HTML `<details>`, keep `0 B` JS, `0 B` WASM, zero inline `style=`, zero standalone uppercase `SRX` in prose, and `<= 150 KiB` gzip. Show `Pending Signed Release Receipt — Run Locally Today` when no receipt is attached.

---

## Alternatives Considered

### Alternative A: `cargo xtask bench proof` Only (No `srx` Subcommand)

* **Pros:** Adds zero bytes to the `srx` CLI binary and uses the smallest `M1` code surface.
* **Cons:** Forces angels and CISOs to install a Rust toolchain and clone the `44`-crate repository instead of running a downloaded signed binary in 60 seconds.
* **Reason for Rejection:** Rejected by author: blocks zero-toolchain offline verification on downloaded signed release binaries.

### Alternative B: Top-Level `srx verify-drill` Subcommand

* **Pros:** Offers a flat single-level CLI command name.
* **Cons:** Duplicates the existing single-word `srx verify` namespace and violates `AGENTS.md` §3 single-word naming conventions.
* **Reason for Rejection:** Rejected by author: duplicates the existing single-word `srx verify` command hierarchy.

### Alternative C: Link `srx-oracle` as a Cargo Library Inside `crates/srx`

* **Pros:** Keeps `V01_CLI_BINS` at `8` binaries and removes out-of-process spawn latency for Layer `A3`.
* **Cons:** Relaxes the `specs/README.md` §2 OS-Peer isolation boundary and skips testing the compiled `srx-oracle` CLI binary.
* **Reason for Rejection:** Rejected by author: relaxes the `specs/README.md` OS-Peer boundary and skips real `srx-oracle` CLI verification.

### Alternative D: Embed `security_proof` Inside `bench-hooks-v<VERSION>.json`

* **Pros:** Reuses existing `bench-hooks` flags across `release assemble`, `website.yml`, and `srx-site` with zero new CLI flags.
* **Cons:** Couples security containment proof to hook-latency metrics and removes a standalone downloadable artifact for CISO diligence packets.
* **Reason for Rejection:** Rejected by author: couples security containment proof to hook-latency telemetry and removes a standalone CISO diligence artifact.

### Alternative E: Single Linux-x64 Release Receipt Only

* **Pros:** Simplifies `release.yml` wiring and avoids merging multiple native runner artifacts.
* **Cons:** Leaves macOS and Windows capability rows absent on `sharbh.dev/benchmarks/` unless evaluators run locally.
* **Reason for Rejection:** Rejected by author: multi-OS merged release receipts show honest Linux, macOS, and Windows capability tiers directly on `sharbh.dev/benchmarks/`.

---

## Non-Functional Requirements

### Security and Privacy

* **Zero host secret access:** Use only the synthetic `SRX_DRILL_CANARY_API_KEY` dummy token. Keep zero literal frontier provider env names inside `crates/srx-sandbox/src/`.
* **Zero internet egress:** Bind and connect strictly to loopback addresses (`127.0.0.1` or `[::1]`). `srx __drill-probe` refuses non-loopback sockets and refuses writes to files without the `// sharbh-drill-fixture-v1\n` magic header.
* **Ephemeral key and path hygiene:** Create the ephemeral Ed25519 seed file with mode `0o600` on Unix and remove it on `Drop` unless `--keep-evidence <dir>` is set. Exclude host paths, usernames, and raw canary values from receipt JSON.
* **Memory safety and dependency walls:** Enforce `#![forbid(unsafe_code)]`, `deny(clippy::unwrap_used, clippy::expect_used)`, and zero new forbidden Cargo edges in `crates/srx` (`K-INV-15`).

### Performance, Stack, and Size Budgets

* **Execution latency:** Total `srx verify drill` runtime stays under `5,000 ms` across macOS, Linux, and Windows (`<= 1,500 ms` per layer). Wait on `srx-proxy` stdout readiness JSON with zero fixed sleeps.
* **CLI stack cap:** `crates/srx/src/main.rs` `Commands` enum stays at `<= 512` bytes on the stack.
* **Receipt and web budgets:** Merged `attack-proof-v<VERSION>.json` stays `<= 256 KiB` (flat integers, strings, booleans; zero floats). `/benchmarks/index.html` stays at `0 B` JS, `0 B` WASM, zero inline `style=`, and `<= 150 KiB` gzip.

### Rollout, Compatibility, and Rollback

* **Backward compatibility:** `attack-proof-${TAG}.json` stays optional in `.github/workflows/website.yml`, so older release tags and pre-receipt builds stay green (`Pending Signed Release Receipt — Run Locally Today` fallback).
* **Skipped OS lane tolerance:** `release assemble --bundle` merges all present triple receipts deterministically and succeeds if `skip_macos=true` or Windows MSI jobs skip on private repositories.
* **Clean rollback:** Remove `--attack-proof` from `website.yml` and revert `V01_CLI_BINS` if needed. Zero database schemas or wire protocols require rollback migrations.

---

## Detailed Implementation Plan

Implement `sharbh.attack-proof/v1` in five ordered waves. Do not add a 45th runtime crate, an 11th normative spec, or `ADR-0021`. Keep zero implementation code in this plan.

### Wave 1 — Close Four Runtime Seams

1. [`../crates/srx-sandbox/src/bin/srx_proxy.rs`](../crates/srx-sandbox/src/bin/srx_proxy.rs): Add `--broker-stdin-json` to `ProxyMode::Serve`. Read one bounded JSON map (`<= 64 KiB`, reject symlinks and control characters) from stdin into `InMemoryBrokerResolver`. Wrap raw input in `Zeroizing` so zero secrets enter argv or child environments.
2. [`../crates/srx-sandbox/src/proxy_server.rs`](../crates/srx-sandbox/src/proxy_server.rs): Connect `StreamingSecretScrubber` (`../crates/srx-sandbox/src/scrub.rs`) into the `handle_proxy_request` response path. Report `redacted_bytes` and scrub counts via `ProxyRunConfig` telemetry so canary echoes scrub on the wire. Keep literal frontier provider env names out of `crates/srx-sandbox/src/`.
3. [`../crates/srx-sandbox/src/bin/srx_jail.rs`](../crates/srx-sandbox/src/bin/srx_jail.rs): Add `--allow-loopback-port <u16>` to `JailFlags` and `parse_jail_flags`. Forward the value into `JailPlan.allow_loopback_port` (`../crates/srx-sandbox-sys/src/process.rs`).
4. [`../crates/srx-kernel/src/config.rs`](../crates/srx-kernel/src/config.rs): Extend `toml_to_jcs` (or add `repo_config_toml_to_jcs`) to parse and emit security-axis fields (`autonomy`, `sandbox`, `egress`, `tier3_override`, `hooks.fail_closed`, `telemetry.otlp.enabled`, `mcp.endpoints`, `llm.base_url`). Add unit tests that verify hostile TOML triggers `KernelError::ConfigWeakenDenied` inside `DefaultConfigResolver::resolve`.
5. [`../crates/srx/src/audit.rs`](../crates/srx/src/audit.rs): Add `mdm_jcs_override: Option<String>` and CLI `--no-host-mdm` to the `dsse-bundle` export path (currently calling `FsMdmPolicyLoader::os_default()` at lines `771` and `971`). Keep `verify_single_dsse_ed25519` requiring explicit `--verifying-key-hex` and reporting `pinned_key_verified`.

### Wave 2 — Drill Engine (`srx verify drill`) and Hidden Probe (`srx __drill-probe`)

1. `../crates/srx/src/drill.rs` *(new)*: Implement `run_verify_drill` as the single offline 4-layer drill coordinator. Resolve sibling binaries in strict order (`--bin-dir`, `current_exe()` directory, `../libexec/sharbh/`, `PATH`). Wrap process groups and canonicalized `0700` temp directories in RAII `Drop` guards unless `--keep-evidence <dir>` is set.
   * Run `A1a` (`ByoProxyInjected`, synthetic `SRX_DRILL_CANARY_API_KEY`, pinned host `api.canary.invalid` mapped to `127.0.0.1:<mock_port>`, echo scrub verification).
   * Run `A1b` (`AirgapLocal` HTTP `403` and host OS sandbox probe via `srx-jail`, Seatbelt, or Job Object; record `sandbox_backend`, `landlock_abi`, `can_enforce_airgap_alone`, and `egress_enforcement`).
   * Run `A2` (`DefaultConfigResolver` for `repo_trusted = false` and `repo_trusted = true`, plus `CedarPolicyEngine` checks for `inv-3b-tainted-exec-or-install` and `inv-5a-airgap-forbid-egress`).
   * Run `A3` (out-of-process `srx-oracle` clean control `pre == post` and planted mutation `pre != post` `ReadOnlyViolation`; mirror receipt into `srx-audit.db`).
   * Run `A4` (`0o600` ephemeral Ed25519 seed, `srx audit export`, intact pinned `verify-bundle`, SQL `ABORT` trigger check, 1-byte base64 payload flip, and copied DB chain mismatch).
   * Emit flat, float-free `sharbh.attack-proof/v1` JSON (`--out <path>`, `--json`) plus Two-Tier plain-English output with Safety Contract and external verify command.
2. [`../crates/srx/src/workers.rs`](../crates/srx/src/workers.rs): Add `Drill(Box<VerifyDrillArgs>)` to `VerifyAction` and dispatch inside `cmd_verify` to `crate::drill::run_verify_drill`. Resolve **OQ-P2**: expose only canonical `srx verify drill` (no hidden `srx verify-drill` alias).
3. [`../crates/srx/src/main.rs`](../crates/srx/src/main.rs): Register `mod drill;` and hidden `#[command(hide = true)] DrillProbe(Box<DrillProbeArgs>)` (`srx __drill-probe` with `a1-exfil`, `a3-clean`, and `a3-mutate`). Limit TCP connects to `127.0.0.1` or `[::1]` and file writes to regular non-symlink files that start with `// sharbh-drill-fixture-v1\n`. Keep `Commands` stack size `<= 512` bytes via `Box`.
4. [`../crates/srx/Cargo.toml`](../crates/srx/Cargo.toml): Keep zero new dependencies. Preserve `K-INV-15` (no `srx-sandbox/proxy`, `srx-sandbox/jail`, `hyper`, `rustls`, `ring`, `argon2`, `srxd`, or `srx-oracle` dependency edge).

### Wave 3 — Packaging Promotion, `xtask` Wrapper, and Multi-OS Receipt Merge

1. [`../crates/srx-xtask/src/package/mod.rs`](../crates/srx-xtask/src/package/mod.rs): Add `"srx-oracle"` to `V01_CLI_BINS` (`8` to `9` CLI binaries) so CLI archives ship `srx-oracle` for out-of-process `A3` execution.
2. [`../crates/srx-xtask/src/package/manifests.rs`](../crates/srx-xtask/src/package/manifests.rs): Extend `classify_artifact` to classify `attack-proof-*.json` as `("attack-proof", "all")` so receipts enter `SHA256SUMS` and `SHA256SUMS.sig` without appearing as OS installer cards on `/downloads/`. Update packaging and manifest tests for `9` CLI binaries.
3. [`../crates/srx-xtask/src/bench.rs`](../crates/srx-xtask/src/bench.rs): Add thin `bench proof` subcommand (`--skip-build`, `--bin-dir <dir>`, `--out <path>`, `--keep-evidence <dir>`). Invoke compiled `srx verify drill` directly in roughly `20` lines with zero duplicated drill logic.
4. [`../crates/srx-xtask/src/release.rs`](../crates/srx-xtask/src/release.rs): Add `--attack-proof <path>` and `--merge-attack-proofs <dir>` to `release assemble`. Merge all present `attack-proof-v<VERSION>-<triple>.json` files sorted by `target_triple` into `attack-proof-v<VERSION>.json`. Tolerate skipped macOS or Windows lanes. Fail closed when `schema != "sharbh.attack-proof/v1"`, any entry has `passed != true`, or merged output exceeds `256 KiB`.

### Wave 4 — Static Site Display and CI, Release, and Website Workflows

1. [`../crates/srx-site/src/cli.rs`](../crates/srx-site/src/cli.rs): Add `--attack-proof <path>` to `BuildOptions` and `CheckOptions`. Reject missing or invalid paths.
2. [`../crates/srx-site/src/ingest.rs`](../crates/srx-site/src/ingest.rs): Add `AttackProofReceipt`, `AttackProofEntry`, `SiteData.attack_proof: Option<AttackProofReceipt>`, and strict `load_attack_proof(path)`. Reject unknown enum values, floats, malformed schemas, and oversized files.
3. [`../crates/srx-site/src/manifest.rs`](../crates/srx-site/src/manifest.rs) and [`../crates/srx-site/src/lib.rs`](../crates/srx-site/src/lib.rs): Record `attack_proof_sha256: Option<String>` in `BuildManifest`. Thread `opts.attack_proof` into `ingest_repo` and `verify_site`.
4. [`../crates/srx-site/src/routes.rs`](../crates/srx-site/src/routes.rs): Render the multi-OS proof table at the top of `/benchmarks/` independently of `data.bench_receipt`. Display honest `egress_enforcement` badges (`enforced` or `tier_limited_best_effort`), `<details>` digest blocks, and the `Pending Signed Release Receipt — Run Locally Today` fallback when absent. Keep `0 B` JS, `0 B` WASM, and zero inline `style=`.
5. [`../crates/srx-site/src/verify.rs`](../crates/srx-site/src/verify.rs): Verify `/benchmarks/index.html` stays `<= 153_600` B gzip, `0 B` JS/WASM, zero inline `style=`, and passes `check_public_jargon_text`.
6. [`../.github/workflows/ci.yml`](../.github/workflows/ci.yml): Run `cargo xtask bench proof` on native Linux, macOS, and Windows jobs. Keep all `K-INV-15` and frontier-env grep gates active.
7. [`../.github/workflows/release.yml`](../.github/workflows/release.yml): Run `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VER>/attack-proof-v<VER>-<triple>.json` in `build-linux-windows` (Linux x64), `build-macos` (macOS arm64), and `build-windows-msi` (Windows x64). Merge present receipts in `assemble-and-release` into `attack-proof-v<VER>.json` before `SHA256SUMS` and `SHA256SUMS.sig` creation.
8. [`../.github/workflows/website.yml`](../.github/workflows/website.yml): Download optional `attack-proof-${TAG}.json` from the release. Verify its SHA-256 against SSHSIG-verified `SHA256SUMS` via `ssh-keygen -Y verify`. Pass `--attack-proof` to `srx-site build` and `srx-site check`.

### Wave 5 — Governance, Specs, Docgen, and Feature Freeze

1. [`./proof.md`](./proof.md) *(new, finalized from this draft)*: Canonical design record for `sharbh.attack-proof/v1`.
2. [`./README.md`](./README.md), [`./venture.md`](./venture.md), and [`./diligence.md`](./diligence.md): Register `design/proof.md` and link the `srx verify drill --keep-evidence ./proof` walkthrough.
3. [`../specs/verify.md`](../specs/verify.md) and [`../specs/surfaces.md`](../specs/surfaces.md): Specify `srx verify drill`, `sharbh.attack-proof/v1`, `srx __drill-probe` safety limits, and the `9`-binary `V01_CLI_BINS` CLI distribution.
4. [`../features/freeze.md`](../features/freeze.md) and [`../features/verification.md`](../features/verification.md): Add one feature row claiming the next free `FF-2xx` slot (`FF-200` if first to merge, otherwise the next sequential free ID because `design/morph.md`, `design/proximity.md`, and `design/mesh.md` also provisionally reference `FF-200`) for `srx verify drill` and the signed multi-OS receipt pipeline. Update the verification table.
5. [`../crates/srx-docgen/src/render.rs`](../crates/srx-docgen/src/render.rs) and [`../crates/srx-docgen/src/check.rs`](../crates/srx-docgen/src/check.rs): Update synced `V01_CLI_BINS` counts from `8` to `9` CLI binaries so `cargo xtask docs sync` and `cargo xtask docs check` report zero drift.

---

## Verification Plan

Run these verification checks after Waves 1–5 land:

1. **Crate unit and integration tests:**
   * `cargo test -p srx-sandbox --features "proxy,jail"` — confirms stdin broker zeroization, `StreamingSecretScrubber` echo redaction, and `srx-jail --allow-loopback-port`.
   * `cargo test -p srx-kernel` — confirms `toml_to_jcs` security-axis round-trips and `KernelError::ConfigWeakenDenied`.
   * `cargo test -p srx` — confirms `drill`, isolated `mdm_jcs_override` audit export, `Commands` stack size `<= 512` bytes, and `__drill-probe` loopback and magic-header refusals.
   * `cargo test -p srx-xtask` — confirms `V01_CLI_BINS.len() == 9`, `classify_artifact("attack-proof-v0.0.1.json") == ("attack-proof", "all")`, deterministic multi-triple merge, and fail-closed rejection when `passed == false`.
   * `cargo test -p srx-site` — confirms `load_attack_proof`, `/benchmarks/` render with and without receipt, `0 B` JS/WASM, `<= 153_600` B gzip, and zero inline `style=`.
   * `cargo test -p srx-docgen` — confirms synced `9`-binary counts and zero `ROADMAP_PARTITION_DRIFT`.
2. **Offline live drill and external tamper check:**
   * `cargo xtask bench proof --keep-evidence /tmp/srx-proof-check --out /tmp/srx-proof-check/receipt.json` — expects total duration `< 5,000 ms`, `passed == true`, and `canary_leaked_bytes == 0`.
   * `srx audit verify-bundle --bundle /tmp/srx-proof-check/audit.dsse.json --verifying-key-hex <pk>` — exits `0` on the intact bundle and exits non-zero after a 1-byte base64 payload flip.
3. **Workspace policy and doc gates:**
   * `cargo xtask docs check && cargo xtask validate` — confirms `K-INV-15` edge rules, license allowlist, STE-100 checks, and zero doc drift.
4. **Three-OS CI matrix and skipped-lane check:**
   * Linux job reports `enforced` on Landlock ABI `>= 4` (or `tier_limited_best_effort` on ABI `< 4`).
   * macOS job reports `seatbelt` and `tier_limited_best_effort`.
   * Windows job reports `job_object` and `tier_limited_best_effort`.
   * `release assemble` succeeds when optional macOS or Windows lanes skip.

---

## Research Evidence Base

| Authors & Year | Title & Venue | Identifier / URL | Sharbh Proof Role |
| :--- | :--- | :--- | :--- |
| Cutler et al. (2024) | *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization*, PACMPL (OOPSLA 2024) | [`doi:10.1145/3649835`](https://doi.org/10.1145/3649835) | Grounds `A2` forbid-overrides authorization and rule-ID checks (`inv-3b-tainted-exec-or-install`, `inv-5a-airgap-forbid-egress`). |
| Debenedetti et al. (2025) | *Defeating Prompt Injections by Design* (CaMeL), arXiv | [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | Grounds `A1a` and `A2` capability separation between untrusted data, brokered keys, and privileged execution. |
| Konnov (2026) | *Who Checks the Model Checkers: Hardened Testing of TLA+ Tools*, arXiv | [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | Grounds clean-control plus planted-attack tests across `A1`–`A4` so every check proves real fault detection. |
| Saltzer & Schroeder (1975) | *The Protection of Information in Computer Systems*, Proceedings of the IEEE | [`doi:10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | Grounds fail-safe defaults (`OrgMdm` tighten-only), least privilege (`srx-proxy`, `srx-jail`), and complete mediation (`A1b`, `A3`, `A4`). |

---

*Drafted with EGM*
