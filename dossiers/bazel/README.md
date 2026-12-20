# Bazel

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [bazelbuild/bazel](https://github.com/bazelbuild/bazel)
* **Access & License:** Open-source core, **Apache-2.0** *(bundled installer/classpath artifacts may carry separate terms such as `GPLv2` with Classpath Exception)*
* **Language / Stack:** Java (`Skyframe` incremental evaluation engine), `Starlark` build DSL, `Bzlmod` (`MODULE.bazel` / `BCR`), gRPC `REAPI` / `CAS` / Action Cache
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bazel** (`bazelbuild/bazel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bazelbuild/bazel` | SPDX `Apache-2.0` | release `9.4.0` | stars `26,227` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bazel (`9.4.0`) is Google's hermetic, reproducible multi-language build and test system and the origin of the gRPC Remote Execution API (`REAPI`) used across enterprise monorepo caches and build farms.

* **`Skyframe` incremental graph:** Evaluates deterministic `Starlark` rules into fine-grained action graphs hashed over inputs, toolchains, commands, and env vars so unchanged targets skip rebuilding.
* **`Bzlmod` dependency management:** Replaces legacy `WORKSPACE` files with `MODULE.bazel`, `MODULE.bazel.lock`, and the Bazel Central Registry (`BCR`) resolving diamond dependencies automatically.
* **Canonical `REAPI` / `CAS` / `AC`:** Defines the gRPC contract for Content-Addressable Storage (`CAS`), Action Cache (`AC`), and remote execution shared by `BuildBuddy`, `EngFlow`, `Buildbarn`, `BuildGrid`, and `NativeLink`.
* **Build Without the Bytes (`BwoB`):** Downloads only top-level final targets (`--remote_download_outputs=toplevel`) by default, cutting network bandwidth and local disk I/O sharply.
* **Dynamic execution:** Races local and remote execution strategies concurrently for the same action, taking whichever result finishes first.
* **Hermetic sandboxing:** Declares explicit inputs and outputs per action, eliminating phantom dependencies and non-reproducible build drift.
* **Broad polyglot rule sets:** Supports `C++`, `Java`, `Go`, `Rust` (`rules_rust`), `Python`, `TypeScript`, `Android`, and `iOS` inside one unified graph.
* **`Starlark` extensibility:** Provides a deterministic, restricted Python-like language for custom macros and repository rules.
* **Legacy `WORKSPACE` deprecation:** Modern Bazel `9.x` releases standardize firmly on `Bzlmod` workflows over deprecated `WORKSPACE` files.
* **Mixed-license artifact nuance:** Core source is `Apache-2.0`, while certain bundled JDK/classpath components carry `GPLv2+CE`, reinforcing strict out-of-process invocation.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `bazel` / `bazelisk` CLI (`build`, `test`, `run`, `query`, `cquery`, `aquery`, `clean`). |
| TUI | Partial | Dynamic ANSI progress/action status bars during execution. |
| Desktop GUI | None | No first-party desktop GUI. |
| IDE | Full | Official/community `BSP` plugins for IntelliJ, VS Code (`bazelbuild/vscode-bazel`), and clangd compilation-DB generators. |
| Web | Partial | External Build Event Protocol (`BEP`) viewers (`BuildBuddy`, `EngFlow`, `Aspect`); no built-in server inside Bazel CLI. |
| Mobile | None | Builds `Android`/`iOS` apps as targets; no mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Version pinning wrapper:** Teams normally invoke `bazelisk` (`USE_BAZEL_VERSION` or `.bazelversion`) to fetch exact Bazel releases reproducibly.
* **Remote cache and `BwoB`:** `--remote_cache`, `--remote_executor`, and `--remote_download_outputs=toplevel` configure `REAPI` farms and skip intermediate artifact downloads.
* **Lockfile hygiene:** `MODULE.bazel.lock` pins exact resolved `Bzlmod` module hashes and extension outputs for deterministic CI builds.
* **Output-base RAM pressure:** Each distinct `--output_base` spawns a separate long-lived JVM server—multiplied across agent worktrees unless coordinated carefully.

---

## Architecture

```mermaid
flowchart LR
  Repo["Monorepo (MODULE.bazel + BUILD.bazel)"] --> CLI["bazel / bazelisk (Out-of-Process)"]
  CLI --> Sky["Skyframe JVM Server (Starlark Action Graph)"]
  Sky --> Local["Local Sandboxed Action"]
  Sky --> REAPI["gRPC REAPI / CAS / Action Cache"]
  REAPI --> Farm["BuildBuddy / Buildbarn / NativeLink"]
  Proxy["Sharbh Host Egress Proxy"] --> REAPI
```

* Managing `output_base` reuse and `REAPI` credentials outside worker sandboxes keeps Bazel monorepos fast without multiplying gigabyte JVM servers per agent worktree.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `26,227` GitHub stars, release `9.4.0`, pushed `2026-12-19`, license `Apache-2.0`.
* **JVM footprint:** Long-lived Java `Skyframe` servers consume gigabytes of RAM per active workspace output base—prohibitive if duplicated carelessly across dozens of parallel agent worktrees.
* **Benchmark note:** Sharbh contains no measured build-speed comparison between Bazel `9.4.0` (`rules_rust`) and `cargo` + `sccache` inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Multi-gigabyte JVM RAM tax:** Running one Bazel server per parallel Git worktree exhausts 16 GB–32 GB laptops rapidly.
* **High Cargo migration friction:** Maintaining parallel `BUILD.bazel` and `MODULE.bazel` manifests alongside `Cargo.toml` adds rule-maintenance overhead for pure-Rust teams.
* **Mixed installer/classpath licenses:** Bundled JDK/classpath components (`GPLv2+CE`) require keeping Bazel strictly out-of-process from Sharbh's `MIT` core.
* **`REAPI` credential exposure:** Passing remote cache write tokens straight into untrusted worker sandboxes enables cache poisoning attacks.
* **Cold analysis time:** First-time `Bzlmod` resolution and `Skyframe` graph loading lag simple incremental `cargo check` runs on small repos.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Maturest polyglot hermetic build ecosystem with industry-standard `REAPI`/`CAS`/`AC` interoperability across open and commercial remote farms.
* `Bzlmod`, `BwoB`, and dynamic execution keep massive multi-language monorepos reproducible and fast in CI.
* Precise `query`/`cquery`/`aquery` graph introspection helps agents reason about exact dependency edges.

### How Sharbh Outperforms or Uses It
* **External CLI/`REAPI` `Interop` only:** Invokes user-installed `bazel` out-of-process from `srx-verify` and Refinery for existing Bazel monorepos—zero JVM, `Skyframe`, or `GPLv2+CE` installer items enter Sharbh's `MIT` core.
* **Resource Lease Broker protection:** Coordinates `--output_base` reuse and caps concurrent JVM server counts across parallel agent worktrees so laptops do not thrash swap.
* **Credential-isolated `REAPI` egress:** Keeps remote `CAS`/`AC` tokens strictly inside the host egress proxy and gates remote-cache writes with `Cedar` policies.
* **Native Rust default:** Pure-Rust Cargo workspaces run directly via `cargo` + `sccache` + `cargo-nextest` (+ `cargo test --doc`) with zero JVM overhead.

### Structural Weaknesses Sharbh Refuses to Inherit
* No multi-gigabyte JVM servers multiplied blindly across parallel agent worktrees.
* No forced `BUILD.bazel` migration for standard Cargo workspaces.
* No Java runtime or mixed-license installer components bundled in Sharbh releases.

---

## Primary Sources

* [bazelbuild/bazel GitHub repository](https://github.com/bazelbuild/bazel)
* [Bazel official documentation (Bzlmod and Remote Execution)](https://bazel.build/)
* [bazelbuild/bazel releases (9.4.0)](https://github.com/bazelbuild/bazel/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
