# Bazel

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [bazelbuild/bazel](https://github.com/bazelbuild/bazel)
* **Access & License:** Open-source core, **Apache-2.0** *(bundled installer/classpath artifacts may carry separate terms such as `GPLv2` with Classpath Exception)*
* **Language / Stack:** Java (`Skyframe` incremental evaluation engine), `Starlark` build DSL, `Bzlmod` (`MODULE.bazel` / `BCR`), gRPC `REAPI` / `CAS` / Action Cache
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bazel** (`bazelbuild/bazel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bazelbuild/bazel` | SPDX `Apache-2.0` | release `9.4.0` | stars `26,231` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`9.4.0`, pushed `2026-12-19`):** Upstream maintains `26,227` GitHub stars under `Apache-2.0` core (bundled JDK/classpath artifacts carry `GPLv2+CE`).
* **`Bzlmod` standardization (`9.x`):** Consolidates dependency resolution on `MODULE.bazel`, `MODULE.bazel.lock`, and `BCR`, superseding legacy `WORKSPACE` files.
* **Canonical `REAPI` / `CAS` / `AC`:** Defines the gRPC remote execution and caching standard shared by `BuildBuddy`, `EngFlow`, `Buildbarn`, `BuildGrid`, and `NativeLink`.
* **Build Without the Bytes (`BwoB`):** Defaults `--remote_download_outputs=toplevel` to cut intermediate artifact downloads and disk I/O.
* **Dynamic execution & `BSP`:** Races local vs. remote actions concurrently and exposes `query`/`cquery`/`aquery` plus IDE `BSP` plugins.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `bazelisk` / `.bazelversion` | Version pin | Fetches exact Bazel release (`USE_BAZEL_VERSION`). | Invoked out-of-process from `srx-verify` and Refinery. |
| `MODULE.bazel` / `.lock` | Dependencies | Pins `Bzlmod` module hashes and extension outputs. | Verified unmodified; zero `BUILD.bazel` forced on Cargo repos. |
| `--remote_download_outputs=toplevel` | `BwoB` flag | Skips downloading intermediate build outputs locally. | Cuts worktree disk/bandwidth overhead for monorepo CI. |
| `--output_base` | Server RAM | Spawns one persistent Java `Skyframe` JVM per base path. | Brokered via Resource Lease Broker to cap concurrent JVMs. |
| `--remote_cache` / `--remote_executor` | `REAPI` | Points at remote `CAS`/`AC` and execution farms. | Write tokens isolated inside host egress proxy + `Cedar`. |

---

## Developer Workflow Analysis

1. **Detect Bazel monorepo:** `srx-verify` detects `MODULE.bazel` (or `.bazelversion`) and invokes user-installed `bazelisk`/`bazel` out-of-process.
2. **Coordinate output base:** Sharbh's Resource Lease Broker reuses `--output_base` and caps concurrent JVM servers across parallel agent worktrees.
3. **Run hermetic graph:** Bazel executes `Skyframe` actions with `BwoB` and optional `REAPI` caching while keeping write tokens inside the host egress proxy.
4. **Keep Cargo repos native:** Pure-Rust workspaces run `cargo`, `sccache`, `cargo-nextest`, and `cargo test --doc` directly with zero JVM tax.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `26,227` GitHub stars, release `9.4.0`, pushed `2026-12-19`, license `Apache-2.0`.
* **JVM footprint:** Long-lived Java `Skyframe` servers consume gigabytes of RAM per active workspace output base—prohibitive if duplicated carelessly across dozens of parallel agent worktrees.
* **Benchmark note:** Sharbh contains no measured build-speed comparison between Bazel `9.4.0` (`rules_rust`) and `cargo` + `sccache` inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Multi-gigabyte JVM RAM tax:** Running one Bazel server per parallel Git worktree exhausts 16 GB–32 GB laptops rapidly.
* **High Cargo migration friction:** Maintaining parallel `BUILD.bazel` and `MODULE.bazel` manifests alongside `Cargo.toml` adds rule-maintenance overhead for pure-Rust teams.
* **Mixed installer/classpath licenses:** Bundled JDK/classpath components (`GPLv2+CE`) require keeping Bazel strictly out-of-process from Sharbh's `Apache-2.0` core.
* **`REAPI` credential exposure:** Passing remote cache write tokens straight into untrusted worker sandboxes enables cache poisoning attacks.
* **Cold analysis time:** First-time `Bzlmod` resolution and `Skyframe` graph loading lag simple incremental `cargo check` runs on small repos.

---

## SWOT Analysis

* **Strengths:** Maturest polyglot hermetic build graph (`26,227` stars at `9.4.0`), `Bzlmod`/`BwoB`, industry-standard `REAPI`/`CAS`/`AC`, and precise `query`/`cquery`/`aquery` introspection.
* **Weaknesses:** Multi-GB Java `Skyframe` RAM per `--output_base`, high `BUILD.bazel` migration cost for Cargo teams, slow cold analysis, and `GPLv2+CE` installer/classpath artifacts.
* **Opportunities:** Lets enterprise monorepo teams plug existing `REAPI` farms into `srx-verify` and Refinery without rewriting build definitions.
* **Threats:** Duplicated JVM servers thrash 16–32 GB laptops across parallel worktrees, and leaking `REAPI` write tokens enables remote cache poisoning.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unverified remote cache endpoints return substituted build artifacts. | Pin trusted `REAPI` endpoints in user-global egress allowlists. |
| Tampering | Exposed `REAPI` write tokens let untrusted workers poison shared caches. | Keep remote cache write tokens inside host egress proxy + `Cedar`. |
| Repudiation | Disconnected remote execution logs lose link to local task IDs. | Record build command hashes and exit metadata in `srx-audit.db`. |
| Information Disclosure | Action env leaks or remote cache uploads expose private source inputs. | Restrict `REAPI` egress and keep air-gapped repos strictly local. |
| Denial of Service | One JVM `Skyframe` server per agent worktree exhausts laptop RAM. | Reuse `--output_base` and cap JVM count via Resource Lease Broker. |
| Elevation of Privilege | Unsandboxed repository rules execute arbitrary scripts during fetch. | Confine `bazel` subprocesses inside scoped `srx-sandbox` profiles. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Bazel (`9.4.0`) | Pure-Rust `cargo` + `sccache` | Sharbh (`cargo` Default + `Bazel` `Interop`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (`GPLv2+CE` bundled) | `MIT` / `Apache-2.0` | Core `MIT` (out-of-process `Interop`) |
| Runtime / RAM footprint | Multi-GB JVM per `--output_base` | Lean native compiler + cache | Zero JVM for Cargo; brokered for Bazel |
| Polyglot monorepo scale | Industry-leading (`C++`/`Java`/`Go`/`Rust`) | Rust-first ecosystem | Supports both without forced migration |
| Remote cache standard | Native gRPC `REAPI`/`CAS`/`AC` | `sccache` / remote buckets | Integrates existing `REAPI` farms |
| Air-gap / offline mode | Offline with vendored `Bzlmod` mirror | Offline with Cargo vendor | Full offline default on both paths |
| Operating cost / TCO | High rule-maintenance + JVM RAM | Low maintenance for Rust repos | Zero JVM overhead unless repo uses Bazel |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Monorepo platform engineer:** Needs reproducible polyglot builds backed by `REAPI`/`CAS` farms and `BwoB` bandwidth savings.
* **Pure-Rust developer:** Needs fast incremental `cargo check`/`nextest` loops without maintaining parallel `BUILD.bazel` manifests.
* **Security engineer:** Needs `REAPI` cache write tokens isolated from untrusted worker sandboxes to prevent cache poisoning.
* **Switching friction and migration:** Invoking existing `bazelisk` pipelines out-of-process adopts Sharbh with zero monorepo build conversion.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Laptop swap thrash | Distinct `--output_base` spawned per worktree | Multi-GB JVM exhaustion | High | Reuse `--output_base` and cap JVMs via Resource Lease Broker. |
| Remote cache poisoning | `REAPI` write token exposed inside worker env | Compromised artifacts served to team | Critical | Isolate write tokens in host egress proxy; gate via `Cedar`. |
| Installer license leak | Bundling JDK/`GPLv2+CE` artifacts in `MIT` zip | Release compliance violation | Critical | Keep `bazel` strictly user-installed out-of-process `Interop`. |
| Slow small-repo feedback | Cold `Bzlmod` + `Skyframe` analysis on Cargo crate | Slower agent inner loop | Medium | Run `cargo` + `sccache` + `nextest` natively for Cargo repos. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise monorepo platform engineers running polyglot `C++`, `Java`, `Go`, `Rust`, `Android`, and `iOS` repositories. Secondary buyers include CI infrastructure teams adopting `REAPI` remote caches. |
| **Positioning & Messaging** | Google-proven hermetic, reproducible build and test graph delivering deterministic incremental caching and `Build Without the Bytes` bandwidth savings across massive polyglot monorepos. |
| **Distribution & Acquisition Channels** | Open-source `bazelbuild/bazel` (`26,231` stars, `v9.4.0`), `bazelisk` version wrapper, Bazel Central Registry (`BCR`), and IDE `BSP` plugins (`vscode-bazel`, IntelliJ). |
| **Pricing, Packaging & Monetization** | Core tool ships free under `Apache-2.0` (`GPLv2+CE` applies to bundled JDK/classpath artifacts). Commercial monetization accrues to third-party `REAPI` vendors (`BuildBuddy`, `EngFlow`, `Aspect`, `NativeLink`). |
| **Sales Motion & Adoption Loop** | Bottom-up `bazelisk` and `MODULE.bazel` adoption inside multi-language teams expands into paid remote execution farms, `BEP` build-event dashboards, and centralized `CAS` infrastructure. |
| **Ecosystem, Partnerships & Moats** | Deep `REAPI`/`CAS`/`AC` gRPC standardization, broad `Bzlmod` rule sets (`rules_rust`, `C++`, `Java`, `Go`), and `BuildBuddy`/`Buildbarn`/`BuildGrid` vendor compatibility create high switching barriers. |
| **Retention, Expansion & Risks** | Multi-GB Java `Skyframe` RAM per `--output_base` strains parallel agent worktrees, while `BUILD.bazel` maintenance drives pure-Rust Cargo teams away toward native `cargo` + `sccache`. |

### Sharbh Counter-GTM Playbook

* Position Sharbh (`srx-verify` and `Refinery`) as an optional `Interop` partner for `MODULE.bazel` monorepos. Teams keep existing `REAPI` farms intact.
* Keep zero-config `cargo` + `sccache` + `cargo-nextest` as the pure-Rust default. Coordinate Bazel `--output_base` reuse via Resource Lease Broker and isolate `REAPI` write tokens in the host egress proxy + `Cedar` (`adr/0007-sandbox.md`, `specs/verify.md`, `specs/kernel.md`).
* Market zero JVM overhead and strict `MIT` licensing for Cargo workspaces. Keep user-installed `bazel` (`GPLv2+CE` artifacts) strictly out-of-process and optional.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Maturest polyglot hermetic build ecosystem with industry-standard `REAPI`/`CAS`/`AC` interoperability across open and commercial remote farms.
* `Bzlmod`, `BwoB`, and dynamic execution keep massive multi-language monorepos reproducible and fast in CI.
* Precise `query`/`cquery`/`aquery` graph introspection helps agents reason about exact dependency edges.

### How Sharbh Outperforms or Uses It
* **External CLI/`REAPI` `Interop` only:** Invokes user-installed `bazel` out-of-process from `srx-verify` and Refinery for existing Bazel monorepos—zero JVM, `Skyframe`, or `GPLv2+CE` installer items enter Sharbh's `Apache-2.0` core.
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
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
