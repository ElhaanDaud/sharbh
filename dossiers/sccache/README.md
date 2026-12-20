# sccache

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [mozilla/sccache](https://github.com/mozilla/sccache)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`RUSTC_WRAPPER` client binary plus persistent background cache daemon supporting local disk, S3, GCS, Azure Blob, WebDAV, and Redis)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`sccache`** (`mozilla/sccache`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla/sccache` | SPDX `Apache-2.0` | release `v0.22.0` | stars `8,115` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`sccache` (`v0.22.0`) is Mozilla's `Apache-2.0` Rust compiler cache intercepting `rustc`, `gcc`, `clang`, and `nvcc` invocations to share compiled crate and object artifacts across parallel agent Git worktrees and CI runners.

* **Client-daemon architecture (`RUSTC_WRAPPER=sccache`):** Thin client hashes compiler flags, source files, and environment inputs, querying a local daemon backed by disk or remote object stores (`S3`, `GCS`, `Azure Blob`, `WebDAV`, `Redis`).
* **Cross-worktree path normalization (`SCCACHE_BASEDIRS`):** Strips configured base directory prefixes before hashing so builds in worktree B reuse artifacts compiled at different absolute paths in worktree A.
* **`CARGO_INCREMENTAL=0` conflict:** Cargo enables incremental compilation (`CARGO_INCREMENTAL=1`) by default in dev/test profiles, causing `sccache` to error out or exit uncached unless disabled.
* **`SCCACHE_ALLOW_INCREMENTAL` override:** Newer releases accept `SCCACHE_ALLOW_INCREMENTAL=1` (allow build, leave incremental crates uncached) or `SCCACHE_ALLOW_INCREMENTAL=cache` (attempt caching incremental crates in shared/CI caches).
* **Multi-language build-script coverage:** Caches both Rust crates and C/C++ build-script artifacts (`cc-rs`, `bindgen`, native SDKs) under one unified store.
* **Cache hit diagnostics:** `sccache --show-stats` reports exact compile requests, hits, misses, errors, and backend latency for CI tuning.
* **Offline local-disk default:** Runs purely against local filesystem caches with zero network egress when no remote storage backend is configured.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `sccache`, `--start-server`, `--stop-server`, `--show-stats`, and `--zero-stats`. |
| TUI | None | Prints structured summary tables to stdout; no interactive TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | Indirect | Accelerates IDE `cargo check` / `rust-analyzer` builds automatically when `RUSTC_WRAPPER=sccache` is configured. |
| Web | None | No web UI. |
| Mobile | None | Runs on build hosts for cross-compilation targets. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Required env pair:** `RUSTC_WRAPPER=sccache` plus `CARGO_INCREMENTAL=0` (or explicit `SCCACHE_ALLOW_INCREMENTAL=cache`) prevents silent cache skips or hard exits.
* **Worktree prefix sharing:** `SCCACHE_BASEDIRS` points to the shared worktrees root (for example `/Users/<user>/Knowledge/worktrees`) so parallel CoW worktrees share cache hits.
* **Cache size ceiling:** `SCCACHE_CACHE_SIZE` (for example `20G`) bounds local disk growth across long-lived multi-agent workstations.
* **Remote cache auth isolation:** Object-store write tokens belong strictly in the host proxy/daemon — never inside untrusted agent worker sandboxes.

---

## Architecture

```mermaid
flowchart LR
  W1["Worktree A (CARGO_INCREMENTAL=0)"] --> Wrap["RUSTC_WRAPPER=sccache (SCCACHE_BASEDIRS)"]
  W2["Worktree B (CARGO_INCREMENTAL=0)"] --> Wrap
  Wrap --> Daemon["External sccache Daemon (Out-of-Process)"]
  Daemon --> Disk["Local Disk Cache (Offline Default)"]
  Daemon --> Remote["Optional Remote Cache (Host-Scoped Creds)"]
```

* Auto-injecting `CARGO_INCREMENTAL=0` and `SCCACHE_BASEDIRS` across spawned agent worktrees eliminates redundant full crate recompiles while keeping `sccache` outside `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `8,115` GitHub stars, release `v0.22.0`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`mozilla/sccache`).
* **Language stack:** Pure-Rust client/daemon supporting `rustc`, `gcc`, `clang`, and `nvcc`.
* **Benchmark note:** Sharbh contains no measured workspace clean-build speedup percentage comparing local `sccache` hits against cold Cargo builds across parallel worktrees.

---

## Architectural Trade-offs, Security & User Pain Points

* **Incremental compilation trap:** Forgetting `CARGO_INCREMENTAL=0` inside spawned worker shells causes `sccache` errors or uncached fallback builds.
* **Proc-macro and `build.rs` misses:** Crates baking absolute paths or reading untracked files via `build.rs` bypass hits even with `SCCACHE_BASEDIRS` set.
* **Remote cache poisoning:** Giving untrusted sandboxed workers direct write credentials to shared `S3`/`GCS`/`Redis` caches enables cross-worker supply-chain poisoning.
* **Background daemon stale sockets:** Abrupt container or host kills occasionally leave stale daemon sockets requiring `sccache --stop-server` recovery.
* **Local disk bloat:** Unbounded caches grow steadily across toolchain upgrades without explicit `SCCACHE_CACHE_SIZE` limits.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature `Apache-2.0` native Rust binary preventing duplicate dependency builds across dozens of parallel Git worktrees.
* Supports both offline local disk caches and remote object stores without Java, Python, or Node.js dependencies.

### How Sharbh Outperforms or Uses It
* **Default external `RUSTC_WRAPPER`:** `srx-verify` and Refinery invoke `sccache` out-of-process, keeping cache daemon state completely outside `srxd`.
* **Automatic env normalization:** Worker spawn templates inject `CARGO_INCREMENTAL=0` (or verified `SCCACHE_ALLOW_INCREMENTAL=cache`) and root-normalized `SCCACHE_BASEDIRS` automatically.
* **Host-scoped remote credentials:** Keeps `S3`/`GCS`/`Azure`/`Redis` write keys strictly on the host boundary so disposable agent sandboxes cannot poison shared caches.
* **Graceful offline fallback:** Falls back cleanly to standard `cargo` when `sccache` is absent or remote stores are unreachable.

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
