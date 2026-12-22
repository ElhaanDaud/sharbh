# Buck2

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [meta/buck2](https://github.com/meta/buck2)
* **Access & License:** Open-source, **Apache-2.0** (upstream dual-licensed with MIT; GitHub API reports `Apache-2.0`)
* **Language / Stack:** Pure Rust build engine (`buck2`) + `starlark-rust` DSL + `superconsole` TUI + gRPC `REAPI` / `CAS` / `BwoB`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buck2** (`meta/buck2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/buck2` | SPDX `Apache-2.0` | release `latest` | stars `4,571` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `buck2` daemon/client CLI (`build`, `test`, `run`, `query`, `uquery`, `cquery`, `bxl`). |
| **TUI** | Partial | Live progress rendering powered by the `superconsole` Rust crate. |
| **Desktop GUI** | None | No standalone desktop GUI. |
| **IDE** | Partial | Community/Meta `BSP` and `rust-project.json` generation integrate with `rust-analyzer`, VS Code, and IntelliJ. |
| **Web** | Partial | External Build Event/trace viewers; no bundled web server in CLI. |
| **Mobile** | None | Builds iOS/Android targets; no mobile client app. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rolling release channel:** Upstream tags rolling `latest` releases (`pushed 2026-12-20`) rather than slow annual major cuts; pin exact binary digests in CI.
* **Introspection (`bxl`):** Buck2 Extension Language (`bxl`) lets scripts inspect configured graphs, generate `rust-project.json`, and query build dependencies programmatically.
* **Remote backends:** Connects via `.buckconfig` to external `REAPI` servers (`NativeLink`, `Buildbarn`, `BuildBuddy`, `EngFlow`) for remote caching and `BwoB` disk savings.
* **Daemon lifecycle:** Long-lived `buck2` background daemon persists graph state per repo—isolate it from `srxd`'s `<50 MB` idle control plane.

---

## Core Concepts and Technical Mechanisms

`Buck2` (`meta/buck2`, `Apache-2.0`, `4,569` stars) is Meta's pure-Rust successor to Java-based Buck1. It separates a language-agnostic hermetic execution engine from `Starlark` build rules while speaking the Bazel Remote Execution API (`REAPI`) natively.

* **Native Rust core (zero JVM):** Rewrites incremental graph evaluation in Rust, eliminating JVM startup latency and garbage-collection stalls (Meta reported ~2x faster internal builds than Buck1).
* **`starlark-rust` DSL engine:** Separates all language logic (`Rust`, `C++`, `Python`, `Go`, `Kotlin`, `OCaml`, `Erlang`, `Swift`) out of the core into deterministic, immutable `Starlark` rules.
* **Standalone reusable crates:** Publishes core pieces such as `starlark-rust` and `superconsole` independently on `crates.io` under permissive terms.
* **Native `REAPI` client:** Speaks the standard gRPC Remote Execution API compatible with `Buildbarn`, `BuildBuddy`, `EngFlow`, and `NativeLink`.
* **Build Without the Bytes (`BwoB`):** Keeps intermediate build artifacts as remote `CAS` digests instead of materializing gigabytes onto local SSDs across parallel agent worktrees.
* **Strict hermeticity:** Seals build actions from ambient host state so cached and remote executions produce reproducible outputs.
* **Virtual filesystem integration:** Integrates with filesystem watchers and virtualized checkouts (`EdenFS`-style) to handle multi-million-file monorepos.
* **Cargo bridge (`Reindeer`):** Generates `BUCK` build definitions from `Cargo.toml` dependencies so Rust workspaces opt into Buck2 graphs incrementally.
* **Dynamic polyglot linking:** Composes mixed-language graphs (for example Python depending on OCaml depending on Rust) inside one execution DAG.
* **Dual permissive licensing:** Upstream Buck2 ships permissively under `Apache-2.0` / `MIT` terms, matching clean-room ecosystem rules.

```mermaid
flowchart LR
  Repo["Monorepo (BUCK + Starlark Rules)"] --> CLI["buck2 CLI (Out-of-Process)"]
  CLI --> Daemon["buck2 Daemon (Rust Core + starlark-rust)"]
  Daemon --> Local["Local Sandboxed Action"]
  Daemon --> REAPI["gRPC REAPI / CAS (BwoB Digests)"]
  REAPI --> Farm["NativeLink / Buildbarn / BuildBuddy"]
  Proxy["Sharbh Host Egress Proxy"] --> REAPI
```

---

## Release Notes and Feature Evolution

* **Rolling `latest` channel (`4,569` stars, pushed `2026-12-20`):** Continuous upstream commits replacing annual major cuts; teams pin release hashes in CI.
* **Modular crate ecosystem:** `starlark-rust` and `superconsole` evolve as independent permissive crates on `crates.io`.
* **Sharbh intake status (verified `2026-12-20`):** Out-of-process **`Interop`** bridge inside `srx-verify` and Refinery for existing Buck2 monorepos.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.buckconfig` | Repo config | Engine settings & `REAPI` endpoints | External build config |
| `BUCK` / `*.bzl` | Build files | `Starlark` target & rule definitions | Kept outside Cargo default |
| `bxl` scripts | Query API | Graph inspection & `rust-project.json` | Optional `LSP` generator |
| `Reindeer` | Bridge CLI | Generates `BUCK` files from `Cargo.toml` | Opt-in monorepo migration |
| `REAPI` / `BwoB` | Remote flag | Digest-only remote `CAS` artifacts | Proxy-gated egress only |

---

## Developer Workflow Analysis

1. **Monorepo authoring:** Developers edit source and `BUCK` rules; `bxl` generates `rust-project.json` for `rust-analyzer` IDE navigation.
2. **Incremental build & test:** Out-of-process `buck2` daemon executes sealed actions locally or dispatches them over gRPC `REAPI` with `BwoB`.
3. **Sharbh integration:** `srx-verify` invokes `buck2` for repos already using `BUCK` files while keeping ordinary Rust workspaces on zero-config `cargo` + `sccache`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4,569` GitHub stars, rolling tag `latest`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Internal speedup claim:** Meta published roughly 2x faster build completion versus Java Buck1; Sharbh has not run a local Rust workspace benchmark comparing `buck2` (`Reindeer`) against `cargo` + `sccache` (`Unmeasured`).
* **Disk savings design:** `BwoB` avoids duplicating intermediate artifacts across parallel agent worktrees when paired with remote `CAS` servers.

---

## Security Posture, CVEs, and User Pain Points

* **Smaller public rule ecosystem:** Outside `Rust`, `C++`, `Python`, and mobile, Buck2 trails Bazel's broad third-party community rule sets.
* **Manifest duplication (`BUCK` vs `Cargo.toml`):** Standard Cargo workspaces must run `Reindeer` or maintain parallel `BUCK` files, adding onboarding friction.
* **External `REAPI` server cost:** Full remote execution and `BwoB` require operating or subscribing to external `CAS`/`REAPI` infrastructure.
* **Remote `CAS` poisoning risk:** Letting untrusted worker sandboxes hold direct remote-cache write credentials risks poisoning shared team builds.
* **Daemon memory footprint:** Large monorepo graphs grow Buck2's resident daemon RAM well above Sharbh's `<50 MB` solo control plane.
* **CVE status:** `Undisclosed` in repo snapshot; pin rolling release binary digests and restrict remote `CAS` write scopes.

---

## SWOT Analysis

* **Strengths:** Pure-Rust hermetic engine with zero JVM; native `REAPI` + `BwoB` SSD savings; permissive `starlark-rust`/`superconsole` crates.
* **Weaknesses:** Smaller rule ecosystem than Bazel; parallel `BUCK` + `Cargo.toml` friction; heavy monorepo daemon RAM; rolling `latest` pinning burden.
* **Opportunities:** Support Buck2 monorepos cleanly via out-of-process `Interop` while reusing `BwoB`/`REAPI` patterns for distributed worker tiers.
* **Threats:** Remote `CAS` poisoning from untrusted workers; infra costs for `NativeLink`/`Buildbarn`/`BuildBuddy` farms.

### Strategic Takeaways

* Keep `cargo` + `sccache` + `cargo-nextest` as Sharbh's zero-config Rust default; drive `buck2` strictly out-of-process for repos opting into `BUCK` files.
* Gate remote `CAS`/`REAPI` write credentials behind Sharbh's host egress proxy and `Cedar` policies.

---

## Competitive Positioning and TCO

| Dimension | `Buck2` (`Apache-2.0` Rust) | `Bazel` (`Apache-2.0` Java) | `cargo` + `sccache` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + `REAPI` infra) | `Apache-2.0` (`$0` + `REAPI` infra) | Built-in / `Apache-2.0` (`$0`) | Core strictly `MIT` |
| **Runtime / Idle Footprint** | Rust daemon (grows per graph) | Heavy JVM daemon (GBs) | Minimal `sccache` daemon | `<50 MB` `srxd` idle |
| **Rule Ecosystem** | Growing (smaller than Bazel) | Largest polyglot catalog | Full `crates.io` native | Zero `BUCK` migration |
| **`BwoB` Disk Savings** | Native `REAPI` / `CAS` | Supported | Shared `sccache` dir | CoW worktree friendly |
| **Sharbh Status** | Out-of-process `Interop` | Optional `Interop` | Default Rust path | Proxy-gated `REAPI` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Monorepo Build Lead** | Keep polyglot builds hermetic. | JVM startup/GC stalls in Buck1/Bazel. | High; maintain `BUCK` rules. | Out-of-process `srx-verify`. |
| **Parallel Agent Ops** | Avoid SSD blowup across worktrees. | Full local `target/` copies eat GBs. | Medium; add `REAPI` farm. | `BwoB` + APFS/`FICLONE`. |
| **Solo Rust Dev** | Build crates with zero setup. | `Reindeer` + `BUCK` duplication. | Zero; stay on `cargo`. | Default `cargo` + `sccache`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `REAPI` server returns fake artifacts. | TLS + digest verification. | Pin approved `REAPI` endpoints. |
| **Tampering** | Untrusted agent poisons remote `CAS`. | Separate CI write creds. | Block worker `CAS` writes via `Cedar`. |
| **Repudiation** | Unreproducible release artifact origin. | Hermetic action digests. | Record build digest in `VerificationEnvelope`. |
| **Information Disclosure** | Secret leaks via remote build action env. | Strict hermetic action sealing. | Audit action inputs before `REAPI` upload. |
| **Denial of Service** | Unbounded monorepo daemon drains RAM. | Per-repo daemon lifecycle. | Cap concurrent `buck2` jobs via lease broker. |
| **Elevation of Privilege** | Floating `latest` binary pulls bad build. | Manual digest pinning. | Pin `buck2` SHA-256 in CI manifests. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Remote `CAS` cache poisoning** | Critical | Low | Compromised team builds | Digest / CI attestation | Revoke write token; flush `CAS` entry. |
| **`BUCK` vs `Cargo.toml` drift** | Medium | High | Broken polyglot build | CI `Reindeer` diff check | Regenerate `BUCK` files in same PR. |
| **Daemon RAM spike on laptop** | High | Medium | Slow IDE / OOM pressure | `srx diag top` | Stop idle `buck2` daemon; cap jobs. |
| **Rolling `latest` regression** | Medium | Medium | Sudden CI build break | Pinned hash check | Roll back to prior pinned digest. |
| **`REAPI` outage stalls local run** | Low | Medium | Cache misses / slower builds | gRPC timeout | Fall back to local hermetic execution. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large monorepo platform teams (`Rust`, `C++`, `Python`, `Go`, `Kotlin`, `OCaml`, `Swift`) seeking JVM-free hermetic builds and `REAPI` caching. |
| **Positioning & Messaging** | Meta's pure-Rust, zero-JVM successor to Buck1 delivering ~2x faster internal build completion, strict `Starlark` rule separation, and `Build Without the Bytes` SSD savings. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`meta/buck2`, `4,571` stars, rolling `latest` releases), `buck2.build` docs, standalone `crates.io` components (`starlark-rust`, `superconsole`), and `Reindeer` Cargo bridge. |
| **Pricing, Packaging & Monetization** | Free dual-licensed `Apache-2.0` / `MIT` open-source engine (`SPDX` `Apache-2.0`). Teams pay separately only for optional `REAPI` farms (`NativeLink`, `Buildbarn`, `BuildBuddy`, `EngFlow`). |
| **Sales Motion & Adoption Loop** | Monorepo leads escape Java Bazel/Buck1 GC stalls with `buck2` + `.buckconfig`, wire `bxl` to `rust-project.json` for `rust-analyzer`, and connect `BwoB` `REAPI` remote caches. |
| **Ecosystem, Partnerships & Moats** | Reusable Rust crates (`starlark-rust`, `superconsole`), native gRPC `REAPI` compatibility with Bazel build farms, `EdenFS`-style virtual checkout hooks, and `Reindeer` `Cargo.toml` migration. |
| **Retention, Expansion & Risks** | Rule coverage trails Bazel, while `BUCK` vs. `Cargo.toml` sync and monorepo daemon RAM add friction. Rolling `latest` digest pinning and remote `CAS` poisoning stay risks. |

### Sharbh Counter-GTM Playbook

* Support existing `BUCK` monorepos cleanly as an out-of-process `Interop` engine inside `srx-verify` and `Refinery`. Keep `buck2` daemon state outside `<50 MB` `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-002`).
* Keep ordinary Rust repos on zero-config `cargo` + `sccache` + `cargo-nextest` while capping `buck2` daemon RAM (`srx diag top`). Record `VerificationEnvelope` digests and gate `REAPI` write credentials behind `Cedar` + host egress proxy (`ADR-0002`, `ADR-0003`, `ADR-0004`, `ADR-0005`, `ADR-0008`).
* Keep `buck2` strictly optional so standard Cargo teams avoid parallel `BUCK` + `Reindeer` manifest overhead and rolling `latest` pinning work.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pure-Rust hermetic build engine with zero JVM startup overhead and permissive upstream licensing.
* Native `REAPI` + `BwoB` minimizes local SSD wear across parallel agent worktrees.
* Modular reusable crates (`starlark-rust`, `superconsole`) cleanly separate engine internals from build rules.

### How Sharbh Outperforms or Uses It

* **Out-of-process `Interop` bridge:** Drives external `buck2` daemons over CLI/gRPC inside `srx-verify` and Refinery for existing Buck2 monorepos—keeping daemon state outside `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-002`).
* **Zero-config Cargo default:** Everyday Rust repositories stay on `cargo` + `sccache` + `cargo-nextest` (+ `cargo test --doc`) with zero `BUCK` migration required (`ADR-0002`, `ADR-0005`).
* **Policy-gated `REAPI` egress:** Routes remote `CAS`/`AC` calls through Sharbh's host egress proxy and `Cedar` policies blocking unauthorized cache writes from workers (`ADR-0003`, `ADR-0004`, `ADR-0008`).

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
