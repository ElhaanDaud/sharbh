# Buck2

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [meta/buck2](https://github.com/meta/buck2)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** core build engine + **`starlark-rust`** Starlark interpreter (rule DSL separated from core)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buck2** (`meta/buck2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/buck2` | SPDX `Apache-2.0` | release `latest` | stars `4,569` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Buck2 is Meta's hermetic, incremental monorepo build system rewritten in Rust, separating a language-agnostic execution engine from Starlark build rules.

* **Native Rust Core + `starlark-rust`:** Delivers lower memory overhead and lower-latency graph evaluation (avoiding JVM startup) while maintaining deterministic, side-effect-free Starlark configuration files.
* **REAPI & Build Without the Bytes (BwoB):** Implements a native gRPC Remote Execution API (**REAPI**) client with **Build Without the Bytes (BwoB)**, keeping intermediate build artifacts as remote Content-Addressable Storage (CAS) digests rather than materializing gigabytes of unused outputs onto local disk — reducing local disk I/O across parallel agent worktrees.
* **C++ / Rust / Python / Mobile Support:** Supports Rust workspaces (e.g., via Reindeer for Cargo dependencies), C++, Python, and mobile builds.

---

## Architectural Trade-offs & Limitations

* **Smaller Polyglot Rule Ecosystem:** Outside Rust, C++, Python, and mobile, Buck2's public rule ecosystem is smaller than Bazel's.
* **Manifest Duplication (`BUCK` vs `Cargo.toml`):** Standard Rust repositories must generate or maintain `BUCK` files (via Reindeer or similar tooling) alongside `Cargo.toml`, adding adoption friction for solo or smaller workspaces.
* **External REAPI Server Dependency:** Full remote execution and BwoB disk-I/O savings require operating or connecting to an external REAPI/CAS backend (such as NativeLink, Buildbarn, BuildBuddy, or EngFlow).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual-licensed `MIT OR Apache-2.0` pure-Rust build engine delivering hermetic incremental graphs without JVM startup cost.
* Native REAPI + BwoB reduces local SSD wear and disk duplication when running many parallel agent worktrees against shared build graphs.
* Separation between Rust engine internals and Starlark rules via `starlark-rust`.

### How Sharbh Outperforms or Uses It
* **Out-of-process `Interop` build daemon bridge:** For polyglot or REAPI-enabled workspaces that already adopt Buck2, Sharbh drives the external `buck2` daemon over CLI/gRPC inside `srx-verify` and Refinery — keeping Buck2's daemon lifecycle and cache state outside `srxd`.
* **Optional Cargo-first default:** Standard Rust repos stay zero-config on `cargo` + `sccache` + `cargo-nextest` (+ `cargo test --doc`) without forcing users to migrate to `BUCK` files.
* **Policy-gated remote execution:** Outbound REAPI/CAS traffic passes through Sharbh's host egress proxy and `Cedar` policies so untrusted workers cannot poison shared remote CAS/AC entries.
* **Reference for future caching:** Sharbh keeps `starlark-rust` and BwoB/REAPI protocol patterns available as permissively licensed (`MIT OR Apache-2.0`) references should future distributed worker tiers need remote digest-only artifacts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring `BUCK` file migrations for everyday `Cargo.toml` repositories.
* Embedding a monolithic monorepo build daemon inside Sharbh's `<50 MB` idle control plane.
* Exposing unauthenticated remote CAS write access directly from disposable agent sandboxes.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
