# Bazel

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [bazelbuild/bazel](https://github.com/bazelbuild/bazel)
* **Access & License:** **Apache-2.0** *(note: specific bundled installer/classpath components carry separate licenses such as `GPLv2` with Classpath Exception)*
* **Language / Stack:** **Java** (Skyframe incremental evaluation framework) + **Starlark** build DSL + gRPC **REAPI** / CAS / Action Cache
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bazel** (`bazelbuild/bazel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bazelbuild/bazel` | SPDX `Apache-2.0` | release `9.4.0` | stars `26,227` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bazel is the canonical hermetic, reproducible build system for large polyglot monorepos and the origin of the industry-standard Remote Execution API (**REAPI**).

* **Skyframe Action Graph:** Evaluates deterministic Starlark build rules into fine-grained action graphs hashed over inputs, toolchains, commands, and environments so unchanged targets never rebuild.
* **Canonical REAPI / CAS / AC Protocol:** Defines the gRPC contract for Content-Addressable Storage (CAS), Action Cache (AC), and remote execution shared across backends such as BuildBuddy, EngFlow, Buildbarn, and NativeLink.
* **Broad Polyglot Ecosystem:** Mature rule sets span C++, Java, Go, Rust (`rules_rust`), Python, TypeScript, Android, and iOS.

---

## Architectural Trade-offs & Limitations

* **Heavy JVM Memory & Cold-Start Footprint:** Running Bazel's long-lived Java server consumes gigabytes of RAM per active workspace output base — prohibitive if embedded or duplicated carelessly across dozens of agent worktrees.
* **Steep Cargo Migration Cost:** Maintaining `BUILD.bazel` / `MODULE.bazel` manifests alongside `Cargo.toml` requires substantial tooling and rule maintenance compared to Cargo-native workflows.
* **Mixed Bundled License Nuance:** Core Bazel is `Apache-2.0`, but specific installer/classpath artifacts carry `GPLv2` with Classpath Exception — reinforcing strict out-of-process invocation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Maturest polyglot hermetic build rule ecosystem available, backed by industry-standard gRPC REAPI/CAS/AC interoperability across multiple open-source and commercial cache servers.
* Strong reproducibility guarantees across multi-language enterprise monorepos and CI fleets.

### How Sharbh Outperforms or Uses It
* **External CLI/REAPI `Interop` bridge only:** For existing Bazel monorepos, Sharbh invokes `bazel` out-of-process from `srx-verify` and Refinery — zero JVM runtime, Skyframe server, or `GPLv2+CE` installer items ever enter Sharbh's `MIT` core.
* **Resource Lease Broker protection:** Because Bazel JVM servers consume substantial RSS per workspace, Sharbh's Resource Lease Broker coordinates output-base reuse and bounds concurrent Bazel server instances across parallel agent worktrees.
* **Credential-isolated REAPI egress:** Remote CAS/AC credentials stay in Sharbh's host egress proxy rather than inside disposable worker sandboxes, and `Cedar` policies govern remote-cache write permissions.
* **Native Rust default for Cargo repos:** Pure-Rust projects run cleanly via `cargo` + `sccache` + `cargo-nextest` (+ `cargo test --doc`) with zero Bazel/JVM overhead.

### Structural Weaknesses Sharbh Refuses to Inherit
* Multi-gigabyte JVM build servers multiplied naively across every parallel agent Git worktree.
* Forcing `BUILD.bazel` migration on standard Cargo workspaces.
* Pulling Java runtimes or mixed-license installer components into Sharbh's core release binary.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
