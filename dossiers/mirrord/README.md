# mirrord

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [metalbear-co/mirrord](https://github.com/metalbear-co/mirrord) *(`metalbear.com/mirrord`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Rust** Cargo workspace (`bazel/`, `changelog.d/`, `medschool/`, `mirrord/`, `packages/`, `scripts/`, `skills/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **mirrord** (`metalbear-co/mirrord`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `metalbear-co/mirrord` | SPDX `MIT` | release `3.299.0` | stars `5,473` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mirrord` Rust CLI wrapping local commands or AI agents inside a target pod's network/env/filesystem context. |
| **TUI** | None | Streaming stdout logs and progress messages only. |
| **Desktop GUI** | None | No standalone desktop GUI. |
| **IDE** | Full | Companion VS Code and IntelliJ extensions (separate packages/repos) driving the CLI. |
| **Web** | Partial | Commercial mirrord Operator/Teams features live outside this MIT core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **AI agent targeting (`metalbear-co/mirrord`):** Upstream description explicitly highlights running local processes or AI agent environments as if they were pods inside Kubernetes (`env vars`, `DNS`, `network`, `traffic`).
* **Bazel + Cargo hybrid (`Cargo.toml`):** Lists every workspace member explicitly without globs so `rules_rs` discovers crates cleanly across platforms.
* **`jaq 3` HTTP/queue filter sandbox (`3.299.0`):** Caps `header_filter_jq` at `4 KiB`, `250 ms` CPU, `16 MiB` RAM, and `agent.jaq_time_limit` inside separate child processes.
* **No `LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` linking in Sharbh:** Sharbh keeps mirrord strictly optional external `MIT` `Interop` (`srx-sandbox`, `srx-policy`, `srxd`, `ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Local-to-pod syscall interception (`mirrord/`):** Injects a Rust layer into a local process to mirror or steal incoming traffic, resolve cluster DNS, read target env vars, and proxy file I/O against a pod.
* **Ephemeral `mirrord-agent` pod:** Spawns a temporary in-cluster Rust agent communicating with the local CLI over Kubernetes port-forward or operator channels.
* **HTTP header and queue filtering (`3.299.0`):** Runs `header_jq` and queue-splitting `jq_filter` rules using `jaq 3` (note semantic shifts such as `null` indexing returning `null`, `fromjson` emitting multiple outputs, and stopping at first error unless `?` is used).
* **Child-process filter sandboxing (`3.299.0`):** Isolates untrusted `header_filter_jq` execution in separate processes capped at `4 KiB` filter size, `250 ms` CPU, and `16 MiB` memory.
* **Target path resolution (`InTargetPathResolver`):** Intends to confine remote file reads/writes inside the target container filesystem rather than the underlying Kubernetes node.
* **Node filesystem escape fix (`GHSA-v4pw-79wr-gqw2`, `2026-11-25`):** High-severity advisory reports `mirrord-agent` `OpenRelative`/`MakeDirAt` bypassed `InTargetPathResolver`, letting absolute paths reach the host node filesystem with read/write access.
* **Traffic mirror vs. steal modes:** Mirror duplicates inbound requests safely without disturbing staging, whereas steal redirects live traffic to the developer laptop or agent.
* **Daily rapid release train:** Publishes frequent `3.x` releases (`3.297.0` `2026-12-14`, `3.298.0` `2026-12-16`, `3.299.0` `2026-12-17`).
* **Bundled agent skills dir (`skills/`):** Ships agent workflow guides alongside the Rust codebase.
* **Why Sharbh uses it as Interop:** Sharbh executes local agents inside `srx-sandbox` (`Landlock`/`seccomp`/microVM) and treats external `mirrord` (`MIT`, `3.299.0+`) strictly as opt-in remote cluster `Interop` with mirror-only default and human approval before traffic steal or cluster writes (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Local["Local Process / Agent (srx-sandbox)"] -.->|"Opt-In Mirror Mode (3.299.0+)"| CLI["mirrord CLI (MIT, Rust)"]
    CLI --> Agent["Ephemeral mirrord-agent Pod (jaq 3 Child Sandbox)"]
    Agent --> Target["Target K8s Pod (Env / DNS / Traffic)"]
```

---

## Release Notes and Feature Evolution

* **`3.299.0` (`2026-12-17`, pushed `2026-12-23`, `5,473` stars, `231` forks, `MIT`):** Upgraded `header_jq` and queue-splitting `jq_filter` to `jaq 3`; enforced `4 KiB` max `header_filter_jq` length; isolated filter execution in child processes with `250 ms` CPU, `16 MiB` memory, recursion limits, and `agent.jaq_time_limit`.
* **`3.298.0` (`2026-12-16`) and `3.297.0` (`2026-12-14`):** Rapid daily release cadence across December `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** Rust Cargo workspace declaring explicit crate members for `rules_rs` Bazel interoperability; `LICENSE` (`MIT`).
* **Repository layout:** `.cargo/`, `.config/`, `.greptile/`, `.vale/`, `bazel/`, `changelog.d/`, `docs/`, `guides/`, `images/`, `medschool/`, `mirrord/`, `packages/`, `sample/`, `scripts/`, `skills/`, `tests/`.
* **Configuration surface:** `.mirrord/mirrord.json` controlling target pod/deployment, `feature.network.incoming` (`mirror`/`steal`), `header_filter_jq`, `agent.jaq_time_limit`, `fs` mode (`read`/`write`/`local`), and env exclusions.
* **Keybindings:** None (CLI + IDE plugin configuration).

---

## Developer Workflow Analysis

1. **Require `3.299.0+` before connecting:** Avoid older `mirrord-agent` builds vulnerable to `GHSA-v4pw-79wr-gqw2` node-filesystem escapes.
2. **Default to read-only mirror mode:** Block `steal` traffic redirection and remote `fs.write` inside `srx-policy` unless a human explicitly approves.
3. **Redact mirrored environment secrets:** Never print or copy full cluster pod env vars fetched by `mirrord` directly into LLM prompts.
4. **Update `jq` filters for `jaq 3`:** Test `header_filter_jq` expressions with `?` guards where missing fields can error under `3.299.0`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,473` stars and `231` forks on `metalbear-co/mirrord` (`MIT`), release `3.299.0`.
* **Published filter caps (`3.299.0`):** `4 KiB` max `header_filter_jq`, `250 ms` CPU time, `16 MiB` memory per isolated child process.
* **Syscall proxy latency and agent pod RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-v4pw-79wr-gqw2` (High, `2026-11-25`):** `mirrord-agent` `OpenRelative`/`MakeDirAt` bypassed `InTargetPathResolver`, letting absolute paths escape the target container and reach the Kubernetes node filesystem with read/write access.
* **Live production data exposure:** Mirroring env vars and inbound requests brings real staging/prod secrets and PII directly onto developer laptops or agent sandboxes.
* **Syscall-interception fragility:** `LD_PRELOAD` / `DYLD_INSERT_LIBRARIES` hooks interact subtly with statically linked binaries and macOS SIP protections.
* **User pain points:** Rapid breaking `jaq 3` filter behavior shifts (`3.299.0`); macOS SIP workarounds; accidental production traffic stealing without operator guardrails.

---

## Architectural Trade-offs and Limitations

* **Zero-rebuild pod fidelity vs. host/node blast radius:** Running local code against real cluster env/DNS/traffic accelerates debugging dramatically, yet demands privileged agent pods where resolver bugs (`GHSA-v4pw-79wr-gqw2`) reach node filesystems.
* **Child-process `jaq 3` sandboxing:** Mirrord's `3.299.0` pattern (separate process, `4 KiB` / `250 ms` / `16 MiB` caps) is a strong clean-room lesson that Sharbh mirrors for untrusted filters.
* **External cluster scope:** Sharbh never injects syscall-interception hooks into `srxd` itself.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure-Rust `MIT` Kubernetes dev tool (`5,473` stars, `3.299.0`) supporting local processes and AI agent pods with `jaq 3` child sandboxing. | Node-filesystem escape advisory (`GHSA-v4pw-79wr-gqw2`) underscores high blast radius of privileged ephemeral agents. |
| Daily release cadence, IDE extensions, and Bazel/Cargo dual-build hygiene. | `LD_PRELOAD`/SIP friction on macOS and risk of leaking live pod secrets into developer/agent sessions. |

| Opportunities | Threats |
| :--- | :--- |
| Strong `MIT` `Interop` companion for developers debugging Kubernetes microservices with Sharbh. | [Telepresence](../telepresence/README.md) (`Apache-2.0`) and [vCluster](../vcluster/README.md) (`Apache-2.0`) offer alternative dev-cluster models. |
| Child-process filter isolation (`250 ms` / `16 MiB`) informs Sharbh's `WASI` / sandbox workers. | Strict zero-trust clusters block ephemeral privileged agent pods in shared staging/prod. |

* **Strategic takeaway:** Keep `mirrord` strictly optional `MIT` `Interop` at `3.299.0+`, defaulting to mirror/read-only mode with human gates before `steal` or `fs.write`.

---

## Competitive Positioning and TCO

| Dimension | mirrord (`3.299.0`) | Telepresence (`Apache-2.0`) | Sharbh Local Sandbox (`srx-sandbox`) |
| --- | --- | --- | --- |
| Primary license | `MIT` core (+ commercial Operator) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Implementation | Rust (`Cargo` + `Bazel`) | Go (`go 1.27.3`) + root daemon | Pure Rust (`Edition 2024`) |
| Pricing / cost | `$0` OSS (+ commercial Teams) | `$0` OSS | `$0` core |
| Filter sandbox | `jaq 3` child (`4 KiB`, `250 ms`, `16 MiB`) | N/A | `Landlock`/`seccomp`/microVM |
| Offline / air-gap | Needs reachable K8s cluster | Needs reachable K8s cluster | Fail-closed local-first default |
| Privilege model | Syscall inject + ephemeral agent pod | System-service root daemon | Unprivileged local confinement |

* **Operational TCO:** Saves hours of slow image-rebuild-push loops for remote Kubernetes services, with disciplined controls around staging secrets and agent versions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend / microservice developer:** Wants to test local code or an agent directly against real cluster DNS, env vars, and mirrored traffic without waiting for CI rebuilds.
* **Security engineer:** Wants `3.299.0+` agent images (`GHSA-v4pw-79wr-gqw2` patched), blocked `fs.write` escapes, and zero unattended production traffic stealing.
* **Platform engineer:** Wants child-process resource caps (`4 KiB` / `250 ms` / `16 MiB`) protecting shared cluster agents from runaway filters.
* **Switching costs:** Low from `telepresence` or port-forward scripts; moderate when teams standardize on commercial mirrord Operator queue-splitting policies.

---

## STRIDE Threat Model

| Category | Risk in mirrord (`3.299.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Local process impersonates staging pod | Gate cluster target allowlists in `srx-policy` |
| **Tampering** | `OpenRelative`/`MakeDirAt` escapes to node (`GHSA-v4pw-79wr-gqw2`) | Require `3.299.0+` + read-only `fs` default |
| **Repudiation** | Ad-hoc traffic `steal` unlogged | Log approvals and sessions in `srxd` |
| **Information Disclosure** | Mirrored pod env vars leaked to LLM prompt | Redact env secrets in `srx-sandbox` |
| **Denial of Service** | Runaway `jq` filter stalls agent | Enforce `jaq 3` child-process caps (`3.299.0`) |
| **Elevation of Privilege** | Agent writes host node filesystem | Block `fs.write` and prod targets without gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Node filesystem escape (`GHSA-v4pw-79wr-gqw2`) | Critical | Medium | Cluster node read/write | Version probe | Upgrade to `3.299.0+`; enforce read-only `fs` |
| Unapproved traffic `steal` disrupts staging | High | Medium | Shared team traffic outage | `srx-policy` mode gate | Restrict default to `mirror` mode |
| Pod secrets printed into agent context | High | Medium | Cluster credential leak | Secret redactor | Exclude secret env keys; rotate leaked creds |
| `jaq 3` filter errors silently stop match | Low | Medium | Missed HTTP intercept | Filter test run | Add `?` guards for optional JSON paths |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native backend teams, Kubernetes shops, and AI-agent developers wanting instant local-to-cluster feedback without rebuilding containers. |
| **Positioning & Messaging** | Markets running local processes or AI agents as if inside a Kubernetes pod (`metalbear.com/mirrord`, `3.299.0`) under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `metalbear-co/mirrord` (`5,473` stars), Homebrew, VS Code/IntelliJ marketplaces, and MetalBear Cloud/Teams trials. |
| **Pricing, Packaging & Monetization** | Open-core `MIT` CLI/agent paired with commercial mirrord Operator/Teams (`Undisclosed` revenue/ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up developer frustration with slow `docker build`/`push` loops converts into enterprise Operator concurrency and multi-tenant RBAC licenses. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust speed, `5,473`-star mindshare, IDE plugin polish, and AI-agent environment positioning. |
| **Retention, Expansion & Risks** | Strong daily inner-loop habit; competes with `Telepresence`, `Skaffold`, and `vCluster` ephemeral clusters. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose external `mirrord` (`MIT`) strictly as opt-in Kubernetes `Interop` — zero `LD_PRELOAD` hooks inside `srxd`.
* **Zero-lock-in land-and-expand path:** Keep developers isolated inside `srx-sandbox`, enabling read-only `mirror` mode only when remote cluster parity is requested.
* **Boundary messaging:** Require `3.299.0+` (`GHSA-v4pw-79wr-gqw2` patched), redact mirrored pod env vars, human-gate `steal`/`fs.write`, and adopt its `jaq 3` child-sandbox caps (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes mirrord Effective Today

* Delivers a pure-Rust `MIT` Kubernetes inner-loop tool (`5,473` stars, `3.299.0`) with `jaq 3` child-process filter sandboxing and AI-agent targeting.

### 2. How Sharbh Outperforms or Uses It

* **Zero ambient cluster risk:** Defaults Sharbh agents to offline `srx-sandbox` (`Landlock`/`seccomp`/microVM) rather than attaching live pods.
* **Policy-gated `Interop`:** Allows `mirrord` (`3.299.0+`) in `mirror`/read-only mode with secret redaction and human gates before `steal` or `fs.write` (`srx-policy`, `srxd`).
* **Borrowed filter-isolation design:** Adopts `3.299.0`'s bounded child-process cap model (`4 KiB`, `250 ms`, `16 MiB`) inside Sharbh extension workers (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running `OpenRelative`/`MakeDirAt` handlers without strict container-root confinement (`GHSA-v4pw-79wr-gqw2`).
* Copying raw staging/production pod env vars directly into autonomous agent prompts.
* Injecting `LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` hooks into core ADE processes.

---

## Primary Sources

* [metalbear-co/mirrord Repository (MIT)](https://github.com/metalbear-co/mirrord)
* [mirrord Official Website](https://metalbear.com/mirrord)
* [mirrord `3.299.0` Release Notes](https://github.com/metalbear-co/mirrord/releases/tag/3.299.0)
* [GHSA-v4pw-79wr-gqw2 (`InTargetPathResolver` Escape)](https://github.com/metalbear-co/mirrord/security/advisories/GHSA-v4pw-79wr-gqw2)

---

## Cross-References

* [Telepresence Dossier](../telepresence/README.md)
* [vCluster Dossier](../vcluster/README.md)
* [Skaffold Dossier](../skaffold/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
