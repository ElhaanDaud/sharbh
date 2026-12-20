# sccache

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [mozilla/sccache](https://github.com/mozilla/sccache)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** (`RUSTC_WRAPPER` client binary + local background caching server daemon)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`sccache`** (`mozilla/sccache`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla/sccache` | SPDX `Apache-2.0` | release `v0.22.0` | stars `8,115` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`sccache` is an `Apache-2.0` compiler cache written in Rust that intercepts `rustc`, `gcc`, `clang`, and `nvcc` invocations to share compiled object/crate artifacts across parallel agent worktrees and CI runners.

* **Client-Daemon Architecture:** Configured via `RUSTC_WRAPPER=sccache`; a thin client hashes compiler flags, sources, and environment inputs and queries a persistent background server daemon backed by local disk or remote backends (S3, GCS, Azure Blob, Redis).
* **Cross-Worktree Path Normalization (`SCCACHE_BASEDIRS`):** Parallel Git worktrees sit at different absolute directory paths, embedding distinct `CARGO_MANIFEST_DIR` and debug-info paths. Setting `SCCACHE_BASEDIRS` rewrites matching prefixes to canonical relative paths so builds in worktree B reuse artifacts compiled in worktree A.
* **`CARGO_INCREMENTAL=0` Requirement:** Cargo enables incremental compilation (`CARGO_INCREMENTAL=1`) by default for dev/test profiles. Historically and by default, **`sccache` refuses to cache incremental `rustc` invocations and fails or falls back uncached unless `CARGO_INCREMENTAL=0` is set** (or, on newer versions, explicitly opting into `SCCACHE_ALLOW_INCREMENTAL=1` to bypass caching for incremental crates, or `SCCACHE_ALLOW_INCREMENTAL=cache` to attempt caching incremental artifacts).
* **Multi-Language Coverage:** Handles mixed Rust + C/C++ build scripts (`cc-rs`, `bindgen`, native SDKs) under one shared cache.

---

## Architectural Trade-offs & Limitations

* **Incremental Compilation Trap:** Forgetting `CARGO_INCREMENTAL=0` in spawned agent worktree shells breaks cache hits silently or fails builds, forcing explicit env management across every worker lane.
* **Proc-Macros & Build Scripts:** Procedural macros, `build.rs` scripts, and crates baking absolute paths via custom macros can still trigger cache misses without careful `SCCACHE_BASEDIRS` tuning (and native glob-pattern support in `SCCACHE_BASEDIRS` beyond community patches was unverified as of December 2026).
* **Daemon Lifecycle & Remote Backends:** Background daemon sockets and remote object-store credentials introduce coordination considerations when running untrusted sandboxed agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, `Apache-2.0`, native Rust binary that eliminates redundant dependency recompilation across dozens of concurrent agent Git worktrees.
* Supports both offline local-disk caching and shared remote caches (S3/GCS/Azure/Redis) without dragging in Java, Python, or Node.js runtimes.

### How Sharbh Outperforms or Uses It
* **Default external `Interop` `RUSTC_WRAPPER`:** Sharbh invokes `sccache` out-of-process as the default compiler cache wrapper inside `srx-verify` and Refinery lanes — keeping the cache daemon outside `srxd` while reaping full multi-worktree speedup.
* **Automatic `CARGO_INCREMENTAL=0` & `SCCACHE_BASEDIRS` injection:** Worker spawn templates enforce `CARGO_INCREMENTAL=0` (configurable to `SCCACHE_ALLOW_INCREMENTAL=cache` where verified) and inject normalized `SCCACHE_BASEDIRS` rooted at the workspace parent so parallel CoW worktrees hit the shared cache on the first run without manual user setup.
* **Credential-isolated remote caches:** Remote cache backends (S3/GCS/Azure/Redis) are proxied or credential-scoped through the host layer so disposable agent sandboxes never hold raw bucket write keys (preventing cache-poisoning attacks across untrusted workers).
* **Graceful fallback offline:** When `sccache` is absent or remote backends are unreachable, builds fall back cleanly to local `cargo` compilation with zero breakage to solo workflows.

### Structural Weaknesses Sharbh Refuses to Inherit
* Silently leaving Cargo's default `CARGO_INCREMENTAL=1` active alongside `RUSTC_WRAPPER=sccache`.
* Giving untrusted sandboxed workers unauthenticated write access to shared remote build caches.
* Re-implementing a custom C/C++/Rust compiler wrapper inside `srxd` when an `Apache-2.0` Rust binary already solves the boundary cleanly.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
