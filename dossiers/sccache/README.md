# sccache

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [mozilla/sccache](https://github.com/mozilla/sccache)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`RUSTC_WRAPPER` client binary plus persistent background cache daemon supporting local disk, S3, GCS, Azure Blob, WebDAV, and Redis)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`sccache`** (`mozilla/sccache`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla/sccache` | SPDX `Apache-2.0` | release `v0.22.0` | stars `8,139` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sccache`, `--start-server`, `--stop-server`, `--show-stats`, and `--zero-stats`. |
| **TUI** | None | Prints structured summary tables to stdout; no interactive TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | Indirect | Speeds up IDE `cargo check` and `rust-analyzer` builds when `RUSTC_WRAPPER=sccache` is set. |
| **Web** | None | No web UI. |
| **Mobile** | None | Runs on build hosts for cross-compilation targets. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Required env pair:** `RUSTC_WRAPPER=sccache` plus `CARGO_INCREMENTAL=0` (or explicit `SCCACHE_ALLOW_INCREMENTAL=cache`) stops silent cache skips or hard exits.
* **Worktree prefix sharing:** `SCCACHE_BASEDIRS` points to the shared worktrees root so parallel CoW worktrees share cache hits.
* **Cache size ceiling:** `SCCACHE_CACHE_SIZE` (for example `20G`) bounds local disk growth across long-lived workstations.
* **Remote cache auth isolation:** Object-store write tokens stay in the host proxy/daemon, never inside untrusted agent sandboxes.

---

## Core Concepts and Technical Mechanisms

`sccache` (`v0.22.0`) is Mozilla's `Apache-2.0` Rust compiler cache intercepting `rustc`, `gcc`, `clang`, and `nvcc` calls to share compiled artifacts across parallel Git worktrees and CI runners.

* **Client-daemon wrapper (`RUSTC_WRAPPER=sccache`):** Thin client hashes flags, inputs, and env state and queries a persistent background daemon.
* **Pluggable storage backends:** Backs cache objects on local disk, `S3`, `GCS`, `Azure Blob`, `WebDAV`, or `Redis`.
* **Path normalization (`SCCACHE_BASEDIRS`):** Strips shared root prefixes before hashing so worktree `B` reuses objects compiled in worktree `A`.
* **`CARGO_INCREMENTAL=0` rule:** Cargo enables incremental mode (`1`) in dev/test by default, breaking `sccache` hits unless disabled.
* **`SCCACHE_ALLOW_INCREMENTAL` modes:** Newer releases accept `1` (pass through uncached) or `cache` (cache incremental crates in shared/CI stores).
* **Multi-language build scripts:** Caches `Rust` crates plus `C`/`C++` artifacts from `cc-rs`, `bindgen`, and native SDK builds.
* **Compiler coverage:** Intercepts `rustc`, `gcc`, `clang`, and `nvcc` through one unified binary.
* **Hit-rate stats (`--show-stats`):** Reports compile requests, hits, misses, errors, and backend latency for tuning.
* **Size cap (`SCCACHE_CACHE_SIZE`):** Limits local disk usage across toolchain upgrades on multi-agent machines.
* **Offline local-disk default:** Runs zero-network against local disk when no remote storage backend is set.

```mermaid
flowchart LR
  W1["Worktree A (CARGO_INCREMENTAL=0)"] --> Wrap["RUSTC_WRAPPER=sccache (SCCACHE_BASEDIRS)"]
  W2["Worktree B (CARGO_INCREMENTAL=0)"] --> Wrap
  Wrap --> Daemon["External sccache Daemon (Out-of-Process)"]
  Daemon --> Disk["Local Disk Cache (Offline Default)"]
  Daemon --> Remote["Optional Remote Cache (Host-Scoped Creds)"]
```

---

## Release Notes and Feature Evolution

* **Cross-worktree `SCCACHE_BASEDIRS` and `SCCACHE_ALLOW_INCREMENTAL`:** Improved hit rates across parallel worktrees and shared CI incremental builds.
* **`v0.22.0` (`8,115` stars, pushed `2026-12-19`):** Active `Apache-2.0` Rust release supporting local disk, `S3`, `GCS`, `Azure Blob`, `WebDAV`, and `Redis`.
* **Sharbh intake status (verified `2026-12-20`):** Default external `RUSTC_WRAPPER` **`Interop`** invoked by `srx-verify` and `Refinery`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `RUSTC_WRAPPER=sccache` | Env var | Routes `rustc` through cache | Set in worker spawn templates |
| `CARGO_INCREMENTAL=0` | Env var | Avoids incremental conflict | Auto-injected by `Refinery` |
| `SCCACHE_BASEDIRS` | Env var | Normalizes worktree prefixes | Shared worktrees root |
| `SCCACHE_CACHE_SIZE` | Env var | Caps local disk (`20G` example) | Bounded workstation GC |
| `SCCACHE_ALLOW_INCREMENTAL` | Env var | `1` or `cache` override | Optional CI tuning |

---

## Developer Workflow Analysis

1. **Inject safe env pair:** Worker templates export `RUSTC_WRAPPER=sccache`, `CARGO_INCREMENTAL=0`, and `SCCACHE_BASEDIRS`.
2. **Share hits across worktrees:** Parallel `CoW` agent worktrees reuse compiled crate objects with zero redundant builds.
3. **Keep creds host-scoped:** Remote `S3`/`GCS`/`Redis` write tokens stay on the host daemon outside worker sandboxes.
4. **Inspect hit ratios:** Operators run `sccache --show-stats` to detect `build.rs` or proc-macro cache misses.
5. **Fallback cleanly:** Builds drop straight back to standard `cargo` when `sccache` is absent or offline.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `8,115` GitHub stars, release `v0.22.0`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`mozilla/sccache`).
* **Language stack:** Pure-Rust client/daemon supporting `rustc`, `gcc`, `clang`, and `nvcc`.
* **Benchmark note:** Sharbh holds no measured clean-build speedup percentage comparing local `sccache` hits against cold Cargo builds across parallel worktrees (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Incremental compilation trap:** Leaving `CARGO_INCREMENTAL=1` active inside worker shells triggers errors or silent uncached builds.
* **Proc-macro and `build.rs` misses:** Crates embedding absolute paths or untracked reads bypass hits even with `SCCACHE_BASEDIRS`.
* **Remote cache poisoning:** Untrusted worker write access to shared `S3`/`GCS`/`Redis` caches enables cross-worker supply-chain poisoning.
* **Stale daemon sockets:** Abrupt container or host kills can leave stale sockets needing `sccache --stop-server`.
* **Local disk bloat:** Unbounded caches grow steadily across Rust upgrades without `SCCACHE_CACHE_SIZE`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.22.0` as of `2026-12-20`; shared remote cache write poisoning remains the top risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Mature `Apache-2.0` pure-Rust binary (`8,115` stars, `v0.22.0`); caches `Rust`/`C`/`C++`/`CUDA`; local disk default plus object stores; `SCCACHE_BASEDIRS`. |
| **Weaknesses** | Conflicts with default `CARGO_INCREMENTAL=1`; stale sockets on crash; `build.rs` absolute-path misses; unbounded disk without size cap. |
| **Opportunities** | Cut parallel agent worktree compile time in `Refinery` and `srx-verify` with zero extra daemon code inside `srxd` (`FF-BLD-001`). |
| **Threats** | Poisoned shared remote caches from untrusted sandbox workers holding write credentials. |

### Strategic Takeaways

* **SO:** Auto-inject `RUSTC_WRAPPER=sccache`, `CARGO_INCREMENTAL=0`, and `SCCACHE_BASEDIRS` in `Refinery` worktrees (`FF-BLD-001`).
* **WO:** Pair pure-Rust `sccache` with `cargo-nextest` + `cargo test --doc` for fast offline verification (`ADR-0001`, `ADR-0002`).
* **ST:** Keep remote `S3`/`GCS`/`Redis` write tokens strictly on the host boundary outside agent sandboxes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never rebuild a custom compiler cache inside `srxd` when `Apache-2.0` `sccache` works out-of-process.

---

## Competitive Positioning and TCO

| Dimension | `sccache` (`Apache-2.0` `Interop`) | `Turborepo` (`MIT` `Interop`) | Cold `cargo` Builds | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` local disk) | `MIT` (SaaS optional) | Built-in (`$0`) | Zero license fee |
| **Idle Footprint** | Small native Rust daemon | CLI-only task runner | Zero daemon | Low RSS |
| **Offline / Air-Gap** | Full local disk default | `--cache=local:` offline | Full offline | Local-first |
| **Compiler Fidelity** | Hashes exact `rustc`/`cc` flags | Manual `turbo.json` inputs | Always exact | Safe hits |
| **Sharbh Status** | Default external `Interop` | Companion `JS`/`TS` runner | Fallback path | Out-of-process |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Dev** | Avoid recompiling deps per worktree. | Every worktree burns CPU/disk. | Zero; auto-injected env vars. | `SCCACHE_BASEDIRS` sharing. |
| **Security Engineer** | Stop shared-cache poisoning. | Workers holding `S3` write keys. | Low; isolate daemon on host. | Host-scoped credentials. |
| **CI Maintainer** | Speed up `Rust` + `cc-rs` builds. | Separate caches for C and Rust. | Zero; one unified wrapper. | Out-of-process `srx-verify`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue daemon hijacks local socket. | User-scoped socket path. | Validate daemon ownership in host env. |
| **Tampering** | Worker poisons shared `S3` cache. | Host-scoped write creds. | Enforce read-only remote for untrusted runs. |
| **Repudiation** | Disputed cached build artifact. | `--show-stats` hit counts. | Log cache mode in `VerificationEnvelope`. |
| **Information Disclosure** | Secret leaks via remote cache bucket. | Private encrypted buckets. | Default to local disk in `AirgapLocal`. |
| **Denial of Service** | Unbounded cache fills laptop SSD. | `SCCACHE_CACHE_SIZE` cap. | Monitor disk free space in `srx doctor`. |
| **Elevation of Privilege** | Worker reads `S3`/`GCS` admin keys. | Env isolation. | Never expose store keys inside sandbox. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Remote cache poisoning** | Critical | Medium | Compromised build output | Audit / uncached rebuild | Lock write creds to trusted CI host. |
| **`CARGO_INCREMENTAL=1` conflict** | Medium | High | Errors or 0% hit rate | `--show-stats` / build fail | Auto-set `CARGO_INCREMENTAL=0`. |
| **Stale daemon socket on crash** | Low | Medium | Failed compiler wrap | Wrapper connect error | Run `sccache --stop-server` and restart. |
| **SSD fill from unbounded cache** | Medium | High | Failed local builds | Disk quota check | Enforce `SCCACHE_CACHE_SIZE=20G`. |
| **`build.rs` absolute-path miss** | Low | Medium | Slow rebuild of one crate | Low hit rate stats | Normalize paths with `SCCACHE_BASEDIRS`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust/C++/CUDA build engineers, parallel worktree developers, and CI owners who want shorter cold compile times across `rustc`, `gcc`, `clang`, and `nvcc`. |
| **Positioning & Messaging** | Mozilla-backed `Apache-2.0` pure-Rust `RUSTC_WRAPPER` and background cache daemon with offline local disk plus `S3`, `GCS`, `Azure Blob`, `WebDAV`, and `Redis` backends. |
| **Distribution & Acquisition Channels** | `mozilla/sccache` GitHub (`8,139` stars, `v0.22.0`), `crates.io`, OS package managers, GitHub Actions CI recipes, and `rust-analyzer` IDE configs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source binary with zero commercial SaaS control plane; users pay only for optional remote object-store or Redis infrastructure. |
| **Sales Motion & Adoption Loop** | Zero-touch OSS adoption: `RUSTC_WRAPPER=sccache`, `CARGO_INCREMENTAL=0`, and `SCCACHE_BASEDIRS` unlock immediate cross-worktree hits via `--show-stats`. |
| **Ecosystem, Partnerships & Moats** | Mozilla Rust heritage, multi-compiler coverage (`rustc` plus `cc-rs`/`bindgen`), and broad cloud storage backends make `sccache` the de facto Rust cache wrapper. |
| **Retention, Expansion & Risks** | Default `CARGO_INCREMENTAL=1` silently breaks hits, shared `S3`/`GCS` write keys in worker envs risk cache poisoning, and uncapped local caches fill workstation SSDs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `sccache` (`v0.22.0`) as Sharbh's default external `RUSTC_WRAPPER` `Interop` (`FF-BLD-001`). Invoke it out-of-process from `srx-verify` and `Refinery` with zero cache code in `srxd`.
* **Zero-lock-in expansion path:** Auto-inject `CARGO_INCREMENTAL=0`, root-normalized `SCCACHE_BASEDIRS`, and bounded `SCCACHE_CACHE_SIZE` across parallel CoW worktrees. Fall back straight to standard `cargo` when `sccache` is absent or offline.
* **Boundary messaging:** Keep `sccache` external and keep remote `S3`/`GCS`/`Azure`/`Redis` write tokens strictly on the host boundary outside disposable sandboxes (`ADR-0004`, `ADR-0005`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature `Apache-2.0` native Rust binary that stops duplicate dependency builds across parallel Git worktrees.
* Supports both offline local disk caches and remote object stores without Java, Python, or Node.js dependencies.

### How Sharbh Outperforms or Uses It

* **Default external `RUSTC_WRAPPER`:** `srx-verify` and `Refinery` call `sccache` out-of-process, keeping cache daemon state outside `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-001`).
* **Automatic env normalization:** Worker spawn templates set `CARGO_INCREMENTAL=0` (or verified `SCCACHE_ALLOW_INCREMENTAL=cache`) and root-normalized `SCCACHE_BASEDIRS` automatically (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Host-scoped remote credentials:** Keeps `S3`/`GCS`/`Azure`/`Redis` write keys strictly on the host boundary so disposable agent sandboxes cannot poison shared caches (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No leaving Cargo's default `CARGO_INCREMENTAL=1` active alongside `RUSTC_WRAPPER=sccache`.
* No untrusted sandbox workers holding raw write tokens to shared remote build caches.
* No reinvented C/C++/Rust compiler wrapper inside `srxd` when an `Apache-2.0` Rust binary handles the boundary cleanly.

---

## Primary Sources

* [mozilla/sccache GitHub repository](https://github.com/mozilla/sccache)
* [sccache Rust configuration docs](https://github.com/mozilla/sccache/blob/main/docs/Rust.md)
* [sccache incremental compilation guide](https://github.com/mozilla/sccache/blob/main/docs/Rust.md#incremental-compilation)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
