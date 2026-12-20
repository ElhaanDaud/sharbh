# Buck2

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [meta/buck2](https://github.com/meta/buck2)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (GitHub API reports `Apache-2.0`)
* **Language / Stack:** Pure Rust build engine (`buck2`) + `starlark-rust` DSL + `superconsole` TUI + gRPC `REAPI` / `CAS` / `BwoB`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buck2** (`meta/buck2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/buck2` | SPDX `Apache-2.0` | release `latest` | stars `4,569` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Buck2 (`meta/buck2`) is Meta's ground-up, pure-Rust successor to Java-based Buck1. It decouples a language-agnostic hermetic execution engine from `Starlark` build rules while adopting the Bazel Remote Execution API (`REAPI`) natively.

* **Native Rust core (zero JVM):** Rewrites incremental graph evaluation in Rust, eliminating JVM startup latency and garbage-collection stalls (Meta reported ~2x faster internal builds than Buck1).
* **`starlark-rust` DSL engine:** Separates all language logic (`Rust`, `C++`, `Python`, `Go`, `Kotlin`, `OCaml`, `Erlang`, `Swift`) out of the core into deterministic, immutable `Starlark` rules.
* **Standalone reusable crates:** Publishes core pieces such as `starlark-rust` and `superconsole` independently on `crates.io` under permissive terms.
* **Native `REAPI` client:** Speaks the standard gRPC Remote Execution API compatible with `Buildbarn`, `BuildBuddy`, `EngFlow`, and `NativeLink`.
* **Build Without the Bytes (`BwoB`):** Keeps intermediate build artifacts as remote `CAS` digests instead of materializing gigabytes onto local SSDs across parallel agent worktrees.
* **Strict hermeticity:** Seals build actions from ambient host state so cached and remote executions produce reproducible outputs.
* **Virtual filesystem integration:** Integrates with filesystem watchers and virtualized checkouts (`EdenFS`-style) to handle massive multi-million-file monorepos.
* **Cargo bridge (`Reindeer`):** Generates `BUCK` build definitions from `Cargo.toml` dependencies so Rust workspaces opt into Buck2 graphs incrementally.
* **Dynamic polyglot linking:** Composes mixed-language graphs cleanly (for example Python depending on OCaml depending on Rust) inside one execution DAG.
* **Dual permissive licensing:** Ships under `MIT OR Apache-2.0`, matching permissive Rust ecosystem rules cleanly.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `buck2` daemon/client CLI (`build`, `test`, `run`, `query`, `uquery`, `cquery`, `bxl`). |
| TUI | Partial | Live progress rendering powered by the `superconsole` Rust crate. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Community/Meta `BSP` and `rust-project.json` generation integrate with `rust-analyzer`, VS Code, and IntelliJ. |
| Web | Partial | External Build Event/trace viewers; no bundled web server in CLI. |
| Mobile | None | Builds iOS/Android targets; no mobile client app. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Rolling release channel:** Upstream tags rolling `latest` releases (`pushed 2026-12-20`) rather than slow annual major cuts; pin exact binary digests in CI.
* **Introspection (`bxl`):** Buck2 Extension Language (`bxl`) lets scripts inspect configured graphs, generate `rust-project.json`, and query build dependencies programmatically.
* **Remote backends:** Connects via `.buckconfig` to external `REAPI` servers (`NativeLink`, `Buildbarn`, `BuildBuddy`, `EngFlow`) for remote caching and `BwoB` disk savings.
* **Daemon lifecycle:** Long-lived `buck2` background daemon persists graph state per repo—must be isolated carefully from `srxd`'s `<50 MB` idle control plane.

---

## Architecture

```mermaid
flowchart LR
  Repo["Monorepo (BUCK + Starlark Rules)"] --> CLI["buck2 CLI (Out-of-Process)"]
  CLI --> Daemon["buck2 Daemon (Rust Core + starlark-rust)"]
  Daemon --> Local["Local Sandboxed Action"]
  Daemon --> REAPI["gRPC REAPI / CAS (BwoB Digests)"]
  REAPI --> Farm["NativeLink / Buildbarn / BuildBuddy"]
  Proxy["Sharbh Host Egress Proxy"] --> REAPI
```

* Keeping `buck2`'s monorepo daemon out-of-process preserves `BwoB` savings for large teams without bloating `srxd` or requiring `BUCK` files on standard Cargo repos.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,569` GitHub stars, rolling tag `latest`, pushed `2026-12-20`, SPDX `Apache-2.0` (`MIT OR Apache-2.0`).
* **Internal speedup claim:** Meta published roughly 2x faster build completion versus Java Buck1; Sharbh has not run a local Rust workspace benchmark comparing `buck2` (`Reindeer`) against `cargo` + `sccache`.
* **Disk savings design:** `BwoB` avoids duplicating intermediate artifacts across parallel agent worktrees when paired with remote `CAS` servers.

---

## Architectural Trade-offs, Security & User Pain Points

* **Smaller public rule ecosystem:** Outside `Rust`, `C++`, `Python`, and mobile, Buck2 trails Bazel's broad third-party community rule sets.
* **Manifest duplication (`BUCK` vs `Cargo.toml`):** Standard Cargo workspaces must run `Reindeer` or maintain parallel `BUCK` files, adding onboarding friction.
* **External `REAPI` server cost:** Full remote execution and `BwoB` require operating or subscribing to external `CAS`/`REAPI` infrastructure.
* **Remote `CAS` poisoning risk:** Letting untrusted worker sandboxes hold direct remote-cache write credentials risks poisoning shared team builds.
* **Daemon memory footprint:** Large monorepo graphs grow Buck2's resident daemon RAM well above Sharbh's `<50 MB` solo control plane.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust `MIT OR Apache-2.0` hermetic build engine with zero JVM startup overhead.
* Native `REAPI` + `BwoB` minimizes local SSD wear across parallel agent worktrees.
* Modular reusable crates (`starlark-rust`, `superconsole`) cleanly separate engine internals from build rules.

### How Sharbh Outperforms or Uses It
* **Out-of-process `Interop` bridge:** Drives external `buck2` daemons over CLI/gRPC inside `srx-verify` and Refinery for existing Buck2 monorepos—keeping daemon state outside `srxd`.
* **Zero-config Cargo default:** Everyday Rust repositories stay on `cargo` + `sccache` + `cargo-nextest` (+ `cargo test --doc`) with zero `BUCK` migration required.
* **Policy-gated `REAPI` egress:** Routes remote `CAS`/`AC` calls through Sharbh's host egress proxy and `Cedar` policies blocking unauthorized cache writes from workers.
* **Reference for distributed caching:** Retains `starlark-rust` and `BwoB`/`REAPI` patterns as permissive references if future distributed worker tiers need digest-only caches.

### Structural Weaknesses Sharbh Refuses to Inherit
* No forced `BUCK` file migration on ordinary `Cargo.toml` workspaces.
* No monorepo build daemon embedded inside `<50 MB` idle `srxd`.
* No unauthenticated remote `CAS` write credentials injected into disposable agent sandboxes.

---

## Primary Sources

* [meta/buck2 GitHub repository](https://github.com/meta/buck2)
* [Buck2 official documentation](https://buck2.build/)
* [Meta Engineering: Buck2 open-source overview](https://engineering.fb.com/2023/04/06/open-source/buck2-open-source-large-scale-build-system/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
