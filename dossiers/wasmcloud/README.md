# wasmCloud

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [wasmCloud/wasmCloud](https://github.com/wasmCloud/wasmCloud)
* **Access & License:** CNCF Incubating (November 2024), **Apache-2.0**
* **Language / Stack:** Rust host runtime (`wasmtime` + Cranelift JIT) linked over a NATS **`wRPC` lattice** for WebAssembly Component Model (`WASI` 0.2 / 0.3) workloads
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`wasmCloud`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wasmCloud/wasmCloud` | SPDX `Apache-2.0` | release `v2.14.0` | stars `2,520` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wash` CLI builds, signs, pushes, starts, links, and inspects Wasm components and local lattices. |
| **TUI** | Partial | Terminal watch logs and lattice inspection commands; no full-screen IDE TUI. |
| **Desktop GUI** | None | No native standalone desktop app. |
| **IDE** | Partial | Works with standard Rust, Go, and JS IDE toolchains plus `wash` tasks. |
| **Web** | Partial | Optional web dashboard UIs for lattice views and component deployment. |
| **Mobile** | None | No mobile host or IDE client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Store reuse optimization:** `proxy_handler_reuse` keeps `wasmtime` stores warm between incoming HTTP requests to avoid per-call allocation overhead.
* **NATS lattice env vars:** Host connection strings, lattice prefixes, and NKey/JWT credentials isolate multi-tenant `wRPC` namespaces.
* **CVE-floor assertion:** `srx-cluster` refuses remote component dispatch unless the target `wasmCloud` host attests a patched `wasmtime` version meeting Sharbh's `48.0.x` LTS baseline.
* **Artifact signing:** Supports signed OCI/Wasm digests compatible with `sigstore` offline and SLSA verification bundles.

---

## Core Concepts and Technical Mechanisms

`wasmCloud` (`v2.14.0`) is a CNCF Incubating (`Apache-2.0`) distributed WebAssembly orchestrator built in Rust over `wasmtime` and NATS `wRPC` lattices for edge, multi-cloud, and Kubernetes clusters.

* **Component Model first:** Executes polyglot `WASI` Preview 2 and Preview 3 components defined with `WIT` interfaces (`wasi:http`, `wasi:keyvalue`, `wasi:blobstore`, `wasi:filesystem`, `wasi:clocks`).
* **Location-transparent `wRPC` lattice:** Routes typed `WIT` RPC calls across hosts over `NATS` so components call capability providers locally or across clusters.
* **NATS supercluster topology:** Connects `NATS` gateways and leaf nodes for flat multi-region discovery, load balancing, and failover without static IP wiring.
* **Declarative deployment (`wadm`):** Reconciles component scaling and capability links declaratively through `wadm` manifests or Kubernetes operators.
* **`wasmtime` execution core:** Runs Bytecode Alliance `wasmtime` with Cranelift compilation, linear-memory bounds, and `proxy_handler_reuse` on hot HTTP paths.
* **Signed OCI/Wasm distribution:** Verifies component digests with `sigstore` and `SLSA` provenance bundles before host startup.
* **Capability provider plugins:** Separates stateless component logic from stateful host providers for HTTP, KV, messaging, and storage access.
* **Shared `NKey` and `JWT` auth:** Isolates multi-tenant `wRPC` subjects and lattice prefixes with cryptographic operator, account, and user keys.
* **`wash` developer toolchain:** Bundles build, sign, push, link, and lattice inspection workflows inside one `CLI` binary.
* **Shared `srx-wit` heritage:** Matches Sharbh's local `srx-wasm` runtime (`wasmtime 48.0.x` LTS) and Bytecode Alliance `WIT` schemas.
* **Optional burst role:** Targets only components tagged `async-distributable` when solo local execution expands onto shared cluster nodes.

```mermaid
flowchart LR
  Plugin["srx-wit Wasm Component (MIT / Apache-2.0)"] --> Local["srx-wasm (Local wasmtime 48.0.x LTS, Zero NATS)"]
  Plugin --> Gate["async-distributable + CVE-Floor Gate"]
  Gate --> Cluster["srx-cluster (async-nats + Sigstore Verify)"]
  Cluster --> Lattice["wasmCloud wRPC Lattice (NATS Supercluster)"]
  Lattice --> Host["Remote wasmCloud Host (wasmtime + Providers)"]
```

---

## Release Notes and Feature Evolution

* **CNCF Incubating acceptance (November 2024):** Entered CNCF Incubating tier under `Apache-2.0` governance with open `WIT` and `wRPC` specifications.
* **`v2.14.0` (`2,520` stars, pushed `2026-12-18`):** Active release built on Rust `wasmtime`, `NATS` `wRPC` lattices, `wadm` reconciliation, and `proxy_handler_reuse`.
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional remote burst **`Interop`** target via `srx-cluster`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `wadm` manifest | Cluster | Declares component scale and capability links | External cluster spec only |
| `NATS` lattice prefix | Env var | Isolates multi-tenant `wRPC` subjects | Mapped inside `srx-cluster` |
| `NKey` / `JWT` credentials | Security | Authenticates hosts and operators | Host egress / cluster secret store |
| `proxy_handler_reuse` | Runtime | Reuses warm `wasmtime` HTTP stores | Separate from local `srx-wasm` |
| `async-distributable` tag | Sharbh | Marks burst-eligible `srx-wit` components | Opt-in gate in `srx-cluster` |

---

## Developer Workflow Analysis

1. **Author `srx-wit` component:** Developer compiles a polyglot `WASI` component against shared `WIT` interfaces.
2. **Run locally first:** `srx-wasm` executes the component in-process (`wasmtime 48.0.x` LTS) with zero `NATS` broker overhead.
3. **Tag burst workloads:** Operator marks only stateless, retry-safe components as `async-distributable`.
4. **Verify remote host floor:** `srx-cluster` checks `sigstore` digests and attested patched `wasmtime` versions before dispatch.
5. **Enforce `Cedar` parity:** Remote provider link grants mirror local least-privilege `Cedar` capability policies.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,520` GitHub stars, release `v2.14.0`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`wasmCloud/wasmCloud`).
* **Governance tier:** CNCF Incubating project (accepted November 2024).
* **Benchmark note:** Sharbh holds no measured `wRPC` hop latency comparison between local in-process `srx-wasm` calls and remote `NATS`-backed `wasmCloud` lattice execution (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **NATS broker overhead:** Running a `nats-server` lattice on a single developer laptop adds unnecessary memory, port, and scheduling weight for local plugins.
* **`wasmtime` CVE floor skew:** Remote `wasmCloud` hosts on older `wasmtime` builds expose Cranelift sandbox escapes unless blocked by version attestation.
* **Distributed failure semantics:** Network partitions, `NATS` reconnects, and `wRPC` timeouts turn fast local calls into retryable distributed RPCs.
* **Capability drift risk:** Broad remote HTTP, KV, or filesystem provider links break least-privilege rules enforced locally by `Cedar`.
* **Operational complexity:** `wadm`, `NATS` superclusters, and host key rotation require platform staffing beyond solo ADE defaults.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2.14.0` as of `2026-12-20`; remote `wasmtime` patch skew remains the primary security risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Incubating `Apache-2.0` governance (`2,520` stars, `v2.14.0`); Rust `wasmtime` core; typed `WIT`/`wRPC` over `NATS`; signed OCI/Wasm artifacts. |
| **Weaknesses** | Mandatory `NATS` broker for distributed lattices; cluster ops burden; distributed RPC failure modes on local calls. |
| **Opportunities** | Optional burst execution of `async-distributable` `srx-wit` components across existing `NATS` clusters (`FF-CLU-001`). |
| **Threats** | Remote hosts lagging `wasmtime 48.0.x` LTS security patches and over-broad remote provider capability grants. |

### Strategic Takeaways

* **SO:** Reuse `srx-wit` component binaries across local `srx-wasm` and optional remote `wasmCloud` clusters (`FF-CLU-001`).
* **WO:** Keep solo laptops on zero-broker `srx-wasm` so developers avoid `nats-server` and `wadm` setup cost.
* **ST:** Enforce `sigstore`/`SLSA` checks and attested `wasmtime` CVE floors before `srx-cluster` dispatches any job (`ADR-0004`, `ADR-0006`).
* **WT:** Never convert synchronous local plugin calls into implicit remote `wRPC` hops without explicit opt-in tags.

---

## Competitive Positioning and TCO

| Dimension | `wasmCloud` (`Apache-2.0` `Interop`) | `Kubernetes` + Containers | `Sharbh srx-wasm` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `Apache-2.0` (`$0` OSS) | `MIT` core (`$0`) | Permissive OSS |
| **Idle Footprint** | `wasmCloud` host + `nats-server` | `kubelet` + containerd + pods | In-process `wasmtime` only | `<50 MB` laptop idle |
| **Offline / Air-Gap** | Needs local `NATS` lattice | Needs local cluster | Zero-broker local default | Local-first |
| **Isolation Model** | `wasmtime` linear memory + `WIT` | Shared-kernel Linux namespaces | `wasmtime` + `fuel` + `Cedar` | Fail-closed sandbox |
| **Sharbh Status** | Optional burst `Interop` | Separate dossiers | Built-in local runtime | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Developer** | Run local Wasm plugins offline. | `nats-server` and `wadm` tax on laptops. | Zero; run `srx-wasm` locally. | Zero-broker default runtime. |
| **Platform Engineer** | Burst signed Wasm jobs to clusters. | Host `wasmtime` drift and secret keys. | Low; reuse `srx-wit` artifacts. | Attested CVE-floor + `Cedar` parity. |
| **Security Auditor** | Trace remote capability grants. | Broad provider links widen blast radius. | Low; declarative `Cedar` mapping. | `sigstore` + least-privilege links. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue host joins `wRPC` lattice. | `NATS` `NKey` / `JWT` operator auth. | Enforce host attestation in `srx-cluster`. |
| **Tampering** | Modified Wasm binary runs remotely. | Signed OCI/Wasm `sigstore` digests. | Refuse unsigned artifacts unconditionally. |
| **Repudiation** | Disputed remote plugin invocation. | `NATS` subject logs / `wadm` state. | Record dispatch digest in `VerificationEnvelope`. |
| **Information Disclosure** | Component reads ungranted host KV. | Explicit `WIT` capability links. | Mirror local `Cedar` denials remotely. |
| **Denial of Service** | Infinite loop or memory spike on host. | `wasmtime` `fuel` and memory caps. | Bound retry storms on `wRPC` timeouts. |
| **Elevation of Privilege** | Guest escapes stale remote `wasmtime`. | Cranelift sandbox isolation. | Block hosts below `48.0.x` LTS floor. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Remote `wasmtime` CVE floor skew** | Critical | Medium | Host sandbox escape | Attestation gate | Block dispatch until host patches. |
| **Over-broad provider link grant** | High | Medium | Unauthorized HTTP/KV access | `Cedar` diff check | Reject link and revert to deny. |
| **`NATS` partition during `wRPC` call** | High | Medium | Timeout or duplicate side effect | Lattice health alert | Mark jobs `async-distributable` idempotent. |
| **Unsigned OCI/Wasm artifact pull** | Critical | Low | Untrusted code execution | `sigstore` verify fail | Fail closed before instantiation. |
| **Local laptop `NATS` resource bloat** | Low | High | Elevated idle RSS | `srx doctor` probe | Keep local runs on `srx-wasm`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform engineers and distributed edge architects who run multi-region Kubernetes or NATS clusters for WebAssembly workloads. |
| **Positioning & Messaging** | Positions `wasmCloud` (`v2.14.0`, `2,520` stars, CNCF Incubating) as a location-transparent `WASI 0.2/0.3` orchestrator unifying `wasmtime`, `wadm`, and `NATS` `wRPC` lattices. |
| **Distribution & Acquisition Channels** | Distributes via `wasmCloud/wasmCloud`, the `wash` developer CLI, signed OCI/Wasm registries, `wadm` manifests, and CNCF community channels. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` project (`$0` license cost); operators fund their own `NATS` superclusters, host nodes, and platform tooling (`Undisclosed` infra cost). |
| **Sales Motion & Adoption Loop** | Lands via `wash` local prototypes and `proxy_handler_reuse` HTTP services, then expands across multi-region `NATS` leaf nodes with `NKey`/`JWT` and `sigstore` verification. |
| **Ecosystem, Partnerships & Moats** | Backed by CNCF Incubating governance, Bytecode Alliance `wRPC`/`WIT` alignment, and decoupled capability providers (`wasi:http`, `wasi:keyvalue`, `wasi:blobstore`). |
| **Retention, Expansion & Risks** | Risks include `nats-server` overhead on laptops, remote `wasmtime` CVE-floor skew below `48.0.x` LTS, distributed RPC failure semantics, and broad provider links. |

### Sharbh Counter-GTM Playbook

* Position `wasmCloud` strictly as an optional remote burst `Interop` target behind `srx-cluster` (`FF-CLU-001`) only for components tagged `async-distributable`.
* Author plugins once against `srx-wit` so solo developers execute locally in zero-broker `srx-wasm` (`wasmtime 48.0.x` LTS) and expand to `wasmCloud` without lock-in (`ADR-0001`, `ADR-0006`).
* Keep synchronous local plugin calls free of `NATS` RPC hops while enforcing `sigstore`/`SLSA` checks, `48.0.x` LTS attestation, and `Cedar` capability parity (`ADR-0004`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Runs polyglot capability-sandboxed `WASI` 0.2/0.3 components across heterogeneous edge and cluster nodes under CNCF Incubating `Apache-2.0` governance.
* Reuses `NATS` infrastructure already supported by Sharbh's optional `ClusterEventBus` (`async-nats`).

### How Sharbh Outperforms or Uses It

* **Write once in `srx-wit`, burst optionally:** Plugins execute locally inside `srx-wasm` (`wasmtime 48.0.x` LTS, `fuel`, linear-memory caps, CAS FD loading) with zero `NATS` tax; only `async-distributable` components burst to `wasmCloud` through `srx-cluster` (`ADR-0001`, `ADR-0006`, `FF-CLU-001`).
* **CVE-floor and signature gates:** Blocks remote dispatch to any `wasmCloud` host that lacks attested patched `wasmtime` builds, and verifies `sigstore` / `SLSA` digests before execution (`ADR-0004`, `ADR-0007`).
* **Least-privilege parity:** Maps `Cedar` capability policies onto remote provider link grants so burst execution cannot escalate permissions (`ADR-0002`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `NATS` `wRPC` lattice required to execute local IDE plugins offline.
* No unverified remote `wasmtime` hosts allowed to downgrade sandbox patch floors silently.
* No implicit conversion of synchronous local plugin calls into flaky distributed RPCs.

---

## Primary Sources

* [wasmCloud/wasmCloud GitHub repository](https://github.com/wasmCloud/wasmCloud)
* [wasmCloud official documentation](https://wasmcloud.com/docs/)
* [wRPC specification and repository](https://github.com/bytecodealliance/wrpc)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 17.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
